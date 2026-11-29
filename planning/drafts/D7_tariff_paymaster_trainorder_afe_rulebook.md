<!--
Drafter: D7 (Claude subagent), 2026-11-27.
Part III §22–§26: Tariff, Paymaster, Train Order, AFE, Rule Book.
Sources read:
- planning/drafts/_DRAFTER_BRIEF.md; planning/PLAN_SPINE.md (binding); planning/brenner/B8_adjudication_and_verdict_register.md (binding), in full.
- planning/brenner/B5_commercial_capital_finance.md, in full (primary source).
- planning/brenner/B7_cross_family_attack.md, in full (C-B5-01..04, CF-06, CF-08 in particular).
- planning/research/R3_franken_accounting_fit.md, in full.
- MOR_CASE.md §2–§5, §7, §8 and Errata ERR-1..5.
- planning/idea_wizard/IW_codex_30_5_15.md I-10, I-11, I-13, I-14, I-15, I-19.
- planning/research/R5_free_rail_data_sources.md §5, §6, §9, §12, §13.
- Excerpts: B2:18–22, :650–655, :953, :1050 (HOS, posting); B3:590–598, :635–660, :794–799, :835–846, :958–966 (value estimand, ARH/foils, execution_authorized, effect classes); B4:335, :367–368, :646 (§236.0, A-012); B6:235–240, :680–710, :730 (§213.237, planner tiers).
- deep-research-results-chatgpt.md lines 13, 26, 32, 52–54, 96–104, 214, 220, 270, 274, 439, 494, 534.
- Mining plan §21 Bullion, §22 Helm I, §23 Helm II, §24 Hallmark (COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:4260–5612).
- Read-only checks: ~/projects/franken_accounting at HEAD b91345bc (2026-11-27): README.md:16–27, :2405, :2909–2910; registries (units, verbs, exit_codes, account_types, entry_classes, evidence_policy); crates fa-journal external_subledger.rs, fa-model ids.rs/rea.rs, fa-canon ir.rs, fa-statements regulatory.rs, fa book.rs, settlement_group.rs. ~/projects/asupersync/franken_decision (v0.7.0): Cargo.toml, src/lib.rs.
-->

## 22. Tariff: commercial — demand, pricing, cost and interchange

Crates (all pure, no asupersync dependency; spine §7.5):
- `frr-econ`: the decision-indexed cost hierarchy, the C3 estimator, the URCS side view, and the tariff, contract, fuel-surcharge and demurrage engines. Round 3 (fresh-eyes Flow A) names its modules: `frr-econ::quote` and `::shipment` (the commercial front end, §22.8.1), `::billing` (commercial triggers and `ChargeId`, §22.9) and `::pricing` (the §22.8 engines, the episode pricing dispatcher and its `PricingInput`, §22.8.1; r4 moved `PricingInput` here from `frr-ledger`). Demurrage has one owner, `frr-econ::pricing`.
- `frr-demand`: shipper and market models, the FAF baseline, sealed private facts per firm, the shipper agents that emit `ShipperMessage`s (§22.8.1), and the industrial-prospecting evidence packs.
- `frr-interchange`: the economics of interchange handoffs (the physical handoff state machine is §16.9's), car hire, divisions, haulage and trackage-rights fees, and settlement economics, including the settlement statement and its digest (§22.9, `frr-interchange::settle`).

Sources: B5 (primary), B7 C-B5-02, C-B5-04 and CF-08, B8 §1.5, §2, §3 (DR-5) and §4.3, IW I-10, I-13 and I-15. All dollar figures in examples are **(illustrative)** unless an anchor is attached.

**Codename crosswalk (DESIGN).** B5 named its subsystems before the spine fixed codenames. The spine wins (spine §5). B5's "Interlocking" is a value-and-capital subsystem and has nothing to do with §29 Interlocking (authority).

| B5 codename (B5 crates) | Plan home |
|---|---|
| Manifest (`frr-money`, `frr-commercial`, `frr-demand`) | `Money` → `frr-core` (§32); commercial engines → `frr-econ`; demand → `frr-demand` |
| Ladder (`frr-cost`) | `frr-econ` |
| Interlocking (`frr-value`, `frr-capital`, `frr-decide`) | C3 estimator → `frr-econ`; capital → §25 AFE (`frr-capital`); cards → §24 Train Order (`frr-decide`) |
| Tariff Bureau (`frr-reg`) | §26 Rule Book (`frr-regime`) |
| Scoreboard (`frr-kpi`) | §23 Paymaster metric engine (`frr-ledger`) |
| Clearing (`frr-acct`, `frr-fa-bridge`) | §23 Paymaster (`frr-ledger`, `frr-fa-bridge`) |
| Mirror (`frr-disclose`) | §14 Test Track (`frr-gen`) generates; §26 Rule Book owns the disclosure rules |

### 22.1 Doctrine

1. **No single cost model is valid for railroad decisions** (CP, B8 §1.5). Every cost number carries the decision question it answers. On a congested resource the reference quantity is C3, the paired-counterfactual network marginal cost computed with common random numbers (CRN). A bounded local approximation is admissible only when its whole error band preserves the decision (DR-5). URCS is a regulatory side view and is never added into a decision.
2. **The objective is long-run economic value.** Operating ratio (OR) is reported and priced, never optimized (spine §7.11). Every KPI ships paired with the metric that its gaming action degrades.
3. **Decisions do not depend on how cash is classified.** Relabeling opex as capex, or leasing as owning, with identical cash timing changes no ranking (PO-ECON-2).
4. **Demand is honest about what public data identify.** A FAF share fit supplies baseline demand only. Price and service elasticities are sensitivity ranges until an independent anchor exists (C-B5-02).
5. **Deterministic engines compute money.** Language models may extract terms from tariffs and contracts. A deterministic engine performs every money calculation and cites each rule it applied (DR:439).
6. **Each firm's private facts are sealed.** Agents see their own firm's channels and the disclosure mirror, never a rival's books (B8 §1.5, CP).
7. **Agents prepare, humans authorize: the owner default (OD-10, MF-14; stated once in D1 §0.4 item 2).** A spot quote inside an approved band is EC-2 and may be released under standing delegation at R4 or above. Contracts and tariff publications are EC-3 and are released per effect, never standing by default (OD-03) (B3:840–844; B8 §1.3; effect classes owned by §29). (r5, CO4-I6-5 and CO5-I1-4(a); r4 said "OD-03 forbids a standing EC-3 exception", but OD-03 is the owner's route to one, D1 §0.4 item 2.)

### 22.2 Brenner verdicts (final states)

| Item | Final state (anchor) | Consequence in this section |
|---|---|---|
| H-001 URCS Phase III as the decision cost | **Refuted** as a decision model; **retained** as the R-level regulatory view (B5 §8; EV-001–EV-004) | `R` is a separate type that cannot enter a decision sum (§22.3, G-ECON-2) |
| H-002 LP duals as the decision cost | **Refuted** as the sole model; S-level price and candidate generator (B5 §8) | Duals generate candidates. They are decision-valid only on C3-fitted curves inside their validity range |
| H-003 own-activity costing (ABC) | **Refuted** as a decision model; becomes rung C2 (B5 §8) | C2 enters a decision only through the scoped admission rule of §22.4.1 and G-ECON-1; low utilization alone never admits it (round 0 read "valid only where every touched ρ_window ≤ 0.5", now the first escalation default) |
| H-004 decision-indexed hierarchy with C3 | **CP, amended** (B8 §1.5; DR-5) | C3 is the reference; the analytically bounded local approximation of §22.4.3 is admissible |
| H-005 demand dominance | **Active, level-split** (B5 §8) | Settled per decision by VOI on the card (§24), never as a global rule |
| H-007 OR as the objective | **Refuted** (EV-010, EV-019) | §22.6 |
| Demand and elasticity | **Amended** (C-B5-02; B8 §1.5) | §22.7: baseline only; ranges until anchored; EVSI, not EVPI (§24.4) |
| H-010 sealed facts plus disclosure mirror | **CP** (B8 §1.5); T-ECON-12b (was B5 T-012b) gap test deferred | §22.7.4 |
| GB-2 legal wording and cost separation | **Amended** (C-B5-04) | §22.5: the 180% sentence is restricted to its proceeding; the hypothetical URCS number is kept apart from the direct operating cost |
| Commercial cost vs maintenance | **Adopted** (CF-08) | §22.4.5: Tariff owns the network marginal valuation; §18 Section Gang owns the intervention and schedule |

### 22.3 Data model

`Money`, `Currency` (`Usd | Cad | Mxn`, D9 §32.3), typed IDs and the tick (`Tick`, `DurationMs`) come from `frr-core` (owned by §32). Claims, evidence colours and bounds (`EvidenceColour`, `ClaimValue<Q>`, `Bounds<Q>`) come from `frr-claim` (owned by §6–§10, D2 §8.6); the card's `EvidenceSummary` is §24.3's. `Determinism` is D9 §36's. The sketches below list only what Tariff owns, plus (r5, CO4-I6-3) the small shared shapes the D7 sketches named without defining. (r4 wrote `Ccy`, `Color`, `DeterminismClass`, `Estimate<T>`, `ValidTime` and `TickRange`, none of which any section defines; r5 uses the defined `Currency`, `EvidenceColour`, `Determinism`, `ClaimValue<T>`, D2 §6.3's `ValidWindow` (whose `TimeBound::Unbounded { witness }` end cites the operative instrument, CO5-I1-4(b)) and `Bounds<Tick>` throughout D7, and `frr-claim` alone defines the Gauge names, D2 §8.6.)

```rust
// ---- cost levels: separate types so that the illegal sums do not compile (G-ECON-2) ----
pub enum DecisionCostLevel { C2OwnActivity, C3NetworkMarginal, C4LongRunIncremental }
pub struct DecisionCost {                     // the only cost type frr-decide accepts
    pub amount: Money, pub level: DecisionCostLevel, pub method: C3Method,   // method is C3Method::NotApplicable for C2
    pub counterfactual: CounterfactualSpec,   // "drop shipment S", "add 2 trains/day on corridor K", …
    pub se: Option<Money>, pub band: Option<ErrorBand>, pub color: EvidenceColour, pub determinism: Determinism,
}
pub struct CertifiedActual(pub Money, pub FaCertificateRef);   // C0: calibration and variance only; never a forward cost
pub struct DriverCard {                                         // C1: $ per driver unit, by avoidability horizon
    pub driver: CostDriver /* CarHour | CarMile | TrainMile | GtmKgMm | CrewStart | LocoHour | Switch | Lift | Gallon */,
    pub rate: ClaimValue<MoneyRate>, pub horizon: Avoidability /* Immediate | Quarter | Year | LongRun */,
    pub fixed_share: Ratio, pub fitted_on: Vec<FaCertificateRef>, pub color: EvidenceColour,
}
pub struct UrcsView { pub vc: Money, pub r_vc: Ratio, pub year: UrcsYear }  // R: no Add impl with DecisionCost
pub struct ReportingOnly<T>(T);                                  // allocated overhead etc.; frr-decide cannot unwrap it
pub struct DualPrice { pub resource: ResourceRef, pub value: MoneyRate, pub validity: Range<i64>,
                       pub curve: CurveProvenance /* C3Fitted{surface} | Assumed */ }  // S

// ---- the C3 estimator and its admissible substitutes (DR-5) ----
pub enum C3Method {
    PairedCrn { reps: u32, rho_crn: f64 },                 // reference: paired kernel runs sharing §15.10 latent-life DrawKeys (spine §7.7)
    MetaModel { surface: SurfaceId, trust: TrustRegion },  // surface fitted from PairedCrn runs; a screen until its error envelope is admitted (G-ECON-4)
    BoundedLocal { surface: SurfaceId, bound: LocalBoundKind, fit_err: ErrorBand },  // admitted only if the whole decision interval preserves the decision
    NotApplicable,
}
// Renamed from `BoundKind` in round 3: §16.4 defines a different `BoundKind` for certified solver bounds (fresh-eyes Flow A item 16).
pub enum LocalBoundKind { ConvexTangentSecant /* k·D'(λ) ≤ ΔD ≤ k·D'(λ+k) on a convex reference */, LipschitzWindow { l: f64 } }
pub struct MarginalCostSurface {                           // one per resource × direction × time window
    pub resource: ResourceRef /* segment×dir×window | terminal×shift | fleet pool | crew pool */,
    pub delay_fn: ConvexPiecewise /* train-hours vs trains per window; convex by construction, which is no evidence
                                     that the simulator's intervention response is convex (§22.4.3) */,
    pub trust: TrustRegion /* bound to plan, topology, resource, window, perturbation size and demand regime */,
    pub envelope: Option<AdmittedErrorEnvelope> /* None ⇒ candidate screen only */,
    pub fitted_from: Vec<PairedRunRef>, pub color: EvidenceColour,
}
pub struct ErrorBand { pub lo: Money, pub hi: Money }      // whole band, not a standard error

// ---- the contribution ladder: nested counterfactuals, never an allocation (B5 §9.6) ----
pub struct ContributionLadder<S: Scope /* Shipment | Lane | Corridor | Line | Network */> {
    pub scope: S, pub period: Period, pub basis: Basis,
    pub revenue: RevenueBreakdown,             // base, fsc, accessorial, demurrage, storage, incentives_contra
    pub own_variable: DecisionCost,            // C2
    pub congestion_externality: DecisionCost,  // C3 − C2; signed (density can lower others' cost)
    pub avoidable_local: DecisionCost,         // drop S at its own level: locals, yard job, branch MOW
    pub jointness_residual: Money,             // Σ children − parent; reported, never allocated away
    pub allocated_overhead: ReportingOnly<Money>,
    pub capital_charge: DecisionCost,          // WACC × capital on a declared AssetValuationBasis (§25.9)
    pub per_binding_unit: Vec<(ResourceRef, MoneyRate)>,   // per car-day, per slot-hour, per crew-start (GB-ECON-3)
    pub urcs_view: Option<UrcsView>,           // side view only; shown on the reconciliation line
    pub color: EvidenceColour,
}

// ---- r5 (CO4-I6-3, type lint): shapes the D7 sketches named without defining. Variants are the round-4 comments ----
pub struct Blake3(pub [u8; 32]);       // the plan's content digest; frr-core::key (D9 §35.1)
pub struct MmrRoot(pub Blake3);        // root of a Merkle mountain range over canonical line digests (§23.4.3 aggregation)
pub enum CostDriver { CarHour, CarMile, TrainMile, GtmKgMm, CrewStart, LocoHour, Switch, Lift, Gallon }
pub enum Avoidability { Immediate, Quarter, Year, LongRun }
pub struct MoneyRate { pub per_unit: Money, pub unit: ReportUnit /* §32.2 registered unit */ }
pub struct UrcsYear(pub u16);
pub enum CurveProvenance { C3Fitted { surface: SurfaceId }, Assumed }
pub struct DecisionQuestion { pub class: DecisionClass /* §24.3 */, pub alternatives: Vec<AltId>, pub scenarios: ScenarioSetDigest }
pub struct CounterfactualSpec { pub baseline: PlanVersionRef /* D5 */, pub change: Blake3 /* canonical perturbation, e.g. "drop shipment S" */ }
pub struct ConvexPiecewise { pub knots: Vec<(u32 /* trains per window */, DurationMs /* train time */)> }  // slopes nondecreasing, checked at construction
pub struct TrustRegion { pub plan: PlanVersionRef, pub topology: Blake3, pub resource: ResourceRef, pub window: Bounds<Tick>,
                         pub max_perturbation: u32, pub demand_regime: Blake3 }
pub struct AdmittedErrorEnvelope { pub band: ErrorBand, pub support: TrustRegion, pub admitted_by: EvidenceRef }
pub trait Scope {}                     // implemented by the ladder levels Shipment | Lane | Corridor | Line | Network
pub struct RevenueBreakdown { pub base: Money, pub fsc: Money, pub accessorial: Money, pub demurrage: Money, pub storage: Money,
                              pub incentives_contra: Money }
pub enum Period { Month(FiscalMonth), Quarter { year: FiscalYear, quarter: u8 }, Year(FiscalYear), Dates(Bounds<CivilDate>) }
pub struct FiscalYear(pub u16);
pub struct FiscalMonth { pub year: FiscalYear, pub month: u8 /* 1–12 on the entity's fiscal calendar, §32.4 */ }
pub struct Qty { pub amount: i64, pub unit: ReportUnit }          // an exact quantity in a §32.2 registered unit
pub struct Weeks(pub u16);
pub struct Timed<T> { pub value: T, pub valid: Bounds<CivilDate> }   // a dated value, such as the §12.5 dated party of a site
pub struct SourceVersion { pub source: SourceRef /* §11 */, pub version: u32, pub digest: Blake3 }
```

**Opaque references in D7 and their owners (r5, CO4-I6-3).** The R15 lint counts the opaque `…Id`, `…Ref`, `…Key`, `…Digest` and `…Hash` names separately. Each one used in a D7 sketch is owned as follows; the owning section defines its meaning and placement, and D7 only carries it.
- **§6–§10 Gauge (`frr-claim`):** `AnchorRef`, `EvidenceRef`, `ForecastId`, `GeneratorLawRef`, `ElicitedLawRef`.
- **§11 Waybill:** `SourceRef`, `IndexSeriesRef`.
- **§12 Roadbed:** `PartyId`, `NodeId`, `LineId`, `EndpointRef`, `NetObjectRef`, `RouteRef`, `InstrumentRef`, `AgreementRef`, `RegionRef`.
- **§14 Test Track:** `SealedRef`, `ScenarioId`, `DemandPathId`, `DisruptionPathId`, `ExecutionPathId`, `FuelPathId`, `InflationPathId`, `LaborPathId`, `ModalCostPathId`, `RatePathId`, `RegimePathId`, `CompetitorDrawId`.
- **§15 Train Sheet and `frr-core`:** `RailroadId`, `EventId`, `EventRef`, `FuelPadId`, `CustodyIntervalRef`, `ResourceRef`, `UnitId` (the authority unit of `FuelSite::OnLine`, D5 §15.18).
- **§32 (D9):** `ConversionLawId` (§32.2's registered conversion law).
- **§16 Trip Plan:** `OrderId`, `CarTypeId`, `PlanChangeRef`.
- **§18 Section Gang:** `AssetId`, `InstallationId`, `RenewalNeedId`, `WorkScopeRef`, `AvoidableCostRef`.
- **§20 Extra Board:** `CrewId`, `AgreementRuleRef`.
- **§27–§28 Roundhouse:** `FirmId`, `FoilRef`, `TerminalValueReceiptRef` and `TerminalReferenceReceiptRef` (addressing D8 §28.7's `TerminalValueReceipt` and `TerminalReferenceReceipt`), `HandoverPolicyRef`, `DisposalMarketRef`, and `FlowPerimeterRef` and `PairedRunRef` (`frr-core` digests, D8 §28.7; r6, CO6-I5-7 (b)).
- **§29 Interlocking:** `EffectDraftRef` (in prose only since r5 removed it from the card, §24.3), `EffectReceiptRef`, `RoleRef` (§29.6).
- **§22 Tariff (this section):** `TariffId`, `TariffItemRef`, `ContractRef`, `QuoteRef`, `RfqId`, `CarRequestId`, `ShipperSiteId`, `ShipperMessageRef`, `ProductFlowRef`, `LadingRef`, `AccessorialRef`, `FscProgramRef`, `IncentiveTierRef`, `ApprovedBandRef`, `ChargeAuthorityReceiptRef`, `NoticeReceiptRef`, `DecisionCostRef`, `SurfaceId`, `LegRef`, `InterchangeAgreementId`, `EquipmentCompensationRef`, `ClearingHouseId`, `CommercialChangeRef`, `TypedEventRef`, `FlowId` (a §22.7 demand flow).
- **§23 Paymaster:** `AccountFamilyId`, `AccountLeafRef`, `AccountRef`, `AllocationId`, `BookId`, `CashTransferRef`, `CostCentreRef`, `DisputeRef`, `EconomicLegRef`, `FaCertificateRef`, `FaEntryRef`, `FaPartyRef`, `GenerationId`, `KpiId`, `PartitionPolicyId`, `PolicyRef`, `PostingManifestRef`, `PreparedPartRef`, `PrincipalScopeRef`, `PropertyUnitRef`, `ResolutionEvidenceRef`, `ResolutionPairId`, `StatementDefRef`, `SupplyTermsRef`, `UsoaFunctionRef`, `UsoaObjectRef`, `AbsenceProofRef`, `CompensationPlanRef`, `RateTableRef` and `PayCalendarRef` (`frr-ledger`, §23.4.1).
- **§24 Train Order:** `DecisionId`, `AltId` (declared in `frr-core::key`, D8 §29.6; its meaning stays in §24.3; r6, CO6-I5-7 (c)), `LossMatrixRef`, `ScenarioIndexRef`, `ScenarioSetDigest`, `WeightingRef`, `StudyLikelihoodRef`, `StudyOutcomeRef`, `AdmissibilityReceiptRef`.
- **§25 AFE:** `CandidateId`, `ClusterId`, `StageGateId`, `ScheduleRef`, `LeaseRef`, `FacilityRef`, `ReferenceClassRef`, `CompositionWitnessRef`, `RouteCertificateRef`. `AffordabilityReceiptRef` is an opaque `frr-core::key` digest whose content §25.7 owns (I5 settled CO4-I4-2(e) in r5; D9 §35.1 records it, CO5-I5-7 (b)).
- **§26 Rule Book:** `PremiseRef`, `RegimeId`, `RegimeRef`, `LawVersionId`, `DeterminationRef`, `ProceedingRef`, `ProvisionRef`, `ClauseRef`, `CodeListId`, `ConditionRef`, `DocketActionId`, `DocketRef`, `FindingRef`, `PredicateRef`, `PredicateReceiptRef`, `ApplicabilityReceiptRef`, `MovementRef`, `OrderRef` and `RateRef` (CTA orders and rates, §26.4), `TriggerRef` and `ApplicableExtentRef` (§26.9), and `BusinessCalendarRef` (the §26.9 business-calendar reading row that D5 §20.4's `ExtensionReport` cites; r5, CO5-I3-3).

**Why separate types instead of a `level` field and a runtime check.** B5 §9.5 proposed a `CostModelLevel` field plus guards. A field can be ignored by a careless sum, and a guard catches it only at run time. With `UrcsView` and `ReportingOnly<T>` as distinct types with no `Add` into `DecisionCost`, the illegal sums of G-ECON-2 fail to compile, and the run-time guard remains for values that arrive through serialization. The cost is some conversion boilerplate at the reconciliation line, which is the only place both kinds appear together.

**DESIGN · Commercial identities: one key per thing (round 3; fresh-eyes Flow A items 5, 6, 8 and 12).** Round 2 gave the shipper four names (`CustomerId`, `ShipperSiteId`, `PartyId`, `PartyRef`), the carrier three (`RailroadId`, an undefined `CarrierId`, `PartyId`) and left four handoff keys undefined. Each thing now has one key with one owner. The newtypes that the kernel, `frr-plan` or `frr-yard` must carry are `frr-core::key` IDs, because those crates cannot depend on `frr-econ`, `frr-demand` or `frr-interchange` (§35.2). This section defines what each key means and how it is derived. Registering the newtypes in `frr-core::key` is a §32 and §35.1 hand-off.

| Thing | The one key | Owner of the meaning · crate of the type | What it replaces or binds |
|---|---|---|---|
| Legal party: shipper, consignee, payer, car owner, fuel supplier, contract party, instrument issuer, statutory payee | `PartyId` | §12.5 Roadbed (CF-01) · `frr-net` | D5's `ServicePromise.recipient: PartyRef` becomes `PartyId` (I3 hand-off). The §23.4.3 FA posting dimension is renamed `FaPartyRef`, so `PartyRef` no longer names two things |
| A shipper's rail-served site (industry track or transload location) | `ShipperSiteId` | §22.7.2 `ShipperSite` · `frr-core::key` newtype | The kernel's and Trip Plan's `CustomerId` (§15 `Placement`, `Release`; §16 `CarOrder`, `PlacementNotice`, the `Placed` car state; §17 `Spot`, `Pull`, `ToCustomer`, `IndustryStop`) is this key under its §15 name, and the rename is an I3 hand-off. A site resolves to its dated shipper `PartyId` through `ShipperSite.party`, so the demurrage payer of a `Placement` is resolved, never assumed (§22.8, §1333.3) |
| Operating carrier in a scenario | `RailroadId` | §15 kernel (§15.5 world state) · `frr-kernel` input types | Tariff's undefined `CarrierId` is retired. Every operating-carrier field in §22–§23 (custodian, liable carrier, host, tenant, counterparty, billing carrier) is a `RailroadId`. Party roles such as car owner and instrument issuer stay `PartyId` |
| A carrier's legal entity and book | `CarrierBinding { railroad: RailroadId, party: PartyId, firm: FirmId, valid: ValidWindow }` (D2 §6.3; r4 wrote `ValidTime`. An open-ended binding's end is `TimeBound::Unbounded { witness }`, citing the instrument or registry row that leaves it open; r5, CO5-I1-4(b)) | Scenario registry, generated by §14 Test Track in the gym and taken from §12 parties in real mode | One dated row per railroad. The issuer `PartyId` of a published instrument resolves to a `RailroadId` only through this row, and the bridge maps a counterparty to its FA party the same way. A §22.10 public-mode computation declares the bindings for the issuers it covers |
| RFQ, quote | `RfqId`; `QuoteRef { id: QuoteId, version: u16 }` | §22.8.1 `frr-econ::quote` mints them · `frr-core::key` newtypes, with `ContractRef` and `TariffItemRef` (r4, CO3-12 (4): r3 placed the type in `frr-econ::quote`, but the shipper-side `frr-demand::message` carries these IDs and cannot depend on `frr-econ`) | `PricingAuthority::Quote(QuoteRef)`, `AuthorityCite`, `QuoteAcceptance.offer` |
| Shipment | `ShipmentId` | Minted by Tariff, `frr-econ::shipment` (§22.8.1) · `frr-core::key` newtype | `TripPlan.shipment`, `ServicePromise.shipment`, `CarOrder.shipment`, `BillingSegmentRef.shipment`, `TypedEvent::Revenue.shipment` |
| Charge | `ChargeId` | Assigned by Tariff, `frr-econ::billing` (§22.9) · `frr-core::key` newtype | One per billable occurrence, stable across retries, carrier-leg decomposition and evidence revisions |
| Charge component and its revision | `ChargeComponentRef { charge_id, line, revision }` | Tariff and `frr-interchange` assign the semantic line key (§22.9) · `frr-ledger` contract type (§23.4.1) | Base, surcharge, incentive or division lines of one `ChargeId`. `TypedEvent::{Revenue, CarHire, Interline}` and `SettlementLine` carry `component`, so their charge accessor is `component.charge_id` (r4, review D item 2) |
| Designated interchange | `InterchangeId` | §16.9 and §12 · `frr-core::key` newtype | `InterchangeRef` (§16 `HandoffPoint`, `TripLeg.handoff`) and the `InterchangeId` of `UsageEvent::CustodyTransfer` become one key (I3 hand-off) |
| One car's handoff, and one offer of it | `HandoffLineageId`, `HandoffAttemptId` | §16.9 (physical) · `frr-core::key` newtypes, derived as §22.9 states | The lineage is the "once per car and handoff lineage" key of §16.9; the attempt is the `attempt` of `InterchangeOffered` |
| Interchange agreement | `InterchangeAgreementId` | §22.9 · `frr-interchange` | Renames round 2's `AgreementId`, which also names the §20 crew labour agreement |
| Settlement | `SettlementId`; `SettlementDigest` | §22.9 · `frr-core::key` newtype (the ID); `frr-interchange::settle` (the statement it digests) | `PendingPair.settlement` and `.digest` (§23.6), `TypedEvent::Interline.settlement`, `CashMoved.settlement`, `ResolutionReason::Netting` |

### 22.4 The cost hierarchy and how C3 is computed

#### 22.4.1 When each level is valid (DESIGN; B5 §9.5, amended by DR-5)

| Level | What it computes | Valid for | Invalid for | Color cap |
|---|---|---|---|---|
| **C0** FA certified actual | What was spent (§23) | Reporting, variance, fitting C1 | Any forward decision (sunk) | Verified for real books; Validated in the certification lane |
| **C1** driver card | $ per driver unit by avoidability horizon, with fixed share | Inputs to C2–C4; in public mode derived from R-1 and URCS (Estimated) | Direct use as "the cost" of a shipment | Weakest source |
| **C2** own activity | The movement's own simulated activity × C1 | Decision use inside a checked separable scope or a supported C3-equivalence envelope (C2 admission, below) | Anything touching ρ_window > 0.7; any decision use with a missing or out-of-scope admission (G-ECON-1) | ≤ simulator calibration color |
| **C3** network marginal | Δ total system cost between paired runs with CRN; or a meta-model surface inside its trust region with an admitted error envelope; or an admitted bounded local approximation | Accept/reject, price floors, service-plan changes, capital, abandonment, congested maintenance windows (CF-08) | Meta-model outside its trust region or without an admitted envelope; a decision interval that straddles the decision | ≤ simulator calibration color; real carriers ≤ Estimated (EV-027) |
| **C4** long-run incremental | C3 plus the capacity capital needed to hold the service standard as volume grows | Multi-year contracts, franchise valuation, growth pricing | Short-run spot decisions | ≤ capital-model color |
| **R** URCS Phase III | Regulatory variable cost and R/VC | The jurisdictional threshold in its own proceeding (§26.5), rate-case screening, STB abandonment costing | Any decision sum (G-ECON-2) | Verified as a reproduction of the regulator's model; says nothing about truth |
| **S** LP/MIP duals | Shadow prices with validity ranges | Candidate generation; prices inside the service-design optimizer | A decision, unless the curve is C3-fitted and the change lies within the validity range | ≤ the C3 surface color |

**DESIGN · C2 admission.** Measure ρ_window as utilization per resource × direction × time window, never as a daily average, because a siding 60% utilized on the day can be full in its four-hour directional peak (EV-005, DR:262). The round-0 thresholds stay as escalation defaults, but utilization alone never admits C2 into a decision:
- **All touched ρ_window ≤ 0.5.** Require either a checked *separability witness* or a scoped C3 audit. A separability witness is a check on the pinned plan that the counterfactual moves no other train's schedule, connection, crew start, recrew or fleet assignment over the perturbation support, so the externality C3 − C2 is zero on that support.
- **0.5 < ρ_window ≤ 0.7 (the round-0 gray zone).** Require a scoped C3 audit on the same resource class (GATE-ECON-1 fixture).
- **Above 0.7.** C3 or an admitted DR-5 bounded approximation (§22.4.3).
- **What an audit pins.** The plan, the resource and window set, the load range, the perturbation, and the reachable crew, connection and fleet thresholds. Its error allowance must be smaller than the current decision margin.
- **Escalation.** An unknown resource load, a reachable threshold crossing or a query outside the audited scope escalates to C3 or to an admitted DR-5 bound. Standalone C2 components remain available for explanation on the reconciliation line.

**Why utilization is not enough.** PO-ECON-3 already contains the counterexample: a missed connection or a new crew start creates a material discrete cost while every resource is lightly loaded. A guard that checked utilization alone would admit exactly the mutant PO-ECON-3 must reject. The witness is the cheap path, so KILL-ECON-1 keeps a viable fast route for uncongested pricing classes.

#### 22.4.2 C3 by paired simulation (the reference)

1. **Pair (DESIGN).** Build both arms from one state: base, and base plus the counterfactual (add the traffic, drop the shipment, change the plan, add the siding). Both arms share the §15.10 latent-life `DrawKey`s (spine §7.7; C-B2-03; ID-46) wherever stream meaning and entity identity correspond, so a given train's failure and weather draws are the same in both arms. Exogenous draws are preserved across arms; realized event times and draw use may differ. Report shared and arm-specific draw coverage, and qualify variance reduction on the paired *decision* difference, not on total cost alone.
2. **Run.** Execute both arms in Train Sheet (§15) at T1 for the decision horizon, `reps` replications each. Replications are the parallel unit (spine §7.5); `frr-runtime` schedules them behind bounded admission (§33).
3. **Difference (DESIGN).** Compute C3 at a declared firm or network perimeter. The cost components are delay train-hours × resource-specific delay cost, car-days, crew starts and recrews, locomotive hours, fuel, missed connections, service-commitment penalties and the demand response through the TLC model (§22.7). Show Δ revenue and Δ retained demand alongside Δ cost. **Each realized consequence has one economic component and one pricing basis.** Service-commitment penalties enter as the payouts realized on each paired leaf, so their expectation enters C3 exactly once. A tail-risk charge is never added on top of C3 as a second copy of the same payouts; a declared risk premium or constraint is separate and sits outside C3 (§22.8.2; PO-ECON-14; r7, DR P-06). A composite train-hour rate (A-ECON-3) declares the crew, equipment and service components it already contains, and those components are then not priced again from their own clocks. Use aligned terminal continuation (§28.4), or demonstrate that unfinished flows and obligations cancel at the horizon. Report the paired mean, its interval and ρ_CRN.
4. **Attribute.** Use the kernel's resource × window delay attribution (owned by §15; B5 OPEN-10, carried as OPEN-ECON-5) for diagnosis. This is what makes C3 a cost that charges the *causing* train, where ABC charges the *suffering* train (GB-ECON-1). Preserve an unattributed or interacting residual when the attribution cannot identify unique causes; the paired total is primary. In multi-carrier runs, show each affected firm's cost and the joint total, with internal transfers eliminated at the joint perimeter.
5. **Stop (DESIGN).** Freeze the comparator, material margin, pair schedule, family error budget and compute cap before evaluation. Use one final look by default, or a registered group-sequential or anytime-valid procedure with an applicable error guarantee. Admit a sign or ordering only when the paired decision interval, widened for material model uncertainty, lies wholly inside one decision region. At the cap, return `Indeterminate` with the interval, the pairs consumed and the next useful evaluation.

**Why a fixed final look.** The previous rule stopped at the first `reps` where SE < |mean − threshold|. An estimate that clears that margin can still have a substantial sign error, and checking after every replication inflates the error rate in a way the nominal SE does not show. A strong ρ_CRN on total annual cost can also coexist with unusable precision for a quote that turns on one terminal window, which is why the decision difference is the estimation unit. The worst useful test is a near-threshold case in which several early looks favor the wrong action (PO-ECON-3).

**HYPOTHESIS · Illustrative affordability arithmetic (A-ECON-1, was B5 A-001).** With equal arm SDs of $2.0M and a target paired-mean SE of $0.25M, unpaired runs need (2.83/0.25)² = 128 replications per arm; paired runs need 39 at ρ = 0.7 and 13 at ρ = 0.9 (counts rounded upward; the earlier "38" rounded down). GATE-ECON-2 records ρ_CRN, the core-seconds, and the probability of resolving the predeclared decision margin at matched budget.

#### 22.4.3 Admissible substitutes for paired runs (DR-5)

- **Meta-model (DESIGN).** A `MarginalCostSurface` per resource × direction × window, fitted from paired runs, is a candidate screen until a decision-valid error envelope is admitted for its query support. Its trust region is bound to plan, topology, resource, window, perturbation size and demand regime. Queries inside the trust region with an admitted envelope return C3. Outside its support, or without admitted error bounds, the estimator falls back to paired runs, and if the budget is exhausted it returns a typed unresolved result and the card refuses (G-ECON-4).
- **Bounded local approximation (DR-5 synthesis; DESIGN).** For a convex reference, or an approximation whose convexity is admitted on its support, the exact discrete increment of k trains obeys k·D′(λ) ≤ ΔD ≤ k·D′(λ+k). Widen that band by the error of the increment (including both endpoint errors when only level errors are available) and by the affected-resource, price and response terms. The result is the **analytic decision interval** [ΔC_lo, ΔC_hi]. Topology, regime and plan changes are explicit exclusions. The approximation is admitted only if the decision is the same over the whole joint interval: for accept/reject, the contribution has the same sign everywhere in it; for a ranking, no pair of alternatives swaps and no requirement changes inside it. If the interval straddles, the estimator escalates to paired runs (G-ECON-8). It never reports the approximate decision.
- **What admits convexity.** A convex fitted curve is convex by construction, so its fit proves nothing about the simulator's full intervention response near a path or operating-plan change. The envelope itself is tested on held-out multi-resource and nonconvex regime changes (GATE-ECON-8), not by checking the convexity of its fitted representation.
- **Worked check on GB-ECON-1's corridor (illustrative; A-ECON-2's curve).** At λ = 22 → 24 trains/day, D′(22) = 10.31 train-h per train and D′(24) = 42.0, so the band is [20.6, 84.0] train-h/day, or [$30.9k, $126.0k] at $1,500/train-h. At R = $25,000 and direct cost $14,000, contribution lies in [−$115.0k, −$19.9k]: reject at both ends, so the approximation is admitted and agrees with the paired answer (−$51.6k). At the break-even price of $76,625 the band is [−$63.4k, +$31.7k], which straddles zero, so the card escalates to paired runs.

**Why admit an approximation at all.** B5 held that C3 by paired simulation is the only valid estimator on a congested resource. B7 argued that an analytically bounded approximation is just as valid when its band cannot change the answer. B8 DR-5 adjudicated a synthesis: C3 stays the reference quantity, and the bounded approximation is admissible. The deciding observation is a decision-error comparison near the capacity knee at equal compute (GATE-ECON-8). The rejected alternative, "C3 by paired runs for every decision", is correct but spends the compute budget of A-CAP-1 on decisions that a convexity bound already settles. The approximation is not a point estimate with an error bar; a point estimate inside a band that straddles the threshold is exactly the case where it is refused.

#### 22.4.4 The reconciliation line

Every card that touches a congested resource shows one line with five numbers, each with its level and basis: URCS VC (R), C2, the externality (C3 − C2), C3, and the contribution at C3 (DESIGN; B5 §9.5). The regulatory view is visible on the card and never added in. The URCS-vs-C3 gap is itself a reported artifact, because URCS variabilities come from a one-time 1980s regression that remains statutorily binding for jurisdiction (AN-003; EV-001).

"Reconciliation line" is bookkeeping wording under ID-40 case (b): it lines up figures computed on different bases, including the FA certified actual. It never asserts agreement between a twin output and public data, which is parity, holdout validation or prospective scoring (MF-1).

#### 22.4.5 Congested maintenance windows (CF-08)

- §18 Section Gang generates candidate maintenance schedules, using track-time duals as prices (B6:687–690). Duals generate candidates only (CF-08).
- Before a maintenance program on a congested resource is ranked, Tariff replays track time, detours and service **jointly** in paired scenarios and returns a `WindowValuation` per candidate: the C3 of the possession, detour and service loss, with its method and band.
- **DESIGN · One owner for each part (r4; fresh-eyes 1.3 items 5 and 7).** Section Gang owns the physical intervention, the program (`MaintenanceProgramRef`) and each checked schedule of it (`MowScheduleRef`), both defined in D6 §18.6. Tariff owns `WindowValuationRequest`, `WindowValuation` and the joint paired replay that fills it, in `frr-econ`; the fork enters as §15's `InterventionBody::PossessionProgram { schedule }`. Building it is an I6 bead hand-off. The duals-only refusal is implemented once, here: a `WindowValuation` whose `joint_replay` is on the card's `ScenarioSetDigest` is the only admissible ranking input for a congested maintenance program, and PO-ECON-13 verifies that a card without one is refused. D6 §18.6, §25.4 and G-CAP-7 cite this rule instead of restating it.

```rust
pub struct WindowValuationRequest { pub candidates: Vec<MowScheduleRef /* §18.6 */>, pub scenario: ScenarioIndexRef,
                                    pub horizon: Bounds<Tick>, pub decision: DecisionQuestion }
pub struct WindowValuation { pub schedule: MowScheduleRef, pub c3: DecisionCost, pub detour_trains: u32,
                             pub service_loss: Money, pub joint_replay: PairedRunRef }   // the receipt PO-ECON-13 checks
```

#### 22.4.6 The exposure meter: independent producer of `ExposureBoundReceipt` (r7, DR P-03)

D8 §29.7 defines `ExposureBoundReceipt { payload, portfolio, horizon, support, model_version, expiry, kind: ExposureClaimKind }`, plus `level`, `effect_bound`, `joint_bound`, `composition`, `producer` and `signature`, and the release checks that consume it (I5). The transactional invariant there is that reserved exposure fits the cap. A bounded-loss claim needs more: a receipt that the reserved number covers the adverse exposure. Tariff names that receipt's producer here.
- **Producer (DESIGN).** `ExposureMeter` in `frr-econ` is a pure function of the frozen effect payload, the portfolio head, the horizon, the registered scenario support and a pinned model version. Interlocking (§29) invokes it on the frozen draft. The proposing agent never calls it, supplies nothing to it beyond the payload, and cannot see the receipt before it proposes. The meter runs as its own service profile with its own signing key in the §31.4 identity and custody manifest, not in `frrd` and not linked into `frr-release` (D8 §29.7 step 5; I5 CO7-I5-6 (a)). `frr-release` sends it the frozen payload, the portfolio head and the open entries, consumes only the signed receipt, and links no model crate.
- **What it computes.** Two numbers, on the receipt's support over the named horizon:
  - `joint_bound` is the conservative adverse exposure of the outstanding reserved portfolio with this effect. That is the C3 of the capacity, connections and customer loss they displace together (§22.4.2–§22.4.3).
  - `effect_bound` is the increase in the joint bound from adding this effect at that portfolio head.

  The `kind` states what the numbers are:
  - `DeterministicBound` only from exact enumeration or an admitted DR-5 decision interval (§22.4.3) on the registered support, taking its adverse end, and only with a checked portfolio composition (a joint evaluation, or a verified netting or subadditivity witness);
  - `CalibratedRiskLimit` from a paired C3 estimate under an admitted probability or elicited weighting (§24.5), with its tail level stated; it is never labelled an absolute loss cap;
  - `BudgetEstimate` otherwise, which supports no bounded-loss claim.
- **The floor is not a receipt.** The §22.8.1 payload floor ℓ_floor remains a consistency check on the agent's ℓ. A receipt below ℓ_floor is inconsistent and refused. A receipt above it is still checked on its own basis.
- **Portfolio.** A sum of isolated bounds is a bound only with a composition witness. A receipt minted against one portfolio head is stale once the head moves.
- **Fixtures (PO-ECON-15).**
  - *Counterexample:* ten cars quoted at the band reference rate. ℓ_floor = 0 and the agent reports ℓ = 0, but the meter's modelled adverse exposure on the support is USD 100,000 (illustrative: a binding connection is displaced). Against a USD 25,000 cap the receipt either charges at least USD 100,000, so standing release refuses, or carries no `DeterministicBound`, so the bounded-loss claim is refused.
  - *Joint exposure:* two quotes with isolated exposures of USD 15,000 each jointly cross a connection threshold to USD 60,000 (illustrative). The sum-of-isolated value (USD 30,000) is not a bound. Composed at the first quote's head, the second receipt carries `joint_bound` USD 60,000 and `effect_bound` USD 45,000. D8 §29.7's release fixture (10,000 + 10,000 → 30,000, netting control 12,000) is the release-side twin.
  - *Green control:* one quote frees the capacity the other consumes. Verified netting lowers the joint exposure, and the receipt carries the netting witness.
  - *Stale head:* a receipt minted at portfolio head h and presented at h + 1 is refused.
  - *Named mutant:* `floor-as-receipt`, which accepts ℓ_floor as the receipt. It must fail the zero-floor case.
- **Milestone.** M1 for the fixture on a synthetic two-quote corridor. The meter must exist before any R4 standing release, which is D8 GATE-AUTH-5's timing. The bead is BD-0342 (WP-26, M1), upstream BD-0144 only. D8 §29.7's receipt check is downstream of it: BD-0258 reruns these fixtures under standing caps (r7, CO7-I6-4 (b); was "an I6 hand-off (CO7-I4-1)", which had also put the receipt-check bead upstream).

### 22.5 GB-ECON-1 · URCS and network marginal cost disagree in both directions (was B5 GB-2; illustrative)

Worked counterexample (B5 §9.13 GB-2; arithmetic reproduced by B7 §10). All numbers are illustrative. The delay curve is an M/M/1-shaped stand-in (A-ECON-2) that T-ECON-1 (was B5 T-001) must replace with DES before any magnitude is cited.

- **Set-up.** A single-track corridor with practical capacity μ = 26 trains/day carries λ = 22 (ρ = 0.846). Traffic X is one loaded unit train per day plus its empty, so λ → 24. Delay per train W(λ) = 0.25 h × ρ/(1 − ρ). Delay cost c_h = $1,500 per train-hour (A-ECON-3).
  - λ = 22: W = 1.375 h, total 30.25 train-h/day.
  - λ = 24: W = 3.000 h, total 72.00 train-h/day.
  - Δ = 41.75 train-h/day, of which 6.00 h fall on X's own two trains and **35.75 h on other trains**.
- **Four answers to "should we accept X at $25,000 per round trip?"**
  - *URCS (R-level, hypothetical figure).* URCS VC = $14,000, R/VC = 179%, contribution **+$11,000/day: accept**.
  - *Hard-capacity LP.* λ < μ, so the capacity dual is 0: **accept**.
  - *ABC (C2).* The direct non-delay operating cost from C1 cards is $14,000/day. This is a C2 figure set equal to the hypothetical URCS number only so the rows line up; per C-B5-04 it is a separate quantity, and PO-ECON-8 tests that neither the C3 nor the C2 computation reads the URCS row. X's own delay adds 6 h × $1,500 = $9,000. Contribution **+$2,000/day: accept**.
  - *C3 (paired).* ΔC = 41.75 × $1,500 = $62,625. Contribution = 25,000 − 14,000 − 62,625 = **−$51,625/day: reject at this price**. About $52k/day of network value would be destroyed.
- **What C3 recommends instead.** Either the break-even rate (about $76,600 per round trip), or X bundled with a siding that raises μ to 30, under which 24 trains incur 24.0 train-h/day, less than today's 30.25. The bundle is a §25 capital card.
  - **The siding needs its own counterfactuals (r4; I1 hand-off, D1 §1.3(a) and NS-10).** At μ = 30 the same curve gives W = 0.6875 h and 15.125 train-h/day without X, and W = 1.000 h and 24.000 train-h/day with it. Relative to the siding-only case X adds 8.875 train-h/day, or $13,312.50/day of delay, so the conditional break-even quote after the same $14,000 direct cost is **$27,312.50/day**, and $25,000/day still loses **$2,312.50/day** with the siding in place. The bundle's 6.25 train-h/day saving against today's no-X case (30.25 → 24.0) screens the bundle; it does not price the quote.
  - **Four arms.** No build or build, each with and without X, on the same non-intervention inputs and scenario set (§24.5). The quote test on the upgraded railroad uses the siding-only arm; the investment test charges the siding's capital and lifecycle costs and competes the bundle with the siding alone and with no build (§25.4).
  - **Comparator-swap fixture.** A card that prices the quote against today's no-X railroad instead of the siding-only arm must fail (G-DEC-7's same-scenario rule does not catch it, because both arms share the scenarios; the card validator checks that the quote's comparator differs from its arm only by X).
- **Duals understate discrete steps.** The convex-curve dual at the start point is 10.3 h per train ($15.5k). The true average over this two-train step is 20.9 h ($31.3k). Even a correct dual understates the discrete change by 2×.
- **The reverse error on an idle branch** (ρ ≈ 0.2). URCS VC is $18k against R = $16k (R/VC 0.89), so URCS says reject. The avoidable cost is $7k because the local runs anyway, so C3 says **accept, +$9k/day**, and the density helps retain the branch.
- **ABC charges the wrong train.** Own-activity costing books X's 6 h and books the other 35.75 h to the trains that suffered them, which then look unprofitable. It is a costing of victims, not causes.
- **The legal sentence, corrected (C-B5-04).** B5 called X "regulatorily unchallengeable" because R/VC < 180%. That overstates 49 U.S.C. §10707(d)(1)(A), which supplies a no-market-dominance finding in a rate proceeding where the carrier proves the qualifying ratio (EV-003; §26.5). The plan claims only that.
- **Intuition.** Averages undercharge congested resources and overcharge idle ones. The error is signed by utilization, so it does not wash out over a portfolio; it systematically pushes traffic onto the wrong parts of the network.
- **What would flip it.** Real meet-delay curves much flatter below ρ = 0.9 (T-ECON-1, was B5 T-001); a shipper willing to pay about $77k; or μ much higher than assumed. The card carries these as `FlipBoundary` records in native units (§24.3; r7, DR E06, matching D1 NS-10): the meet-delay slope in train-hours per added train, the quote in $ per round trip, and the corridor capacity μ in trains per day, each with its direction, kind and checked bound. Any one collapses the gap, and KILL-ECON-1 then retires routine C3 calls for the affected pricing class, with C3 kept as the reference and escalation path.
- **One pricing basis per consequence.** The $1,500 train-hour rate (A-ECON-3) already contains crew, locomotive, car and service-retention components. A C3 computation that used it must not also price the same crew hours, locomotive hours, car-days or lost shippers from their own clocks (§22.4.2 step 3). PO-ECON-3's duplicated-component mutant tests exactly this.

### 22.6 OR is never an objective, and classification never moves a decision

**The OR trap (FACT for the arithmetic, E061, EV-010; reproduced by B7 §10; EV-019 for the legal predicate).** Revenue 100, opex 60: OR 60%, operating income 40. Drop a shipment with revenue 10 and fully avoidable variable cost 7.5 (its own ratio is 75%). Opex becomes 52.5 on revenue 90: **OR 58.3%, operating income 37.5**. The ratio improves and the company is worse off by 2.5. When the fixture stipulates a reasonable request for common-carrier service, declining it solely to improve OR also breaches the service requirement: a carrier "shall provide the transportation or service on reasonable request" (49 U.S.C. §11101(a); EV-019). Where §11101 applies, the commercial alternatives are price, terms and service, and a covered rate increase or service-term change waits out the §11101(c) notice interval (§22.8). §26.5 resolves applicability and notice for each commercial alternative and movement.

**DESIGN rules.**
- The gym reward and every card objective use K-EV as §28.4 defines it: discounted truth cash plus its registered continuation and disposal estimator (spine §7.11; B3 §9.7; ID-19). §23 and §25 reference that estimator and do not redefine it. OR appears as a reported KPI and, where constrained, with a shadow price on the KPI price list (§23.9).
- **Every KPI is registered with its pair**: the metric its cheapest gaming action degrades, plus at least one foil in the suite (G-FA-7; the full table is §23.9). A KPI without a pair and a foil cannot be registered.
- Safety and the common-carrier obligation are hard constraints, never priced (B5 §9.8; G-DEC-1).

**Classification invariance, PO-ECON-2 (was B5 PO-MONEY-2).**
- Statement: every DecisionCard ranking is invariant to capex↔opex and lease↔own relabeling with equal cash timing.
- Mechanism: decision economics read only the typed cash-only view of the truth event stream (§23.4.1). Accounting classification is a policy object in the FA pack (§23.8, parts 8–10). It moves reported OR, depreciation and the balance sheet, and nothing in `frr-decide`.
- Verification: the metamorphic test of T-ECON-8 (was B5 T-008). Relabel and rerun every card in the fixture set; rankings must be byte-identical, and the KPI price list must show only the reported-OR shift. Mutation potency: inject a bug that reads book depreciation into the objective; the test must fail.
- What the board sees instead: "capitalizing the surfacing program lowers reported OR by x points and changes E[K-EV] by $0" (GB-FA-3).

### 22.7 Demand: baseline, response ranges, shippers and sealed facts

#### 22.7.1 What public data identify (C-B5-02)

- **Baseline demand.** A FAF mode-share fit by distance band × commodity group, with a held-out region, plus PUWS lane distributions (E088), supplies *baseline* origin–destination demand (T-ECON-6, was B5 T-006; GATE-ECON-3). Producers (r6b, R6 fresh-eyes #1): BD-0032 parses FAF5 and PUWS; BD-0142 fits `FafShareFit` by distance band × commodity group and runs T-ECON-6 on the held-out region with the shuffled-distance control; BD-0146 files GATE-ECON-3 from that. It is a zone-level aggregate; its transfer to lane level is A-ECON-7.
  - **FAF vintages (r7, DR EX-01; ID-4 as amended r7).** The fit pins FAF5.7, and `FafShareFit.source` records that `SourceVersion`. FAF5.7.1 (released 2025-08-15) and FAF 6 (released 2026-07-31; base year 2022, zones consistent with the 2022 CFS) are published candidate vintages of SRC-US-066. The label is "FAF 6", as the BTS notice prints it. The release facts are FACT as ID-4 and D3 §11.4's FACT block record them: I2 read the BTS pages through Internet Archive captures, because bts.gov returns 403 to plain clients, and D7's own plain request got the same 403 on 2026-11-28. Each candidate records acquired bytes, parser status, semantic comparison and decision-scope admission as separate events (D3 §11). Failing to acquire or admit a vintage does not change its release status.
  - **Committed fits stay.** A committed FAF5.7 fit and its T-ECON-6 result stay byte for byte; no vintage replaces one in place.
  - **Re-admission.** A FAF 6 fit, or any FAF5-to-FAF 6 comparison, needs its scope's admission and D3 §11.4's `VersionBridge` (PO-SRC-13), and is refused with RC-220 otherwise. Only then does a new vintage re-run T-ECON-6 and GATE-ECON-3 (I2 CO7-I2-4 (a)). The bridge records zone-system, base-year, commodity, mode, price-basis and annual-revision mappings, unmatched mass, and allocation uncertainty on split zones. A FAF5-to-FAF 6 difference is never read as a change in physical demand without that bridge.
  - **Fixture.** An unchanged synthetic flow under a changed zone partition gives aggregate agreement on common support. A planted demand change must survive the bridge.
  - **ID-4.** Amended r7 by operator ruling after I2's verification. FAF5.7 stays the committed pin, and no vintage replaces a committed one in place.
- **Response is not identified by the same fit.** A geographic share fit does not identify how an individual shipper responds to a price change. In a two-mode logit with equal baseline cost, price coefficients of 0.01/$ and 0.10/$ both fit a 50% rail share exactly. After a $20 rail premium they imply 45.0% and 11.9% rail share (B7 C-B5-02; recomputed). That is GB-ECON-4.
- **DESIGN consequence.** Policy elasticities (price, reliability, frequency) are `SensitivityRange`s until an independent anchor narrows them (GATE-ECON-7). Unanchored coefficients live in an admissible *joint* set with its constraints and provenance. Every card that uses demand response shows endpoint diagnostics and searches for reversals over jointly feasible values, including interior regimes and admissible equilibria. A whole-set ranking needs certified or conservative bounds. A budget-limited search produces a partial witness or an unresolved interval, and the card shows an actionable witness that would flip the decision (PO-ECON-9). A point elasticity without an anchor is refused (G-ECON-7).
- **Why endpoints are not enough.** Testing both ends of each range can miss an interior reversal. In an illustrative fixture whose value difference is 1 − 8(x − 0.5)² over x ∈ [0, 1], both endpoints give −1 and the midpoint gives +1. Capacity thresholds, switching and stockout behavior create the same shape. Endpoints remain the explanatory view; the decision rests on the joint-set search (C-B5-02; §21's feasible-perturbation work).
- **What can anchor an elasticity (OPEN-ECON-2).** A partner-approved randomized price pilot on low-consequence traffic (B8 §1.3, C-B3-02); recovery of planted coefficients on sealed synthetic worlds (necessary, not sufficient); a public natural experiment, such as fuel-price shocks that move truck cost relative to rail, which is HYPOTHESIS until a study with a credible identifying design exists.

#### 22.7.2 Shippers and total logistics cost (I-15; E065)

- **Choice set.** Each `ShipperSite` × product × destination has a set of `AlternativeChain`s: feasible rail chains built from the Roadbed rights graph (carrier, gateway, switching, transload), truck, barge or pipeline where relevant, and an outside option "relocate or do not ship" (DR:202, via B5 §9.3).
- **Utility = −TLC.** TLC = linehaul price + dray + lifts + storage + equipment + insurance + damage + pipeline inventory + safety stock + expected disruption (E065). Reliability enters through σ_transit and P(late beyond buffer), which are kernel outputs, so a service change moves demand.
- **Model.** Nested logit with nests rail vs non-rail and carrier within rail. Contracts impose inertia: a shipper re-chooses at renewal or on breach of service terms.
- **Equilibrium (DESIGN).** Capital and service-plan cards iterate service → TLC → traffic → service with damping, from registered low, high and decision-relevant initial conditions. They record the residual tolerance, the fixed points found, iterates that were capped or oscillated, and the scope of any uniqueness proof, and report `EquilibriumStatus` (A-ECON-4). Where the commercial contract specifies adjustment dynamics, use the reachable trajectories. Report alternative values across supported equilibria, or an unresolved range when the search cannot bound them. One successful damped iteration from one start cannot distinguish a unique equilibrium from the selection of one of several. Non-convergence is shown on the card, never hidden.
- **What the gym teaches (I-15).** Agents can discover when better service wins more profitable traffic, and when winning traffic degrades service on the existing book, because the C3 externality and the demand response come from the same kernel run.

```rust
pub struct ShipperSite { pub id: ShipperSiteId /* §22.3: the kernel's `CustomerId` is this key */, pub facility: FacilityId,
                         pub party: Vec<Timed<PartyId>> /* the dated shipper party (§12.5) behind the site; round 3 */,
                         pub products: Vec<ProductFlowRef>,
                         pub private: SealedRef<ShipperPrivate>, pub contract_book: Vec<ContractRef> }
pub struct ShipperPrivate {                    // sealed: drawn at reset from a TypePrior card (A-ECON-5)
    pub load_value: Money, pub carrying_rate: Ratio, pub z_service: f64, pub stockout_cost: Money,
    pub switching_cost: Money, pub lock_in: LockIn, pub reservation_tlc: Money,
}
pub struct AlternativeChain { pub legs: Vec<ChainLeg /* RailLeg{carrier, right} | Truck | Barge | Transload{site} */>,
                              pub tlc: TlcBreakdown, pub sigma_transit: Duration, pub p_late: Ratio }
pub struct DemandModel {
    pub baseline: BaselineDemand { fit: FafShareFit, gate: GateStatus /* GATE-ECON-3 */ },
    pub price_coef: SensitivityRange, pub reliability_coef: SensitivityRange, pub frequency_coef: SensitivityRange,
}
pub struct SensitivityRange { pub lo: f64, pub hi: f64, pub anchor: Option<AnchorRef>, pub status: AnchorStatus }
pub struct AdmissibleResponseSet { pub coefs: Vec<SensitivityRange>, pub joint: Vec<JointConstraint>, pub provenance: Vec<AnchorRef> }
pub enum EquilibriumStatus {                   // the search and residual contract of §22.7.2 (A-ECON-4)
    ConvergedFromTestedStarts { residual: ResidualBound },   // no uniqueness claim beyond the tested starts
    MultipleFixedPoints { witness: EvidenceRef }, Oscillating { witness: EvidenceRef }, Unresolved,
}
// r5 (CO4-I6-3, type lint): demand shapes named above. Variants follow the round-4 comments and the §22.7.1–22.7.2 prose.
pub enum LockIn { None, UntilRenewal { contract: ContractRef, ends: CivilDate }, BreachReopens { contract: ContractRef } }
pub enum ChainLeg { RailLeg { carrier: RailroadId, right: RouteRef }, Truck, Barge, Pipeline, Transload { site: ShipperSiteId } }
pub struct TlcBreakdown { pub linehaul: Money, pub dray: Money, pub lifts: Money, pub storage: Money, pub equipment: Money,
                          pub insurance: Money, pub damage: Money, pub pipeline_inventory: Money, pub safety_stock: Money,
                          pub expected_disruption: Money }   // the E065 terms; TLC is their exact sum
pub struct FafShareFit { pub cells: Vec<(u8 /* distance band */, u8 /* commodity group */, Rational /* rail share */)>,
                         pub held_out_region: RegionRef, pub source: SourceVersion }
pub enum GateStatus { NotRun, Passed { receipt: EvidenceRef }, Failed { receipt: EvidenceRef } }
pub enum AnchorStatus { Unanchored, Anchored { by: AnchorRef }, Contested { anchors: Vec<AnchorRef> } }  // G-ECON-7 refuses a point
                                                                                                     // value that is not Anchored
pub struct JointConstraint { pub coefs: Vec<u16 /* indices into `coefs` */>, pub law: Blake3 /* the registered constraint */ }
pub struct ResidualBound { pub max_abs: Rational, pub norm: Blake3 /* the registered residual norm */, pub starts_tested: u16 }
```

#### 22.7.3 Competitors and guards

- Competitor prices are estimated from public tariffs and the disclosure mirror, never read from another firm's channel (G-ECON-6).
- The pricing model must not train on historical negotiated prices alone, "because that can perpetuate stale segmentation and hidden discrimination" (DR:447; G-ECON-6).
- There is no cross-firm side channel. A colluding-pair foil tests the market-competitiveness metrics. Real deployments must never feed a competitor's confidential data to a pricing agent; antitrust and 49 U.S.C. §11904 exposure need counsel before any real pricing agent (OPEN-ECON-8).

#### 22.7.4 Sealed private facts and the disclosure mirror (CP, B8 §1.5)

| Fact | Real-world status | Gym access class | Public-mode treatment (real carriers) |
|---|---|---|---|
| Contract rates and terms | Confidential, bilateral (49 U.S.C. §10709; EV-017) | `Bilateral(shipper, carrier)` | Distribution inferred from PUWS revenue per ton-mile by lane class; label `inferred-not-disclosed` |
| Interline divisions | Confidential (DR:98) | `Bilateral(carriers)` | Mileage-prorate prior |
| Shipper volumes, routing, consignees | Protected (§11904; EV-018) | `Firm(carrier)` + `UseLabel::NoCompetitorSolicitation`; interline-learned data `UseLabel::InterlineOnly` | Not modeled at shipper level |
| Segment density, train plans, car events | Confidential or excluded (E084, E092, E093) | `Firm` (own); `EvaluationOnly` (truth) | Estimated with bands (§13, §21) |
| Own cost parameters | Internal | `EvaluationOnly`; the actor sees its own projected statements | R-1- and URCS-derived C1 (Estimated) |
| Tariffs, fuel-surcharge programs, demurrage tariffs | Public | `Public` | Real published documents |
| R-1, URCS, PUWS, EP 724, Form 55, CTA determinations, ATTRAPI monthly | Public | `Public`, generated by the mirror | Real public data (R5) |
| Confidential waybill sample | Regulator only (49 CFR 1244; excluded, E093) | `Regulator(US)` for the gym's synthetic regulator | Never used |

- **Sealed types.** At reset each rival firm's private parameters (cost rates, contract book, reservation prices, capacity plans, and strategy family for scripted rivals) are drawn from versioned `TypePrior` cards. A firm's actor never reads another firm's channel; a read outside its class is refused (E046; R4 §3.1).
- **Disclosure mirror.** §14 Test Track generates PUWS-, R-1-, EP 724-, Form 55- and tariff-analogs from sealed truth by the rules §26.8 registers. In-gym rate cases therefore use the same artifact the STB uses: the gym's regulator computes URCS from the mirrored R-1.
- **The value of a design partner can be estimated before one exists (amended r7, DR E10).** A frozen policy's paired value with `Firm`-class partner data, minus its value with mirror-only data, measures *that policy's* gross, simulator-conditional gain from the channel (U05; B5 §9.10). It is not an upper bound on what the channel is worth to the decision class, because a policy can ignore an informative signal.
  - *Counterexample:* two equally likely states. A safe action pays 1, and either state-specific action pays 10 if matched and −10 otherwise. Without information, safe is optimal (1). With a perfect signal the optimum is 10, so the information is worth 9, yet a frozen always-safe policy gains 0.
  - *What the card reports, separately:* the current-policy gain; the gain of a policy adapted to each information structure at matched design and execution budgets, evaluated as §24.4 evaluates a frozen study policy; a justified EVPI or decision-class upper bound; acquisition, integration and latency cost; and model and transport uncertainty. A feed that arrives after the opportunity expires earns nothing.
  - *Was:* "Policy value with partner data minus value with mirror-only data is the VOI of a partner". D8 §27.16 GB-GYM-2 owns the gym experiment (I5).
- The leak obligation is owned by §27 as PO-GYM-15 (ID-25; PO-ECON-10 is tombstoned to it; was B5 PO-GYM-1). Tariff contributes its commercial-channel test, T-ECON-12a (was B5 T-012a), which has two arms (r7, DR P-09). The causal boundary is §27.11's channel registry, which admits interchange, contracts, bilateral facts and jointly experienced service outcomes as mediators.
  - **Arm 1 (no mediator).** Hold F's authorized public, bilateral and service-outcome histories fixed and perturb G's remaining private state, for example G's contract rate with a third shipper. F's transcript must stay identical.
  - **Arm 2 (registered mediator).** Let a registered causal path from G's private state reach an authorized message or outcome. For example, G's private capacity changes the receiving window G offers at an interchange F uses. The change must appear only in that allowed projection, at its declared delivery boundary, without G's cost parameters or private reason code.
  - **Mutants.** A planted raw leak (G's contract rate in F's observations) must fail. So must a delivery before the declared boundary.
  - **Was:** "perturbing firm G's sealed parameters must change firm F's actor observations only through public-mirror channels". That wording would fail a correct arm 2 or push an implementation to remove the competitive interaction the gym studies.

### 22.8 Pricing: tariffs, contracts, fuel surcharges and accessorials

DESIGN, B5 §9.2 and §9.4, re-homed into `frr-econ`. Every engine is a pure function of (pricing instrument, index series, shipment or car events, regime determinations) and returns an itemized charge in which every rule application is cited.

**DESIGN · Resolve authority per charge before computing it.** An itemized subtotal is reproducible even when the wrong tariff version, contracting party, date or index was selected, so arithmetic correctness alone proves little. Before any engine runs, a `ChargeAuthorityReceipt` pins the applicable carrier, leg, party, event date, governing instrument version and its precedence evidence, eligibility, effective notice, index vintage, units and rounding law. The pure engine consumes that receipt and outputs exact itemized charges or a typed missing-premise result. Competing instruments are surfaced with the evidence needed to resolve them. When the customer's actual payable amount requires private evidence (a contract or a private agreement), a published-tariff comparison stays available on its declared terms.

```rust
pub enum PricingAuthority { Tariff(TariffItemRef), Contract(ContractRef), Quote(QuoteRef),
                            Regulated(DeterminationRef /* CTA interswitching, §26 */) }
pub struct Tariff { pub id: TariffId, pub issuer: PartyId /* legal issuer; its RailroadId via CarrierBinding (§22.3) */, pub source: SourceVersion, pub items: Vec<TariffItem>,
                    pub rules: Vec<TariffRule>, pub valid: ValidWindow /* D2 §6.3; r4: ValidTime */,
                    pub notice: NoticeRule /* §11101(c): 20 days after notice to the prior-12-month recipients; EV-019 */ }
pub struct TariffItem { pub scope: LaneScope, pub base: RateBasis /* PerCar | PerTon | PerUnit | MileageScale(Table) */,
                        pub minimums: Minimums, pub accessorials: Vec<AccessorialRef>, pub fsc: FscProgramRef,
                        pub escalator: Option<IndexEscalator> }
pub struct FscProgram { pub index: IndexSeriesRef, pub lag: Weeks, pub strike: Money, pub step: Money,
                        pub per_step: Money /* r5: the surcharge per full step, per `basis` unit */,
                        pub window: IndexWindow /* r5: which index values are averaged */, pub index_rounding: Rounding /* §32.3 */,
                        pub basis: FscBasis } // §26.5 supplies the scoped EP 661 predicates G-ECON-5 enforces (r5, review D item 7)
pub enum Accessorial { Switching, Storage { per_day: Money, free: Duration }, Lift, EmptyMove,
                       Demurrage(DemurrageRule), Diversion, Weighing, Other(ChargeCode) }
pub struct DemurrageRule { pub free_time: Duration, pub placement: PlacementKind /* D5: Actual | Constructive; r4: Placement */,
                           pub ladder: Vec<(DayRange, Money)>, pub credits: Option<CreditDebit>,
                           pub billing_rules: RegimeRef /* 49 CFR Part 1333 §§1333.2–.5 (§26.3); fixtures OPEN-REG-4 */ }
pub struct Contract {                                     // §10709(c)(1): transportation under it "shall not be subject to this part" (EV-017)
    pub id: ContractRef, pub parties: Vec<PartyId>, pub term: ValidWindow, pub lanes: Vec<ContractLane>,
    pub volume: Option<VolumeCommitment>, pub tiers: Vec<IncentiveTier>, pub escalator: Option<IndexEscalator>,
    pub fsc: FscProgramRef, pub service_terms: Option<ServiceLevel /* window, penalty, product */>,
    pub access: AccessClass, pub use_labels: Vec<UseLabel>,
}
pub struct ChargeAuthorityReceipt {                       // resolved before the engine runs; one per charge
    pub carrier: RailroadId, pub leg: LegRef, pub party: PartyId, pub event_date: CivilDate,
    pub instrument: PricingAuthority, pub instrument_version: SourceVersion, pub precedence: Vec<EvidenceRef>,
    pub applicability: ApplicabilityReceiptRef /* §26.3 `Applicability` with its §26.5 predicates (r5: r4 pointed at §26.5 alone);
                                                  replaces the old `regulated: bool` */,
    pub serving_class: CarrierClass /* r5: selects the §1333.3(b) and §1333.4–.5 Class I branches (fresh-eyes §1.2 item 13) */,
    pub fuel_basis: Option<EvidenceRef> /* r5: the evidenced fuel-related movement basis an FSC line needs (§26.5; G-ECON-5) */,
    pub notice: Option<NoticeReceiptRef>, pub index_vintage: Option<IndexVintage>, pub units: UnitLaw, pub rounding: RoundingLaw,
}
pub enum ChargeOutcome { Charged(ItemizedCharge), MissingPremise { missing: Vec<PremiseRef>, competing: Vec<PricingAuthority> } }
pub struct ItemizedCharge { pub lines: Vec<ChargeLine>, pub total: Money /* == Σ lines exactly */ }
pub struct ChargeLine { pub authority: ChargeAuthorityReceiptRef, pub rule: RuleCite,
                        pub event_basis: Vec<TypedEventRef>, pub basis_qty: Qty, pub amount: Money }
// r5 (CO4-I6-3, type lint; fresh-eyes §1.2 items 6, 7 and 13): instrument shapes named above. Variants are the round-4 comments.
pub enum CarrierClass { ClassI, ClassII, ClassIII, NonUs }   // the serving carrier's dated STB class, a §26.3 premise; never defaulted
pub struct LaneScope { pub origin: ShipperSiteId, pub destination: ShipDestination, pub product: ProductFlowRef, pub car_type: Option<CarTypeId> }
pub enum RateBasis { PerCar(Money), PerTon(Money), PerUnit(Money), MileageScale(Vec<(u32 /* miles up to */, Money)>) }
pub struct Minimums { pub per_car_weight: Option<Qty>, pub per_shipment_cars: Option<u16>, pub per_car_charge: Option<Money> }
pub struct IndexEscalator { pub index: IndexSeriesRef, pub base: IndexVintage, pub cadence: Cadence /* D3 */, pub excludes_fuel: bool,
                            pub rounding: Rounding }
pub enum IndexWindow { Week { lag: Weeks }, MonthlyAverage { months_back: u8 } }
pub enum FscBasis { PerMile, PerUnit, PctOfLinehaul }
pub struct IndexVintage { pub series: IndexSeriesRef, pub as_of: CivilDate, pub digest: Blake3 }
pub struct UnitLaw { pub billing_unit: ReportUnit, pub conversion: ConversionLawId /* §32.2 */ }
pub struct RoundingLaw { pub money: Rounding, pub quantity: Rounding, pub stage: RoundingStage }
pub enum RoundingStage { PerLine, PerCharge }
pub struct RuleCite { pub instrument: SourceVersion, pub item: String /* item or rule number as published */ }
pub struct TariffRule { pub cite: RuleCite, pub applies_to: Vec<ChargeCode> }
pub struct NoticeRule { pub days: u16, pub recipients: NoticeRecipients }
pub enum NoticeRecipients { RequestedOrShippedPrior12Months /* §11101(c) */, Published /* §11101(d) */, None }
pub struct ChargeCode(pub String);
pub struct DayRange { pub from_day: u16, pub to_day: Option<u16> /* None: and after */ }
pub struct CreditDebit { pub credit_per_day: Money, pub debit_per_day: Money, pub settle: Period }
pub struct ContractLane { pub scope: LaneScope, pub base: RateBasis, pub minimums: Minimums }
pub struct VolumeCommitment { pub cars: u32, pub per: Period, pub shortfall: Option<Money> /* per car short */ }
pub struct IncentiveTier { pub id: IncentiveTierRef, pub from_cars: u32, pub rebate_per_car: Money }
pub struct ServiceLevel { pub window: Duration, pub penalty: PenaltyRule,
                          pub product: Option<ReliabilityProductId> /* r7 (DR A-04): §22.8.2 at M5; None before */ }
pub struct PenaltyRule { pub per_late_car: Money, pub cap: Option<Money> }
pub enum UseLabel { PricingOnly, PlanningOnly, NoTraining, NoCompetitorUse }   // B5 §9.10 use restrictions
```

- **Tariffs and contracts are different types (DESIGN · applicability).** A single `is_regulated` flag is too coarse to decide notice, rate-case jurisdiction, service duty, fuel rules or demurrage. For each movement and charge, Tariff resolves the effective instrument and the specific predicate bundle from Rule Book (§26.5) and keeps separate outcomes for common-carrier duty, notice, §10707 jurisdiction, EP 661 and demurrage. Any §10709 contract treatment is scoped to the transportation the contract covers (EV-017; §10709(c)(1), (f)), and the contract book stays bilateral (§22.7.4).
- **Fuel surcharge (FACT / DESIGN).** An index-linked program with dated index, lag, strike and step inputs. Where EP 661 applies, a surcharge computed as a percentage of the base rate is refused, and so is "double-dipping": applying to the same traffic both a fuel surcharge and a rate increase based on a cost index that includes a fuel component. **FACT** (EV-022; STB press release of 2007-01-26 and 72 FR 45384, 2007-08-14, which states the ruling "is applicable only to regulated traffic" and treats traffic exempted under 49 U.S.C. §10502 as unregulated). The fixtures exercise both refusals and a fuel-excluded escalator that must pass. A third predicate (r5, review D item 7): where EP 661 applies, the program needs an evidenced basis in movement attributes that directly affect fuel consumed, such as mileage, which `ChargeAuthorityReceipt.fuel_basis` cites; the index measures the change in fuel cost and cannot supply that basis (§26.5, from 84 FR 46602). OPEN-REG-5 completes the review of the original decision's wording and contract scope. Fuel-surcharge revenue is always itemized and reported separately (K-ORx; DR:100).
- **Accessorials.** Switching, storage, lifts, empty moves, diversions and demurrage. Railroad demurrage is detention of railcars beyond allowed time and is not ocean-container detention (DR:96).
- **U.S. demurrage engine (FACT / DESIGN; 49 CFR Part 1333, §§1333.1–1333.5, read 2026-11-27 via LII and confirmed 2026-11-28 on the GovInfo CFR 2025 annual edition, title 49 vol. 9).**
  - **FACT.** §1333.2 lets a serving carrier and its customers contract about demurrage, and lets a third-party intermediary contract with a shipper or consignee; absent such contracts, demurrage is governed by the serving carrier's demurrage tariff. Under §1333.3(a), a person receiving cars for loading or unloading is liable under a tariff only with "actual notice of the demurrage tariff providing for such liability prior to the placement of the rail cars" (written or electronic). Under §1333.3(b), direct billing of the shipper or consignee for a third-party intermediary begins only after joint notice to the serving Class I carrier and continues until a party notifies both the carrier and the other party. §1333.4 lists the information Class I demurrage invoices must carry, and §1333.5 requires Class I carriers to provide machine-readable access to it.
  - **DESIGN.** Resolve the applicable agreement or serving-carrier tariff first. For tariff liability, require evidence of actual notice before placement. Model the Class I intermediary joint-notice and termination branches and their effect on the billed party. Keep actual placement, constructive placement, notification, release, free time, credits and dispute events distinct. For Class I invoices, validate the §1333.4 fields and §1333.5 access. A recorded constructive placement alone supports neither the correct payer nor a valid billed day (PO-ECON-11).
  - **Inputs.** Generated kernel events in the gym; authorized partner records only in reality, under OD-11, because E093 excludes portal scraping. Carrier-specific calendars, notice, credits and dispute terms stay OPEN-REG-4; M1 runs on the synthetic default in §22.8.1's instrument book (r5).
- **Canadian grain MRE (DESIGN).** Pricing values the scenario-dependent eligible revenue, the entitlement and the statutory payout jointly, by prescribed carrier and crop year (§26.6), rather than treating the entitlement as a hard cap. The entitlement itself moves with tonnes and haul length (s.151(1)), and an excess is a cash consequence: the excess plus a penalty of 5% or 15% of the *whole* excess, with the tier set by whether the excess exceeds 1% of the entitlement (SOR/2001-207 s.2). A hard constraint would therefore discard feasible strategies and misvalue changes that move the entitlement. A voluntary board limit (for example "stay under the entitlement") is a separate policy and can be a portfolio constraint with a scoped dual. Because the payout jumps at the tier boundary, pricing near it uses finite differences or paired pricing comparisons that reflect the actual payout, not a local dual. Both carriers landed within 0.6% of their 2024–25 entitlement (FACT, CTA release of 2025-12-19; AN-004's reading of it as a binding constraint is HYPOTHESIS). The engine lives in §26; pricing reads its determination, its payout schedule and any policy dual. **Eligible revenue is a statutory basis, not the gross invoice** (§26.6): a movement counts only inside the s.147 scope, and each charge line is classified under s.150(3)–(5), so one car can produce counted linehaul, excluded demurrage and a dispatch payment that cannot reduce revenue. **s.149 (§26.6 holds the FACT text, re-read r5).** The 3% comparison is against the company's nearest main-line grain delivery point measured in a straight line, for the same grain under substantially similar conditions and haul distance. Rule Book's scoped predicate receipt resolves that reference point and comparator, and Tariff evaluates the receipt for every applicable grain rate on its own; a payout computation never shows that a rate is lawful (r5, review D item 9: r4 said "the comparable rate at the nearest main-line point", which left the geometry and comparator to the implementer).
- **Notice latency (FACT / DESIGN).** **FACT** (49 U.S.C. §11101(c); EV-019): a carrier "may not increase any common carrier rates or change any common carrier service terms unless 20 days have expired after written or electronic notice is provided to any person who, within the previous 12 months," requested those rates or terms under §11101(b) or made arrangements for a shipment subject to them. §11101(d) adds a publication duty for agricultural products (grain, its products and fertilizer). **DESIGN.** The gym enforces the interval as action latency on `Tariff.notice`, counted from *evidenced* delivery of notice to the applicable recipients; a publication timestamp alone is insufficient delivery evidence. Fixtures exercise a rate decrease with unchanged terms (no notice interval), a favorable service-term change (notice required), staggered notices, a missing recipient and an agricultural publication under §11101(d).
- **Action classes.** Spot quotes inside an approved band are EC-2 drafts (standing release possible at R4). A contract, a tariff publication or a fuel-surcharge program change is EC-3, released per effect (OD-03). In real mode the default envelope is R3: drafts only (OD-02).

**Billing audit (B8 §4.3).** Billing and demurrage audit ranks second in the domain research's AI-opportunity list (E067 #2). Until authorized records exist it is a **synthetic closed-loop task**: Test Track worlds plant leakage (unbilled constructive placement, wrong free-time credits, misapplied fuel-surcharge steps, duplicate accessorials) and authority errors (a superseded tariff version, the wrong payer, notice given after placement, a stale index vintage), and an agent must find them from invoices plus car events. These eight classes are a closed list and the only `flag.reason` vocabulary of D8 §28.9's TASK-BILLING-AUDIT (`commercial.bill_audit/1`; r6b, CO6-I5-10 (b)–(c)). GATE-ECON-9 scores recall and precision against the planted set. The authority receipt makes the desk useful in M2 as well: it names exactly which terms or evidence a user must supply. Real billing audit needs a design partner and its records under OD-11; the plan does not scrape portals (E093).

#### 22.8.1 The commercial front end: shipper messages, quotes, shipments and car orders (round 3; fresh-eyes Flow A)

Shortline-1's traced sentinel shipment (§27.10) needs this chain at M1. (r2 had no message types, nothing minted `ShipmentId`, `CarOrder` had no commercial link, and `price()` took only a `UsageEvent`, so linehaul revenue had no input; fresh-eyes Flow A items 1, 2, 13 and 14.)

```rust
// ---- shipper-side wire types: frr-demand::message (a pure leaf over frr-core IDs, Money and its own types) ----
// A message carries only what a shipper would send or receive. No ShipperPrivate field crosses (§22.7.4; MF-2).
pub enum ShipperMessage {                          // shipper → carrier, on the §27 "Shipper messages" partner channel
    Rfq(Rfq),                                      // decision point commercial.rfq/1
    QuoteResponse { quote: QuoteRef, answer: QuoteAnswer /* Accept { volume: Option<VolumeAsk> } | Decline { reason: DeclineReason } | Counter { rfq: RfqId } */ },
    CarRequest(CarRequest),                        // decision point car.order/1
    Instructions(ShippingInstructions),            // releases a loaded car to the carrier, with its bill of lading
    Diversion { shipment: ShipmentId, car: Option<EntityKey>, to: ShipDestination, at: Tick },
    Complaint { shipment: Option<ShipmentId>, topic: ComplaintTopic /* Service | Billing | CarSupply | Damage */, at: Tick },
}
pub enum CarrierReply {                            // carrier → shipper, on the same channel
    Quote(QuoteOffer),
    CarRequestAck { request: CarRequestId, shipment: ShipmentId, order: OrderId },
    Refused { to: ShipperMessageRef, reason: CommercialRefusal /* NoAuthority | QuoteExpired | OutOfScope | CapacityDeclined */ },
}
pub struct Rfq { pub id: RfqId, pub from: PartyId, pub origin: ShipperSiteId, pub destination: ShipDestination,
                 pub product: ProductFlowRef, pub car_type: CarTypeId, pub volume: VolumeAsk /* cars per period, and term */,
                 pub service_ask: Option<ServiceAsk /* transit and arrival window */>, pub reply_by: Tick }
pub struct QuoteOffer { pub quote: QuoteRef, pub rfq: Option<RfqId>, pub carrier: RailroadId,
                        pub lane: (ShipperSiteId, ShipDestination, ProductFlowRef), pub price: OfferedPrice /* PerCar | PerTon | PerUnit */,
                        pub fsc: FscTerms /* the program as published to the shipper */, pub valid: (Tick, Tick),
                        pub volume: Option<VolumeAsk>, pub service: Option<ServiceAsk> }
pub struct CarRequest { pub id: CarRequestId, pub from: PartyId, pub site: ShipperSiteId,
                        pub authority: AuthorityCite /* Quote(QuoteRef) | Contract(ContractRef) | Tariff(TariffItemRef): IDs only */,
                        pub destination: ShipDestination, pub car_type: CarTypeId, pub count: u16, pub window: (Tick, Tick) }
pub struct ShippingInstructions { pub car: EntityKey, pub shipment: ShipmentId, pub consignee: PartyId, pub destination: ShipDestination,
                                  pub lading: LadingRef /* commodity and weight */,
                                  pub billing: Option<BillingRequest /* e.g. Rule 11 segments and their payers */>, pub at: Tick }
pub enum ShipDestination { Site(ShipperSiteId), OffLine { gateway: InterchangeId, station: NodeId } }

// ---- carrier-side records: frr-econ::quote and frr-econ::shipment ----
pub struct Quote { pub id: QuoteRef, pub rfq: Option<RfqId>, pub carrier: RailroadId, pub to: PartyId, pub lane: LaneScope,
                   pub base: RateBasis, pub minimums: Minimums, pub fsc: FscProgramRef, pub valid: (Tick, Tick),
                   pub volume: Option<VolumeCommitment>, pub service_terms: Option<ServiceLevel>,
                   pub authority: ChargeAuthorityReceiptRef, pub cost: DecisionCostRef /* §22.4: the cost the quote was set against */,
                   pub band: Option<ApprovedBandRef> /* Some: an EC-2 spot quote inside the band; None: EC-3 (§22.1 item 7) */,
                   pub release: EffectReceiptRef /* §29 release receipt; the QuoteOffer is sent only after it */ }
pub struct QuoteAcceptance {     // r4 (review D item 4): committed once per authenticated, timely acceptance
    pub offer: QuoteRef, pub shipper: PartyId, pub accepted: EventRef,
    pub order_window: Bounds<Tick>, pub service_window: Bounds<Tick>, pub cars_committed: u32,   // half-open; r4: `TickRange`
}
pub struct ShipmentId(Blake3);   // frr-core::key. Minted by frr-econ::shipment as H(origin RailroadId, the one committed
                                 // acknowledgement's EventKey), so a replay mints the same ID
pub struct ShipmentRecord {
    pub id: ShipmentId, pub carrier: RailroadId /* origin carrier, the minting owner */, pub shipper: PartyId, pub origin: ShipperSiteId,
    pub destination: ShipDestination, pub authority: PricingAuthority /* resolved from the request's AuthorityCite */,
    pub request: CarRequestId, pub order: OrderId /* the §16 CarOrder built from the request */,
    pub cars: Vec<(EntityKey, EventRef /* the ShippingInstructions that bound the car */)>,
    pub billing: Option<SettlementPath> /* frozen by the first instructions; §22.9 */,
    pub revisions: Vec<ShipmentRevision>,
    pub opened: EventRef,
}
// r5 (CO4-I6-3, type lint): shapes named above. Variants are the round-4 comments. The shipper-side ones stay in
// frr-demand::message and use only frr-core types (Money, Tick, DurationMs, Blake3 and frr-core::key IDs).
pub enum QuoteAnswer { Accept { volume: Option<VolumeAsk> }, Decline { reason: DeclineReason }, Counter { rfq: RfqId } }
pub enum DeclineReason { Price, Service, NoLongerNeeded, Other }
pub struct VolumeAsk { pub cars: u32, pub per_days: u16, pub term_days: u16 }        // cars per period, and the term
pub struct ServiceAsk { pub transit: DurationMs, pub arrival: Option<(Tick, Tick)> }  // transit and arrival window
pub enum OfferedPrice { PerCar(Money), PerTon(Money), PerUnit(Money) }
pub struct FscTerms { pub strike: Money, pub step: Money, pub per_step: Money, pub window_months_back: u8,
                      pub program: Blake3 /* digest of the published FscProgram */ }
pub enum AuthorityCite { Quote(QuoteRef), Contract(ContractRef), Tariff(TariffItemRef) }   // IDs only
pub enum BillingRequest { Through { payer: PartyId }, Rule11 { segments: Vec<(RailroadId, PartyId /* the segment's payer */)> } }
pub enum ComplaintTopic { Service, Billing, CarSupply, Damage }
pub enum CommercialRefusal { NoAuthority, QuoteExpired, OutOfScope, CapacityDeclined }
// frr-econ::shipment: every revision cites its evidence, and none silently edits the record (step 5).
pub enum ShipmentRevision { Diversion { to: ShipDestination, evidence: EventRef },
                            Reconsignment { consignee: PartyId, evidence: EventRef },
                            BillingPathChange { to: SettlementPath, supersedes: Vec<ChargeId>, evidence: EventRef } }
```

`QuoteId`, `QuoteRef`, `RfqId`, `ContractRef` and `TariffItemRef` are `frr-core::key` IDs (§22.3; registered in D9 §35.1). `PricingAuthority` wraps them in `frr-econ`, so a shipper agent can cite an authority without depending on `frr-econ`. `ShipperSiteId`, `ShipmentId`, `InterchangeId`, `EntityKey` and `EventKey` are also `frr-core::key` types (§22.3). `CarTypeId` and `OrderId` are §16's. `QuoteAcceptance` is an `frr-econ::quote` record.

**DESIGN · The chain, with one owner per hop.**
1. **Request.** A shipper agent (`frr-demand`) sends an `Rfq` or a `CarRequest`. The Commercial desk answers an RFQ at `commercial.rfq/1`, and the Car desk answers a car request at `car.order/1` (§27). `frr-demand` stays a pure leaf. It emits messages built from `frr-core` IDs and its own types, and it never constructs an `frr-plan` type.
2. **Quote.** A Commercial-desk action becomes a `Quote` in `frr-econ::quote`. The §22.8 engines price it under its `ChargeAuthorityReceipt`, and it records the §22.4 decision cost it was set against. Inside an approved band it is EC-2; otherwise it is EC-3, as is any contract or tariff publication (§22.1 item 7). The shipper receives the `QuoteOffer` projection only after the §29 release receipt. A released quote remains committed exposure until it is accepted and delivered, or until its validity ends unaccepted (§29.6). A quote with no response by the end of its validity lapses, and no message is needed for that.
   - **Exposure floor (r4; I5 CO4-I5-5(c), for D8 §29.7's exposure-trust rule).** An EC-2 spot quote registers the payload-only floor ℓ_floor = max(0, band reference rate − offered rate) × the offered volume in the band's billing units: the margin given up below the band reference. `frr-authz` evaluates it from the decoded `QuoteOffer` fields and the pinned `ApprovedBandRef` table, without any model crate. It bounds the agent-computed ℓ from below and is not a §22.4 decision cost. It is a consistency check only, never an `ExposureBoundReceipt`: a quote at the band reference rate has a zero floor and can still displace a binding connection, so a bounded-loss claim needs the §22.4.6 exposure meter's receipt (r7, DR P-03). A quote without a stated `volume` has no floor, so it is admitted only for per-effect human release (D8 §29.7).
3. **Shipment.** Resolve the authenticated shipper, request and service scope against an accepted quote, a contract lane in term, a tariff item or a regulated determination. In Shortline-1 a `QuoteAcceptance` is committed once for an authenticated acceptance received inside the offer's half-open validity window. It freezes the offer version, the covered order and service windows and the authorized car quantity, and later orders use those terms even after the offer expires. Missing or exhausted authority yields a typed `CarrierReply::Refused` with its repair premise and opens no shipment. Tariff is the only minting owner. These windows are a synthetic design default for the fixture; published instruments and real agreements supply their own clocks. (r3 required "an accepted, unexpired quote", so a timely acceptance followed by an authorized order after the offer window was refused here while §29.7 still carried the commitment; review D item 4.)
4. **Car order.** `frr-econ::shipment` builds the §16 `CarOrder { id, site, shipment, car_type, count, window }` (D5 §16; the `econ → plan` edge is granted, §35.2). One committed operation checks `(origin RailroadId, shipper PartyId, CarRequestId)` with the canonical request digest, allocates the permitted quantity, mints the `ShipmentId`, and records the shipment, the order and the acknowledgement. An identical retry returns the same acknowledgement; the same key with changed content is a conflict; a race for the last cars cannot allocate them twice.
   - The order reaches its quote, contract or tariff item through `ShipmentRecord.authority`; a copy on the order could disagree with it. A connecting carrier learns the parent `ShipmentId` only from the bilateral interchange channel and its billing segment (§22.9), never from the shipper channel.
   - Under §29.7, the accepted portion of offer exposure moves into the resulting commitment and is not freed by offer expiry or a retry. Cancelling or releasing unfilled quantity needs its own disposition under the frozen terms.
   - **Fixture (WP-26 one-partner).** Lose an acknowledgement, retry with the same key and receipt from a later decision point, and race two new requests for one remaining car. Add a timely acceptance followed by an order inside its authorized window after offer expiry, and an acceptance at the expired boundary. Expect one shipment, order, acknowledgement and allocation per accepted request. The Car desk can answer whether a request succeeded, how much authority remains and which premise blocks a new request.
5. **Loading and instructions.** Empty distribution assigns a car to the order (§16), and the car is placed and loaded. The shipper's `ShippingInstructions` then bind the loaded car to the shipment and freeze its billing path (§22.9). Instructions that name a destination, consignee or payer outside the shipment's authority scope either open a new shipment or become an evidenced, typed revision (diversion, reconsignment or billing-path change). They never silently edit the record.
6. **Trip plan.** §16 builds the loaded car's `TripPlan` with that `ShipmentId`. How a `TripPlan` enters the kernel is §16's and §15.18's question (I3). The interface Tariff needs is listed below.
7. **Earning and pricing.** Tariff's billing fold (`frr-econ::billing`) turns the shipment, its frozen billing path and the committed usage evidence into `CommercialTrigger`s (§22.9), each with a stable `ChargeId`. `frr-econ::pricing::price()` accepts them through `PricingInput::Commercial` (crate edges below).
8. **Recognition.** Tariff emits priced components of the `ChargeId` (`ChargeComponentRef`, §22.9). Paymaster derives each `EconomicLegRef` and emits recognition and later cash or resolution events (§23.4.1).

**DESIGN · What Tariff needs from §16 and §15.18 (interface request to I3).** Whichever mechanism carries trip plans into the kernel, Tariff needs the following:
- `TripPlan.shipment` holds the `ShipmentId` that Tariff minted, and every revision keeps it.
- The kernel commits an event when a trip-plan revision attaches to a car, or exposes a committed lookup from car to (trip plan, revision, shipment) at any tick. Either way, `Placement`, `Release`, `CarCustody` and `CustodyTransfer` can be joined to their shipment without guessing.
- `TripLeg.handoff` and `HandoffPoint::Interchange` carry an `InterchangeId`.
- Every handoff event carries the §22.9 `HandoffLineageId` and `HandoffAttemptId`. Acknowledgement, refusal and expiry are committed events: §16.9 names these states, but §17's `YardEvent` has no acknowledgement or refusal event.
- `CarOrder` carries `shipment` and `site` (step 4).

None of these adds a money field to a kernel event (CF-06).

**Delivered (I3, r3; D5).** `TripPlan { car, shipment: ShipmentId, legs, … }`; the committed `TripPlanAttached { car, trip: TripPlanRef, revision, shipment, at }`, emitted when a `TripPlanIssue` applies (the committed-event option of the second request); `HandoffPoint::Interchange(InterchangeId)` and `TripLeg.handoff: Option<InterchangeId>`; §17.4's `Interchange{Offered, Acknowledged, Refused, Expired, Delivered, Received}`, keyed by `HandoffAttemptId`, the offer listing the `HandoffLineageId`s it covers; and `CarOrder.site` and `.shipment`. D5 uses the §22.3 keys: `ShipperSiteId` with its dated `PartyId` (`ServicePromise.recipient: PartyId`), `RailroadId` for the operating carrier (`InterchangeOffered.to`, `InterchangeReceived.from`) and `ShipmentId`.

**DESIGN · M1 implementing components (fresh-eyes Flow A item 14).** Shortline-1 needs §22 pricing at M1 (§27.10). The implementing components are:
- **`frr-econ::pricing`.** The §22.8 engines for the instruments Shortline-1 exercises, each behind its `ChargeAuthorityReceipt`:
  - quote, contract and tariff linehaul, with minimums and one index escalator;
  - the fuel-surcharge program;
  - switching, storage and the other accessorials;
  - demurrage, with the §1333.3 notice and billed-party branches.

  The module also holds the episode pricing dispatcher, `price_episode`. It routes each `PricingInput` to its instrument-family pricer: the §22.8 engines here, the §22.9 charges in `frr-interchange`, and crew pay, fuel and realized work in `frr-ledger`. It is the named composition that calls the pricers, and it sits in `frr-econ` because `econ → interchange` and `econ → ledger` are both granted edges.
- **`frr-econ::quote`, `::shipment` and `::billing`.** The front end above, and the triggers of §22.9.
- **`frr-interchange`.** Car hire, divisions, haulage, trackage rights and switching (`::charges`), and the settlement statement and its digest (`::settle`).

These stay M2 (BD-0203, WP-40): mileage-scale tables, incentive tiers, the CTA interswitching and MRE pricing inputs, and the ≥ 30 published-tariff examples. Demurrage is built in `frr-econ::pricing`, not in `frr-interchange`. The beads (I6 hand-offs; r5 restates r4's arrows as words, because "→" read both ways):
- the one M1 bead for these engines inside WP-26, with BD-0143's demurrage moved to it (applied in r4: BD-0277);
- BD-0169 depends on BD-0097 (applied);
- WP-26 depends on WP-27, so that the pricers come after the `frr-ledger` contract they return (applied: §44.3 writes "WP-26 ← 07,22,27");
- **r5 (fresh-eyes §1.2 items 1–3, 8, 10 and 11; §6 fix 1):**
  - one WP-26 M1 bead for `frr-econ::quote`, `::shipment` and `::billing`: `ShipmentId` minting, the `QuoteAcceptance` commit, the `CarOrder` build, `ChargeId` derivation and the `CommercialTrigger` fold, with the step-4 fixture (lost acknowledgement, retry and the last-car race). BD-0277's `PricingInput::Commercial` has no producer without it, and BD-0169's Shortline-1 trajectory needs it;
  - BD-0277 depends on BD-0143, whose `frr-interchange` pricers its dispatcher calls;
  - a WP-27 bead for the `frr-ledger` pricers `price_crew`, `price_work` and `fuel_fold` (below), with BD-0277 depending on it;
  - a Rule Book bead that seeds the Part 1333, EP 661 and §11101 rows (§26.3) the receipts cite, before BD-0277;
  - a Shortline-1 instrument-book fixture bead for the book below, which BD-0277 and BD-0145 consume;
  - BD-0277's acceptance gains the known answers below and §35.2's four-producer dispatcher build (a linehaul charge, a custody interval, a non-completing work attempt and a fuel receipt).

**DESIGN · Shortline-1's instrument book (r5; fresh-eyes §1.2 items 6, 8, 9, 11 and 13). Synthetic, drafter-chosen values, so that each engine has a known answer.** The approved-band table and every rate below are sealed scenario facts that the actor sees only through its authorized channel.
- **Tariff item.** `PerTon` USD 15.00 with a minimum of 80 t per car; billed weight rounds `Ceiling` to 1 t before the minimum is applied. A car of 70.4 t bills 80 t, USD 1,200.00. A car of 95.2 t bills 96 t, USD 1,440.00.
- **Contract lane.** `PerCar` USD 1,100.00 with an annual fuel-excluded `IndexEscalator` (`excludes_fuel: true`), rounded `HalfEven` to the cent. With I₀ = 100.0 and I₁ = 103.2 the rate is USD 1,135.20. Because the escalator excludes fuel, it passes EP 661's double-dipping refusal beside the FSC.
- **Spot quote.** Band reference USD 1,300.00 per car, offered USD 1,250.00 for 10 cars: the §29.7 exposure floor is (1,300 − 1,250) × 10 = USD 500.00.
- **FSC program.** The index is the scenario's §24.5 fuel path published as a weekly, HDF-like series; `window: MonthlyAverage { months_back: 2 }` (the month m − 2 average applies in month m); strike USD 3.00/gal; step USD 0.05; `per_step` USD 0.01 per car-mile (`FscBasis::PerMile`); `index_rounding: HalfEven` to 0.001. Steps = ⌊(index − strike) / step⌋, and zero at or below the strike. **Known answer:** weekly values 3.249, 3.250, 3.249 and 3.250 average 3.2495, which rounds half-even to 3.250. That gives 5 steps, and 5 × 0.01 × 200 car-miles is USD 10.00. A truncating mutant reads 3.249, gives 4 steps and USD 8.00, and must fail. A `PctOfLinehaul` variant is refused where the §26.5 predicates apply.
- **Demurrage tariff.** Free time 48 h; USD 50 per day for chargeable days 1–4, then USD 100 per day; chargeable days = ⌈(release − placement − 48 h) / 24 h⌉, and zero inside free time. A car placed on day 0 at 08:00 and released on day 5 at 10:00 has 74 h beyond free time: 4 days, USD 200. Released on day 7 at 09:00 it has 121 h: 6 days, USD 400. Tariff liability needs evidenced actual notice of the tariff before placement (§1333.3(a)); without it the charge is a scoped `PricingGap` and a billing-audit finding, never a zero.
- **Demurrage clock law (closes the M1 half of OPEN-REG-4; amended r7, DR P-11).** The M1 synthetic tariff counts actual elapsed milliseconds between the resolved placement and release instants (§32.4), from the evidenced actual or constructive placement. One billable unit is 86,400,000 ms, with no holiday exclusion and no credits. The serving yard's calendar resolves source labels to instants and does nothing else. A civil-day tariff is a separate registered instrument, with its own boundary, holiday and exception rules. Real carriers' calendars, credits and dispute terms stay OPEN-REG-4 (M2). PO-ECON-11 (BD-0145, M1) runs on this law. (Was "counts elapsed 24 h periods in the serving yard's local time", which a reader could implement by subtracting local labels.)
  - **Counterexample (America/New_York).** A car is placed 2026-03-07 08:00 EST (13:00Z) and released 2026-03-10 08:30 EDT (12:30Z). Elapsed time is 71.5 h, so 1 chargeable day (USD 50). Subtracting the civil labels gives 72.5 h and 2 days.
  - **Boundary fixtures (computed).** From the same placement, 48 h elapsed falls at 2026-03-09 09:00 EDT: exactly at the boundary gives 0 days, and 1 ms later gives 1 day. The label-arithmetic mutant charges 1 day at the boundary instant. The 72 h boundary falls at 2026-03-10 09:00 EDT: 1 day at it and 2 days 1 ms later. For fall-back, a car placed 2026-10-31 08:00 EDT reaches 48 h at 2026-11-02 07:00 EST: 0 days at it and 1 day 1 ms later. A release at 2026-11-02 08:00 EST is 49 h elapsed and 1 day, where label arithmetic says 48 h and 0 days.
  - **Green control.** The UTC and explicit-offset (−04:00) representations of the 71.5 h case both give 1 day.
  - **Named mutant.** `civil-label-subtraction` must fail both the spring and the fall fixtures.
- **Carrier class.** Shortline-1's serving carrier is `CarrierClass::ClassIII`, so the §1333.3(b) joint-notice branch and the §1333.4–1333.5 invoice branches resolve as not applicable. A second fixture run with `serving_class: ClassI` exercises them. The class is a dated §26.3 premise on the receipt and is never defaulted.

**DESIGN · One routing for shipper-billed charges (r5; fresh-eyes §1.2 item 12).** Demurrage, storage and every other shipper-billed accessorial reach pricing only as a `CommercialTrigger { occurrence: BillableOccurrence::Accessorial { code, car } }` that `frr-econ::billing` folds from the shipment and its committed `Placement`, `Release` or `CarHandling` evidence. The trigger carries the `ChargeId`, payer and authority that a `Revenue` event needs. Those usage events are evidence and statistics only; r4 also priced them directly through `PricingInput::Usage`, which left a `Revenue` event without a `ChargeId`. Carrier-to-carrier charges (car hire, haulage, trackage rights and switching between carriers) stay `Usage` inputs that `frr-interchange::charges` prices. Their `ChargeId` is H(agreement, agreement version, billable occurrence), derived by `frr-interchange` because no shipment owns them.

**DESIGN · Crate edges for pricing (fresh-eyes Flow A item 13; r4, review D item 1).** `frr-econ::pricing` owns the dispatcher input below and calls the instrument-family pricers. Those functions take their own inputs and return the ledger-owned `TypedEvent` and `PricingGap`, under the pinned ledger `PricingContext`. §35.2 grants `econ → ledger` and `interchange → ledger`. `InterchangeChargeKind` stays the ledger enum that mirrors §22.9's `InterchangeCharge` minus `CarHire`, checked by an exhaustive match.

```rust
pub enum PricingInput<'a> {                 // frr-econ::pricing (r3 placed it in frr-ledger; fresh-eyes Flow A item 1)
    Usage(&'a UsageEvent),                  // §15 quantities, including §18's committed work-attempt, completion and retirement facts
    Commercial(&'a CommercialTrigger),      // §22.9 earning occurrences: linehaul, FSC, incentives, billing-path lines
    Supply(&'a SupplyReceipt),              // external fuel receipts from an admitted scenario or authorized source record
}
// r5 (fresh-eyes §1.2 items 4 and 5): the dispatcher and per-family pricer signatures. Every pricer is pure; each slice is
// in canonical EventKey order.
pub struct EpisodePricingInput<'a> { pub usage: &'a [UsageEvent], pub commercial: &'a [CommercialTrigger],
                                     pub supply: &'a [SupplyReceipt] }
pub struct EpisodePricing { pub events: Vec<TypedEvent>, pub gaps: Vec<PricingGap>, pub digest: Blake3 /* over both, canonical */ }
pub fn price_episode(input: &EpisodePricingInput<'_>, ctx: &PricingContext) -> EpisodePricing;              // frr-econ::pricing
pub fn price(input: PricingInput<'_>, ctx: &PricingContext) -> Result<Vec<TypedEvent>, PricingGap>;         // one stateless input
pub fn price_charge(trigger: &CommercialTrigger, ctx: &PricingContext) -> Result<Vec<TypedEvent>, PricingGap>; // frr-econ, §22.8
pub fn price_interchange(event: &UsageEvent, ctx: &PricingContext) -> Result<Vec<TypedEvent>, PricingGap>;  // frr-interchange::charges
pub fn price_divisions(charge: ChargeId, through: &[TypedEvent] /* the through bill's priced lines */,
                       division: &ThroughDivision /* §22.9; r6: was one `agreement: (InterchangeAgreementId, u32)` */,
                       ctx: &PricingContext) -> Result<Vec<TypedEvent>, PricingGap>;                     // frr-interchange::charges
pub fn price_crew(event: &UsageEvent, ctx: &PricingContext) -> Result<Vec<TypedEvent>, PricingGap>;         // frr-ledger
pub fn price_work(event: &UsageEvent, ctx: &PricingContext) -> Result<Vec<TypedEvent>, PricingGap>;         // frr-ledger
pub fn fuel_fold(usage: &[UsageEvent], supply: &[SupplyReceipt], ctx: &PricingContext)
                 -> (Vec<TypedEvent>, Vec<PricingGap>);                                                   // frr-ledger, stateful in input
```

**DESIGN · How `price_episode` routes and aggregates (r5).**
- **Fuel.** `Supply`, `UsageEvent::Fuel` and `UsageEvent::Refuel` go together to `fuel_fold`, because lot state spans events (§23.4.1). `price` on one of them alone returns `GapKind::Lot`.
- **Other usage.** `CrewDuty` goes to `price_crew`, and §18's committed work facts go to `price_work`. `CarCustody`, a tenant's or haulage customer's `TrainMovement`, and a carrier-to-carrier `CarHandling` go to `price_interchange`. `Placement`, `Release`, `CustodyTransfer` and a shipper `CarHandling` are evidence for triggers and are not priced directly.
- **Commercial.** Each `CommercialTrigger` goes to `price_charge`. When the trigger carries a frozen `division` (§22.9), `price_divisions` divides the returned lines once across all covered legs under those pinned agreement versions; the registered terms select the participating lines, and Σ divisions equals their through amount exactly (PO-ECON-1). A divisible through occurrence without its division terms is a scoped `PricingGap` for the divisions only, and separately quoted bills stay independently priced. Why (r6, review D item 3): r5 passed one agreement that neither the trigger nor `JointThroughRate` carried, so the dispatcher could not find it, a later agreement version could replace the one frozen at the earning occurrence, and dividing a three-carrier bill under each bilateral agreement separately could pay it twice. BD-0145 prices two through triggers on the same clearing cycle under different agreement versions; substituting either version must change or refuse its division.
- **Gaps.** A gap blocks only the statement lines in its `blocks`. Every unblocked event is still emitted, and no input is priced at zero. The output is sorted canonically and digested, so a replay under the same `PricingContext.digest` reproduces `EpisodePricing.digest`.
- **Crate edges.** `frr-interchange` cannot import `frr-econ`, so `price_divisions` takes the ledger-owned `TypedEvent` lines and the `ChargeId`, never `CommercialTrigger` or `ItemizedCharge`.
The shared keys `ShipmentId`, `ChargeId`, `SettlementId`, `ClearingRef`, `AfeId`, `ScheduleRef`, `LeaseRef` and the financing `FacilityRef` are opaque `frr-core::key` values. `CustodyIntervalRef` is an opaque `frr-core::service` reference to §15's committed interval, resolved under §22.9's terms. The ledger carries these keys without importing the producers' models. Why the move: `PricingInput::Commercial(&CommercialTrigger)` in `frr-ledger` needed `frr-econ::billing`'s type, and a Rust reference still requires its defining crate, so r3's placement formed a cycle; the same would recur if the ledger imported interchange-owned custody types or AFE-owned finance types while those producers return ledger events. BD-0147 builds the producer-independent contract alone. The WP-26 dispatcher build exercises a linehaul charge, a custody interval, a non-completing work attempt and a fuel receipt, and the §35.2 closure check rejects every reverse dependency from `ledger` to `econ`, `interchange` or `capital` (I6 hand-off; distinct from CO3-14's `interchange → ledger` edge, which is applied).

#### 22.8.2 Capacity-backed reliability products (r7, DR A-04; staged M5)

**Purpose.** GB-ECON-5 proposes reliability tiers. This subsection turns that watch idea into one executable economic object. The object ties a service promise to the capacity that holds it, the remedy it pays, the shipper inventory consequence it protects and the portfolio risk it adds. The decision it enables is a contract card (`DecisionClass::ContractOffer`, §24.7) that compares a rigid guarantee, a delivery window, a capacity reservation and contingent priority under disruption on one scenario set.

```rust
pub struct ReliabilityProduct {                          // r7 (DR A-04); frr-econ. A contract's ServiceLevel.product cites one
    pub id: ReliabilityProductId, pub lane: LaneScope,
    pub delivery: DeliveryEvent,                         // the evidenced event that fulfils the promise (placement, interchange tender)
    pub window: (DurationMs, DurationMs),                // earliest and latest, on resolved instants (§32.4; the P-11 law)
    pub custody: Vec<CustodyHandoff>,                    // who holds the car on each leg and who answers for each handoff
    pub priority: DisruptionPriority,                    // the rank the product holds in §16's recovery plan under disruption
    pub remedy: PenaltyRule,                             // the contractual payout
    pub reservation: CapacityReservation,                // resource × direction × window claims that hold the promise (§16, I3)
    pub capacity_witness: Option<CapacityWitnessRef>,    // §16's check that the reservation is feasible on the plan; None: not sellable
    pub exposure: Option<ExposureBoundReceiptRef>,       // §22.4.6, when a bounded-loss claim is made
    pub risk: RiskTreatment,                             // the only risk charge, and it sits outside C3 (P-06)
}
pub enum RiskTreatment {                                 // expected payouts are already in C3; each variant prices the extra only
    None,                                                // rank on K-EV alone (spine §7.11)
    TailConstraint { alpha: Ratio, limit: Money, weighting: WeightingRef, horizon: Bounds<Tick>, aggregation: PortfolioRule },
    MeanExcessPremium { alpha: Ratio, lambda: Ratio, weighting: WeightingRef, horizon: Bounds<Tick>, aggregation: PortfolioRule,
                        why_lambda: PremiseRef },        // E[L] + λ(CVaR_α[L] − E[L]): a declared preference, not a universal premium
    CapitalCost { model: PremiseRef /* economic-capital, insurance or liquidity cost */, aggregation: PortfolioRule },
}
pub enum PortfolioRule { MarginalToBook /* joint with the outstanding book on one ScenarioSetDigest */, StandaloneReportOnly }
pub struct ReliabilityProductId(pub Blake3);             // frr-core::key (§22.8.1); H(lane, delivery event, window, remedy, revision)
pub enum DeliveryEvent { Placement { site: ShipperSiteId }, InterchangeTender { at: InterchangeId }, Release { site: ShipperSiteId } }
pub struct CustodyHandoff { pub from: PartyId, pub to: PartyId, pub at: InterchangeId, pub evidence: PremiseRef /* who answers for it */ }
pub enum DisruptionPriority { Ordinary, Protected { rank: u16 /* lower is served first in §16's recovery plan */ } }
pub struct CapacityReservation { pub claims: Vec<(ResourceRef, Direction, TickInterval)>,   // §16 resource × direction × window
                                 pub plan: Blake3 /* the §16 plan revision the claims are made on */ }
pub struct ReliabilityProductRef { pub id: ReliabilityProductId, pub revision: u16, pub digest: Blake3 }   // one frozen revision; frr-core::key
// Both IDs are frr-core::key values (D9 §35.1): frr-plan names the reference and econ → plan already exists, so a frr-econ home
// would close a plan → econ cycle. `ReliabilityProduct` stays in frr-econ (r7, CO7-I6-4 (a)).
// I3 CO7-I3-4 (b), confirmed: D5 §16.6's `ClaimSource::Reservation { product: ReliabilityProductRef, term: u16 }` names this
// type, and `term` indexes `CapacityReservation.claims`. Each claim compiles into dated `ResourceClaim`s that D5's resource
// witness sweeps, and that sweep is the product's `capacity_witness`. A product whose claims overload a resource fails there.
```

- **Pricing rule.** The physical cost of holding the promise is the C3 of its reservation and priority, counted once (§22.4.2). That includes slack capacity withheld and other traffic displaced under disruption. Expected payouts are C3 as well (P-06). A risk charge comes only from a declared `RiskTreatment`. Under `SupportOnly` weighting no CVaR exists (§24.5), so only `None` with support bounds is admissible.
- **Portfolio, not product.** Every promise is evaluated with the outstanding book on the shared scenario index, so that one terminal or interchange outage can break several promises together. A risk charge is marginal to the book. A standalone CVaR is a report only.
- **Shipper side.** TLC (§22.7.2) values the promise through σ_transit and P(late beyond buffer), so a shipper can prefer a later but reliable delivery. The shipper agent also models what happens after a failure, including the loss of future traffic, on G-ECON-7 ranges. Sealed multi-firm runs negotiate the terms through §22.8.1's shipper messages.
- **Not sellable without capacity.** A product whose reservation has no passing §16 capacity witness is refused, whatever its margin (G-ECON-11).
- **Prerequisites.** §16 capacity reservation and recovery priority (I3), the §22.7.2 shipper agent, §24 contract cards, the shared §24.5 index and PO-ECON-14. All exist by M4, so the program is staged at M5.
- **First demonstration (M5; GATE-ECON-11).** Two shippers share one bottleneck terminal. The card compares the four product forms on one scenario set.
  - *Known answers (computed):* two USD 1,000 promises, each failing with probability 0.1, have E[L] = 200 whatever their dependence. Their portfolio CVaR₀.₉ is 1,000 if the failures are mutually exclusive, 1,100 if they are independent and 2,000 if they are perfectly correlated. The sum of standalone CVaR₀.₉ is 2,000 in every case. A deterministic penalty gets a zero mean-excess premium.
  - *Mutants that must fail:* a nominally profitable product with a failing capacity witness; standalone CVaR summing presented as a book charge; CVaR stacked on C3.
- **Kill (KILL-ECON-4).** On sealed worlds with correlated disruptions, suppose no tier is profitable after its declared risk treatment over the registered shipper response ranges, for any product form. Then tiers remain a research view, and OPEN-ECON-6 closes negative. This is GB-ECON-5's falsifier, made executable.

### 22.9 Interchange economics (I-10)

A carrier's local improvement can shift delay or cost to its neighbor (I-10). Interchange is therefore modeled as explicit agreements between separately simulated carriers, each with a private operating view, and its money is settled through §23's two-book settlement.

```rust
// ---- interchange keys (round 3; fresh-eyes Flow A items 7–9): one set, carried by §15, §16.9, §17 and here; frr-core::key newtypes ----
pub struct InterchangeId(u32);         // a designated interchange: gateway node, interchange tracks and the two railroads, dated
                                       // (§12 rights, §16.9 plan); replaces §16's `InterchangeRef`
pub struct HandoffLineageId(Blake3);   // derived, not minted: H(car, interchange, n), where n counts the car's completed custody transfers
                                       // at that interchange before this lineage opened; retries and re-offers keep it
pub struct HandoffAttemptId { pub interchange: InterchangeId, pub offered_by: RailroadId, pub ordinal: u32 }
                                       // one offer of a cut, minted by the offering carrier; the offer lists the lineages (cars) it covers

pub struct InterchangeAgreement { pub id: InterchangeAgreementId /* was `AgreementId`, which also names the §20 crew agreement */,
    pub version: u32, pub carriers: (RailroadId, RailroadId), pub at: InterchangeId /* round 2's `gateway: NodeId` is its gateway node */,
    pub eligibility: InterchangeEligibility /* r5: was `Eligibility` */, pub receiving_capacity: CapacitySchedule, pub cutoffs: Vec<Cutoff>,
    pub custody: CustodyTriggerRef /* round 2's `custody_rule: CustodyRule`; it pins the frozen §16.9 interchange rule (below) */,
    pub settlement: SettlementTerms, pub source: AgreementSource /* Synthetic | Partner | Public */ }
pub struct CustodyTriggerRef { pub interchange: InterchangeId, pub rule_version: u32, pub digest: Blake3 }
                                // names D5 §16.9's `CustodyTrigger` (frr-plan::schema) by its key; digest = H(canonical CustodyTrigger)
// Round 2's `CommitmentState { Offered, Accepted, CapacityReserved, CutoffMissed, InCustodyTransfer, Handed { at }, Refused { reason },
// BorderHold { until } }` is retired. The one handoff state machine is §16.9's; the mapping and economic reading are tabulated below.
pub enum InterchangeCharge {
    CarHire { owner: PartyId, liable: RailroadId /* the custodian in possession; round 2 typed it `liable_party: PartyId` */,
              custody: CustodyIntervalRef /* the committed `UsageEvent::CarCustody` interval it prices */,
              terms: EquipmentCompensationRef },   // time and mileage components derived from the custody interval under the terms
    Division { leg: LegRef, rule: DivisionRule },
    Haulage { host: RailroadId, tenant: RailroadId, basis: HaulageBasis },
    TrackageRights { host: RailroadId, tenant: RailroadId, basis: TrackageFeeBasis /* r5: r4's `TrackageBasis` collided with §26.4's */,
                     mow_share: Option<AvoidableCostRef /* emitted by §18 */> },
    Switching { regime: Option<DeterminationRef /* CTA interswitching */> },
}
pub enum DivisionRule { MileageProrate { weights: ProrateTable }, FixedPerUnit(Money), Agreement(ContractRef),
                        Regulated(DeterminationRef) }

// ---- billing path and commercial triggers: frr-econ::billing (review D item 2; fresh-eyes Flow A item 1) ----
pub enum SettlementPath { SeparatelyQuoted { segments: Vec<BillingSegmentRef> },   // "Rule 11": one bill per carrier segment, linked to one parent shipment
                          JointThroughRate { authority: PricingAuthority /* the through rate's own authority */,
                                             division: ThroughDivision /* r6: holds r5's `clearing`, plus the agreements */ } }
pub struct BillingSegmentRef { pub shipment: ShipmentId /* parent */, pub carrier: RailroadId, pub payer: PartyId,
    pub from: NodeId, pub to: NodeId, pub rate_basis: PricingAuthority, pub charge_id: ChargeId /* unique per eligible segment */ }
pub struct ChargeId(Blake3);   // frr-core::key. H(shipment, commercial obligation, billable occurrence): independent of retry,
                               // carrier-leg decomposition and evidence revision. A carrier-to-carrier charge with no shipment
                               // uses H(agreement, agreement version, billable occurrence), derived by frr-interchange (r5, §22.8.1)
pub struct CommercialTrigger {                 // revenue input of frr-econ::pricing::PricingInput::Commercial (§22.8.1)
    pub charge: ChargeId, pub shipment: ShipmentId, pub occurrence: BillableOccurrence,
    pub authority: ChargeAuthorityReceiptRef, pub evidence: Vec<EventRef /* committed usage events and shipper messages */>,
    pub division: Option<ThroughDivision> /* r6: copied from the frozen JointThroughRate path for a divisible occurrence */,
    pub revision: u16 /* evidence revision; the ChargeId does not change with it */,
    pub supersedes: Option<ChargeId> /* the explicit superseding or compensating charge on a billing-path change */,
}
pub struct ThroughDivision { pub clearing: ClearingRef, pub agreements: Vec<(InterchangeAgreementId, u32 /* version */)> }   // frr-interchange::charges
// The billing fold checks complete, compatible agreement coverage of the occurrence's legs before it emits a division.
pub enum BillableOccurrence {                  // the instrument chooses the unit and the earning trigger; eligible quantities sit in the evidence
    Linehaul { scope: BillScope, unit: BillingUnit },
    Accessorial { code: ChargeCode, car: Option<EntityKey> },   // every shipper-billed accessorial, demurrage and storage
                                                                // included (r5: one routing; fresh-eyes §1.2 item 12)
    Incentive { tier: IncentiveTierRef, period: Period },
}

// ---- settlement identity and digest (fresh-eyes Flow A item 12): frr-interchange::settle ----
pub struct SettlementTerms { pub house: ClearingHouseId /* the synthetic clearing house of the table below */,
                             pub cycle: CycleRule, pub currency: Currency /* D9 §32.3; the statement currency (below); r4: `Ccy` */,
                             pub terms: TermsRule /* §23.4.1; normally Clearing(ClearingRef) */, pub rounding: RoundingLaw }
pub struct ClearingRef { pub house: ClearingHouseId, pub cycle: u32 /* cycle index under the CycleRule */ }   // frr-core::key
pub struct SettlementId(Blake3);   // frr-core::key. Derived, not minted: H(agreement, agreement version, ClearingRef, ordinal).
                                   // Both carriers compute it from shared terms, and pricing can cite it before the cycle closes
pub struct SettlementStatement {   // computed by each carrier's frr-interchange::settle from its own authorized evidence
    pub id: SettlementId, pub agreement: (InterchangeAgreementId, u32 /* version */), pub cycle: ClearingRef,
    pub ordinal: u16 /* 0: the original statement; n: the n-th supplementary statement for late or corrected charges */,
    pub parties: (RailroadId, RailroadId), pub currency: Currency /* == the agreement's SettlementTerms.currency */,
    pub lines: Vec<SettlementLine> /* canonical order: by component, payer and payee */, pub net: Money /* == Σ signed lines exactly */,
}
pub struct SettlementLine { pub component: ChargeComponentRef /* r3: `charge: ChargeId` */, pub kind: SettledKind,
                            pub payer: RailroadId, pub payee: RailroadId, pub amount: Money,
                            pub basis: Blake3 /* digest of the itemized charge and its authority; an amendment binds the previous version */ }
pub struct SettlementDigest(Blake3);   // Blake3 of the canonical SettlementStatement encoding under a versioned codec

// r5 (CO4-I6-3, type lint): agreement and settlement shapes named above; variants are the round-4 comments.
pub struct InterchangeEligibility { pub cars: Vec<CarTypeId>, pub commodities: Vec<ProductFlowRef>, pub embargoes: Vec<EvidenceRef> }
pub struct CapacitySchedule { pub windows: Vec<(Bounds<Tick>, u16 /* cars the receiving carrier accepts */)> }
pub struct Cutoff { pub train_or_cut: Blake3, pub offer_by: Tick }   // an offer after its cutoff expires (§16.9 `Expired`)
pub enum AgreementSource { Synthetic, Partner { record: EvidenceRef }, Public { source: SourceVersion } }
pub enum HaulageBasis { PerCar(Money), PerTrain(Money) }
pub enum TrackageFeeBasis { PerCarMile(Money), PerTrainMile(Money) }
pub struct ProrateTable { pub legs: Vec<(LegRef, u32 /* prorate miles or weight */)>, pub rounding: RoundingLaw }
pub enum BillScope { ThroughBill, Segment(BillingSegmentRef) }
pub enum BillingUnit { Shipment, Car(EntityKey) }
pub enum CycleRule { CalendarMonth, Days(u16) }
pub enum SettledKind { CarHire, Interline(InterchangeChargeKind /* §23.4.1 */) }
```

| Mechanism | What the plan models | Status |
|---|---|---|
| Car hire and per diem | The carrier in possession pays the car owner for time and mileage on a foreign car; private-car mileage allowances; empty-return rules decide who captures equipment economics (DR:104). The engine resolves the liable party, equipment ownership and the applicable agreement or tariff, and supports time and mileage components, a private-car allowance, a documented exception and an unpaid or disputed amount | The economics are FACT[U] at the level of DR:104 (a secondary synthesis; §0.1 plan-wide rule 4, D1:105); the core definition is now anchored primary. **FACT** (Railinc public pages, read 2026-11-27): "Car Hire is rental paid by railroads to equipment owners"; CHARM "is the official source of time and mileage rates on freight cars"; RIC 6007-O is the "Mileage Allowance on Cars of Private Ownership" tariff, a separate program. The rate granularity (hourly or otherwise) and detailed applicability stay instrument-specific and HYPOTHESIS [DK], so gym rates are sealed synthetic draws (OPEN-ECON-4) |
| Revenue divisions | A through rate divided among carriers by prorate, fixed amount, agreement or regulated rate; Σ divisions = through rate (PO-ECON-1) | Divisions are confidential (DR:98) and appear only as bilateral sealed facts |
| Haulage | One carrier operates the train for another (E070; DR:52); the tenant keeps the customer relationship and pays a haulage fee | Fee bases are HYPOTHESIS; synthetic terms only |
| Trackage rights | The tenant runs its own trains over the host's track and pays a usage fee plus, where agreed, a share of maintenance; §18 emits `AvoidableCost` for the maintenance share (B6:705) | Rights objects are FACT in NARN `TRKRGHTS1–9` and Mexican titles (E070, E071); fee bases are HYPOTHESIS |
| Rule 11 and junction settlements | `SettlementPath::SeparatelyQuoted` carries distinct carrier billing segments, each with its payer and rate basis, and a common parent-shipment reference. A movement can have a separate segment bill even when no joint through rate is available | **FACT** (read 2026-11-27): CN's eBusiness help applies Rule 11 "Where the shipper requires invoicing from more than one carrier in a shipment's route", with "a payer of freight … specified for each segment which represents a different carrier invoice"; CN shows a "Rule 11 Published Price" to the CN gateway when no through price exists. Railinc's ISS manual sends every route carrier a "Rule 11 Notification Parent Waybill" (no rates or divisions), referenced by each "Rule 11 Child Revenue Waybill". Full commercial eligibility, valid segments, and dispute and cancellation semantics stay OPEN-ECON-3. Mexico's LRSF art. 36 Ter gives a user the same choice between per-segment tariffs and one through tariff (§26.6) |
| Multi-carrier settlement | A clearing step nets interline revenue, car hire and switching among carriers; in reality Railinc runs an Interline Settlement System and Railroad Clearinghouse (DR:102) | Railinc data are licensed and excluded (E093); the gym uses a synthetic clearing house. Railinc's *public documentation* (the ISS manual, car-hire and national-tariff pages) informs the synthetic message design only, under a rights review (OPEN-ECON-3); no Railinc data are ingested |
| Regulated interchange prices | Canadian interswitching within 30 km and long-haul interswitching; US reciprocal switching only by case-by-case order under §11102(c) | Engines and statuses in §26 |

- **Neighbor-shift accounting.** Every interchange run reports, per carrier, the delay, dwell and car-hire cost that crossed the gateway, so a policy that clears its own yard by pushing backlog to a connection is visible in both carriers' C3 and service results (I-10). The paired metric for cars-online and terminal-dwell KPIs is the receiving-capacity breach count at the neighbor (§23.9).
- **DESIGN · Billing basis (identity and counting; review D item 2).**
  - **Count once.** A shipment is one economic movement. Carrier legs reference it and never copy it, so counting each carrier's handled traffic as a shipment is impossible by construction (PO-ECON-1; DR:102). Count parent shipments once, and count each carrier's handling at its declared leg scope. Keep one parent shipment across carrier legs and a unique charge identity per eligible billing segment. Custody, accrued charge, clearing and payment keep separate records. One physical journey can carry several revenue bills or one through bill divided among carriers.
  - **One billing path.** Freeze one effective revenue billing path per shipment and covered service. The applicable instrument selects its earning trigger and eligible quantities, and §16.9's offer, delivery and custody receipts can supply distinct evidence for that trigger. Tariff assigns the `ChargeId` from the shipment, the commercial obligation and the billable occurrence. The ID does not depend on retries, on how the movement splits into carrier legs, or on evidence revisions.
  - **Car hire.** Car hire follows the equipment-compensation terms and the custody interval, not the billing path. A car can have one custodian while its equipment compensation follows an agreement with its own time, mileage and exception terms.
  - **Path change.** When the billing path changes, retain the prior billing state. An accepted original needs an explicit compensating or superseding charge that references it (`CommercialTrigger.supersedes`) before the replacement can take effect.
- **DESIGN · Close and settle (review D item 2).**
  - **Agree the boundaries.** Both carriers agree the custody interval boundaries and event IDs before custody changes. The lineage and attempt keys above are derived or exchanged with the offer, so both sides know them in advance. Failed and duplicate attempts keep their original references.
  - **What each path produces.** A through bill produces shipper revenue and its accountable divisions. Separate segment bills produce revenue against their own payers.
  - **Charges into Paymaster (r4, review D item 2).** A charge is a billable occurrence; its stable line keys distinguish the base, surcharge, incentive or division components. A line key comes from the instrument's semantic line role and scope, including the beneficiary or segment where applicable. It is independent of vector order and survives an amount-only revision. Each priced component carries its evidence revision (`ChargeComponentRef.revision`), and Paymaster alone derives the legs and recognition (fresh-eyes Flow A item 11 settled that split). Why: one trigger can yield linehaul, a fuel surcharge and several divisions, and with `ChargeId` alone two lines on the same economic side competed for one `EconomicLegRef`, so the second could be mistaken for a changed retry, overwrite the first, or post as a second original; settlement ordering and dispute matching had the same ambiguity.
  - **Verify and test.** Verify clearing and corrections against the original bills and the §23.6 settlement manifest. In the PO-ECON-1 fixture keep the parent shipment, two independently priced bills, the border hold (at M1 in BD-0145, a frozen, hand-built `CustomsHold` trace consumed only by `frr-econ`; the kernel mints holds from M2, BD-0318; r6b, R6 fresh-eyes #13), the challenged charge and the later corrected payment. Exercise a through bill with linehaul, FSC and divisions, plus partial payment and an FSC or linehaul correction after clearing. Permuting lines, replaying the same revision or replaying the same supplementary statement leaves every total unchanged. A dropped sibling line, a second original, an out-of-order correction or a gross rebill fails.
  - **Audit.** Each desk explains the movement lineage, its visible charge components and any authorized repair from its own evidence. A line can be challenged without moving the whole bill into dispute.
  - **Statement currency (r5; fresh-eyes §3 #13).** A bilateral statement is denominated in the one currency its agreement's `SettlementTerms.currency` names, so both carriers compute the same lines and digest. Each book records its side's legs in that transaction currency and remeasures or translates them into its own functional currency under a named §32.3 `FxReceipt` (dated rate and conversion law), carried on `SettlementAllocation.fx` (§23.4.1). The FX result is each book's own recognition, never a statement line, so it cannot break digest equality. PO-ECON-12's cross-currency payment is this case as an M1 truth-fold fixture. Certification scope is in §23.6.
- **DESIGN · One handoff state machine (fresh-eyes Flow A item 7).** §16.9 owns physical handoff execution, so its machine is the only one: `Offered → Acknowledged → Delivered → Received`, or `→ Refused { cause }` followed by a re-plan, or `→ Expired { at }` when the cutoff passes without delivery (D5 §16.9 `HandoffState`, in `frr-core::service`). D7 does not own a second machine. Round 2's `CommitmentState` maps onto it as follows, and each mapped state has a single economic reading:

  | Round-2 `CommitmentState` | §16.9 state | Economic reading (§22.9) |
  |---|---|---|
  | `Offered` | `Offered`: an attempt opens with its `HandoffAttemptId` and the lineages it covers | No charge. The offer can serve as reporting evidence (§17.8 EP 787) |
  | `Accepted`, `CapacityReserved` | `Acknowledged`: the receiving carrier's acknowledgement carries the capacity reservation and the cutoff | No charge |
  | `CutoffMissed` | `Expired { at }`: the attempt expires without delivery and the custodian is unchanged ("a rejected or expired offer leaves the existing custodian recorded"); the committed event is `InterchangeExpired { attempt }`, and the re-plan opens a new attempt in the same lineage | No charge. The delay shows in neighbor-shift accounting |
  | `InCustodyTransfer` | `Delivered`: physical delivery on the interchange track (workflow evidence) | None by itself. Car hire follows the committed `CustodyTransfer` below, so under a `PhysicalDelivery` trigger the delivering carrier's interval closes here, and under the other triggers it stays open |
  | `Handed { at }` | `Received`: confirmed receipt (workflow evidence) | None by itself. The car-hire boundary is the one `UsageEvent::CustodyTransfer` per (car, lineage) that D5 §16.9 commits atomically on the pinned trigger's qualifying event, which may precede confirmation; it is also evidence for the instrument's earning trigger (r4, I3 CO4-I3-2: r3 read `Received` as the transfer, which mis-dated a physical-delivery agreement) |
  | `Refused { reason }` | `Refused { cause: HandoffRefusal, at }`, with `HandoffRefusal { ReceivingCapacity \| Eligibility \| Embargo \| CustomsHeld { hold: CustomsHoldId } }`; the committed event is `InterchangeRefused { attempt, cause }` | No charge |
  | `BorderHold { until }` | Not a handoff state (r5, D5 §16.9). A `CustomsHold` per car and jurisdiction is kernel state opened and closed by committed border events, and the car waits under `WaitCause::CustomsHold`, independent of the attempt. An `Acknowledged` attempt stays open; it is refused (`CustomsHeld { hold }`) only when the receiving carrier refuses because of the hold. A release closes the hold under §26.9's customs predicates | No charge. The hold's `expected_end` is the adapter's `Estimated` forecast and never a release. Delay shows in neighbor-shift accounting |

  Every transition is a committed event carrying the interchange, lineage and attempt keys (D5 §17.4 `YardEvent::Interchange*`). (Closed r3, I3: r2's explicit expiry and timed border hold had no §16.9 state; D5 now has `Expired { at }` and `HandoffRefusal::BorderHold { expected_end }`, and the interim "attempt record carries them as attributes" rule is retired. r5, I3: the border hold left the handoff machine for D5 §16.9's `CustomsHold`, and `BorderHold` became `CustomsHeld { hold }`; R4 fresh-eyes §3 #2.)
- **DESIGN · The custody trigger lives where the kernel can read it (fresh-eyes Flow A item 9).** The kernel emits `CustodyTransfer`, and it cannot depend on `frr-interchange` (§35.2). The trigger that decides which committed §16.9 event transfers custody (delivery, confirmation, or the delivery-and-documentation join) is therefore frozen input data in `frr-plan::schema`, pinned at attempt admission: D5 §16.9's `CustodyTrigger { interchange: InterchangeId, rule_version, on: CustodyOn /* PhysicalDelivery | ConfirmedReceipt | DeliveryWithDocumentation */ }` (added by I3 in round 3). `InterchangeAgreement.custody: CustodyTriggerRef` points to that `CustodyTrigger` by its `interchange` and `rule_version` and pins its canonical encoding by `digest`. `frr-interchange` never decides custody. It reads the committed `CustodyTransfer`.
- **DESIGN · Settlement identity and digest (fresh-eyes Flow A item 12; r4, review D item 2).** Each carrier's `frr-interchange::settle` derives the same `SettlementId` from the agreement and clearing terms, so neither side has to send it first, and computes the statement from its own authorized evidence. The canonical Blake3 `SettlementDigest` binds each line's component and revision, payer, payee, signed amount and basis, plus the net. §23.6 needs equal digests to open a pending pair and verified FA receipts to certify it: equal digests prove agreement on intent only, not that both books committed (C-B5-03). Mismatches are resolved by component and revision, and a disputed line goes to `ResolutionReason::Dispute`. Late lines and the signed differences of approved revisions go into a supplementary statement with the next `ordinal`. A component revision contributes to only one accepted statement in the bilateral settlement scope, and a digested statement is never edited. A multilateral cycle lists its bilateral statements under its `ClearingRef`.
- **Milestone.** Multi-carrier interchange is an M3 deliverable (spine §9). Shortline-1 in M1 interchanges with one scripted connecting carrier through the same types.

### 22.10 Public products (B8 §4.3), each gated on its own decision evidence

Both run on dated rights and facility queries from M2 (spine §7.20). Neither needs a partner, a real dispatch twin or MXN posting support (B7 §9 item 3).

**Tariff intelligence.**
- What it does: compute itemized charges from published tariffs and fuel-surcharge programs, compare carriers' published structures by lane, and show the URCS R/VC side view for regulated movements.
- Inputs (FACT, R5): short-line 2026 tariffs and accessorial schedules (R. J. Corman, OmniTRAX, Patriot; DR:98); the USDA AgTransport railroad fuel-surcharge series `f883-g4tq` (SRC-US-051) and rail tariff rates for grain, fertilizer and the Mexico border (SRC-US-053; R5 §5); URCS 2024 (SRC-US-033; R5:33); CTA 2026 interim interswitching rates (SRC-CA-014, §26.4) and the MRE determinations (SRC-CA-015, §26.6). BD-0203 (WP-40) admits them as GATE-ECON-5's engine reference amounts (r6b, R6 fresh-eyes #3). The short-line rows are D3 App. J's SRC-US-095 (R. J. Corman accessorial and switching tariff RJC 100.2 and the per-line 2026 price tables), SRC-US-096 (Patriot charge catalogs) and SRC-US-097 (OmniTRAX) (r7, CO6-I2-8 (a); was "the short-line examples under the App. J rows of D3 §11.4's coverage table"). URCS's M1 interpreter is BD-0141's (SRC-US-033, behind BD-0032's fetch and interpret split), and BD-0203 reuses it at M2 as a WP-40 reference set (r7, CO6-I6-7).
- **Mexico coverage (DESIGN; LRSF arts. 46–47, §26.6; amended round 3, review D item 7).**
  - **What the manifest reports.** Admitted instruments by registrant (concessionaire, assignee or permit holder) and by service. These are the registered maximum, the electronically published schedule or the servicios diversos catalog with its charges and rules, and any applicable determination. Each carries party, scope, currency, authority and effective dates.
  - **Three things, three receipts.** A registered maximum, a published charge schedule and an applicable payable amount are independently useful to the M2 desk, so each has its own receipt. A maximum renders as a maximum. An applicable payable amount needs its own `ChargeAuthorityReceipt` (§22.8). The card shows which premise would turn a comparison into an amount.
  - **Typed gaps.** The public maximum comparison stays available, with a typed gap for a missing agreement, a missing precise scope or a missing transitional instrument.
  - **Separate dispositions.** Concession duty, PTU and GATE-FA-3 (FA cannot certify MXN) each have their own disposition. This is still a useful M2 public instrument and evidence product while they are missing.
  - **Confidential inputs.** They stay in their admitted lane. No right is shown beyond its documented scope, or beyond what the public documents evidence.
  - **Delivery (D10 hand-off).** WP-40's gate column should say that GATE-ECON-5, -6, -9 and GATE-REG-1, -2 file dispositions, and that each output is admitted on its own material receipts under the rule below. Round 2's wording, "before any regulatory output", contradicts the material-dependency rule. The independent evidence-pack path is preserved.
- **DESIGN · Gate on engine correctness, by material dependency (B8 §4.3; CF-05).** Each rendered output declares its jurisdiction, artifact kind, version and required receipts, and only those receipts gate it:
  - published instrument evidence (a tariff, a fuel-surcharge program, a Mexican registered tariff or catalog) needs its admitted source and scope receipts;
  - an itemized computation needs its `ChargeAuthorityReceipt` and a passing GATE-ECON-5 engine disposition for the applicable instrument family (r5, review D item 11);
  - a US R/VC result or a conclusion that uses it needs GATE-ECON-4 (was B5 GATE-T13, US part);
  - Canadian interswitching and MRE outputs need their own PO-REG-5 and PO-REG-4 dispositions under GATE-REG-2 (§26).
  A missing dependent field stays visibly unavailable, and a comparison whose conclusion depends on it stays unqualified. A failed URCS reproduction therefore blocks the R/VC column, not a Mexican instrument pack. (Round 0 required GATE-ECON-4 plus PO-REG-4/5 "before any output is public", which would have held the whole M2 wedge on an unrelated engine.)
- Gate on decision evidence: the GATE-ECON-5 user-class disposition. Named users (for example short-line pricing managers or shippers' logistics buyers) use it on registered decisions, and the record counts changes to quotes, routing choices or disputes. Engine correctness alone does not pass this disposition, and a pending or failed user-class disposition leaves a correctly computed workpaper available at its evidenced scope (r5, review D item 11).

**Industrial prospecting (I-13).**
- What it does: for a short line or a regional, find candidate shippers and show the evidence for direct rail, transload and service alternatives, ending in the next commercial action (verify a connection, call the transload operator).
- Inputs: NTAD TOFC/COFC terminals and ERDC transload facilities (E081), the dated rights graph (§12), commodity compatibility, plausible local service from Trip Plan (§16), and admitted establishment data whose license is checked first (OPEN-ECON-7). The industry-siding-to-shipper map is a known gap that must be inferred (E092; R5 §12), so every match carries its evidence and a match class.
- **DESIGN · Dated evidence.** Facility identity, physical connection, usable transload and verified service are distinct dated claims. Each carries a source, a join witness, a status and a next verification action. A dated siding is evidence for a siding, not for service; a verified serving relationship or a later transition needs its own label. Analyst confirmations and false matches version the shared facility record (I-13) and never overwrite the frozen evaluation labels.
- **DESIGN · Evidence pack first (MF-10).** M2 packs ship on admitted dated inputs with their match class and field-level gaps, and preserve a useful next action with source, age and uncertainty visible. Until GATE-ECON-10 passes, lift is unqualified and the product is an evidence pack without a lift claim.
- **DESIGN · Decision evidence.** Prospects are enrolled and labels frozen under GATE-ECON-10 before review. GATE-ECON-6 compares a fixed-budget worklist with the existing facility lookup or analyst workflow on common cases, and records beneficial contact or offer changes, false positives, misses (including stale matches), unknown labels and analyst effort. Interface correctness, a beneficial decision change and measured predictive lift are separate receipt fields, and evidence of changed actions is kept distinct from prospective conversion. A blinded stale connection and a recently reactivated facility are the label audit's cheap potency checks.
- Crate home: a `prospect` module in `frr-demand` (DESIGN; the spine's crate map has no separate crate).

**Exclusions apply to both products.** No hazmat-exposure or vulnerability ranking (OD-06), no excluded source (E093), and density published only as a class at segment resolution (OD-05).

### 22.11 Interfaces

| Direction | Counterpart | What crosses |
|---|---|---|
| In | §15 Train Sheet | Paired runs, delay attribution by resource × window, car-days, crew and locomotive usage, placement events |
| In | §12 Roadbed | Rights graph (trackage, haulage, concessions), gateways, facilities |
| In | §16 Trip Plan, §17 Hump | Service plans and terminal processes as counterfactual arms |
| In | §16 Trip Plan, §15.18 (round 3) | Trip-plan revisions per car with their `ShipmentId`; the committed car → (trip plan, revision, shipment) join; §16.9 handoff events carrying `InterchangeId`, `HandoffLineageId` and `HandoffAttemptId`; the frozen custody-trigger rule (§22.8.1 interface request; §22.9) |
| Out | §16 Trip Plan (round 3) | `CarOrder`s built by `frr-econ::shipment` from acknowledged car requests (`shipment`, `site`, car type, count, window); the `ShipmentId` each loaded car's trip plan carries; the `CustodyTriggerRef` each interchange agreement pins (§22.8.1, §22.9) |
| In and out | §27 Commercial and Car desks (round 3) | `ShipperMessage`s from the shipper agents, `CarrierReply`s and `QuoteOffer`s to them, on the Shipper-messages partner channel (§22.8.1) |
| In | §18 Section Gang | Candidate maintenance schedules as `MowScheduleRef` (D6 §18.6) for `WindowValuationRequest`, and `AvoidableCost` events (CF-08) |
| In | §26 Rule Book | Determinations (interswitching, MRE), scoped applicability receipts per action and movement (replacing `is_regulated`), notice rules, FSC rules, regime branches |
| In | §14 Test Track | Sealed truth, `TypePrior` draws, mirror datasets |
| Out | §24 Train Order | `DecisionCost`, contribution ladders, reconciliation lines, demand ranges and equilibrium status |
| Out | §25 AFE | C3 oracles for portfolio valuation; `WindowValuation` |
| Out | §23 Paymaster | Typed revenue, car-hire, division and demurrage events, each priced as a `ChargeComponentRef` (charge, semantic line, revision; r4). Paymaster derives the economic leg (`EconomicLegRef`) from the component and economic side, with separate recognition, clearing and payment events for the truth stream. `SettlementStatement`s and their `SettlementDigest`s open the §23.6 pending pairs |
| Out | §27–§28 Roundhouse | Commercial desk observations and actions; shipper agents; KPI pairs and foils |
| Out | §31 Cab | Verbs registered in D8 §31.3 (r4; I5 CO4-I5-5(d)). Owner registry rows (DESIGN; kind and the projection served): `econ.cost` (`run`; a `DecisionQuestion` in, a `DecisionCost` with level, method and band out; actor projection of the caller's firm), `econ.quote` (`prepare`; a `Quote` draft released only through §29), `econ.reconcile` (`read`; the §22.4.4 line), `econ.prospect` (`read`; a §22.10 prospect evidence pack at its declared scope; was `frr prospect`) and `demand.fit` (`run`; a demand range with its GATE-ECON-3 status). `econ.reconcile` renders the §22.4.4 reconciliation line: decision cost by level against the FA certified actual and the URCS side view. That is bookkeeping under ID-40 case (b), so the name stays (ID-40 check, round 3, I5 companion edit). It never reports agreement between a twin output and public data; such a check would be a parity or holdout verb |

### 22.12 Discriminating experiments

The cheapest test that could kill the design is T-ECON-2 (was B5 T-002) plus T-ECON-4 (was B5 T-004). Run in this order:

| Test (B5 ID) | Discriminates | Expected signal | Potency check | When |
|---|---|---|---|---|
| T-ECON-4 (was B5 T-004) CRN effectiveness | C3 affordable (A-ECON-1) vs KILL-ECON-2 | ρ_CRN ≥ 0.7 on annual system cost | A known 1% cost perturbation must be detected at n ≤ 50 | M1, first |
| T-ECON-1 (was B5 T-001) corridor counterexample in DES | A-ECON-2's magnitude | Sign flip near ρ ≈ 0.85 | The DES must recover 41.75 train-h/day ±15% on the planted analytic externality first | M1 |
| T-ECON-2 (was B5 T-002) synthetic flip-rate study (200 traffics and 30 projects per world, 20 worlds, ρ 0.3–0.95) | H-001 vs H-004; the Q-001 falsifier | Value-weighted flip rate ≥ 10%, concentrated at ρ_window > 0.7 and on idle branches | Planted flips recalled ≥ 0.9, else inconclusive | M1–M2 |
| DR-5 knee comparison (new) | Bounded approximation vs paired runs | At equal compute, admitted approximations make zero decision errors on exact small cases near the knee; false decisions, valid admissions, unresolved cases and core-seconds are reported on the same registered tasks | A planted non-convex window and a held-out multi-resource regime change must be refused by the envelope admission; a narrow interval with poor coverage counts as a failed estimator | M2 (GATE-ECON-8) |
| T-ECON-6 (was B5 T-006) FAF mode-share fit | Baseline demand predictability | MAE ≤ 8 pp on the held-out region | A shuffled-distance control must fit worse | Month 1; public data |
| C-B5-02 coefficient profile (new) | Whether demand response is identified | Profile price and reliability coefficients across all models that pass GATE-ECON-3; record pricing-rank reversals | The identical-fit logit fixture (GB-ECON-4) must show a reversal | M1 |
| T-ECON-12a (was B5 T-012a) leak test | PO-GYM-15 (§27; was PO-ECON-10, ID-25) | Two arms (§22.7.4; r7, DR P-09). Arm 1: with F's authorized public, bilateral and service-outcome histories held fixed, perturbing G's remaining private state leaves F's transcript identical. Arm 2: a registered §27.11 mediator, such as G's private capacity changing an interchange window F uses, changes F's view only in that projection and only at its delivery boundary. (Was "No cross-firm change except through mirror channels") | A planted raw leak (G's contract rate in F's observations) and an early delivery must both be caught; a correct arm 2 must pass | M1 |
| Charge-authority known answers (new; GATE-ECON-5) | Whether Tariff selects the right instrument, payer, date and index before computing | Correct charges and correct typed refusals on ambiguous cases | Plant a superseded tariff version, a late demurrage notice and a changed payer; each must be refused or corrected | M2 |
| T-ECON-13 (was B5 T-013; the one owner row under ID-56, with two parts; §26.11 points here) known answers | Engine correctness | **Part 1, URCS:** within $1 or 0.1% per test movement against the STB program. **Part 2, Canadian MRE and interswitching (run with §26):** match the pinned CTA published values on their own basis and precision; check the statutory formula at exact precision; require interswitching eligibility before rate execution. For the CPKC 2024–25 case, record the public figure (C$133,012, release) and the formula's figure (5% × C$2,660,250 = C$133,012.50) as separate fields, and the same for the total (C$2,793,262 in the annual report, C$2,793,262.50 by formula) | The oracle is the regulator's own published output in both parts. Part 2 also exercises s.147 scope, s.150 revenue classification, the payout tier (exactly 1% and just above), an s.129 exclusion and the §22/§23 pricing and posting consumers; each must change the result where it should. PO-REG-5's interswitching cases (§26.14) are part 2's eligibility arm | Part 1: M1 (BD-0144 on BD-0141's URCS 2024 Phase III interpreter, SRC-US-033; GATE-ECON-4 filed by BD-0146; r7, CO6-I6-7). Part 2: M2 (BD-0206 after BD-0203; GATE-REG-2 filed by BD-0208), when §22.8.1's Canadian inputs exist (r6, review D item 9: r5's "M1" preceded its producer) |

### 22.13 Assumptions

| ID | Assumption | What breaks if false | Measured by |
|---|---|---|---|
| A-ECON-1 (was B5 A-001) | CRN makes C3 affordable: ρ_CRN ≥ 0.7, because draws are keyed by stable entity and dispatch is deterministic given state | C3 by paired runs becomes noise or unaffordable; KILL-ECON-2 | GATE-ECON-2 |
| A-ECON-2 (was B5 A-004) | The M/M/1-shaped delay curve stands in for single-track meet delay | GB-ECON-1 magnitudes; only the sign argument survives | T-ECON-1 (was B5 T-001) |
| A-ECON-3 (was B5 A-005) | Delay cost ≈ $1,500 per train-hour (crew $300, three locomotives $450, 100 cars $200, service retention $550; illustrative). Because the rate is composite, a C3 run that uses it declares these four components as displaced and does not price them again from their own clocks (§22.4.2 step 3) | Every C3 money figure scales with it; double counting if a component is priced twice | Sensitivity on each card; Test Track truth; PO-ECON-3's duplicated-component mutant |
| A-ECON-4 (was B5 A-007) | Damped service ↔ demand iteration converges within 10 iterations for most capital cases, and the fixed point found is the only supported one near the decision | Cards show `Oscillating`, `MultipleFixedPoints` or `Unresolved`; a point ranking that relied on one selected equilibrium can reverse | Equilibrium status census across T-ECON-2 worlds, from registered low, high and decision-relevant starts, reporting the residual and the resolution rate at matched budget |
| A-ECON-5 (was B5 A-008) | Shipper TLC parameters are private facts; in public mode they are elicited priors, Estimated at best | Demand-induced value terms become unidentifiable | GATE-ECON-7 |
| A-ECON-6 (new) | Delay responses are convex in load inside an admitted support (a property of the simulator's response, not of the fitted surface, which is convex by construction) | The bounded approximation's interval is invalid | Held-out multi-resource and nonconvex regime changes against the admitted envelope (GATE-ECON-8) |
| A-ECON-7 (new) | A zone-level FAF share fit transfers to lane-level baseline demand | Baseline demand on thin lanes is wrong | Held-out PUWS lane distributions |

### 22.14 Galaxy-brain cards (illustrative values)

GB-ECON-1 is §22.5.

**GB-ECON-2 · Where rail stops winning, and what reliability is worth (was B5 GB-1).**
- **Equation.** d* = [C_dray+lift + V·r·Δt/365 + V·r·z·(σ_rail − σ_truck)/365 + (P_late,rail − P_late,truck)·L] / (P_truck − P_rail).
- **Substituted.** Dray plus terminal $1,400 (DR:118 via B5); V = $80k, r = 12%/yr, Δt = 2.5 d → $65.8; z = 1.65, σ 1.2 d vs 0.3 d → $39.1; P_late 4% vs 1%, L = $8k → $240. Premium $1,744.8; P_truck − P_rail = $1.40/mi; **d\* = 1,246 mi**. Halving the rail transit-time *standard deviation* (σ_rail 1.2 → 0.6 d) and the rail late probability (4% → 2%) gives 1,113 mi. Halving the rail *variance* instead (σ_rail = 1.2/√2 ≈ 0.849 d) with the same late-probability change gives 1,121 mi. Cutting terminal and dray by $200 gives 1,103 mi.
- **JIT freight** (L = $50k): d* moves from 2,146 to 1,413 mi, and that reliability gain (standard deviation and late probability halved) is worth **$1,026 per load**. With variance halved instead, d* moves to 1,421 mi and the gain is $1,015 per load.
- **Arithmetic (r7, DR P-10; recomputed).** The r6 text said "halving rail variance" while substituting σ_rail = 0.6 d, which halves the standard deviation and quarters the variance. Base 1,246.2935 / 2,146.2935 mi; standard deviation halved, 1,113.4090 / 1,413.4090 mi and $1,026.0384 per JIT load; variance halved, 1,121.1129 / 1,421.1129 mi and $1,015.2529. The App. E fixture stores `sigma_rail_days` and `var_rail_days2` under explicit names, checks that var = σ², and renders these figures from them. A mutant that halves σ under a "variance" label must fail (D10b App. E.11's GB-ECON-2 fixture, CO7-I6-4 (c); was "I6 hand-off, CO7-I4-3").
- **Intuition.** For ordinary freight the market boundary is set by terminal and dray cost. For JIT freight it is set by tail reliability, which shippers value above the railroad's cost of producing it (E065). The rate is the least informative input.
- **Flip.** Autonomous trucking at $1.60/mi moves d* to 2,326 mi (DR:282 via B5), which turns intermodal-terminal capital into a stranded-asset question on the `modal` scenario path (§24.5).

**GB-ECON-3 · When the fleet binds, rank by contribution per car-day (was B5 GB-4).**
- Fleet 500 cars. P: $1,200 per load, 12-day cycle, $100/car-day, demand 400 cars. Q: $800, 5 days, $160/car-day, demand 300 cars.
- Ranking per load (P first): 400 P + 100 Q = $14.60M + $5.84M = **$20.44M/yr**. Ranking per car-day (Q first): 300 Q + 200 P = $17.52M + $7.30M = **$24.82M/yr**, +21% on the same fleet.
- **Intuition.** DR:188's car-cycle economics as a pricing rule. A car-day counts every day the car cannot earn, wherever it sits, so moving cars off terminal limits does not shorten it (DR:154).
- **Flip.** Spare fleet (≥ 700 cars) makes ranking harmless. If Q cycles through a congested terminal whose C3 externality exceeds $60 per car-day, use duals on two constraints.

**GB-ECON-4 · Two elasticities, one perfect fit (C-B5-02).**
- **Set-up.** Two modes, equal baseline cost, logit share s = 1/(1 + e^(β·Δp)). Both β = 0.01/$ and β = 0.10/$ give s = 50% at Δp = 0, so both pass any share-error gate.
- **Substituted.** A $20 rail premium gives s = 1/(1 + e^0.2) = **45.0%** under β = 0.01 and s = 1/(1 + e^2) = **11.9%** under β = 0.10.
- **Consequence.** A pricing card that would raise rates by $20 sees a 5-point loss under one model and a 38-point loss under the other. It cannot report a revenue-maximizing price; it reports the range and the price at which the ranking flips (PO-ECON-9).
- **Falsifier of the design choice.** If the coefficient profile of §22.12 shows no pricing-rank reversal across all models passing GATE-ECON-3 on Test Track worlds whose truth spans the range, ranges are needlessly conservative and point estimates may be admitted per decision class.

**GB-ECON-5 · Sell reliability as a product (watch; was AN-005).**
- **Idea.** GB-ECON-2 says a JIT shipper values halving the rail transit-time standard deviation and late probability at about $1,026 per load ($1,015 if the variance is halved instead). North American carload pricing rarely sells explicit reliability tiers [DK/U]. Make service-level contracts (`Contract.service_terms`) an action and let agents price them under sealed truth. Charge their cost at C3 once: the slack capacity that holds the promise plus the expected penalty payouts. Add a declared portfolio risk treatment for correlated payouts, either a tail constraint, a stated mean-excess premium λ(CVaR − E[L]) or a capital cost, marginal to the whole book (§22.8.2 `RiskTreatment`; r7, DR P-06).
  - *Was:* "C3 … plus the CVaR of correlated penalty payouts". CVaR is a tail mean, not an increment over the mean. A certain USD 100 penalty already in C3 has a CVaR of 100 at every level, so C3 + CVaR charged 200 for a cost with no uncertainty.
  - *Program:* §22.8.2 turns the idea into the A-04 program (M5).
- **Falsifier.** On sealed worlds with correlated disruptions, no service tier is profitable after its declared risk treatment (KILL-ECON-4). That supports B5's candidate explanation (carriers cannot credibly commit on a stochastic network). If tiers are very profitable, either the model is missing a cost or the industry is leaving money on the table; either finding is worth a card.
- **Status.** HYPOTHESIS; OPEN-ECON-6.

### 22.15 Guards, proof obligations, gates and kills

| Guard (first match wins) | Condition | Action |
|---|---|---|
| G-ECON-1 (was B5 G-MONEY-1) | C2 ranks a decision without a §22.4.1 admission (separability witness or scoped C3 audit), or a decision touching ρ_window > 0.7 uses a level below C3 with no admitted DR-5 bounded approximation | Escalate to C3, or return a typed unresolved decision; never rank on the unadmitted level. PO-ECON-3's low-load missed-connection and discrete-crew-start mutants must be rejected through this same card path |
| G-ECON-2 (was B5 G-MONEY-2) | An R-level or `ReportingOnly` amount enters a decision sum | Compile error; refuse at deserialization |
| G-ECON-3 (was B5 G-MONEY-3) | A ratio mixes valuation bases, or nominal and real | Refuse |
| G-ECON-4 (was B5 G-MONEY-4) | Meta-model queried outside its trust region, or without an admitted error envelope for the query support | Fall back to paired runs, else return a typed unresolved result and refuse |
| G-ECON-5 (was B5 G-MONEY-5) | Scoped EP 661 applicability holds and the proposal uses a base-rate percentage, duplicates the fuel component on the same traffic, or lacks an evidenced fuel-related movement basis (§26.5; r5, review D item 7) | Refuse the applicable defect with its cited predicate. Unresolved applicability or movement basis yields the missing premise. Exercise the existing two refusals and the fuel-excluded escalator control, plus an evidenced mileage basis that passes and a per-unit program with no fuel-related movement derivation that is refused; the refused program can still yield a published-tariff workpaper under §22.10 |
| G-ECON-6 (was B5 G-MONEY-6) | Pricing model trained only on historical negotiated prices, or reading another firm's channel | Refuse training or evaluation |
| G-ECON-7 (new, C-B5-02) | A point elasticity without an anchor used on a card | Refuse; show the range |
| G-ECON-8 (new, DR-5) | A bounded approximation whose decision interval straddles the decision | Escalate to paired runs; never report the approximate decision |
| G-ECON-10 (new) | A charge computed without a resolved `ChargeAuthorityReceipt` (§22.8) | Refuse; return the missing premises and competing instruments |
| G-ECON-9 (new, B8 §4.3) | A computed or decision-qualified claim in a public-product output lacks one of its own required receipts (§22.10) | Withhold that claim, watermarked `unqualified`. Independently admitted records and evidence packs stay releasable at their declared scope (CF-05; MF-10). Fixtures: a valid Mexican instrument pack with a failed US URCS reproduction, a blocked R/VC field, a prospect pack with no qualified service lift, and a bundle that fills a missing result from an unrelated green gate, which must fail |
| G-ECON-11 (new r7, DR A-04 and P-06) | A reliability product or service tier is offered or priced without a passing §16 capacity witness for its reservation, or carries a risk charge that is not a declared `RiskTreatment` (CVaR stacked on C3's expected payouts, a CVaR under `SupportOnly` weighting, or standalone CVaRs summed as a book charge) | Refuse the offer or the price; return the failing witness or the undeclared charge (§22.8.2) |

B5's G-MONEY-7 (stale regime citation) is G-REG-1 in §26.

| PO | Statement | Verification |
|---|---|---|
| PO-ECON-1 (was B5 PO-MONEY-1) | Σ leg divisions = through revenue; separate segment bills keep their own payers and charges; each shipment is counted once in traffic aggregates (round 3, review D item 2) | Property tests: split and merge legs. Hand over two cars in one billed segment through separate attempts, replay one attempt, then accept an evidenced replacement billing path. Each report must conserve the eligible quantity and show one live freight liability per billable occurrence, with corrections linked to any earlier original. Plant a per-custody division, and concurrent active original bills under both paths; both mutants must fail. Run both billing paths in the one-partner fixture (BD-0142–0145). The fixture also keeps the border hold, one challenged charge component and the later corrected payment that §22.9 lists (r5, fresh-eyes §3 #15; BD-0145's acceptance carries them) |
| PO-ECON-2 (was B5 PO-MONEY-2) | Card rankings invariant to capex↔opex and lease↔own relabeling with equal cash timing | Metamorphic test (T-ECON-8, was B5 T-008) with a planted depreciation-read mutation |
| PO-ECON-3 (was B5 PO-MONEY-3) | On the declared low-load separable control, C3 and C2 are equivalent within a predeclared economic margin; low utilization alone (all ρ_window < 0.3) grants no equivalence | Exact control plus a low-load counterexample with a missed connection or a discrete crew start. Inject a duplicated delay component, and a zero-margin case under repeated looks; both must fail |
| PO-ECON-4 (was B5 PO-MONEY-4) | The URCS engine reproduces the STB 2024 Phase III output within $1 or 0.1% per test movement | Known answer (T-ECON-13, was B5 T-013) |
| PO-ECON-5 (was B5 PO-MONEY-7) | No float on authority money paths; FX only through a named law | Lint plus type check |
| PO-ECON-6 (was B5 PO-VAL-1) | The paired estimator is unbiased on the analytic corridor (A-ECON-2) | Known answer; χ² over seeds |
| PO-ECON-7 (new, DR-5) | A bounded approximation is admitted only when its whole band preserves the decision; on the knee fixture, every admitted decision equals the paired decision | Exact small cases; planted non-convex window refused |
| PO-ECON-8 (new, C-B5-04) | Neither C3 nor C2 reads an R-level field: changing the hypothetical URCS VC in GB-ECON-1 leaves C3, C2 and both contributions and decision outputs unchanged (C2 extension per D1 NS-10 and ANTI-05; round-1 I1 handoff A6) | Metamorphic test, one mutation per rung |
| PO-ECON-9 (new, C-B5-02) | A card shows endpoint diagnostics for every range and reports a robust choice only over a bounded joint response and equilibrium set; otherwise it reports a witness or an unresolved interval | GB-ECON-4; an equal-sign-endpoint fixture with an interior reversal; two admissible fixed points with opposite rankings; a hidden basin that reverses the result although every registered start converges (a start census alone must not admit it); and multiple bounded equilibria that all preserve the same choice (a robust choice must be admitted) |
| PO-ECON-10 | **Tombstoned → PO-GYM-15** (§27; ID-25). Was B5 PO-GYM-1, Tariff channels. Tariff's commercial-channel perturbation (T-ECON-12a, was B5 T-012a) is one of PO-GYM-15's verifications | — |
| PO-ECON-11 (new) | Every billed demurrage day has its governing rule, payer, applicable notices, event interval, calendar and exact charge derivation; invoice total = Σ justified lines exactly | Known answers and mutations: late notice, constructive placement without evidenced notification where required, changed payer, a disputed event correction, overlapping tariff versions and a stale index vintage. r7 (DR P-11): the §22.8.1 clock-law fixtures add spring-forward and fall-back placements just below, exactly at and just above the 48 h free-time boundary and the next charge-day boundary, and UTC and explicit-offset forms of the same instants must give the same charge. The `civil-label-subtraction` mutant must fail |
| PO-ECON-12 (new, I-10) | Custody intervals do not overlap and gaps are explicit; each foreign car-hour has exactly one custodian. Contractually eligible charges match reciprocal accruals on the same transaction basis; opening balances, offsets, cash and adjustments roll forward to closing balances | Two carriers, a duplicated handoff, a border delay, a disputed interval, netting across month-end, and a cross-currency payment with explicit FX: a CAD-denominated statement under the agreement's `SettlementTerms.currency`, recorded by a USD book through its pinned `FxReceipt` (§22.9 statement currency; r5). The truth fold proves it at M1; FA certification of the pair is M3 (§23.6) |
| PO-ECON-13 (new, CF-08) | A congested maintenance program is ranked only with a joint paired-replay receipt: a `WindowValuation` for its `MowScheduleRef` on the card's scenario set (§22.4.5) | Refusal test at the one implementing site: a duals-only ranking, and a valuation replayed on a different scenario digest, are refused. G-CAP-7 and D6 §18.6 cite this test (r4) |
| PO-ECON-14 (new r7, DR P-06) | Expected service payouts enter C3 exactly once. Any risk treatment is declared outside C3 with its tail level, weighting basis, horizon and portfolio rule, and the C3 payout trace agrees with the risk calculation | Counterexample: a certain USD 100 penalty. C3 is 100, and the mutant `c3-plus-cvar` charges 200 and must fail. Green control: a mean-excess premium λ(CVaR − E[L]) is 0 for it. Portfolio known answers (§22.8.2, computed): two USD 1,000 penalties each with probability 0.1 have E[L] = 200, and CVaR₀.₉ is 1,000 if mutually exclusive, 1,100 if independent and 2,000 if perfectly correlated. A `SupportOnly` set cannot acquire a CVaR by equal row weighting. M1 (§6 "First" item 11 of the review; BD-0339) |
| PO-ECON-15 (new r7, DR P-03) | An `ExposureBoundReceipt` comes only from the §22.4.6 exposure meter, on the frozen payload and current portfolio head. Its `kind` matches its basis, and a payload floor is never accepted as the receipt | The §22.4.6 fixtures: the zero-floor reference-price quote (USD 100,000 modelled exposure against a USD 25,000 cap), two quotes with joint exposure above the sum of isolated estimates, verified netting as the green control, and a stale portfolio head. The `floor-as-receipt` mutant must fail. M1 fixture (BD-0342; BD-0258 reruns it); the meter is required before R4 standing release |

| Gate | Threshold (TARGET) | When |
|---|---|---|
| GATE-ECON-1 (was B5 GATE-COST-01) | On Test Track worlds, C3 recovers planted externalities with median relative error ≤ 15% and decision-flip recall ≥ 0.9; false decisions, unresolved cases and core-seconds are recorded on the same registered tasks. **Pass:** C3 admitted to pricing. **Fail:** C3 is not admitted to pricing, and G-ECON-1 returns a typed unresolved decision wherever C3 is required (r4, CO3-12; the register's held pointer "See KILL-ECON-1" is not adopted, because that kill fires on T-ECON-2's flip rate, not on C3 accuracy) | M1–M2 |
| GATE-ECON-2 (was B5 GATE-CRN-01) | ρ_CRN ≥ 0.7 on annual system cost (diagnostic), plus ρ and the probability of resolving the predeclared decision margin on the paired decision difference per registered task class, with core-seconds at matched budget | M1 |
| GATE-ECON-3 (was B5 GATE-DEMAND-01, amended) | FAF rail-share MAE ≤ 8 pp on the held-out region admits *baseline* demand only; else demand-induced terms are labeled uncalibrated and shown as ranges. It never admits an elasticity | M1 |
| GATE-ECON-4 (was B5 GATE-T13, US part) | URCS known-answer reproductions pass before a public URCS reproduction, R/VC field or conclusion that uses one (§22.10 dependency rule; round 0 read "before any public tariff or regulatory output") | M1 |
| GATE-ECON-5 (new; two dispositions on one receipt since r5, review D item 11) | Tariff intelligence. **Engine disposition:** ≥ 30 registered published-tariff examples reproduced to the cent across more than one carrier, with the correct typed refusal on registered ambiguous cases (competing instruments, missing notice evidence, private terms); the receipt reports the exercised and admitted instrument families. **User-class disposition:** the decision record shows at least one changed registered quote, routing or dispute decision per piloted user class, with the evaluated denominator; a missing panel or class is recorded as pending. A workpaper needs only its applicable engine disposition. Product qualification for the M3 review needs both, with the user claim scoped to the passing classes. Fixture: an engine pass with zero observed user changes still publishes the workpaper and leaves user benefit unqualified (BD-0208 files both fields) | M2 |
| GATE-ECON-6 (new) | Industrial prospecting: after GATE-ECON-10, compare on ≥ 50 registered prospects and pass predeclared beneficial-decision, false-match and coverage thresholds against the fixed-budget baseline. Report all eligible, reviewed, verified and unresolved denominators | M2 |
| GATE-ECON-7 (new) | An elasticity range is narrowed only by an anchor with an identifying design, plus recovery of planted coefficients on sealed worlds. **Fail:** the literature range is kept | Per decision class; the first disposition (which ranges stay literature ranges) is an M1 exit gate filed by BD-0146 (§43.6) |
| GATE-ECON-8 (new, DR-5) | Knee comparison of §22.12 passes, measured on paired runs near the capacity knee: zero decision errors among admitted approximations on exact small cases, with false decisions, valid admissions, unresolved cases and core-seconds reported; a narrow interval with poor coverage fails. **Pass:** approximations are admitted on their certified support, and C3 stays the reference near the knee. **Fail:** no approximation is admitted there, G-ECON-8 escalates to paired runs, and the result is recorded as BET-4 evidence | M2 |
| GATE-ECON-9 (new) | Synthetic billing audit: recall ≥ 0.9 and precision ≥ 0.9 on planted leakage over ≥ 20 worlds. The task is D8 §28.9's TASK-BILLING-AUDIT row at `commercial.bill_audit/1`, compiled by BD-0205. Its counts are pooled over the worlds: recall = matched plants / planted leaks, and precision = matched flags / all flags. A flag matches a plant when its `ChargeComponentRef` is the plant's and its reason is the plant's class, and each plant matches at most one flag, so a duplicate flag or one on an unplanted component is unmatched. The scored subject is the frozen Commercial-desk auditor agent, against the default that flags nothing (r6b, R6 fresh-eyes #7; CO6-I5-10 (a)). **Pass:** the billing-audit task is admitted. **Fail:** the task stays a fixture | M1–M2 |
| GATE-ECON-10 (MF-10; minted in D10a App. B and registered in §40) | Time-cut facility-service label audit: freeze pre-cut features and identities, independently verify later transitions, and require the pre-registered minimum number of verified transitions before any lift claim | Before claiming lift (M2) |
| GATE-ECON-11 (new r7, DR A-04) | Capacity-backed reliability products (§22.8.2). On sealed two-shipper worlds that share a bottleneck, compare a rigid guarantee, a delivery window, a capacity reservation and contingent priority on one scenario set. The PO-ECON-14 portfolio known answers must hold. The capacity-witness, standalone-CVaR and stacked-CVaR mutants are refused. Every offered product carries its capacity witness and declared `RiskTreatment`. **Pass:** reliability tiers enter contract cards as labelled alternatives. **Fail:** tiers stay a research view | M5 (BD-0385 to BD-0387; WP-67) |

| Kill | Trigger | Consequence |
|---|---|---|
| KILL-ECON-1 (was B5 KILL-COST-1; the Q-001 falsifier) | In a registered pricing class, C3's decision gain over C2 and over the admitted bounded approximation stays within the frozen material regret tolerance, measured against independent known answers and the sealed paired reference across the utilization strata (D1 BET-4). T-ECON-2's (was B5 T-002) value-weighted flip rate below 2% at adequate precision is reported beside it as a diagnostic; a low flip rate alone is not the trigger. (r7, DR §9 item 3: was "T-ECON-2 supports a value-weighted flip rate < 2% … at adequate precision", which disagreed with BET-4's verdict rule) | Retire routine C3 calls for that class within qualified C2 or bounded-approximation support. URCS stays a side view and is never added into the decision (G-ECON-2); C3 stays the reference and the escalation path. Keep C3 for capital where §25's interaction tests show interactions |
| KILL-ECON-2 (was B5 KILL-CRN-1) | ρ_CRN < 0.3 and cluster evaluation exceeds 24 core-hours for k = 10 (retained diagnostic); the decision-resolution rate at budget is reported separately | Capital cards use labeled screens on queueing or flow meta-models where the reference is unaffordable. Pricing may use a surface fitted from unpaired runs only with the same decision-preserving admission proof. G-ECON-1 and the CF-08 paired-maintenance requirement still apply |
| KILL-ECON-3 (new; D1 BET-8's falsifier, with the same consequence, judged at GATE-PROGRAM-M3) | GATE-ECON-5's product qualification (both dispositions, r5) or GATE-ECON-6 fails at M3 | Suspend the affected qualification. An engine-disposition failure suspends workpapers only for the affected instrument family. Admitted public evidence packs and reproducible workpapers stay available at their declared scope (MF-10); incremental development moves to the synthetic billing-audit task and the M3 interchange work |
| KILL-ECON-4 (new r7, DR A-04; GB-ECON-5's falsifier) | On sealed worlds with correlated disruptions, no reliability product form is profitable after its declared `RiskTreatment`, over the registered shipper response ranges (GATE-ECON-11; filed by BD-0387) | Tiers stay a research view and OPEN-ECON-6 closes negative. The finding supports B5's candidate explanation that carriers cannot credibly commit on a stochastic network |

### 22.16 OPEN items

| ID | Item | Owner | Decision rule | Default |
|---|---|---|---|---|
| OPEN-ECON-1 (was B5 OPEN-1) | URCS Phase III workbook mechanics, and whether test movements can be costed reproducibly | Tariff | Cost five PUWS-like movements from the URCS 2024 workbook (R5:33) | URCS engine is a reproduction target, not yet a claim |
| OPEN-ECON-2 (new, C-B5-02) | Which anchor can narrow price and reliability elasticities | Tariff + Yard Check (§21) | First anchor with an identifying design that passes GATE-ECON-7 | Ranges only |
| OPEN-ECON-3 (new) | Rule 11 applicability, valid segments, and dispute and cancellation semantics (the billing-segment pattern itself is now FACT from CN and Railinc public documentation, §22.9) | Tariff | Admit free carrier and Railinc documentation with a rights review; verify movement-specific terms independently | Use the documented billing-segment pattern with synthetic commercial terms |
| OPEN-ECON-4 (new) | Car-hire rate granularity and the governing industry rules beyond "time and mileage" (Railinc CHARM, FACT) | Tariff | A public primary source; AAR text is likely copyrighted (E025), so model the rules without redistributing text | Sealed synthetic rates |
| OPEN-ECON-5 (was B5 OPEN-10) | Kernel interfaces C3 needs: delay attribution by resource × window, year-boundary state, fidelity tiers usable by the oracle | §15 Train Sheet with Tariff | Interface frozen before M1 exit | Stable Philox keys are already fixed (spine §7.7) |
| OPEN-ECON-6 (was B5 AN-005) | Is reliability under-priced (GB-ECON-5)? | Tariff | Sealed-world result (GATE-ECON-11, KILL-ECON-4; §22.8.2) plus one partner observation | Watch item until the A-04 program runs at M5 (r7) |
| OPEN-ECON-7 (new) | License and redistribution terms of establishment data for prospecting | Waybill (§11) | License row admitted per source | Use NTAD layers only |
| OPEN-ECON-8 (was B5 §10) | Antitrust and §11904 exposure of real pricing agents | Owner + counsel | Counsel opinion before any real pricing effect above EC-0 | No real pricing effect |

## 23. Paymaster: accounting through franken_accounting, the truth ledger and the metric engine

Crates:
- `frr-ledger` (pure, no asupersync): the truth cash event stream, Paymaster's pricing of crew pay and fuel (§23.4.1; Tariff prices its instruments in `frr-econ` and `frr-interchange`), the pure statement projection (B5's `frr-acct-proj`; §23.4.2) and the metric engine (module `frr-ledger::metric`; §23.9).
- `frr-fa-bridge` (uses asupersync for subprocess orchestration; spine §8): the FA subprocess bridge, the posting contract, pending pairs, receipts and certification. Zero FA crates in the Cargo graph (E014).

Sources: B5 §9.8 and §9.11, R3, B7 C-B5-03 and CF-06, B8 §1.5 and §5, MOR_FOLD_IN MF-7 (C011, C070, C119), mining §21 Bullion (the bridge, automaton, evidence triple and acceptance-suite patterns are lifted from it). FA facts below were rechecked read-only at FA HEAD `b91345bc` (2026-11-27); R3 read `86f817fa` the same day. The round-1 integrator re-read the README status paragraph, the `post`/`PostBatch` verb row, `external_subledger.rs`, `units.toml`, `PartyKind` and the document-kind registry at HEAD `47a8b993` (2026-11-27, one commit later) and found them unchanged.

### 23.1 Doctrine

1. **FA is the sole book of record** for real entities and for any accounting claim the project publishes, including gym claims about accounting quantities (spine §7.14). `frr` never computes or displays an authoritative balance; it cites FA certificates (G-FA-2).
2. **FA is kept out of the training loop** (B8 §5; CF-06). Training uses the truth cash event stream and a pure statement projection. The reasons that hold today are structural: a training step must be a pure, replayable fold, each FA book has one writer, and embedding FA would import its pinned nightly toolchain (§23.5.1 "Why a subprocess"). Throughput (A-FA-1, was B5 A-002) points the same way, but its 0.5 s/post input is unmeasured, so that argument is HYPOTHESIS until T-ECON-9 measures it (MF-7).
3. **Sampled certification.** Sampled episodes are replayed into fresh FA books through the subprocess bridge, and the projection's trial balance must match FA's to the cent (PO-FA-1). Certified FA receipts are produced only in the accounting lane (CF-06).
4. **Never fork FA, never build a GL** (R3 §2; mining §21.3 KILL-1). The projection has a hard feature ceiling: no posting API, no book periods, no journal corrections, no persisted balances (G-FA-5). If it outgrows that, it is killed (KILL-FA-3).
5. **Lane, corridor and shipment economics never enter FA.** They stay in Tariff (§22). FA receives monthly summaries keyed by book, month, slot and account family (B5 §9.11 item 4).
6. **Judgment stays with humans.** FA "never picks an account, never applies a GAAP treatment" (R3 §1.1). Every accounting policy (units of property, depreciation-study rates, lease classification, in-transit revenue method) is a named, versioned policy object with an approver.
7. **Agents prepare, humans authorize: the owner default (OD-10, MF-14; stated once in D1 §0.4 item 2; r5, CO4-I6-5).** In real books, `frr` service principals post through Production or Preparer profiles with caveats; the Agent profile writes only drafts (R3 §1.13, FA-REF-013).

### 23.2 Brenner verdicts (final states)

| Item | Final state (anchor) | Consequence |
|---|---|---|
| H-008 FA in the training loop | **Refuted** (B5 §8; EV-012, A-002) | Training never posts to FA |
| H-009 projection plus sampled certification lane | **CP, amended** (B8 §1.5; C-B5-03) | Durable pending pairs, receipt-based reconciliation, reviewed compensation; both receipts required; per-jurisdiction gates (§23.6–§23.7) |
| FA posting and accounting truth | **Adopted** (CF-06) | One Paymaster bridge contract over detailed typed events; maintainer as a detail dimension where admissible; deterministic overflow partitioning (§23.4) |
| B3 KILL-FA-GYM ("internal double-entry truth ledger", B3:963) | **Superseded** by CF-06 | No double-entry ledger exists in training; the truth is a cash event stream plus a pure projection |
| FA in training (B8 §5) | **No** | `frr-ledger` is a pure projection; FA certifies sampled episodes and all real books |
| OR never an objective (B5 §9.8) | **CP** (B8 §1.5) | The metric engine computes and prices OR; it never feeds a reward (G-FA-8) |

### 23.3 FA facts that shape this design (FACT, checked at FA `b91345bc` unless noted)

| Fact (anchor) | Consequence |
|---|---|
| README status line: "Verified at 46e48c36102d (2026-11-23): RED" (`README.md:16`) | Treat FA as an evolving dependency: pin a rev, run our own acceptance suite (§23.5.5) |
| The pinned README reports that "the forensic procedure used one registered read at both 1,000 and 10,000 entries. The vertex scan still grew from 4,174 to 40,473 rows" (`README.md:16–24`; B7 C-B5-03). That is a forensic procedure-query scan count, not a posting cost. Posting throughput is unmeasured in that comparison, and V34 performance is UNPROVEN (R3 §1.14; MF-7, C011) | Per-post scaling is unknown, not "linear". Keep monthly summaries; directly benchmark the actual writer path separately for each certification jurisdiction (FD-FA-RAIL-2, GATE-FA-1..3, FA-RAIL-ACC-16) and use the scan evidence only to choose which book sizes to include |
| One writer per book (R3 §3.7) | One fresh book per (sampled episode, firm) in the certification lane |
| 13 registered units, no MXN; only `fa unit list`, no `fa unit add` (`registries/units.toml`; `registries/verbs.toml:134–137`). The unit, party-kind and document-kind lists are closed today (MF-7, C070) | Mexico stays in decision economics until FD-FA-RAIL-1 lands (KILL-FA-2) |
| `post` admits a `PostBatch` whose members "commit … atomically, in order, in one transaction", of one principal with distinct keys (`registries/verbs.toml`, `post` usage); the external-subledger path derives a separate batch identity from book, feed and batch key (`crates/fa-journal/src/external_subledger.rs:704`, `derive_batch_identity`) | A rebuilt Workpaper under a new feed key would defeat FA's consumption guard, so feed and batch identity are frozen in the posting manifest (§23.4.3). Whether `PostBatch` covers the exact external-subledger members we need is a GATE-FA-5 acceptance question, not an assumption |
| External-subledger detail: `MAX_EXTERNAL_DETAIL_ROWS = 128`, `MAX_EXTERNAL_SUMMARY_LEGS = 32`, `MAX_EXTERNAL_DETAIL_BYTES = 8192` (`crates/fa-journal/src/external_subledger.rs:38–40`) | The partitioner of §23.4.3 respects all three limits |
| Eight dimension kinds plus `legal_entity` and `party` (`crates/fa-model/src/ids.rs:444`) | USOA function × object is encoded in chart leaves; maintainer maps to `party` or a leaf (§23.4.3) |
| `PartyKind` has no `Carrier`; `InstrumentKind` has no `FixedAsset` (`crates/fa-model/src/rea.rs:49–58, 99–111`) | Interim `Counterparty` parties; FD-FA-RAIL-5 and -8 (MF-7) |
| 22 closed document kinds, including `Workpaper`, `Rate`, `Contract`, `Invoice`; no `Waybill`, `InterlineSettlement` or car-hire statement kind (`registries/evidence_policy.toml`) | Interim `Other` plus `Workpaper`; FD-FA-RAIL-8 (MF-7) |
| `RegulatoryForm { Ffiec031, Ffiec041, FrY9C }` (`crates/fa-statements/src/regulatory.rs:32–39`) | R-1 schedules go through custom `StatementDefinition`s; FD-FA-RAIL-11 |
| Canon nodes are `Literal \| Resource \| Input \| Slot \| Add \| Sub \| Scale` (`crates/fa-canon/src/ir.rs:60–85`) | Canon does account determination only; `frr` computes group depreciation, MRE and lease amounts (EV-029) |
| Consolidation across books with translation and CTA "is not available yet (fa-76hy)" (`README.md:2405`); no commit-time cross-book pairing (R3 §1.7) | Two-book settlement needs our own pending-pair state (§23.6); cross-book translation is an upstream ask (FD-FA-RAIL-9, MF-7) |
| Exit codes 0 and 2–8; exit 1 never emitted (`registries/exit_codes.toml`) | The bridge's slot automaton maps exits exactly (§23.5.3) |
| `fa scenario fork\|run\|diff --certify` with replayable certificates (`registries/verbs.toml:231–240`); `Book::create_memory` (`crates/fa/src/book.rs:740`) | Embedded books stay in conformance tooling only; the production seam is the subprocess (R3 §3.7) |
| `fa close start` accepts at most 16 tasks per CloseRun (`registries/verbs.toml:179`); R3 §3.4 lists about 20 railroad close tasks | Split the railroad close into two dependent CloseRuns, or ask upstream (OPEN-FA-5) |
| Chart templates `us-gaap-smb`, `ifrs-sme`, `us-bank-call-report` are "starting points, not GAAP, IFRS or regulatory advice" (`registries/verbs.toml:106`) | §23.10 projections start from them and say so |
| r7 (DR EX-03; code read-only at FA `f32c64a6`, the commit the R7 review inspected, local clone, 2026-11-28). `crates/fa-money-core` is "Stack-only signed rates, unit-tagged mantissas and exact rounding for no_std clients" (`Cargo.toml`, `publish = false`, optional `alloc` feature). It is `#![no_std]` and `#![forbid(unsafe_code)]` (`src/lib.rs:16–17`), with `Amount { unit: UnitId, mantissa: i128 }`, `UnitId(pub u32)` and a gcd-normalized `SignedRate { numerator: i128, denominator }` (`src/lib.rs:41–79`) | Paymaster does not adopt it directly. §23's `Money` arithmetic is D9 §32.3's `frr-core` `Money`, which I6 may back with this core through D9's adapter (EX-03 is I6's: D9 §32.3's money-core adapter binding and §34.2's `fa-money-core` row; was "D9 §32.2", CO7-I6-4 (d)). The adapter treats FA's `UnitId` as registry-local, so integer 1 in one registry is not evidence of the same currency or scale as unit 1 in another. It binds registry identity and scale wherever an amount crosses into or out of FA (§23.5 bridge and posting manifest, §23.4.3). FA's writer, runtime, graph store and authorization stay out of the kernel (CF-06). The posting boundary keeps its own FA unit check (FD-FA-RAIL-1, FA-RAIL-ACC-17) |

### 23.4 Data model: the truth cash stream, the projection and the bridge contract (CF-06)

#### 23.4.1 Detailed typed events in, one contract out

The kernel (§15), crews (§20), maintenance (§18) and Tariff (§22) emit **detailed typed facts and events**. None of them posts. One Paymaster-owned contract summarizes them (CF-06). This resolves four inconsistent posting descriptions: B2:653–655 (one summary per period), B5:679–689 (book, month, slot and account family with a 128-row cap), B6:702–706 (maintainer in the key) and B3:963 (an internal double-entry ledger).

**DESIGN · The input contract: quantity, then price, then cash.** No money enters the kernel (§15.18; §20.6: "§23 Paymaster prices them with the agreement's rates (CF-06). No money enters the kernel."), so a priced `TypedEvent` is never a kernel output (validation round 1 removed r1's contradiction, in which owners emitted `amount: Money` while the kernel carried none). The contract has three stages. Each stage is a pure fold with one owner:
1. **Usage and other quantity inputs (no money).**
   - **Kernel and crews.** The kernel and `frr-crew` emit integer `UsageEvent`s (schema owned by §15): `TrainMovement`, `CarCustody`, `CarHandling`, `CrewDuty`, the `Fuel { loco, train, ml, pad, site, during }` burn, the quantity-only refuelling transfer `Refuel { loco, pad, ml, at }` (round-3 review D item 3), `Placement`, `Release` and `CustodyTransfer` (D5 §15.18).
   - **Tariff.** Tariff adds `CommercialTrigger`s (§22.9). These are earning occurrences carrying a stable `ChargeId`, eligible quantities and evidence, but no money (round 3; fresh-eyes Flow A item 1).
   - **External fuel receipts.** External fuel receipts come from an admitted scenario or an authorized source record outside the kernel, so no kernel event carries a money field.
   - **Work and other priced sources (r4; review D item 1, I3 CO4-I3-1).** §18 emits committed work-attempt quantities, completion, retirement and realized casualty facts, quantity-only (D6 §18.6–18.7). They reach `price()` as committed usage facts through `PricingInput::Usage`, carrying D6's `WorkAttemptId` or `CompletedWorkId`, the job's `WorkScopeRef`, the asset and installation, `MowCategory` and `MaintainerRef`. They are D5 §15.18's `UsageEvent::WorkAttempt`, `WorkCompleted` and `Retirement` (delivered by I3, CO4-I4-1 (a)); `price_work` and `classify_work` take exactly those three variants, and any other variant is a typed `PricingGap` (r5). Paymaster prices and classifies the work against the pinned rates and policy, using approved claim or disposal amounts where applicable, and builds `MowCapex`, `MowOpex`, `Capital { InService | Retirement }` and `Casualty` itself (capital work lifecycle, below). §25 prepares capital, lease and financing flows from approved AFEs and contracts through the Paymaster output contract. (r3: "§18 emits capex, opex, retirement and realized casualty events as signed minor-unit amounts", which invited a second pricing of the same labor and materials and contradicted D6 §18.6.)
2. **Pricing (owned by the owner of the pricing instrument).**
   - **The function.** The episode entry is `frr-econ::pricing::price_episode(&EpisodePricingInput, &PricingContext) -> EpisodePricing`, and the single-input form is `price(input: PricingInput<'_>, ctx: &PricingContext) -> Result<Vec<TypedEvent>, PricingGap>`; both are pure. §22.8.1 types every per-family pricer and the routing and gap-aggregation rule (r5; fresh-eyes §1.2 item 4). The episode dispatcher composes the stateless routing with the stateful-in-input fuel fold below and the priced work and capital sources above. (r2 accepted only a `UsageEvent`, which left linehaul revenue without an input.)
   - **Owners.** The function is implemented per instrument family:
     - crew pay, fuel and realized work pricing in `frr-ledger`;
     - tariff, contract, quote, fuel-surcharge and demurrage charges in `frr-econ`;
     - car hire, divisions, haulage, trackage rights and switching in `frr-interchange` (§22 crates).

     The dispatcher that calls them is `frr-econ::pricing::price_episode` (§22.8.1).
   - **Replay.** `PricingContext` pins every `RateTableRef` the episode uses (owner, version, digest, evidence colour) and the scenario paths, so a replay reprices identically.
   - **Gaps.** A missing material rate row is a typed `PricingGap` scoped to the accounting claims that depend on it, which it blocks (review D item 3). It is never priced at zero. The table below is the complete map.
   - **Fuel.** Fuel uses the opening-stock, acquisition and inventory-issue fold below. Attribution stays quantity-first: each locomotive-keyed issue is priced on its own, and the priced lines are then grouped by their `train` attribution before a `TypedEvent::Fuel` leaves the crate.
3. **Cash (owned by Paymaster).**
   - **Legs (r4, review D item 2).** Paymaster derives `EconomicLegRef` from the charge, semantic line key, firm and economic side (`ChargeComponentRef`). Families without a charge use their stable source identity and the component within that source, such as `PayKind` on one duty interval, or the work key and its `WorkClass` for priced work. Pricing owners supply the priced facts; Paymaster emits recognition (fresh-eyes Flow A item 11).
   - **Amendments.** Apply each canonical component revision once. Identical content at a previously applied revision returns its receipt; conflicting content or a missing predecessor opens a conflict. A change of amount emits the signed difference against the existing leg. A change of payer, payee or billing path atomically retires the outstanding basis and opens the replacement on its own key. Historical cash is kept, and any refund, unapplied amount or evidence-backed reallocation is applied explicitly.
   - **Known answer.** USD 100 linehaul plus USD 12 FSC, USD 80 collected, then a USD 3 approved linehaul reduction leaves USD 29 open. Replaying that reduction leaves USD 29 open and preserves the USD 80 cash receipt. The two-carrier arm verifies reciprocal component allocations before the pending pair opens. (r3 deduplicated by charge alone, so a second line on the same side looked like a changed retry.)
   - **Open items.** An event that creates a receivable or payable opens its leg under `PaymentTerms`, which schedule its `CashMoved` and `CashApplied` events (payment timing table below). Internal recognitions carry `opens: None`: no open item, and they never receive cash (review D item 3). Examples are a fuel issue from stock or an in-service transfer. Direct treasury cash, internal inventory transfers and consumption are recorded under their own event semantics.
   - **Payment.** Only a realized payment emits `CashMoved`, and each application names the obligation it discharges. Whether and when a counterparty actually pays, including partial payment, delay and default, is a truth draw from its agent or the Test Track scenario. It is never a deterministic default.

| Usage event (§15) or priced source | Priced by, and the rate source | Priced `TypedEvent` | No applicable instrument |
|---|---|---|---|
| `CrewDuty { crew, interval }` | Paymaster. The §20 `Agreement` defines the pay quantities (duty hours, starts, distance units, time held away from the home terminal, deadhead). The Paymaster `PayRateTable` holds the rate per `PayKind` unit by craft and agreement version (sealed synthetic draws in the gym; partner data in reality) | `CrewPay { crew, kind, amount }`, one per `PayKind` with a nonzero quantity | None; every duty interval prices or raises a `PricingGap` |
| External fuel receipt (`SupplyReceipt`), quantity-only refuelling transfer (`UsageEvent::Refuel`), and the `Fuel { loco, train, ml, pad, site, during }` burn (round 3, review D item 3; `site` per CO-8) | Paymaster. Prices an external acquisition from the supply instrument: the pad's registered supply-contract price and terms, or an explicit synthetic fuel-price path (§24.5 `fuel`). Carries the lot basis through internal refuelling, and prices each burn at its locomotive as an issue of that stock. The priced issue lines are then grouped by `train` attribution (fuel stock and attribution, below) | `Fuel(FuelFlow::Acquired { … })` per receipt; `Fuel(FuelFlow::Issued { attribution, millilitres, pad, consumed, amount, lines })`, one per attribution, originating pad and book month: `Train(t)` when `train` is `Some(t)`, otherwise the `CostCentre` that the pinned `FuelCostCentreRule` assigns to the event's `site`. Internal transfers stay in the stock and audit fold | None. Missing acquisition, lot or attribution evidence gives a scoped `PricingGap`, and the physical litres remain available. An event with `train` = `None` whose `site` the pinned rule does not map to a cost centre raises a `PricingGap`; it is never put into a train or yard figure by default (CO-8) |
| `CarCustody { car, owner, custodian, from, to, loaded_mm, empty_mm }` | Tariff. Applies the car's equipment-compensation terms through §22.9 `InterchangeCharge::CarHire` (`EquipmentCompensationRef`; time and mileage components). The owner party is resolved from the car's registered owner in the scenario equipment registry, because `OwnerClass` on the usage event is a class, not an owner. The terms' billing units (hours, miles) and their rounding are applied once per billable occurrence, by a registered §32 `ConversionLawId` with its receipt, never per event (round 3; fresh-eyes Flow A item 10) | `CarHire { component, car, owner, liable, custody, held_ms, loaded_mm, empty_mm, billed, amount }` when the custodian is not the owner | Own car on own line: statistic only |
| `Placement` and `Release` | Tariff's billing fold reads them as evidence and emits the demurrage or storage `CommercialTrigger` (`BillableOccurrence::Accessorial`), priced in the `CommercialTrigger` row under its §22.8 authority and free time (r5, one routing, §22.8.1; r4 also priced them here directly, which left `Revenue` without a `ChargeId`) | Nothing directly; `Revenue { kind: Demurrage \| Storage }` through the trigger | Inside free time: statistic only. No authority or no evidenced tariff notice: a scoped `PricingGap` on the trigger and a billing-audit finding |
| `CustodyTransfer { car, from, to, at, interchange, lineage, attempt }` (r5: r4 omitted D5's `lineage` and `attempt`) | Tariff records custody and supplies it as evidence to the applicable earning trigger. The trigger, keyed by its stable `ChargeId`, applies the billing path (`CommercialTrigger` row below; round 3, review D item 2). Round 2 priced a `Division` on each custody event, which is per car | Nothing directly. Through the `CommercialTrigger` row, a joint through bill yields freight revenue plus the applicable `Interline { charge: Division, … }`, and separate segment bills yield `Revenue { kind: Linehaul, … }`, each with its own payer and scope | A custody event with no eligible commercial trigger changes custody only. Applicable car hire follows its own row |
| `TrainMovement { train, unit, railroad, mm, gross_kg }` | Tariff. Applies a §22.9 `TrackageRights` or `Haulage` agreement when the train is a tenant or a haulage customer | `Interline { charge: TrackageRights \| Haulage, … }` | Statistic only: train-km and gross tonne-km for R-1 statistics and the metric engine |
| `CarHandling { car, yard, kind }` | Tariff. A handling that a tariff item makes a shipper accessorial (switching, weighing) is evidence for the billing fold's `Accessorial` trigger (r5, one routing). A carrier-to-carrier §22.9 `Switching` charge is priced here by `frr-interchange` | `Revenue { kind: Accessorial }` through the trigger, or `Interline { charge: Switching, … }` | Statistic only |
| `CommercialTrigger` (§22.9; was "Waybill movement (§22)", which had no type). Tariff's billing fold emits it from the shipment, its frozen billing path and the committed usage evidence | Tariff. Applies the quote, contract or tariff rate, with its fuel-surcharge program and incentive terms, or the accessorial, demurrage or storage rule (r5, one routing), under the trigger's `ChargeAuthorityReceipt` | `Revenue { kind: Linehaul \| Fsc \| Incentive \| Accessorial \| Demurrage \| Storage }` with the charge's payer. A joint through bill also yields its `Interline { charge: Division, … }` lines | None. A movement without a pricing authority raises a `PricingGap` |
| §18 committed work-attempt quantities, completion, retirement and casualty facts (D6 §18.6–18.7; r3: "§18 (already priced)") | Paymaster applies the pinned rates and policy, or uses the approved claim or disposal amount, preserving maintainer and source identity, and classifies under `UnitsOfProperty` (`classify_work`, below). Price each realized attempt once, including one with zero completion. Match payroll and contractor evidence to the same economic occurrence under §22.4.2's one-basis rule | `MowCapex`, `MowOpex`, `Capital { InService }` on a capital completion, `Capital { Retirement }` keyed by the retired installation's vintage, `Casualty`, as applicable | A material missing basis yields a scoped `PricingGap`; the physical quantities and completion facts remain available |
| §25 approved AFE records (§25.3 `AfeRecord`), lease and financing terms (§25.7, §25.9) | AFE prepares the flows under Paymaster's output contract | `Capital { Cip }` only for capital spend with no §15 or §18 work fact (an acquisition such as rolling stock or land), `Capital { Grant }`, `Capital { Disposal }` for an approved sale, `Lease`, `Financing` | None. A `Capital { Cip }` whose AFE scope has a work fact is refused (one capex emitter, below) |
| §26 determinations and tax rows | Rule Book engines (MRE payout and scoped Mexican rail concession duty, §26.6) and registered scenario tax rows | `Statutory`; for concession duty use `RegulatoryFee` with the operative legal basis, payee, holder and title, the bimonthly obligation identity, and the applicable payment schedule (r5, review D item 8) | Missing material revenue, title or payment premises yield a scoped `PricingGap` (r4: "None") |

**DESIGN · Fuel stock and attribution: acquired by supply event, issued and priced by locomotive, summarized by train (round 3, review D item 3; the key was decided in round 2).**
- **Inputs.** The kernel emits `UsageEvent::Fuel { loco: EntityKey, train: Option<EntityKey>, ml, pad, site: FuelSite, during }` and `UsageEvent::Refuel { loco, pad, ml, at }` (§15.18). §15 owns quantities and the locomotive key. The locomotive is the key because it owns the fuel state (§15.9). The §15 owner has decided this key, so it is no longer a pending dependency.
- **Attribution.** `train` is the attribution: `Some(train)` charges train operations. `None` means non-train fuel (yard, light-engine or idle), which takes the pinned yard or terminal cost-centre rule, including its light-engine origin default, or returns a scoped `PricingGap`.
- **Site.** A committed usage record must carry the unit's site at its original event key. CO-8 is resolved (I3, round 3). Each burn carries `site: FuelSite { Yard(YardId) | Terminal(TerminalId) | OnLine(UnitId) }`, which is the kernel's own record of where the unit stood throughout `during`, and the kernel splits a burn at every site change (D5 §15.18). Paymaster reads the site from the event and never looks up a position.

Acquisition, consumption and payment are separate (r3; r2 priced every burn at the pad price with its own payment terms, which could create a supplier payable for fuel already held, move supplier cash dates with a policy's drawdown rate, and let a tank-filling policy hide an unburned purchase from affordability). Paymaster's `TypedEvent::Fuel` is produced in three pure steps:
1. **Acquire.**
   - **Opening stock.** Each firm and fuel location starts from committed opening stock.
   - **External receipt.** An external receipt (`SupplyReceipt`) names the supplier, site, native pricing terms and intact receipt identity. It creates a valued lot and a supplier payable, and it pins the supplier's payment schedule (`FuelFlow::Acquired`).
   - **Internal refuelling.** A transfer from a firm-owned pad to a locomotive carries the lot's quantity and basis without a second purchase.
2. **Issue and price per event.**
   - **Fold.** Process burns and transfers in committed event order (the canonical `EventKey` order, so a replay values identically). The synthetic default is FIFO by acquisition event key (`PolicyKind::FuelInventory`), with canonical ordering of fragments of the same lot. Each `UsageEvent::Fuel` is priced at its locomotive as an issue of that stock, giving one priced usage line with its per-lot contributions.
   - **Exact minor units (r4, review D item 10).** For a lot with original quantity Q and posted basis B, freeze a cumulative allocation rule R(k) = ρ(B·k/Q) for k in [0, Q], with R(0) = 0 and R(Q) = B. ρ is the rounding law pinned with the `FuelInventory` policy entry; the synthetic default is floor, which the partition control below assumes (round-to-nearest on the same lot gives 0, 1, 0, so the law is a declared parameter, not an implementation choice). A contiguous fragment [a, b) carries R(b) − R(a). Keep the original lot, interval and rounding law through internal transfers: a transfer cannot reset the allocation or spend the same fragment again. The allocator uses exact rational or checked integer arithmetic and returns a scoped gap on overflow or a missing basis. Why: rounding every issue independently passes the 100 L fixture, yet a one-cent lot of three equal units can then expense zero cents with the tank empty, and the event partition at a site change alters inventory expense, C3's stock-cost attribution and the certified statement for identical operations.
   - **Month boundary.** Assign issue quantities to their actual book months before grouping. For an interval that straddles a month end, use additive quantity evidence split at that boundary from §15.18 or an admitted source. An unresolved split keeps the episode total and a scoped month-allocation gap.
   - **Close quantity and value.** Opening plus receipts and transfers in, less issues, transfers out and evidenced losses, equals closing, independently for quantity and value. Adjacent fragments telescope to the original value even when the event boundary changes; each fragment is attributed once to its evidenced recipient, train or cost centre.
   - **Verification.** Check fragment membership, checked sums and replay before a monthly issue is eligible for the FA workpaper.
3. **Group by attribution.**
   - **One event per group.** A fold over the priced issue lines emits one `FuelFlow::Issued` per (attribution, originating pad, book month). It sums the millilitres and the line amounts.
   - **Audit trail.** `lines` is the MMR root of the locomotive-keyed lines it sums, so an auditor can descend from a train's fuel to each unit that burned it (§23.4.3 aggregation). The native amounts and per-unit physical statistics are kept.
   - **Exact sums.** Pricing comes before grouping, so a group amount is exactly the sum of its line amounts, and no averaged price is ever applied to a group.
   - **Month ends.** A train that crosses a month end yields one event per month, which keeps the Accrual slot per period.
   - **Order independence.** The grouping fold is a pure function of the priced line *set*, so the order in which lines arrive cannot change a group.

**DESIGN · Fuel valuation (review D item 3).**
- **Affordability.** Paymaster sends actual acquisition payments and unpaid uses to §25.7.
- **Handover.** Paymaster sends opening and closing usable stock and outstanding supplier obligations to the §28.4 handover. Cash from a future replenishment, disposal or fulfilment that the continuation already represents is counted once.
- **C3.** Consumption serves operating attribution and C3, while acquisition and payment supply the affordability path. Tariff can use a separately labelled marginal replenishment basis for C3 under §22.4.2's rule of one economic component and one pricing basis per consequence. The proposed lot rule is a simulation policy, and US regulatory mappings remain under the existing account and policy review (OPEN-FA-6).

**DESIGN · Fuel fixture (review D item 3; arithmetic checked).**
- **Case.** Buy 100 L at CAD 2/L in month A, on terms payable in month B. Burn 40 L in A and 10 L in B.
- **Expected totals.** Under the synthetic inventory policy the expenses are CAD 80 in A and CAD 20 in B. Payment is CAD 200, once, in B. The closing stock after B is 50 L, valued at CAD 100 (200 = 80 + 20 + 100).
- **Invariance.** An internal refuel and a retry keep those totals; a genuine second purchase changes them.
- **Partition control (PO-FA-1; r4, review D item 10).** A synthetic three-unit lot costing one cent under the floor cumulative rule allocates 0, 0 and 1 cent in unit order. Compare one burn, three burns, and a transfer of the last two units followed by burns across month end with known quantities. Full depletion expenses one cent and leaves zero stock and value in every arm; the month with the last unit gets the cent. Independent per-event rounding, re-rounding a transferred fragment, or posting the expense twice on retry must fail (BD-0148 and BD-0210).
- **Scope.** The first Shortline-1 fuel case needs one opening lot and one external replenishment per supply point. Later profiles can supply several sources and approved inventory policies through the same fold.

How `train` maps to an attribution:
- **`train` = `Some(t)`.** The attribution is `FuelAttribution::Train(t)`: road fuel of train t, recognized in the train-operations function (posting-family map).
- **`train` = `None` (yard, light-engine or idle fuel).** The attribution is `FuelAttribution::CostCentre(c)`, recognized in the yard-operations function. The pinned `FuelCostCentreRule` in `PricingContext` maps the event's `site` to its registered cost centre (`registries/cost_centres.toml`):
  - **`FuelSite::Yard(y)` and `FuelSite::Terminal(t)`.** The yard's or terminal's registered cost centre.
  - **`FuelSite::OnLine(u)` (for example a light engine between terminals).** The cost centre the rule registers for authority unit `u`. Round 2's default, "its origin terminal", needed the movement origin, which the event does not carry. The rule therefore registers that default per unit, for instance the home terminal of the unit's territory, so it can be read from `site` without a lookup.
  - **Gap.** Only a `site` that the pinned rule does not map to a cost centre raises a `PricingGap`. Such an event is never put into a train or yard figure by default.
  - (CO-8, closed r3 by I3 with the `site: FuelSite` field, D5 §15.18; the position-lookup alternative is retired, and the gap rule never depended on that choice.)

The locomotive is the usage key. The train, or the cost centre, is the summary key. A `None` train means non-train fuel, never a missing train. Litres by locomotive and pad stay a statistic read from the usage stream (posting-family map). (Was: r1 keyed `TypedEvent::Fuel` by train alone; r2 keyed it by locomotive and back-filled a per-train figure from consist intervals when `train` was absent.)

```rust
// r4 (CO3-12 (7)): the scoped gap every pricer returns; never a zero price.
pub struct PricingGap { pub input: Blake3 /* canonical digest of the PricingInput or fold step */, pub kind: GapKind,
                        pub missing: Vec<PremiseRef>,
                        pub competing: Vec<Blake3> /* r5: digests of the competing PricingAuthority values G-ECON-10 surfaces; the
                                                      ledger cannot import frr-econ, so ChargeOutcome::MissingPremise carries the values */,
                        pub blocks: Vec<StatementLine> /* the scoped claims it blocks */ }
pub enum GapKind { RateRow, Authority, Lot, Attribution, MonthSplit, Basis, Vintage, Overflow }
// r5 (fresh-eyes §1.2 items 4 and 7): the pinned context every pricer takes; a replay with the same digest reprices identically.
pub struct PricingContext { pub rates: Vec<RateTablePin>, pub authorities: Vec<(ChargeAuthorityReceiptRef, Blake3)>,
                            pub policy: PolicySet /* §23.4.2 */, pub fuel_rule: FuelCostCentreRule,
                            pub scenario_paths: Blake3 /* the §24.5 paths the episode reads, fuel among them */, pub digest: Blake3 }
pub struct RateTablePin { pub table: RateTableRef, pub owner: PricingFamily, pub version: u32, pub digest: Blake3,
                          pub colour: EvidenceColour }
pub enum PricingFamily { Econ, Interchange, Ledger }   // which crate's pricer reads the table (§22.8.1 routing)
pub struct PayRateTable { pub craft: String, pub agreement: (AgreementRuleRef, u32), pub rates: Vec<(PayKind, Money)> }
pub struct FuelCostCentreRule { pub version: u32, pub sites: Vec<(FuelSite /* D5 §15.18 */, CostCentreRef)>,
                                pub online_default: Vec<(UnitId /* D5 */, CostCentreRef)> }   // §23.4.1 attribution rule
// frr-ledger contract used by Tariff, interchange and Paymaster (r4, review D item 2).
// `line` is the canonical semantic line key under `charge_id`, independent of line order.
pub struct ChargeComponentRef { pub charge_id: ChargeId, pub line: Blake3, pub revision: u16 }
pub enum TypedEvent {                       // emitted by pricing owners; Paymaster maps each to a family (§23.4.3) or a statistic
    Revenue { component: ChargeComponentRef /* r3: charge_id */, shipment: ShipmentId, payer: PartyId /* segment bills keep their own payers */,
              kind: RevenueKind, amount: Money, earned: Bounds<Tick> /* in-transit share is computed from this; r4: TickRange */ },
    CarHire { component: ChargeComponentRef, car: EntityKey /* the kernel's car key (r2: `CarId`) */, owner: PartyId, liable: RailroadId,
              custody: CustodyIntervalRef, held_ms: u64, loaded_mm: u64, empty_mm: u64 /* exact, from UsageEvent::CarCustody */,
              billed: (ReportedQuantity, ReportedQuantity) /* time, distance in the terms' units, via §32 ReportScale; applied once
                                                             per billable occurrence (round 2's `hours: u64` rounded per event) */,
              amount: Money },
    Fuel(FuelFlow),  // acquisition and issue are two cases of one family (r3; r2's flat Fuel { … } is now FuelFlow::Issued)
    CrewPay { crew: CrewId, kind: PayKind, amount: Money },
    // r4 (Flow C; I3 CO4-I3-1): built by Paymaster from §18's quantity-only work facts after classify_work
    MowCapex { maintainer: MaintainerRef, property_account: PropertyAccount, work: WorkKey, asset: AssetId,
               units: Qty, amount: Money, afe: Option<AfeId> },   // the one capex emitter for work; CIP accrues per work.job
    MowOpex { maintainer: MaintainerRef, category: MowCategory /* D6 §18.6 closed enum */, work: WorkKey, amount: Money },
    Interline { component: ChargeComponentRef, settlement: SettlementId /* derived before the cycle closes, §22.9 */, counterparty: RailroadId,
                charge: InterchangeChargeKind, amount: Money },
    Casualty { kind: CasualtyKind, amount: Money }, Lease { contract: LeaseRef, kind: LeaseFlow, amount: Money },
    Capital { afe: Option<AfeId> /* r3: AfeId; None for an unfunded §18 renewal */, property_account: PropertyAccount,
              kind: CapitalFlow, amount: Money },
    Statutory { payee: PartyId /* the authority or fund paid, e.g. the Western Grains Research Foundation */, kind: StatutoryFlow,
                basis: Option<LawVersionId>, amount: Money,
                obligation: Blake3 /* r6: H(liable entity, provision, covered period, scope, instalment), from §26.6 */,
                terms: Option<PaymentTerms> /* None while the due date or schedule is unresolved */ },
    Financing { facility: FacilityRef, kind: FinancingFlow, amount: Money },
    Treasury { kind: TreasuryFlow, counterparty: PartyId, amount: Money },
    // CLOSED: these 13 variants are the complete M1 set. A new family is a reviewed schema change, and PO-FA-10's
    // exhaustive match fails until §23.4.3 maps it.
}
pub enum RevenueKind { Linehaul, Fsc, Accessorial, Demurrage, Storage, Incentive /* contra-revenue */ }
// PricingInput moved to frr-econ::pricing (r4, review D item 1; §22.8.1).
pub struct SupplyReceipt { pub delivery: EventId, pub supplier: PartyId, pub pad: FuelPadId, pub millilitres: i64,
                           pub terms: SupplyTermsRef /* native pricing and payment terms of the supply instrument */, pub receipt: EvidenceRef }
pub enum FuelFlow {                          // round 3 (review D item 3)
    Acquired { delivery: EventId, supplier: PartyId, pad: FuelPadId, millilitres: i64, amount: Money, terms: PaymentTerms },
    Issued { attribution: FuelAttribution /* grouping of the loco-keyed §15 usage by `train`; round 1 was `train: TrainId` */,
             millilitres: i64, pad: Option<FuelPadId> /* originating supply pad */, consumed: Bounds<Tick>, amount: Money,
             lines: MmrRoot /* root of the locomotive-keyed priced issue lines summed here */ },
}
pub enum FuelAttribution {
    Train(EntityKey),            // UsageEvent::Fuel.train = Some(t): road fuel of the train the unit was powering
    CostCentre(CostCentreRef),   // train = None (yard, light-engine or idle): the cost centre that the pinned FuelCostCentreRule
                                 // assigns to the event's `site: FuelSite` (CO-8, resolved round 3); an unmapped site is a PricingGap
}
pub enum PayKind { DutyHours, Start, DistanceUnit, HeldAway, Deadhead, Arbitrary { rule: AgreementRuleRef } } // quantities from the §20 Agreement
pub enum InterchangeChargeKind { Division, Haulage, TrackageRights, Switching }  // §22.9 `InterchangeCharge` minus CarHire, which has its own variant;
                                                                                 // an exhaustive-match test checks the mirror (round 3)
pub enum CasualtyKind { PersonalInjury, Environmental, Derailment, Crossing, LadingDamage, Other { code: CasualtyCode } }
pub enum LeaseFlow { Payment, Commencement, Remeasurement, Termination }
pub enum CapitalFlow {                       // r4 (Flow C): each case carries the key its lineage check (PO-FA-11) uses
    Cip { afe: AfeId, line: u16 },           // acquisition spend with no §15/§18 work fact; work-backed CIP is MowCapex
    InService { source: CapitalSource, installation: Option<InstallationId> /* successor the completion opens */ },
    Retirement { installation: InstallationId, vintage: PropertyUnitRef },   // keyed by the retired installation's vintage
    Disposal { installation: Option<InstallationId>, proceeds: EvidenceRef },
    Grant { award: EvidenceRef },
}
pub enum CapitalSource { Work { job: WorkScopeRef, completion: CompletedWorkId }, Acquisition { afe: AfeId, line: u16 } }
pub enum WorkKey {                           // D6 §18.6 identities; CIP and opex are keyed per job and per fact
    Attempt { job: WorkScopeRef, attempt: WorkAttemptId },        // attempt usage, including zero completion
    Completion { job: WorkScopeRef, work: CompletedWorkId },
}
pub struct PropertyAccount(pub AccountFamilyId);   // a property-account leaf of registries/account_families.toml (USOA numbering: OPEN-FA-6)
pub enum WorkClass { Opex { category: MowCategory }, Capex { account: PropertyAccount } }   // Paymaster's UnitsOfProperty verdict
pub fn classify_work(fact: &UsageEvent, policy: &PolicySet) -> Result<WorkClass, PricingGap>;  // the PolicyKind::UnitsOfProperty entry
pub struct PropertyUnit {                    // Paymaster's vintage register row: one per in-service installation (or opening seed)
    pub id: PropertyUnitRef /* opaque frr-ledger key: H(installation, in_service, source) */, pub installation: InstallationId, pub asset: AssetId, pub account: PropertyAccount,
    pub in_service: CivilDate, pub original_cost: Money, pub source: Option<TypedEventRef> /* None: opening register */,
}
pub enum StatutoryFlow { MrePayout, IncomeTax, OtherTax, RegulatoryFee,
                         BranchDiscontinuanceCompensation /* round 3: CTA s.146.1 payments to a municipality or district (§26.6) */ }
pub enum FinancingFlow { Draw, Repayment, Interest }
pub enum TreasuryFlow { BankFee, FxConversion, InternalTransfer }
pub struct TruthEconomicEvent {              // the CF-06 truth stream: realized facts, never stored balances (was `TruthCashEvent`)
    pub id: EventId, pub firm: FirmId, pub at: Tick, pub valid: CivilDate,
    pub source: TypedEventRef,
    pub kind: EconomicEventKind,
}
pub enum EconomicEventKind {
    Recognized { leg: EconomicLegRef, amount: Money, coverage: Bounds<Tick>,            // earned or incurred; moves no cash
                 opens: Option<PaymentTerms> /* round 3: Some opens a receivable or payable under these terms; None is an internal
                                                recognition (fuel issue, in-service transfer) with no open item and no cash */ },
    CashMoved { transfer: CashTransferRef, signed_amount: Money, counterparty: PartyId, settlement: Option<SettlementId> },
    CashApplied { transfer: CashTransferRef, allocation: SettlementAllocation },         // applies part of one transfer to one leg
    NonCashResolution { allocation: SettlementAllocation, reason: ResolutionReason, basis: ResolutionEvidenceRef },
}
pub struct SettlementAllocation {
    pub id: AllocationId, pub leg: EconomicLegRef, pub amount_in_leg_currency: Money,
    pub amount_in_transfer_currency: Option<Money>, pub fx: Option<FxReceipt /* §32.3-owned dated conversion receipt */>,
}
pub enum ResolutionReason {                  // closed
    Offset { pair: ResolutionPairId },       // mutual offset; both directions cite the same pair ID
    Netting { group: SettlementId },         // multilateral or clearing netting under a settlement group
    WriteOff { policy: PolicyRef },          // under a registered credit policy or a collections action (below)
    Dispute { case: DisputeRef },            // amount moved out of the collectible balance pending resolution
    Correction { reverses: AllocationId },   // reverses part or all of a prior CashApplied or NonCashResolution allocation
                                             // on the same leg; never edits it (r6, review D item 8: r5 said "application" only)
}
pub struct PaymentTerms { pub rule: TermsRule, pub source: TermsSource }
// r5 (CO4-I6-3, type lint): variants are the round-4 comments.
pub enum TermsRule { NetDays(u16), Calendar(PayCalendarRef), Clearing(ClearingRef), Milestones(ScheduleRef),
                     StatutoryDue { due: CivilDate, witness: EvidenceRef } }   // r6: was `OrderDate(DeterminationRef)`, the wrong MRE clock
pub enum TermsSource { Contract, Tariff, Agreement, Statute, ScenarioDefault }
pub struct CasualtyCode(pub String);   // a registered casualty code (registries), for causes outside the named kinds
pub enum ResolutionKind { Offset, Netting, WriteOff, Dispute, Correction }   // the fieldless discriminant of ResolutionReason
```

`CashTransferRef`, `AllocationId`, `ResolutionPairId`, `ResolutionEvidenceRef`, `EconomicLegRef`, `ChargeComponentRef`, `PricingContext`, `RateTableRef`, `PayRateTable`, `PricingGap`, `PaymentTerms`, `TermsRule`, `TermsSource`, `PayCalendarRef`, `PolicyRef`, `DisputeRef`, `CasualtyCode`, `FuelAttribution`, `FuelCostCentreRule`, `CostCentreRef`, `SupplyReceipt`, `SupplyTermsRef`, `FuelFlow`, and (r4) `PropertyAccount`, `WorkClass`, `WorkKey`, `CapitalSource`, `PropertyUnit` and `PropertyUnitRef` are `frr-ledger` types. A `CostCentreRef` identifies a `registries/cost_centres.toml` row, versioned with the `PolicySet` and chart. `ResolutionKind` is the fieldless discriminant of `ResolutionReason`. §32.3's `MonetaryArithmetic::translate` returns the dated `FxReceipt`, binding `FxRate` and `conversion_law`; round 2's proposed `FxLawRef` has no definition.

§22.8.1 specifies the shared key placements, the dispatcher input (`PricingInput`, now in `frr-econ::pricing`) and the mirrored charge kinds. §12.5 owns the party's meaning (`PartyId`); §15 owns `RailroadId`, which keys every carrier field (§22.3), `EntityKey`, `FuelPadId` and `UsageEvent`; §22.9 owns `CommercialTrigger` and the charge kinds; §20 owns `CrewId`, `Agreement`, `AgreementRuleRef` and `DutyInterval`; §18 owns `MowCategory`, `MaintainerRef`, `WorkScopeRef`, `WorkAttemptId`, `CompletedWorkId`, `AssetId` and `InstallationId` (D6 §18.3, §18.6); §25 owns expenditure, milestone, lease and financing semantics (`AfeId`, `ScheduleRef`, `LeaseRef`, `FacilityRef`; §25.3, §25.9); §26.3 owns `LawVersionId` and `DeterminationRef`; §32 owns `ReportedQuantity` and `ConversionLawId`. (r3 listed `PropertyAccount` as §18's; D6 §18.6 now assigns it, with capex and opex classification under `UnitsOfProperty`, to Paymaster.)

**DESIGN · Capital work lifecycle: one capex emitter, one lineage (r4; fresh-eyes Flow C fix 1; I3 CO4-I3-1).** Fresh-eyes Flow C found that §18 and §25 could both emit capex for the same renewal, that `MowCapex { afe: None }` never left CIP, and that nothing tied a retirement to the installation it removed. The rule:
- **Opening register (r5, CO5-I3-4 (d); D6 §18.6, CO4-I4-1 (b)).** At scenario start Paymaster seeds one `PropertyUnit` with `source: None` per in-service installation in D6 §18.6's registry. §18 supplies the physical basis only: `installation`, `asset`, the in-service date, `AssetKind` and `MowCategory`. `original_cost` and `account` come from Paymaster's pinned seed policy (a `PolicySet` entry, versioned with the chart). An installation whose seed policy yields no cost or no account gets no row and is a scoped `PricingGap`, so its later retirement is that gap, never a zero-cost vintage. The seed is a committed opening fact on the same trace, so §25.7 actuals and GATE-FA certification see it.
- **Classification.** Paymaster classifies each §18 work fact once, under the pinned `UnitsOfProperty` entry (`classify_work`), whichever encoding (§18 program or §25 AFE) authorized the work (§25.4 renewal encoding). §18 supplies the physical basis (asset class, installation and retired vintage); it never supplies an account or an amount.
- **CIP.** Capital-classified attempt and completion facts emit `MowCapex` keyed by `WorkKey` and the asset, with `afe: Some` when an `AfeRecord` funds the job. CIP accrues per `WorkKey.job`. §25 emits `Capital { Cip }` only for spend with no §15 or §18 work fact (an acquisition line of an AFE), and Paymaster refuses a `Capital { Cip }` whose AFE scope has a work fact.
- **In service.** On §18's committed completion that opens a successor installation (`MappingLineage::Renewal` or `Initial`, D6 §18.3), Paymaster emits `Capital { InService { source: Work { job, completion }, installation } }`, transferring that completion's quantity share of the job's CIP under the pinned allocation, whether or not an AFE funds it. When the job's `WorkDisposition` is final, any remaining CIP (abandoned or zero-completion attempts) is capitalized into the job's completions or expensed per the policy, so a closed job holds zero CIP. Each in-service event writes one `PropertyUnit` (the vintage).
- **Retirement.** `MappingLineage::Renewal { retired, work }` yields one `Capital { Retirement { installation, vintage } }` per retired installation, at the vintage's original cost under `GroupDepreciation`. A retired installation with no `PropertyUnit` (no opening seed and no in-service event) is a scoped `PricingGap`, never a zero.
- **Back to §18 and §25.** The completed work returns to §18 as `RealizedIntervention` (D6 §18.6), which updates the registry lineage and the AFE card scope; §25.7 reads the CIP and in-service events for its affordability and stage-gate actuals.
- **Proof.** PO-FA-11 (§23.16).

**DESIGN · Cash, recognition and settlement are distinct events.** The stream stays one typed event stream with a pure projection (CF-06; ID-21), but a recognized receivable is not cash. The old `TruthCashEvent { kind: Cash | Accrual }` let an implementer value an earned receivable as cash, value it again when paid, or drop it to protect the cash objective. Car hire that accrues daily, nets at month-end and is paid next period had the same ambiguity. Earnings, cash and open receivables therefore follow three independently checkable schedules.

**DESIGN · One transfer, many obligations.** A round-1 cash event could address only one `EconomicLegRef`, so a net transfer had to be booked against each open item (cash counted twice) or against one arbitrary item (the other left wrongly open). A realized transfer now has its own identity and can be applied to several gross obligations, and an obligation can be paid in instalments:
- Fold each application ID once against its leg.
- Conserve the transfer amount across applied cash, separately evidenced fees (`Treasury { BankFee }`) and any unapplied remainder. An unapplied balance stays visible.
- Match mutual offsets by a shared `ResolutionPairId` and check both directions in the agreed currency.
- Preserve native amounts and the dated FX receipt.
- Make a correction cite the exact allocation it reverses, checked for the same leg and currency and for the allocation's remaining reversible amount. Replaying the correction's allocation ID changes nothing. Reversing an application restores unapplied cash on its existing transfer; reversing a noncash resolution reopens the leg only.

This is still a pure projection over CF-06 events. FA draws the same distinction: `SettlementGroupRequest` takes the complete payment with explicit target selections, and `SettlementLegAllocation` carries each allocation (FACT, `crates/fa/src/settlement_group.rs:39–58` at FA `47a8b993`, read round 2). Whether the pinned subprocess and the external-subledger path preserve these allocations is a GATE-FA-5 acceptance question (PO-FA-1).

**DESIGN · What K-EV reads.** K-EV and every reward consume a typed **cash-only view** of the stream (`CashMoved` events), plus the §28.4 continuation, never the projection and never FA (B3:595; G-FA-8).
- **Perimeter.** The valuation selects the firm or the consolidated perimeter up front. Reciprocal internal cash is matched by transfer identity and party and currency evidence, and eliminated inside the declared perimeter. Each firm keeps its own cash view.
- **Scope.** External fees, taxes and FX cash flows stay in scope.
- **Unresolved receivables (amended r7, DR P-05).** A receivable whose cash consequence is unresolved at the horizon contributes only through its expected recovery in the registered §28.4 continuation. That includes a written-off leg that is still legally enforceable (`RecoveryState`, "Who writes off" below). Was "a receivable open at the horizon", which keyed the continuation to the accounting status.
- **Fixtures.** The decisive fixture is a shipment earned in one quarter, partly paid in the next and written off later. GB-FA-2 is the two-carrier netting case: apply USD 0.35M of offset in both directions, then apply the USD 0.85M actual transfer once. Both gross items close, and consolidated internal cash is zero. It exercises the same boundary across §22, §23 and §28.

**DESIGN · Whose value, on which basis (r7, DR EX-06).** A perimeter says which entities are inside the boundary. It does not say whether the score is enterprise operating value, equity value or a declared discounted-cash utility, nor which financing cash belongs in it. The cash-only view includes the `Financing` events (`FinancingFlow::Draw`, `Repayment`, `Interest`; §23.4.1). Every value specification therefore declares its perimeter (above) and one `ValueBasis`. Tariff, AFE, Train Order and D8 §28.4 consume the same record (I5 hand-off, CO7-I4-4).

```rust
pub struct ValueBasis {                                  // r7 (DR EX-06); frr-ledger value contract, consumed by D8 §28.4
    pub target: ValueTarget, pub method: ValuationMethod,
    pub eligible_cash: EligibleCashRule,                 // which CashMoved families count, including financing principal and interest
    pub financing_tax: FinancingTaxRule,                 // tax cash and any financing side effect, each with its named mechanism
    pub discount_kernel: DiscountKernel,                 // §28.4's continuous β, with its claimant-consistent basis
    pub bridge: Option<ValueBridgeRef>,                  // the bridge view to another target on the same paths
}
pub enum ValueTarget { EnterpriseOperatingValue, EquityValue, ScenarioCashUtility { definition: PremiseRef } }
pub enum ValuationMethod { DiscountedCash, AdjustedPresentValue { side_effects: Vec<FinancingMechanism> } }   // APV is a method, not a claimant
pub struct EligibleCashRule { pub families: BTreeSet<CashFamily>, pub financing: FinancingTreatment,
                              pub opening: OpeningBalanceRule, pub terminal: TerminalClaimRule }
pub enum FinancingTreatment { Excluded /* operating value */, Included /* equity or declared utility */ }
pub enum FinancingMechanism { Subsidy, TaxShield, FeeAvoided, DistressAvoided, LiquidityValue, KernelRateGap }
pub struct DiscountKernel { pub beta: Rational /* per year, continuous (§28.4) */, pub basis: PremiseRef }
pub enum CashFamily { Operating /* Revenue, CarHire, Fuel, CrewPay, MowCapex, MowOpex, Interline, Casualty */,
                      Lease, Capital, Statutory, Financing, Treasury }   // CashMoved grouped by the TypedEvent family it settles
pub struct FinancingTaxRule { pub tax: PremiseRef, pub side_effects: Vec<(FinancingMechanism, PremiseRef)> }
pub enum OpeningBalanceRule { ExcludeOpeningCash, IncludeOpeningCashOnce }
pub enum TerminalClaimRule { OperatingContinuationOnly, NetOfOutstandingDebt, DeclaredUtility { definition: PremiseRef } }
pub struct ValueBridgeRef { pub to: ValueTarget, pub digest: Blake3 /* the bridge receipt on the same scenario paths */ }
pub struct ValueBasisRef(pub Blake3);                    // content address of one registered ValueBasis (D8 §28.4 and §24.6.3 cite it)
// `ValueBasisRef` is a frr-core::key digest (D9 §35.1); `ValueBasis` itself stays in frr-ledger. D8 §28.7's `ValueEstimate`
// reads the digest, and a frr-ledger home would add an arena → ledger edge for it (r7, CO7-I6-4 (a); was frr-ledger, CO7-I4-9 (a)).
```

- **Registered combinations.** Each combination fixes the eligible families, the treatment of interest and principal, tax cash, the kernel, the opening balances, the terminal treatment of cash, debt and rights, and any bridge.
  - `EnterpriseOperatingValue` excludes financing flows and charges no debt at the horizon.
  - `EquityValue` includes them, uses an equity-consistent kernel and deducts the outstanding principal at the horizon once.
  - `ScenarioCashUtility` discounts the declared truth-cash families at a declared kernel. It is permitted, but it never acquires an enterprise or equity label.
- **The eligible cash view.** D1 GOAL-20 and A.2 say EV reads "the eligible cash view". That view is the realized `CashMoved` events whose family `eligible_cash.families` admits, with `eligible_cash.financing` deciding the financing flows, the opening and terminal rules applied once, and discounting by `discount_kernel` (I1 hand-off CO7-I1-5 (d), confirmed).
- **Counting rules.** Principal and its residual claim are counted exactly once. A draw or repayment that crosses the horizon carries its outstanding balance into the terminal rule, so nothing is lost or duplicated. Opening cash spent and then counted again in a terminal balance creates no value.
- **Financing contributions.** Financing attribution alone does not make cash eligible. A positive financing contribution names its `FinancingMechanism`. `KernelRateGap`, a facility rate below the kernel, is reported as an artifact of the basis and never as value.
- **v1.** K-EV keeps its spine §7.11 meaning, discounted truth cash at the declared perimeter, labelled `ScenarioCashUtility`. Every card also reports the `EnterpriseOperatingValue` bridge and the paired financing delta. Capital structure stays fixed and financing terms stay scenario-fixed (§25.9), so this is a semantic contract, not a corporate-finance optimizer. The operator ruled that the v1 primary target stays K-EV declared as `ValueBasis { target: ScenarioCashUtility, .. }`, with no spine change (ID-58 (d)). Moving the primary target to `EnterpriseOperatingValue` is an owner choice that may be raised at M4 or later, after the bridge is validated on the M3 cards. It is not the default.
- **Not an observed exploit.** Identical financing cash at identical dates in both arms cancels from the paired difference. Policy-dependent draws do not cancel: a program that draws the §25.7 facility to hold its liquidity floor does not. G-FA-10 covers that case.
- **Fixtures (PO-FA-12; arithmetic checked).**
  - *Counterexample:* hold the operating business fixed, draw 100 now and repay 105 a year later. Discounting all cash at 10% a year (β = ln 1.10) adds 100 − 105/1.10 = 50/11 ≈ 4.545 to a `ScenarioCashUtility` score. The `EnterpriseOperatingValue` score is unchanged, and at a matched 5% kernel the leg is worth 0.
  - *Green controls:* identical financing cash in both arms cancels from the paired financing delta. The equity-to-enterprise bridge accounts exactly for the cash, debt and other claims between the two values on the same fixture.
  - *Horizon and opening balance:* moving the repayment across the horizon keeps the residual principal exactly once, and opening cash cannot be counted twice.
  - *Named mutant:* `all-cash-as-enterprise` reports the 4.545 as enterprise value and must fail.

**DESIGN · When cash moves (payment timing).** Recognition happens at the economic event. Cash follows the leg's `PaymentTerms`, which must come from the contract, tariff, agreement or statute where one exists. The defaults below are synthetic and illustrative. Scenarios override them, and each default is tagged `ScenarioDefault` in the receipt:

| Family | Cash timing rule |
|---|---|
| Freight revenue, demurrage, accessorials | Shipper credit terms in the contract, or the tariff's terms (illustrative net 30 days). The counterparty's payment draw decides partial, late or no payment |
| Incentives and rebates | The contract's settlement date, as a payment or as a credit offset against later invoices (`NonCashResolution { Offset }`) |
| Crew pay | The payroll calendar (illustrative biweekly, in arrears); unpaid time at month-end accrues |
| Fuel | Supplier terms on each acquisition, per the pad supply contract (illustrative net 10 days). An issue from stock moves no cash (round 3, review D item 3) |
| Car hire | Accrues per hour and mile. Settled monthly through car-hire clearing in the following month (§23.6 in certification and real books) |
| Interline divisions, trackage rights, haulage, switching | The settlement agreement's clearing cycle (§22.9 `SettlementTerms`) |
| MOW opex and capex | Own forces through payroll. Contractors on invoice terms. AFE-funded work follows the `AfeRecord.schedule` milestones (§25.3; §25.7 affordability receipt); the in-service transfer moves no cash (`opens: None`) |
| Capital disposal, grants | Disposal proceeds at closing. Grants on their eligible receipt dates (§25.7) |
| Leases | The lease's payment schedule |
| Casualty | The claim's settlement date. Reserves are recognition only, and cash moves at settlement |
| MRE payout, taxes, fees, branch compensation | Rule Book supplies the `Statutory.obligation` identity and its witnessed due date or schedule (`TermsRule::StatutoryDue`, §26.6). The identity binds the liable entity, provision, covered period and scope and distinguishes instalments, so the forecast accrual and the determination true-up refer to the same obligation. MRE: due no later than 30 days after the carrier receives the Agency's decision or order, with written notice to the Agency of the amount and date at payout (SOR/2001-207 s.4(2)–(3)). CTA s.146.1 branch compensation: three annual instalments, the first on the date s.146.1(1) or (2) sets for the transition (round 3). A due date constrains the payment; only the realized transfer emits `CashMoved`. An unresolved due date is a scoped gap (r6, review D item 4: r5 paid MRE "on the order date") |
| Financing | The facility schedule |

**DESIGN · Who writes off.** Paymaster never decides on its own that a receivable is lost (§23.1 item 6).
- **Emitters.** A `NonCashResolution { WriteOff }` is emitted only by the firm's registered credit policy (a `PolicySet` entry stating the days past due, the evidence it requires and the approver) or by an explicit, approved collections action. In the gym that action is an agent action under §27; in a real book it is a human decision.
- **Effect.** It moves no cash and closes only the collectible balance it names. It changes the carrying value and the accounting trail, and nothing else.
- **Recovery.** A later recovery first reopens the recovered amount with a `NonCashResolution { Correction }` citing the write-off allocation, then applies the new realized transfer to the same leg (`CashApplied`). The original write-off and the new cash date are both kept. **BD-0148 control (r6, review D item 8; arithmetic checked):** write off 20, later recover 8; the leg ends with 8 of new cash applied, 12 still written off and nothing open, and replaying either recovery event changes no balance.
- **Three independent states (r7, DR P-05).** An accounting write-off is not the extinguishment of a legal right, and it is not the end of possible cash. Each receivable leg therefore carries three states that move separately:

```rust
pub struct ReceivableStatus { pub accounting: AccountingStatus, pub legal: LegalDisposition, pub recovery: RecoveryState }
pub enum AccountingStatus { Open, WrittenOff { allocation: Blake3, on: CivilDate }, Closed }   // the book trail (§23.4.3 families)
pub enum LegalDisposition { Enforceable,                                                     // each change needs dated evidence
    Compromised { settled_for: Money, evidence: EvidenceRef }, Released { evidence: EvidenceRef },
    TimeBarred { evidence: EvidenceRef }, Disposed { buyer: PartyId, proceeds: Money, evidence: EvidenceRef } }
pub enum RecoveryState {                                                                     // r7 (DR P-05); frr-ledger memo projection
    NotPursued, Pursued { action: CollectionActionRef /* the §27 agent action or the human decision */ },
    PartlyRecovered { cash: Vec<CashTransferRef> }, Exhausted { evidence: EvidenceRef } }
```

  - **Terminal rule.** §28.4's continuation consumes every economic right and obligation whose cash consequence is unresolved at the horizon. That includes a written-off leg that is `Enforceable` and not `Exhausted`, valued under the same collection and recovery law used inside the horizon. Off-book recovery rights count.
  - **What changes the value.** New economic information or a changed collection action (`CollectionActionRef`) can change the valuation. A book classification cannot. Extinguishment, limitation, compromise and disposal each need their own dated evidence.
  - **Where the register lives.** `RecoveryState` is a pure `frr-ledger` memo projection over CF-06 events. FA's book certification and the economic continuation stay distinct, and an FA-native representation is an upstream ask (FD-FA-RAIL-18).
  - **Source.** **FACT** (AASB 7 compiled standard, Compilation no. 10, applicable to annual periods beginning on or after 2026-07-01, read 2026-11-28 on standards.aasb.gov.au, HTTP 200). Paragraph 35F(e) requires disclosure of "the policy for financial assets that are written-off but are still subject to enforcement activity". Paragraph 35L requires disclosure of "the contractual amount outstanding on financial assets that were written off during the reporting period and are still subject to enforcement activity". This supports the distinction; it does not impose that framework on every railroad book.
- **K-EV (amended r7, DR P-05).** A write-off never changes K-EV, directly or through the continuation, because §28.4 reads `LegalDisposition` and `RecoveryState`, not `AccountingStatus`. (Was "It changes only the expected-collectible input of the §28.4 continuation for legs still open at the horizon". Under that rule, moving only the write-off date across the horizon moved the terminal value.)
  - **Fixtures (PO-FA-13; arithmetic checked).** Extend the BD-0148 control with three horizons: before the write-off, after the write-off and after the recovery. Take recovery of 8 at t = 1.5 years and β = ln 1.10. The expected recovery is worth 8·1.10^−1.5 ≈ 6.934 at t = 0 under every placement, so there is no jump at the write-off date.
  - **Named mutant.** `open-legs-only` drops the right once the leg is written off before the horizon, valuing it at 0 instead of 6.934, and must fail.
  - **Green control.** A dated legal release (`Released`) moves the modelled recovery to 0 for its stated reason.

**DESIGN · Pricing a crew call's committed exposure ℓ (round 3; I5 companion edit for §29.7).** §29.7 defines a crew call's exposure ℓ as "the pay the call commits under the §20 `Agreement` as §23.4.1 prices it (the call guarantee and the minimum duty it starts), plus any deadhead and lodging the call commits". The release path reserves ℓ before any send, so ℓ comes from a prospective call, not from a worked `CrewDuty`. Paymaster supplies it from the same rate source:
- **Function.** `price_call_exposure(call: &CrewCallAction, agreement: &Agreement, ctx: &PricingContext) -> Result<Money, PricingGap>` is a pure, non-posting `frr-ledger` function. `CrewCallAction` is §27.4's; `agreement` is the §20 version that `ctx` pins.
- **Quantities.** It derives the quantities the call commits from the §20 `Agreement`, which is the pay-quantity owner:
  - the guaranteed start and the minimum duty hours the agreement attaches to a started duty;
  - any deadhead the call requires;
  - any lodging at an away-from-home terminal the call commits.
- **Rates.** It prices those quantities with the `PayRateTable` row for the craft and agreement version that `CrewDuty` pricing uses. Lodging is priced from a registered lodging `RateTableRef` pinned in the same `PricingContext`.
- **Result.** The result is nonnegative and in the cap row's currency, converted, where needed, only by a §32.3 `FxReceipt`, so the §29.7 step-5 reservation compares same-basis amounts.
- **Gaps.** A missing pay row, a missing lodging row or an agreement that does not define the guaranteed quantity raises a `PricingGap`, so the reservation is refused. ℓ is never set to zero.
- **No truth event.** The function emits no `TypedEvent` and no truth-stream event: an exposure is a reservation input, not recognition (CF-06; ID-21).
- **After the call.** When the call is worked, the `CrewDuty` usage event is priced as usual (the pricing table above). The exposure charge stays until the call is worked, cancelled under the agreement's terms, or expires unworked (§29.7 commitments rule).
- **Fixture.** A priced call's ℓ equals the `CrewPay` of the duty it starts, when that duty is worked for exactly the guaranteed minimum with the committed deadhead and lodging.

#### 23.4.2 The pure statement projection

```rust
/// A function, not a store: no posting API, no book periods, no journal corrections, no persisted balance (G-FA-5).
pub fn project(events: &[TruthEconomicEvent], policy: &PolicySet, basis: ReportingBasis, period: Period) -> ProjectedStatements;
pub enum ReportingBasis { UsGaapProjection, IfrsProjection, UsoaRegulatoryProjection, Management }
pub struct ProjectedStatements {
    pub trial_balance: BTreeMap<AccountRef, Money>,     // what PO-FA-1 compares with FA's certified trial balance
    pub lines: BTreeMap<StatementLine, Money>,          // scoped statement lines, also compared under PO-FA-1
    pub open_items: Vec<OpenItemRollForward>,          // opening + recognized − cash applied − non-cash resolutions = closing, per leg
                                                       // that opened an item (`Recognized.opens` is Some; round 3)
    pub unapplied: Vec<(CashTransferRef, Money)>,      // transfer amounts not yet applied to any leg; never netted away
    pub unsupported: Vec<UnsupportedTreatment>,          // treatments with no approved policy or engine in `policy`, never guessed
    pub authority: NonAuthoritative, pub policy_version: PolicyVersion,
}
pub struct PolicySet {                                 // the named, versioned, approved accounting policies of one firm (§23.1 item 6)
    pub version: PolicyVersion, pub firm: FirmId,
    pub entries: BTreeMap<PolicyKind, PolicyRef>,      // each PolicyRef pins its object, version, approver and approval date
}
pub enum PolicyKind { InTransitRevenue, UnitsOfProperty, GroupDepreciation, LeaseClassification, Credit /* write-off rule */,
                      MreRecognition, GrantAccounting, FxTranslation, CasualtyReserve,
                      FuelInventory /* round 3: lot rule for fuel issues; FIFO by acquisition event key is the synthetic default */ }
pub struct StatementLine { pub statement: StatementDefRef, pub line: LineCode }  // a line of a registered StatementDefinition (§23.10)
pub struct OpenItemRollForward { pub leg: EconomicLegRef, pub opening: Money, pub recognized: Money, pub cash_applied: Money,
                                 pub non_cash: BTreeMap<ResolutionKind, Money>, pub closing: Money }   // closing must equal the identity exactly
pub struct UnsupportedTreatment { pub kind: PolicyKind, pub events: BTreeSet<EventId>, pub amount: Money,
                                  pub reason: UnsupportedReason }
// r5 (CO4-I6-3, type lint): variants are the round-4 comments.
pub enum UnsupportedReason { NoApprovedPolicy, EngineNotRegistered, OutsideBasis }
pub struct NonAuthoritative;            // marker: a projection is never an FA certificate or a posting (G-FA-5)
pub struct PolicyVersion(pub u32);
pub struct LineCode(pub String);        // a line code of the registered StatementDefinition (§23.10)
```

**DESIGN · What "unsupported" means.** Round 1 contradicted itself here: this field listed group depreciation and leases as treatments the projection never computes, while §23.5.4 and pack parts 8 and 10 have `frr` compute rate × average gross plant and lease amounts (validation round 1). The rule is that a treatment is computed exactly when `policy` carries an approved entry for it and the engine it names is registered at that version:
- **Supported.** Group depreciation (`GroupDepreciation`, EV-029) and lease amounts (`LeaseClassification`) are computed, and the ARH-06 depreciation variants exist as alternative policy entries.
- **Unsupported.** With no approved entry, or an unregistered engine, the affected events and amounts are listed in `unsupported`, outside the certified scope (PO-FA-1). They are never approximated.

- The projection is what each firm's actor sees of its own books (actor class), so agents infer unit costs from their statements, as managers do (B5 §9.8). The sealed cost parameters are evaluation-only.
- **Ceiling (TARGET).** The projection module stays under about 3k lines of code. It folds committed economic allocations and their §23.4.1 reversals, and has no posting, book-period or journal-correction law (B5 H-009). A lint fails the build if `frr-ledger` exports a book-posting, book-period or journal-correction API (G-FA-5); FA period law and posting corrections stay behind the bridge. (r6, review D item 8: r5's lint banned any exported "reversal" type, which included the ledger's own `ResolutionReason::Correction`.)

#### 23.4.3 The Paymaster posting contract

```rust
pub struct PostingKey { pub book: BookId, pub entity: LegalEntityCode, pub month: FiscalMonth,
                        pub slot: SlotKind,
                        pub family: AccountFamilyId /* a row of registries/account_families.toml: USOA function × object leaf family, or a GAAP family */ }
pub struct AccountFamily {                             // registry row (DESIGN); versioned with the PolicySet and the chart (pack part 1)
    pub id: AccountFamilyId, pub basis: FamilyBasis, pub class: FamilyClass,
    pub function: Option<UsoaFunctionRef>, pub object: Option<UsoaObjectRef>,   // USOA account numbers stay OPEN-FA-6
    pub normal_side: EntrySide, pub leaves: Vec<AccountLeafRef>,                // the chart leaves this family posts to, per book
}
// r5 (CO4-I6-3, type lint): variants are the round-4 comments. `EntrySide` replaces r4's `Side`, which D3 §12.5 defines as a
// lateral side (Left | Right | On).
pub enum SlotKind { ExtSub, Close, Accrual, Settlement }
pub enum FamilyBasis { Usoa, Gaap, Management }
pub enum FamilyClass { Revenue, ContraRevenue, Expense, Asset, Liability, Equity, Memo, Statistical }
pub enum EntrySide { Debit, Credit }
pub struct LegalEntityCode(pub String);   // the FA legal-entity code of the book's firm (§23.5.1 topology)
pub struct SummaryLeg { pub family: AccountFamilyId, pub side: EntrySide, pub amount: Money }   // an expected gross leg
pub enum WorkpaperException { IndivisibleGroupTooLarge { events: BTreeSet<EventId> }, Unbalanced { group: Blake3 } }
pub struct DetailRow { pub account: AccountRef, pub side: EntrySide, pub dims: DetailDims, pub amount: Money,
                       pub source_digest: MmrRoot /* root of the event slice that folds to this row */ }
pub struct DetailDims { pub maintainer: Option<MaintainerDim>, pub region: Option<RegionRef>,
                        pub party: Option<FaPartyRef>, pub project: Option<AfeId> }
    // FaPartyRef (was `PartyRef`, renamed in round 3; §22.3) is the FA `party` dimension value that the bridge maps from a §12.5 PartyId
pub enum MaintainerDim { Party(FaPartyRef) /* another legal entity: host railroad, contractor */,
                         Leaf(AccountLeafRef) /* internal maintainer encoded in the chart */ }
pub struct PartitionPolicy { pub version: u32, pub order: [DimKind; 4] /* maintainer, region, party, project */,
                             pub max_rows: u16 /* 128 */, pub max_legs: u8 /* 32 */, pub max_bytes: u16 /* 8192 */ }
pub struct SummaryPart { pub key: PostingKey, pub part: u16, pub of: u16, pub rows: Vec<DetailRow>, pub legs: Vec<SummaryLeg> }
pub struct SourcePostingGroup { pub events: BTreeSet<EventId>, pub rows: BTreeSet<DetailRow> }   // individually balanced; never split
pub fn summarize(key: &PostingKey, groups: BTreeSet<SourcePostingGroup>, p: &PartitionPolicy)
    -> Result<Vec<SummaryPart>, WorkpaperException>;
/// Frozen and persisted before the first FA call; both transports resume exactly these bytes (PO-FA-2, PO-FA-3).
pub struct PostingManifest { pub generation: GenerationId, pub cut: EvidenceCutId, pub partition: PartitionPolicyId,
    pub principal: PrincipalScopeRef, pub parts: Vec<PreparedPartRef>, pub digest: Blake3 }
// A prepared part pins the exact intent bytes, the FA idempotency key, the feed and batch identity and the expected gross legs.
```

**DESIGN · The posting-family map (the total map PO-FA-10 checks).** Every `TypedEvent` variant maps to a recognition entry (debit and credit families) and a slot. Every cash event maps to a settlement entry, and every unpriced usage event maps to a statistic. The family names are registry IDs. Their chart leaves and USOA account numbers are OPEN-FA-6, so this table fixes structure, not numbering. Where a cell says "per policy", the `PolicySet` entry decides, and without one the amount is `unsupported` (§23.4.2).

| `TypedEvent` (or event) | Recognition: Dr / Cr families | Slot | Cash or resolution entry (Settlement slot) | Statistics (non-posting) |
|---|---|---|---|---|
| `Revenue { Linehaul \| Fsc \| Accessorial \| Demurrage \| Storage }` | Dr `Receivable.Shipper` / Cr `Revenue.Freight.<kind>`. The in-transit share follows the `InTransitRevenue` policy | ExtSub; in-transit share at month end in Accrual | Collection: Dr `Cash` / Cr `Receivable.Shipper` | Carloads, revenue tonne-km |
| `Revenue { Incentive }` | Dr `ContraRevenue.Incentive` / Cr `Payable.Shipper` | ExtSub | Payment, or a credit `Offset` against a later invoice | — |
| `CarHire` | In possession of a foreign car: Dr `Expense.Equipment.CarHire` / Cr `Payable.CarHireClearing`. As owner: Dr `Receivable.CarHireClearing` / Cr `Income.CarHire` | ExtSub; unbilled hours at month end in Accrual | Monthly clearing settlement, net by `Netting` | Car-hours and car-km by owner class |
| `Fuel { Acquired \| Issued }` (round 3, review D item 3) | Acquisition: Dr `Inventory.Fuel` / Cr `Payable.FuelSupplier`. Issue, by attribution under `FuelInventory`: `Train`: Dr `Expense.Transportation.Train.Fuel` / Cr `Inventory.Fuel`. `CostCentre`: Dr `Expense.Transportation.Yard.Fuel` / Cr `Inventory.Fuel`, with the cost centre as a chart leaf where the book has one, otherwise kept inside the MMR-folded detail. Round 2 credited `Payable.FuelSupplier` on each burn, with an inventory family "where an inventory policy applies"; the payable now arises only on acquisition. USOA numbering stays OPEN-FA-6 | ExtSub; receipts not yet invoiced at month end in Accrual | Supplier payment against the acquisition obligation | Litres by locomotive, supply pad, train and cost centre (from the usage stream); opening and closing stock |
| `CrewPay` | Dr `Expense.<function of the assignment>.Wages` / Cr `Accrued.Payroll` | ExtSub; unpaid time at month end in Accrual | Payroll run | Crew starts and paid quantities by `PayKind` |
| `MowOpex` | Dr `Expense.Way.<MowCategory>` / Cr `Payable.Contractor` or `Accrued.Payroll` | ExtSub | Contractor payment or payroll | — |
| `MowCapex` | Dr `Property.Cip.<property_account>` (sub-keyed by `work.job`) / Cr `Payable.Contractor` or `Accrued.Payroll`. Capital versus expense follows `UnitsOfProperty` (`classify_work`) | ExtSub | As `MowOpex` | Units by property account |
| `Capital { Cip }` / `{ InService }` | `Cip` (acquisition lines only): Dr `Property.Cip.<property_account>` / Cr `Payable.Contractor`. `InService`: Dr `Property.InService.<property_account>` / Cr `Property.Cip` for exactly the CIP of its `CapitalSource` (a work job's completion share, or an acquisition line), writing one `PropertyUnit` | Close | Progress payments on the AFE schedule; none for the transfer | — |
| `Capital { Retirement }` / `{ Disposal }` | Per `GroupDepreciation` (under group accounting, Dr `AccumulatedDepreciation` / Cr `Property.InService` at the retired `PropertyUnit`'s original cost, with no gain or loss); disposal proceeds Dr `Receivable.Buyer` / Cr per policy | Close | Proceeds at closing | — |
| `Capital { Grant }` | Per `GrantAccounting` (deferred grant or reduction of the asset) | Close | Grant receipt | — |
| Depreciation (a `GroupDepreciation` engine output at close, not a `TypedEvent`) | Dr `Expense.Depreciation.<property_account>` / Cr `AccumulatedDepreciation` | Close (one Adjusting summary per property account per month, §23.5.4) | — | — |
| `Interline { Division \| Haulage \| TrackageRights \| Switching }` | By side: Dr `Clearing.Interline.<counterparty>` / Cr `Revenue.Interline.<charge>`, or Dr `Expense.Transportation.<charge>` / Cr `Clearing.Interline.<counterparty>` | ExtSub | Clearing cycle; two-book pending pairs (§23.6) | Train-km and gross tonne-km on foreign track |
| `Casualty` | Dr `Expense.Casualty.<kind>` / Cr `Liability.Claims`. Reserves follow `CasualtyReserve` | ExtSub; reserve changes in Accrual | Claim settlement | — |
| `Lease` | Per `LeaseClassification`: Dr `Expense.Lease` / Cr `Payable.Lessor`, or right-of-use asset and lease liability | Close | Lease payment | — |
| `Statutory { MrePayout }` | Per `MreRecognition` (for example Dr `ContraRevenue.Mre` / Cr `Payable.Statutory`, pack part 14) | Accrual at the forecast, trued up at the determination | The realized payment applied to the same statutory obligation; its receipt-based due date is checked separately (§23.4.1) | — |
| `Statutory { IncomeTax \| OtherTax \| RegulatoryFee \| BranchDiscontinuanceCompensation }` | Dr `Expense.Tax.<kind>` or `Expense.Regulatory` / Cr `Payable.Statutory`. Branch compensation (round 3, review D item 5) keeps the provision, the covered mileage per municipality or district, and the payee (§26.6); its expense family follows the `PolicySet` | Accrual | The realized payment applied to its obligation, checked against the filing, order or statutory schedule due date (§23.4.1) | Covered miles by municipality or district |
| `Financing { Interest }` | Dr `Expense.Interest` / Cr `Accrued.Interest` | Accrual | Interest payment | — |
| `Financing { Draw \| Repayment }` | None: a balance-sheet cash flow on the `Debt.<facility>` leg | — | Dr `Cash` / Cr `Debt` (draw), reversed for a repayment | — |
| `Treasury { BankFee }` | Dr `Expense.BankFee` / Cr `Cash`, evidenced separately from the transfer it reduces | Settlement | Part of the conservation check of the transfer | — |
| `Treasury { FxConversion }` | Realized FX difference to `Income.Fx` or `Expense.Fx`, from the `FxReceipt` under `FxTranslation` | Settlement | Both currency legs | — |
| `Treasury { InternalTransfer }` | Dr / Cr `Intercompany.<firm>`, eliminated at the consolidated perimeter | Settlement | Both firms' cash views | — |
| `NonCashResolution { Offset \| Netting }` | Dr `Payable.<party>` / Cr `Receivable.<party>` for the matched amount, both directions citing one pair ID | Settlement | — | — |
| `NonCashResolution { WriteOff }` | Dr `Expense.BadDebt` (or the allowance family under `Credit`) / Cr `Receivable.<party>` | Accrual | — | — |
| `NonCashResolution { Dispute \| Correction }` | Dispute: reclassify to `Receivable.Disputed`. Correction: the exact reverse of the cited application | As the original | — | — |
| Unpriced `UsageEvent` (no applicable instrument, pricing table above) | None | — | — | R-1 statistics and metric-engine drivers; never posted (FD-FA-RAIL-4 interim, §23.5.4) |

- **Aggregation.** Each (account, side, dimension tuple) folds to one detail row. Its `source_digest` is the MMR root of the event slice behind it, so an auditor can descend from an FA leg to every typed event by digest (mining §21.3.4 pattern).
- **Maintainer is a detail dimension where admissible** (CF-06). It is a dimension when the maintenance family assigns cost responsibility (joint facilities, trackage-rights maintenance shares, contractor work) and the book has a place for it: `party` for another legal entity, a chart leaf for an internal maintainer. A registry row (`registries/posting_dims.toml`, DESIGN) decides admissibility per family. Otherwise the maintainer stays inside the MMR-folded detail only (OPEN-FA-4).
- **DESIGN · Deterministic overflow partitioning.** If a summary exceeds 128 rows, 32 legs or 8 KiB, `summarize` packs canonical, individually balanced source posting groups into parts *before* folding their detail rows. It uses the declared dimension order (`order`) where that preserves balance, packing canonical-ID-sorted values greedily. Each part is checked against the pinned FA encoder and validator for balance, unit and entity rules, rows, legs and bytes, and exact event membership and gross-leg conservation are checked across parts. `summarize` stays a pure function of the group *set* and the policy version, so event order cannot change the result, and the parts fold exactly to the unpartitioned total (PO-FA-4). An indivisible group that cannot fit returns a typed workpaper exception, never a truncation.
- **Why balanced groups first.** Splitting gross rows by party can put a debit in one part and its credit in another, so a part fails FA admission even though the summary as a whole balances. Re-running the partitioner after a timeout can also turn `p1of2` into `p1of3`, and changing the posting principal has the same effect: FA would then see a different identity for arguably the same obligation. FA's external-subledger path also tracks feed and batch consumption (`external_subledger.rs:704`), so rebuilding a Workpaper under a new feed key would defeat that protection. Freezing the event cut, the balanced parts and the FA identities before submission closes all three gaps, extending the B8 saga and CF-06 without adding another GL.
- **DESIGN · Idempotency key grammar.** Keep `frr1:<book>:<slot_kind>:<entity>:<family>:<period>:p<k>of<n>:g<gen>` (B5 §9.11 item 5, extended with the part index). FA's identity rule is vid = H(book ‖ principal_scope ‖ idempotency_key) (R3 §1.3), so a duplicate post is a point conflict. The entire `PostingManifest` is persisted before the first FA call, and both transports resume the same prepared bytes, principal and feed and batch identities. An identical retry recovers the recorded outcome; changed content at the same identity is a conflict. `gen` increments only through a supersession record. Late source events and partition changes enter an explicitly reviewed correction or supersession, after the prior generation has a verified disposition.
- **DESIGN · Publication (r5, review D item 10).** Use an atomic same-book `PostBatch` only for the binary, transport and member shape whose GATE-FA-5 receipt proves atomic conformance. Use the independently admitted per-part transport when applicable, persisting each disposition and exposing incomplete slots until every expected receipt verifies. An ambiguous batch first needs verified disposition of its submitted members under §23.5.3. Keep one live generation per logical slot. An accepted partial generation blocks a replacement `Original`. (r4 allowed `PostBatch` "where GATE-FA-5 proves the pinned path supports the intended members", which an all-green gate reading could not distinguish from a per-part path.) **FACT** (FA code read-only at `a9b50b3e`, 2026-11-28): `crates/fa/src/settlement_group.rs` defines `SettlementGroupRequest { proposal, payments }` and a `PreparedSettlementGroup` described as an "exact in-memory review, NOT an authorization or posting certificate"; preservation on the rail subprocess path still needs a FA-RAIL-ACC run.
- **Prohibited granularity.** Shipment-, car- and train-level postings are refused at the bridge (G-FA-1, was B5 G-RAIL-FA-1). Per-shipment posting at Class I scale would need about 81 days of single-writer time per year (GB-FA-1).

### 23.5 The bridge (`frr-fa-bridge`)

#### 23.5.1 Transport and book topology (DESIGN; mining §21.3.1–21.3.2 pattern)

- **Primary path:** `fad` hosts each book with its writer lease, and the bridge calls `fa --json` robot verbs as a subprocess. **Fallback:** a signed intent outbox fed to `fa post --dry-run` then `fa commit --plan`, with identical intent bytes and keys on both paths so switching cannot double-post.
- Neither `fmine-fa-bridge` nor `frr-fa-bridge` exists (E016). The bridge is built so mining can lift it: one shared envelope schema as data, not a shared crate (B5 §9.11 item 5).
- **Book topology.** One book per (legal-entity functional-currency group × basis), with `legal_entity` balancing (R3 §1.7, §3.1). A management-basis book carries Memo and Statistical accounts for maintenance debt and replacement cost (pack part 20; `registries/account_types.toml` lists Memo and Statistical). Gym certification uses one fresh book per (sampled episode, firm).

**Why a subprocess, and why FA stays out of training (DESIGN; B8 §5; CF-06).** Before round 2 these reasons were scattered across §23.3, GB-FA-1 and §34 (validation round 1). Three structural reasons decide it, and none depends on a throughput number:
1. **Training needs a pure fold.** D0 determinism and replay require every training step to be a pure function of the event stream (CF-06; §15.1). A posting call into a stateful book with its own idempotency and period law is not.
2. **One writer per book.** FA serializes each book behind one writer (R3 §3.7, §23.3; `fad`'s writer lease, primary path above). Thousands of parallel worlds would contend for writer leases or need one book per world-firm. The certification lane accepts that cost only on a sample.
3. **FA's pinned toolchain.** **FACT** (FA `rust-toolchain.toml` at `47a8b993`, read round 2): `channel = "nightly-2026-08-31"`. Embedding FA books would put FA's nightly toolchain and its exact pins into the `frr` build (R3 §3.7). A subprocess at a pinned rev keeps zero FA crates in the Cargo graph (E014) and lets FA move on its own schedule. Embedded books stay in conformance tooling only (§23.3).

The throughput argument points the same way but is weaker than round 1 stated. A-FA-1's 0.5 s/post is an assumption, not a measurement (MF-7), so GB-FA-1's 81 single-writer days are HYPOTHESIS until T-ECON-9 and FA-RAIL-ACC-16 measure the writer path. H-008 stays refuted on the three structural reasons alone. A fast measured writer would change the M2 certification sample size, not the seam (GB-FA-1 "Flip").

#### 23.5.2 Evidence triple, made assertion-specific (amended r7, DR P-08)

Every summary entry in a real book cites three things: (1) the `frr` `Workpaper` (grade `Generated`); (2) the support each of its declared assertions needs; and (3) an independent human `Reviewed` attestation. The attestation names the assertions and the registered controls it checked. A human review never substitutes for missing underlying support. A summary lacking (2) or (3) for any assertion is held in `Prepared` and never committed (G-FA-3). Only the affected posting or claim waits.

- **Assertions per family (DESIGN).** Each posting family (§23.4.3) declares the financial assertions it must support and the evidence or control paths admitted for each: occurrence, completeness, rights and obligations, valuation, classification and cutoff.
- **Evidence attributes.** Origin (self-sourced or not), independence, directness, freshness and relevance are separate attributes. A document unrelated to the asserted fact satisfies no control, whatever its origin. An unrelated bank statement supports no depreciation assertion.
- **Two admitted paths.**
  - *Counterparty facts* (interline divisions, car hire, settlements, fuel invoices) keep a mandatory non-self-sourced counterparty document relevant to the exact cycle and components, plus the review.
  - *Internally generated facts* (depreciation, internal capitalization, reserves, payroll) may use an independently controlled internal-record path: source-data lineage, reconciliation to the controlling record, and segregation of preparation from review.
- **Reuse.** Evidence admitted earlier is reused for assertions it still supports, such as a historic asset invoice for cost basis. No new-period document is required merely because a recurring summary posts.

```rust
pub struct AssertionSupport { pub assertion: FinancialAssertion, pub items: Vec<SupportItem>, pub attested: Option<Blake3 /* Reviewed attestation */> }
pub enum FinancialAssertion { Occurrence, Completeness, RightsObligations, Valuation, Classification, Cutoff }
pub struct SupportItem { pub evidence: EvidenceRef, pub origin: EvidenceOrigin, pub independent: bool, pub direct: bool,
                         pub as_of: CivilDate, pub relevance: PremiseRef /* why it supports this assertion */,
                         pub control: Option<ControlRef> /* the registered control it evidences */ }
pub enum EvidenceOrigin { SelfSourced, Counterparty, ThirdParty, ControlledInternalRecord { lineage: Blake3 } }
```

**Why assertion-specific, and why still both.** Mining's G-BULL-2 accepts either a document or a review. A railroad's large summaries (interline divisions, car hire) have counterparty statements as natural non-self-sourced documents, so requiring one there costs little. Requiring a review as well keeps an agent-prepared summary from reaching a real book on counterparty paper alone.

r6 required "at least one non-self-sourced document" for every family. That tests document origin, and origin does not establish the support for each assertion:
- two depreciation workpapers can cite the same relevant historic invoice while one substitutes a rate or omits an asset;
- a bank statement supports a cash movement but not a capitalization judgment.

The review load is measured by A-FA-4. If it binds, the relaxation is per family and recorded, never global, and it never relaxes relevance or completeness. In the certification lane the evidence is synthetic and the books are disposable, so those certificates support claims about the gym's accounting only.

**Source note (HYPOTHESIS).** The R7 review cites PCAOB AS 1105 ¶¶.06–.10A for the same control principle: reliability depends on source and circumstances, company-produced information needs evaluation of its accuracy and completeness, and so does external electronic information. D7 could not read it, because pcaobus.org returned a Cloudflare challenge (HTTP 403) to a plain client on 2026-11-28. AS 1105 governs PCAOB audits; it does not govern every railroad book, and the rule above rests on its own control-design argument.

**Fixtures (PO-FA-14).**
- *Counterparty path:* a relevant interline statement supports its exact cycle and components; unrelated outside paper does not.
- *Internal path:* a depreciation summary reuses a historic external asset invoice for cost basis, while the registered rate, population-completeness and current-period controls supply their own evidence. With those satisfied it passes.
- *Failures:* a substituted rate, an incomplete asset population or a missing reviewer fails even though the invoice is present.
- *Receipt:* the receipt shows which assertion each item supports.
- *Named mutant:* `origin-only` accepts any non-self-sourced document and must fail the unrelated-bank-statement case.

#### 23.5.3 The posting-slot automaton (lifted from mining §21.3.4)

```text
Planned ─prepare─▶ Prepared{workpaper_digest, payload}
  ─import─▶ Imported{doc_oid} ─review─▶ Reviewed{attestation_vid}
  ─dry-run─▶ Planned@FA{plan_digest} ─commit─▶ Committed{EntryRef, cert}
            │exit 3/7 ─▶ Refused{FA-REF-nnn}   (human triage; never auto-modify)
            │exit 6   ─▶ Replan | ALARM (idempotency conflict ⇒ frr bug)
            │timeout  ─▶ Indeterminate ─verify by pinned identity─▶ Committed | ProvenAbsent | Indeterminate
Committed ─recompute differs─▶ Drift ─▶ Replace (open period: Reversal + Replacement, g+1)
                                    └▶ Adjusting EstimateChange (closed period, new slot)
```

**DESIGN.** One token per logical slot and at most one live `Original` per manifest part (PO-FA-2). A timeout never returns a slot to `Planned`: a writer that may still publish leaves it `Indeterminate` until FA shows the part `Committed`, or until a verified FA read plus a fenced or drained writer proves it absent. Recovery publishes any intended missing parts at most once and preserves every previously published part, Workpaper and receipt (PO-FA-3). A stale FA plan can be refreshed against the same approved intent only if its admitted effects still match; otherwise it needs a new dry run (`registries/verbs.toml`, `post` usage).

#### 23.5.4 Interim postures while upstream asks are pending

Each posture is correct before and after its ask lands (mining §21.3.6 rule).

| Ask | Interim posture | Switch-over |
|---|---|---|
| MXN (FD-FA-RAIL-1) | Mexico in decision economics only; no Mexican FA book | First open period after the unit has landed on the `frr` pin (GATE-FA-3's definition); no back-posting. Real books switch prospectively. A certification episode that began before the landing is replayed whole into a fresh book on the new pin, so the rule never splits an episode (r5, fresh-eyes §1.6 item 11) |
| Statistical units (FD-FA-RAIL-4) | R-1 statistics (car-miles, GTM, train-miles, gallons) stay in `frr` reports, not FA | Only if statistics move into FA |
| Group depreciation and `FixedAsset` (FD-FA-RAIL-5) | `frr` computes rate × average gross plant per property account and vintage; one Adjusting summary per property account per month with a Workpaper (EV-029) | FA's family becomes the computation; `frr`'s becomes an oracle cross-check |
| Party kind `Carrier`, document kinds (FD-FA-RAIL-8) | `Counterparty` parties; `Other` + `Workpaper` documents | New kinds apply prospectively |
| Cross-book consolidation and pairing (FD-FA-RAIL-9) | `frr` computes consolidated figures citing FA certificates; pending-pair state for two-book settlement (§23.6) | `frr`'s computation becomes an oracle cross-check |
| Leases (FD-FA-RAIL-10) | `frr` lease engine computes ROU and liability amounts; monthly Adjusting summaries; labeled `projection-only` in the IFRS and US GAAP projections | FA's family takes over |

#### 23.5.5 Acceptance suite (GATE-FA-5; run against the pinned FA rev)

FA-RAIL-ACC-01…13 lift mining's FA-ACC-01…13 unchanged: envelope and exit dictionary; idempotent replay; same key with different members (exit 6); external Workpaper with 128 rows, 129 rows and a non-folding summary; Agent-profile refusal on trunk; closed-period Original refused and Adjusting with approval accepted; `fa replay` byte identity; bundle tamper detection; scale at 10⁵ entries; lease contention; daemon kill between dry-run and commit over 1,000 LabRuntime seeds; `PostBatch` of summaries. Railroad additions:

| ID | Test | Pass |
|---|---|---|
| FA-RAIL-ACC-14 | Two-book fault: commit side A, refuse or interrupt side B, resume by key (C-B5-03 `evidence_to_confirm`) | Each book, open items, statement subtotals and the pair state are correct; no certificate issues (GB-FA-2) |
| FA-RAIL-ACC-15 | For splittable groups, exercise 128/129 rows, 32/33 legs and 8,192/8,193 encoded bytes; permute event order; include a debit/credit pair split by party | Identical balanced parts, exact gross totals and event membership. A forced oversized indivisible group returns the typed refusal |
| FA-RAIL-ACC-16 | Ten-year monthly synthetic railroad book, per jurisdiction (US, CA; MX on a candidate pin that registers MXN, for GATE-FA-3), at several book sizes holding payload and environment fixed, plus a separate payload-size sweep, on the registered allocation (MF-4, ID-44) | Within 8 h per book (KILL-FA-1 threshold, HYPOTHESIS until measured); preparation and codec cost, direct FA publication, end-to-end bridge publication and verification timed separately on the pinned binary; durable committed parts and certified episodes counted, including failures and retries |
| FA-RAIL-ACC-17 (r5, review D item 10; was "an MXN-denominated summary before FD-FA-RAIL-1") | An MXN-denominated summary against the legacy pin lacking its registered unit, plus the same native-unit fixture on a candidate pin with MXN | Legacy pin: refusal with no postings. Candidate pin with MXN: verify exact native units and replay on the local disposable book, then require GATE-FA-3 for jurisdiction qualification. Neither path silently converts the amount |
| FA-RAIL-ACC-18 (new; extended r5, review D item 4) | Multipart and ambiguous outcomes: kill after FA commit before the receipt is read; retry through the fallback transport; interrupt a multipart side; race a retry against compensation; deliver a delayed receipt after the deadline. Also publish A1 and B1, refuse A2 and leave B2 in flight at the deadline | No duplicate or lost part; the slot stays `Indeterminate` until verified; recovery preserves every published part, and no certificate issues while any outcome is indeterminate. Exercise reviewed completion without republishing A1 or B1, and reviewed void with neutralization of every published part, including B2 if its receipt arrives late (PO-FA-2, -3, -5; GATE-FA-6; BD-0210 runs the fault, BD-0211 carries one end-to-end lineage through it) |

### 23.6 Two-book settlement (C-B5-03)

**The problem.** An interline settlement, a car-hire net settlement or an intercompany charge has two sides in two books. B5 required equal settlement digests and a shared settlement ID before posting both sides (B5 §9.11 item 5). B7 showed that equal digests prove agreement on *intent* only: one book can commit while the other refuses or is unavailable, and trial-balance equality on happy-path samples cannot see that distributed state (C-B5-03). FA has no commit-time cross-book pairing (R3 §1.7, `fa-76hy`), so atomic commit across books is not available.

**The design (DESIGN; amended per B8 §1.5).** A durable saga with a pending-pair state, receipt-based reconciliation and reviewed compensation.

```rust
pub struct PendingPair {                           // persisted in frr-store before any FA call
    pub settlement: SettlementId, pub digest: SettlementDigest,   // both carriers' settlement digests, equal at open (§22.9)
    pub sides: [PairSide; 2], pub state: PairState,
    pub version: u64,                                        // every transition is a compare-and-set on this version
    pub deadline: CivilDate, pub log: Vec<PairTransition>,
}
pub struct PairSide {                                        // was { key, slot, receipt: Option<VerifiedReceipt> }
    pub book: BookId, pub manifest: PostingManifestRef,      // §23.4.3: frozen parts, keys, principal, feed and batch identity
    pub parts: Vec<PartVerification>,                        // one per manifest part
}
pub struct PartVerification { pub part: PreparedPartRef, pub slot: SlotState, pub outcome: PartOutcome }
pub enum PartOutcome {
    NotSubmitted, Verified(VerifiedReceipt),
    ProvenAbsent { basis: AbsenceProofRef /* verified FA read + fenced or drained writer for that submission */ },
    Indeterminate,                                           // submitted; outcome not yet proven either way
}
pub struct VerifiedReceipt { pub entry: FaEntryRef, pub certificate: FaCertificateRef, pub how: ReceiptCheck,
                             pub checked: ReceiptBinding /* book, principal, intent digest and generation all match */ }
pub enum PairState {
    Open,                                           // both sides Planned
    Prepared,                                       // both sides Planned@FA; plans retained
    OneCommitted { side: u8 },                      // durable; never reported settled, never certified
    Indeterminate { verified_side: Option<u8> },    // a side may still be in flight; never compensated on a guess
    BothCommitted,                                  // receipts not yet verified
    Settled,                                        // complete verified receipt set for both sides: the only certifiable settlement
    CompensationRequired { failed: Vec<PreparedPartRef> }, // publication facts come from both sides' PartOutcome rows
                                                    // (r5, review D item 4: was { committed: u8, failure: SideFailure }, a whole committed side)
    CompensationProposed { plan: CompensationPlanRef },    // complete the missing parts on the same agreement, or reverse every published part
    Compensated { receipts: Vec<VerifiedReceipt> },        // human-reviewed; ends Settled or Voided; bound to the original pair
    Voided { neutralization: Vec<VerifiedReceipt> },       // its own lineage; can never certify a settlement
}
// r5 (CO4-I6-3, type lint): the §23.5.3 slot states and the receipt-check vocabulary named above.
pub enum SlotState { Planned, Prepared { workpaper: Blake3 }, Imported { doc: Blake3 }, Reviewed { attestation: Blake3 },
                     PlannedAtFa { plan: Blake3 }, Committed { entry: FaEntryRef, certificate: FaCertificateRef },
                     Refused { code: u16 /* FA-REF-nnn */ }, Indeterminate, ProvenAbsent, Drift }
pub enum ReceiptCheck { ReadByKey, Replay }
pub struct ReceiptBinding { pub book: BookId, pub principal: PrincipalScopeRef, pub intent: Blake3, pub generation: GenerationId }
pub struct PairTransition { pub from_version: u64, pub to: PairState, pub at: Tick, pub cause: EvidenceRef }   // compare-and-set log
```

1. **Open.** Each firm's settlement engine (`frr-interchange::settle`, §22.9) computes its `SettlementStatement` and its `SettlementDigest`. The statement covers divisions, car hire, haulage, trackage rights and switching, under the `SettlementId` derived from the agreement, cycle and ordinal. Round 2 said "division engines" and left the ID and digest undefined (fresh-eyes Flow A item 12). The pair opens only if the digests are equal, and it is persisted before either side is planned. Unequal digests open no pair; the line-level difference by `ChargeComponentRef` and revision goes to the dispute path, so one challenged component does not move the whole charge into dispute (r5, fresh-eyes §6 fix 7; r4 keyed it by `ChargeId`, which cannot separate linehaul, FSC and division lines of one charge, §22.9).
2. **Commit each side** through its own slot automaton (§23.5.3), one manifest part at a time or as an admitted `PostBatch`. Each part's receipt is the FA entry reference plus certificate.
3. **DESIGN · Reconcile by manifest, never by local belief.** After a crash, timeout or restart, each expected FA receipt is read from FA by its pinned identity and verified against book, principal, intent and generation. Every transition is persisted with a compare-and-set on the pair version. One verified side and a potentially in-flight opposite side remain `Indeterminate`. A timeout plus an empty lookup is not an absence proof while the writer could still publish: absence needs a verified FA basis and a fenced or drained writer for that submission. Local state alone never moves a pair to `Settled`.
4. **DESIGN · Compensate only under review (r5, review D item 4).** A deadline opens a work item. Fence or drain submissions for both manifests before compensation, then verify every potentially published part. Any remaining ambiguity keeps the pair `Indeterminate`. An incomplete, definitively resolved pair enters `CompensationRequired`, including when both sides partially published (A1 committed, A2 refused, B1 committed, B2 resolved). A human reviews the complete receipt set and evidence triple. The plan either completes missing logical parts against the same agreement and digest, with approved replacement lineage where needed (a corrected re-post at `g+1`), or reverses every published part in both books. Recheck the receipt set and its fence at execution, so the bridge can never reverse a real posting while the other side is still committing. Every completion or reversal receipt binds its original part, and the bridge never reverses automatically. (r4 assumed one whole committed side and one failed side: with partial posts on both sides, reversing one book left an unmatched posting in the other, and restarting either manifest could post an original twice.)
5. **DESIGN · Certify a terminal disposition** (G-FA-4). `Settled` requires a complete verified receipt set covering both agreed manifests, with any reviewed replacements linked to the original parts and the same agreed gross obligations and net. Changed economic terms require a distinct §22.9 statement. `Voided` requires verified neutralization of every published part and a definitive disposition of every remaining part; its lineage cannot certify a settlement. Any other state fails PO-FA-5 for a sampled-episode certificate.

**Why a saga and not something simpler.** "Post both and hope" is the failure B7 constructed. Posting both sides into one book is impossible across legal entities with different functional currencies (one functional currency per book; R3 §1.7). Waiting for FA's commit-time pairing puts an unscheduled upstream ask on the M2 path. The saga is correct on the FA that exists, and when `fa-76hy` lands it remains correct, with FA's pairing as a cross-check.

**DESIGN · Where it runs.** In training, both firms' sides derive from the same recognized agreement, because truth is one event stream; open balances then resolve, and cash moves only on the simulated payment event (§23.4.1). The pending-pair machinery runs in the certification lane (two sampled firms, two fresh books) and in every real settlement whose two books are both under an admitted controller (`ControlledTwoBook`, below). Accounting publication and cash payment have distinct receipts and times. (r7, DR P-07: was "and in every real book".)

**DESIGN · Settlement topologies (r7, DR P-07).** A normal deployment is often not two controlled books. The partner controls only its own ledger, the counterparty may run another accounting system, and access to the counterparty's postings may not be granted. Three things are different claims here: agreement on a settlement statement, an actual bank payment, and a certificate for a ledger. Each settlement therefore declares its topology at open:

```rust
pub enum SettlementTopology {                                 // r7 (DR P-07); declared per SettlementId at open
    ControlledTwoBook { books: [BookId; 2] },                 // both ledgers under an admitted controller: the PendingPair saga above
    FederatedAttested { local: BookId, counterparty: PartyId, key: AttestationKeyRef },   // the counterparty signs statements
    LocalOnly { local: LocalLedger, counterparty: PartyId },  // local evidence only; no attestation channel
}
pub enum LocalLedger { Fa(BookId), External { system: String /* the partner's own system; frr posts nothing */ } }
pub struct SettlementStatus {                                 // four independent states; none implies another
    pub local_book_posted: Option<VerifiedReceipt>,           // LocalBookPosted
    pub statement_agreed: Option<StatementAgreement>,         // StatementAgreed
    pub payment_confirmed: Option<PaymentEvidence>,           // PaymentConfirmed: a bank reference or the CashMoved receipt
    pub bilateral_certified: Option<FaCertificateRef>,        // BilateralBookCertified: ControlledTwoBook only, from PairState::Settled
}
pub enum StatementAgreement { EqualDigests { digest: SettlementDigest }, Attested(CounterpartyAttestation) }
pub struct CounterpartyAttestation { pub settlement: SettlementId, pub revision: u32,
    pub components: Vec<(ChargeComponentRef, Blake3)>,         // component-level statement lines (§22.9)
    pub signer: PartyId, pub signature: Blake3, pub issued: Tick, pub expires: Option<Tick> }
pub struct PaymentEvidence { pub transfer: Option<CashTransferRef>, pub bank_reference: Option<EvidenceRef>, pub amount: Money }
```

- **`ControlledTwoBook`.** The saga above runs unchanged and is the only topology that can earn the two-FA-book certificate.
- **`FederatedAttested`.** It uses immutable component-level statements and signed counterparty attestations. Disagreement and late correction work at `ChargeComponentRef` granularity through §22.9's dispute path, and each correction is a new attestation revision. The design can later carry privacy-preserving matched manifests without sharing commercial ledgers.
- **`LocalOnly`.** The local firm posts its own valid receivable or payable and reports a reconciled payment from its own evidence.
- **Control boundary.** Compensation commands (`CompensationProposed`) operate only on books the topology controls. Counterparty evidence establishes the fact it attests to. It confers no local write capability and claims no FA certification for the counterparty's book (G-FA-11).
- **Bad attestations.** A forged, stale or expired attestation is refused without blocking unrelated local postings.
- **Fixtures (PO-FA-15).**
  - *Three modes:* run the same interline month under `ControlledTwoBook`, `FederatedAttested` and `LocalOnly`, the last with an external local ledger. The local ledger and the cash reconciliation succeed wherever the mode supports them, and only `ControlledTwoBook` earns the bilateral certificate.
  - *Counterexample:* a CAD settlement where the partner books in FA and the other carrier sends only an authorized statement and a bank reference. The r6 `PendingPair` could not represent it without inventing a second `BookId`.
  - *Named mutant:* `reverse-uncontrolled` emits a reversal for the counterparty's book and must fail.
  - *Bad attestation:* a forged attestation and a stale revision are refused, while an unrelated local posting still commits.
- **Milestone.** Synthetic fixtures at M2 with GATE-FA-1. Real use comes with the partner branch (M-P), where the partner's counterparty is rarely on FA.

**DESIGN · Cross-currency pairs (r5; fresh-eyes §3 #13).** The pair's digest is over the statement in its agreement currency (§22.9), and each side's FA intent carries its transaction-currency legs plus its own remeasurement under the pinned `FxReceipt`. **Which rate (DESIGN; r6b, R6 fresh-eyes #9).** In a synthetic world, each §14 world card carries a dated synthetic `FxRate` path as a world parameter (`FxRateKind::DailyReference`, under a registered `ConversionLawId`), so no Test Track pair needs a real series. On real data, Paymaster selects, for the remeasurement purpose only, the Bank of Canada daily rate (SRC-CA-023) for USD–CAD and the Banco de México FIX column (SRC-MX-012) for USD–MXN, each as `DailyReference` on the observation date with its publication cut (D9 §32.3), subject to Waybill's use review of those rows. A missing eligible value refuses with `MissingRate`. BD-0228 (USD–CAD, M3) and BD-0313 (MXN remeasurement) cite this rule. M2 certification excludes cross-currency pairs: GATE-FA-1 and GATE-FA-2 certify same-currency pairs, with US and CAD measured separately (BD-0212). A USD–CAD pair is PO-ECON-12's M1 truth-fold fixture, and it becomes a certification case at M3 with multi-carrier interchange (spine §9), when each book's remeasurement entry is checked to the cent against the same `FxReceipt`. Cross-book consolidation and translation stay FD-FA-RAIL-9.

### 23.7 Sampled certification and per-jurisdiction gates

- **Sampler.** Each week the certification lane draws episodes stratified by world family, firm type and jurisdiction, replays each firm's truth event stream through `summarize` and the bridge into fresh FA books, and compares trial balances, scoped statement lines and applicable open-item roll-forwards to the cent (PO-FA-1). A one-cent rounding-law difference is planted in a control episode and must be caught (T-ECON-10, was B5 T-010).
- **Sampled scope is reported.** Every certification report states the number of episodes, jurisdictions, world families and the share of truth cash covered, so "certified" never silently means "certified on the easy cases" (C-B5-03).
- **Gates are separate per jurisdiction** (B8 §1.5). GATE-FA-1 (US) and GATE-FA-2 (Canada) measure throughput and conformance independently. GATE-FA-3 (Mexico) needs the MXN unit row first.
- **Kills are separate too.** A US or Canadian throughput failure triggers KILL-FA-1 for that jurisdiction only; an absent MXN unit triggers KILL-FA-2. Removing Mexico is never the response to a US/CAD throughput failure, because it cannot improve that replay (C-B5-03). PO-FA-6 tests the independence.
- **Shortline-1 (B8 §4.1).** In M1, Shortline-1's management cash reporting comes from the projection with no FA dependency (GATE-FA-7, which defines the statement). Certification of Shortline-1 episodes starts in M2 (spine §9).
- **WP-61 work (r5 hand-off, delivered by I6; fresh-eyes §6 fix 9; placements per CO5-I6-1 (a), r6).** BD-0255 is a gate bead, and its producers are now beads: the Mexican books and chart import (the OPEN-FA-7 default topology) and the `frr-fa-bridge` native MXN amounts and remeasurement are BD-0312 and BD-0313 (WP-61); Mexican episodes run on `gen:shortline-mx/v1` (D4 §14.4), built by BD-0308 in WP-55 (r5 wrote WP-15 after CO5-I2-2, which would close a WP cycle; WP-61 is optional under the M5 exit); pack part 15 and the art. 232-B row (§26.6) are BD-0314 (WP-55); and the M5 analytical MXN close that BD-0256 shows is BD-0315 (WP-62). The FD-FA-RAIL-1/-9 ask tracker, on the pattern of Rail Mill's BD-0239, is BD-0311 (WP-41) and files the "landed" evidence GATE-FA-3 reads; BD-0275 reads its record at the cutoff without a blocking edge (§44.4 rule 23). BD-0255's acceptance fails on a missed threshold rather than recording a gap.

### 23.8 The railroad domain pack (B5 §9.11, refining R3's 19 parts into 21)

Tier A is needed by M2 (honest gym KPIs and the certification lane), Tier B by M3–M4, Tier C when the jurisdiction or entity type is in scope (B5 §9.11).

| # | Part | Tier | `frr` computes | FA records via | Blocker / interim |
|---|---|---|---|---|---|
| 1 | Chart (USOA function × object leaves), dimension map, Canon rules, StatementDefinitions | A | — | `fa chart` import, dimensions, custom statements | None; USOA numbering to verify (OPEN-FA-6) |
| 2 | Freight revenue and in-transit (ASC 606) | A | In-transit share from `Revenue.earned` | Original summaries + Adjusting accrual with Workpaper | Method is a policy object (HYPOTHESIS) |
| 3 | Interline divisions and settlement | B | Division engine; pending pairs (§23.6) | Party AR/AP, `settles`, `settlement_group` (`crates/fa/src/settlement_group.rs:1–8`) | FD-FA-RAIL-8, -9 |
| 4 | Car hire (per diem, mileage) | A | Car-hours and car-miles per owner class | Party AP/AR summaries (≤ 128 owners per part) | FD-FA-RAIL-8 |
| 5 | Demurrage and accessorials | A | Demurrage engine (§22.8) | Summaries in the gym; invoice-level AR in real mode is OPEN-FA-1 | FD-FA-RAIL-8 |
| 6 | Fuel surcharge and fuel inventory | A | FSC with index lag; true-up | Revenue leaves; inventory lots | FD-FA-RAIL-7; interim Workpaper citing the series digest |
| 7 | Contracts: incentives, rebates, shortfalls | B | Variable consideration | Accrue/Defer + Adjusting EstimateChange | None |
| 8 | Group depreciation and study register | A | Rate × average gross plant per account and vintage; retirements at original cost to reserve | One Adjusting summary per property account per month | FD-FA-RAIL-5, -6 |
| 9 | Capital programs and units-of-property capitalization | A | AFE/CIP from §25; UoP policy object | `project` dimension; CIP → in-service Reclassification | None |
| 10 | Leases (locomotives, cars) | B | ROU and liability engine | Monthly Adjusting summaries | FD-FA-RAIL-10 |
| 11 | Casualty reserves (FELA, environmental, derailment) | C | External actuarial and environmental estimates | Accrue + EstimateChange + Workpaper | FD-FA-RAIL-16 |
| 12 | Labor, RRTA/RUIA, pension/OPEB | C | External payroll summaries | Summaries; AOCI leaf | FD-FA-RAIL-14 |
| 13 | Joint facilities, affiliates, pools | B | Joint-facility billing (maintainer dimension); equity pickups | Party; single-book consolidation | Shared with mining FD-FA-13 |
| 14 | Canada MRE | C (CA) | §26 entitlement, excess, penalty and payment schedule, with a forecast-to-determination true-up | A named, reviewed accounting policy and Workpaper for recognition (for example a revenue-contra Adjusting entry, `EFFECTIVE BETWEEN` crop year); the actual payout to the Western Grains Research Foundation is a separate cash event | FD-FA-RAIL-12 |
| 15 | Mexico concession, duty, PTU, remeasurement | C (MX) | Duty accrual and dated obligation from §26.6 (art. 232-B baseline, r5); PTU treatment and remaining title-specific premises under OPEN-REG-6; remeasurement under the OPEN-FA-7 default | Accrue/Adjusting | **FD-FA-RAIL-1 (MXN)** for certification |
| 16 | STB R-1, CBS/QCS, wage forms | B | Money from FA custom statements; statistics from `frr` | Custom StatementDefinitions | FD-FA-RAIL-11; FD-FA-RAIL-4 only if statistics move into FA |
| 17 | URCS and revenue adequacy | B | URCS engine (R, §22); ROI vs cost of capital | Reads certificates; posts nothing | None |
| 18 | Metric engine | A | §23.9 | Reads certificates | None |
| 19 | Close orchestrator and controls | B | About 20 tasks (R3 §3.4) | Two dependent CloseRuns of ≤ 16 tasks | OPEN-FA-5 |
| 20 | Management book: maintenance-debt memo, replacement-cost register, economic depreciation | A | Condition models (§18) → maintenance-debt PV; MEA replacement cost | Management-basis book, Memo/Statistical accounts | None |
| 21 | Certification lane and projection conformance | A (gym) | `project`, sampler, replay | Fresh FA books per sampled episode | FD-FA-RAIL-2 at volume |

### 23.9 The metric engine

**Doctrine (mining §21.6 pattern).**
- One authority per number: FA owns certified actuals; `frr` owns physical drivers, plans and metric definitions.
- One function, two inputs: `kpi(rules_version, inputs)` runs identically on plan quantities × driver rates and on certified actuals (PO-FA-8, the pattern of mining PO-PUSH-9).
- Variants are named adjustment layers with reason codes. A reported gap that cannot be decomposed into named layers is a refusal (G-FA-9, the pattern of mining G-BULL-3).
- **DESIGN · Variance bridges.** Variance bridges cover revenue quality and the OR walk:
  - Apply the log-mean Divisia index to matched cells where every factor is positive, or where a documented limit case defines the term.
  - Wherever a factor comparison is undefined, carry the item as a named signed contribution: lane entry and exit, sign changes, contra-revenue and nonrecurring items (for example property gains).
  - Use the variant registry to keep each amount in exactly one contribution.
  - A zero or inadmissible OR denominator yields an undefined ratio, reported together with the underlying extensive amounts, which stay usable. A zero numerator with an admissible positive denominator yields OR = 0, not an undefined ratio (round 3, review D item 10). In either case the extensive amounts are retained.
  - Assign display rounding by one versioned rule, so that the rendered bridge reproduces the base and comparison statements exactly (PO-FA-9).

  Round 1 called LMDI "exact and order-independent" without stating its domain. A lane with no prior volume has no prior unit price, so imputing a small positive amount makes the price effect depend on that arbitrary choice, and dropping the lane can hide a franchise loss.
- No KPI is an objective. K-EV is the objective and the reward (spine §7.11).

**DESIGN · Component and crate.** The metric engine is the `metric` module of `frr-ledger` (pure; spine §8 roles unchanged). It holds the `KpiDef` registry, `kpi(rules_version, inputs)`, the variance bridges below, the KPI price list and the KPI-to-foil registry. It reads plan quantities and driver rates, truth-stream drivers (including the statistics in §23.4.3's last row) or FA certified actuals, and it posts nothing. PO-FA-8 and PO-FA-9 test this module, so the WP-27 bead list needs a bead that builds it. That wiring belongs to the delivery owner (validation round 1).

**DESIGN · Bridge factor structure.** This structure is written out here; round 1 cited only "the pattern of mining PO-PUSH-10". Let L(a, b) = (a − b)/(ln a − ln b), with L(a, a) = a. Totals and cells are those declared by the `KpiDef` and its `rules_version`.
- **Revenue quality (K-RQ).** For each matched revenue cell c (a registered commodity group × lane class), R_c = V · s_c · p_c. Here V is total volume (carloads or revenue tonne-km, as the `KpiDef` declares), s_c is the cell's volume share and p_c is its unit revenue excluding FSC. Then ΔR_c = L(R₁c, R₀c)·[ln(V₁/V₀) + ln(s₁c/s₀c) + ln(p₁c/p₀c)], which gives the volume, mix and price layers. FSC revenue forms the separate fuel layer, split the same way into volume and FSC per unit.
- **Expense layers.** For each expense family j, E_j = D_j · u_j. Here D_j is the family's registered driver (gross tonne-km, car-days, crew starts or train-km) and u_j is its unit cost. Fuel is split further into GTM × litres per GTM × price per litre. Then ΔE_j = L(E₁j, E₀j)·Σ ln(factor₁/factor₀).
- **OR walk.** ΔOR = L(OR₁, OR₀)·[ln(E₁/E₀) − ln(R₁/R₀)], and ln(X₁/X₀) = ΔX / L(X₁, X₀) for X ∈ {E, R}. So any additive piece ΔX_k contributes L(OR₁, OR₀)·ΔX_k / L(X₁, X₀) OR points: positive for an expense piece, negative for a revenue piece. On the positive domain the LMDI layers sum exactly to ΔOR. The named signed contributions (entry, exit, sign change, contra-revenue, nonrecurring) enter by the same formula. The walk therefore closes whenever E and R are positive in both periods.
  - **Outside the positive expense domain (round 3, review D item 10).** If the `KpiDef` admits E but either period has E ≤ 0, and R is admitted and positive in both periods, the walk uses the symmetric arithmetic bridge. This is the average of the two orders of changing expense and revenue. Each expense piece contributes ΔE_k·(1/R₀ + 1/R₁)/2, and each revenue piece contributes −ΔR_k·(E₀ + E₁)/(2·R₀·R₁). Because 1/R₁ − 1/R₀ = −ΔR/(R₀·R₁), the pieces sum exactly to E₁/R₁ − E₀/R₀.
  - **Both paths.** Both include the named signed contributions, close to E₁/R₁ − E₀/R₀ before display rounding, and use the same versioned display rounding and variant registry.
  - **Undefined walk.** Only an inadmissible or nonpositive denominator R leaves the OR walk undefined, as above. The extensive bridge stays available.
  - **Worked example.** With (E₀, R₀) = (0, 100) and (E₁, R₁) = (20, 200), OR goes from 0 to 0.10. Expense contributes 20·(1/100 + 1/200)/2 = +0.15, and revenue contributes −100·(0 + 20)/(2·100·200) = −0.05, which closes to +0.10. Round 2 called both ratios undefined here, and the logarithmic form cannot be evaluated at E₀ = 0.
  - **Scope.** This changes a reporting calculation only. K-EV continues to consume cash under §28.4 (spine §7.11).

```rust
pub struct KpiDef {
    pub id: KpiId, pub rules_version: RulesVersion, pub formula: KpiFormula, pub basis: Basis, pub denominator: Denominator,
    pub role: KpiRole,
    pub pairs: Vec<KpiId>,            // metrics the cheapest gaming action degrades; ≥ 1 (G-FA-7)
    pub foils: Vec<FoilRef>,          // ≥ 1 registered foil (foil suite owned by §28)
    pub public_analog: Option<SourceRef>,
}
// r5 (CO4-I6-3, type lint): variants are the round-4 comment; the formula is a registered, versioned expression.
pub enum KpiRole { Objective, Reported, SoftConstraint, ServiceRequirement }
pub struct RulesVersion(pub u32);
pub struct KpiFormula { pub expression: Blake3 /* canonical expression over metric-engine drivers */, pub version: RulesVersion }
```

**Railroad KPIs and their pairs (DESIGN for the definitions; the gaming actions are HYPOTHESIS until the foil suite shows them; public analogs FACT where anchored).**

| KPI | Definition (DESIGN) | Public analog | Cheapest gaming action | Paired metric |
|---|---|---|---|---|
| K-EV economic value | §28.4: discounted truth cash (the cash-only view, §23.4.1) plus the registered terminal estimator (ID-19) | — | End-of-horizon deferral; redundant capex near the horizon (C-B3-03) | Terminal-value foils; signed incremental terminal contribution (PO-FA-7) |
| K-OR reported OR | OpEx / Revenue, GAAP projection basis | R-1, filings (E061) | Defer maintenance; drop marginal traffic; capitalize; cut locals | Maintenance-debt PV (part 20); retained share of the TLC-feasible market; K-EV |
| K-ORx OR ex-fuel and gains | (OpEx − fuel) / (Revenue − FSC revenue), excluding property gains (DR:100) | — | Inflate FSC; time property sales | K-RQ fuel layer |
| K-ORc condition-adjusted OR | (OpEx + annualized Δ maintenance debt) / Revenue ex-FSC | — | — (it is a pair) | — |
| K-VEL train velocity | Train-miles ÷ train-hours en route, by train type | EP 724 train speed by type (E086) | Hold trains at terminals or staging so that only moving time counts; cancel slow trains | Trains held (EP 724); K-CYC |
| K-TDW terminal dwell | Hours per car at a named terminal | EP 724 terminal dwell by named yard (E086) | Move cars off terminal limits to nearby staging (DR:154); skip classification | K-CYC (car-days wherever the car sits); cars not moved > 48 h (E086) |
| K-CDW customer dwell | Hours from actual or constructive placement to pull | — | Hold cars short of the customer under constructive placement | Demurrage dispute rate; K-ISP |
| K-COL cars online | Cars on line per day | EP 724 cars online (E086) | Push cars to connections early; return empties to owners prematurely | Receiving-capacity breaches at the neighbor (§22.9); car hire paid; revenue loads |
| K-TLN train length | Feet and cars per train, by type | — (HYPOTHESIS: not in the EP 724 list of E086) | Combine trains to cut crew starts | Departures per day; meet-delay externality (C3); trains longer than the sidings they meet on; K-OTD |
| K-GTE GTM per employee | Gross ton-miles ÷ average employees | R-1 Schedule 755 for GTM (E087); employee counts from wage forms are HYPOTHESIS (R3 §3.4 [DK]) | Cut crews, locals and maintainers; contract work out | Purchased services per GTM; K-ISP; maintenance-debt PV; HOS margin (§20). Safety exposure is a requirement, not a pair |
| K-FUE fuel efficiency | GTM per gallon | R-1 fuel statistics (R3 §3.3; schedule numbers unverified, R3 §3.8): HYPOTHESIS. The NEI route recovers inventory-allocated gallons only (C-B4-02) | Run slower and longer trains | K-VEL; K-CYC; K-OTD |
| K-OTD service reliability | P(delivered within 24 h of the original ETA) per lane over 12 weeks, borrowed from the vacated §1145.2 definition as a KPI only (EV-016); a versioned metric definition | EP 787 OETA metrics, a separate STB collection (R5 §5). **FACT** (STB PR 26-10, 2026-05-08): Class I weekly OETA and ISP reporting began 2026-07-08, each carrier may report a metric "consistent with the manner in which they track it in the ordinary course of business", and each files a methodology document. A comparison pins that carrier's methodology and time support | Drop hard lanes from the denominator; pad ETAs | Lane coverage; ETA padding (OETA − realized median transit); K-FR |
| K-ISP local service | Spot-and-pull success in window (§1145.2(e) definition); a versioned metric definition | EP 787 industry spot-and-pull (R5 §5; PR 26-10 as for K-OTD). The gym tests one common algorithm against the metric semantics each carrier actually reports | Cut local frequency | Frequency-cut mirror of the vacated 90% rule; K-CDW |
| K-CYC car cycle | Load-to-load days, counting every day the car is unavailable regardless of location | — | — (it is a pair) | — |
| K-CPU contribution per binding unit | Contribution per car-day, slot-hour or crew-start (GB-ECON-3) | — | — | C3 externality per unit |
| K-RQ revenue quality | LMDI split into price, mix, volume and fuel | — | FSC inflation | K-ORx |
| K-FR franchise | Retained share of the TLC-feasible market; exposure to shippers with limited alternatives is bounded from dated rights and feasible service chains (§22.7.2). R/VC above 180% is a jurisdictional threshold in a scoped rate proceeding (§26.5), not a measure of captivity | Scoped URCS R/VC side view where applicable | Harvest shippers with limited alternatives | Trend in access to feasible alternatives; demand response ranges (§22.7) |

**The KPI price list (mining §23.6 pattern; B5 §9.8).** Every KPI used as a soft constraint has a published shadow price with its validity range: "holding OR ≤ 60% in 2028 costs $Y of E[K-EV]". The Goodhart monitor (was B5 M-KPI-1) fires when a shadow price exceeds 5% of program E[K-EV]. The board sees the price; `frr` never adjusts KPIs on its own.

**The foil suite (T-ECON-7, was B5 T-007; GATE-FA-4).** Foils: defer maintenance; cut locals; drop marginal traffic; capitalize more; lease↔own swap; move cars off terminal limits; store locomotives; raise FSC; cherry-pick OETA lanes; end-of-horizon deferral; redundant capex and disposal near the horizon (C-B3-03). No registered foil may raise K-EV under sealed truth by more than 2 SE. A known value-creating action (removing a genuinely useless yard job) must raise it, or the suite is blind. B5 expects OR to improve for at least five foils, which is the point. The suite's machinery and its foil IDs are owned by §28; Paymaster owns the KPI-to-foil registry.

### 23.10 Statement projections: US GAAP and IFRS

The projection produces four bases. Each line it cannot support is listed in `unsupported`, never guessed.

| Item | US GAAP projection | IFRS projection | Status |
|---|---|---|---|
| Starting chart | `us-gaap-smb` template plus USOA leaves | `ifrs-sme` template plus USOA leaves | FACT that the templates exist and are "starting points, not GAAP, IFRS or regulatory advice" (`registries/verbs.toml:106`) |
| Freight revenue over time | In-transit share from `Revenue.earned`; method is a policy object | Same; IFRS 15 | HYPOTHESIS on method; the judgment stays outside FA (R3 §1.1, §1.8) |
| Track and equipment depreciation | Group or composite method, rates from depreciation studies | Componentization under IAS 16 | **OPEN**: FA has straight-line per acquisition only (R3 §1.5); study cadence OPEN-FA-7 |
| Leases | ASC 842 lessee and lessor | IFRS 16 | **OPEN**: no lease accounting in FA (R3 §1.6); FD-FA-RAIL-10 |
| Casualty reserves | Actuarial Workpapers | Same | HYPOTHESIS |
| Pension, OPEB, OCI | AOCI leaf via closing route | Same | **OPEN**: no OCI subtypes (R3 §1.4); FD-FA-RAIL-14 |
| Mexican concession | — | IFRIC 12 vs IAS 16/38 is debatable [U] (R3 §3.4) | **OPEN**: needs MXN and a policy decision |
| Multi-country group | Consolidation in `frr` citing certificates | Same | **OPEN** until FD-FA-RAIL-9 |
| STB regulatory basis | Custom StatementDefinitions for R-1 schedules | — | HYPOTHESIS; schedule numbers to verify (R3 §3.8) |

In the gym, actors see their own firm's projected statements on the basis their scenario declares. The projection never claims GAAP or IFRS conformity; an FA certificate "establishes replay and arithmetic over the journal; it does not establish GAAP conformity" (`README.md:2909–2910`).

### 23.11 FA gaps and upstream asks (FD-FA-RAIL-n)

Ranked as B5 §9.11 ranks them. "*" marks asks shared with mining, which strengthens the case. Where R3 ranked differently, B5 (the B-file) wins (spine §0; ID-22: MXN and FA scale are P0, statistical units and custom dimensions P1/P2). MF-7 requires four asks because the rail bridge needs upstream FA changes to lists that are closed today: an MXN unit (FD-FA-RAIL-1), a carrier party kind and car-hire and interline document kinds (FD-FA-RAIL-8), and cross-book translation (FD-FA-RAIL-9). **§23's priority judgment (ID-22):** MXN stays P0 because no interim posture can certify a Mexican book. The party kind, the document kinds and cross-book translation stay P1, because each has an interim posture that is correct before and after the ask lands (§23.5.4), and none blocks the US/CAD certification lane, which uses one book per firm.

| ID | Ask | Priority | Blocks | Shared |
|---|---|---|---|---|
| FD-FA-RAIL-1 | MXN unit row (`registries/units.toml` has 13 units, none MXN; MF-7) | **P0** | Every Mexican book; GATE-FA-3 | — |
| FD-FA-RAIL-2 | Directly measured FA posting cost at scale (V34): TARGET p99 ≤ 2 s at 10⁵ entries on the registered workload. The README's 4,174 → 40,473 figure is a forensic procedure-query vertex scan, not posting cost, and serves only to pick the book sizes to benchmark (MF-7, C011) | **P0** | Certification at volume; any real Class I book | * |
| FD-FA-RAIL-3 | Authenticated segregation of duties (V19) | **P0** for real production only | Real books | * |
| FD-FA-RAIL-4 | Railroad statistical units or a journaled `fa unit add` | P1 (R3: P0) | R-1 statistics in FA | * (mining FD-FA-01) |
| FD-FA-RAIL-5 | Group-depreciation schedule family + `InstrumentKind::FixedAsset` | P1 | Pack part 8 in FA | * (mining FD-FA-09) |
| FD-FA-RAIL-6 | Canon var×var, division and table inputs (`fa-c34`) | P1 | Rate × balance in Canon | * |
| FD-FA-RAIL-7 | Non-currency index and Rate documents (diesel, RCAF, VRCPI) | P1 | FSC and escalator evidence | * (mining FD-FA-06) |
| FD-FA-RAIL-8 | Party kind `Carrier`; document kinds `Waybill`, `InterlineSettlement`, `CarHireStatement`, `DemurrageInvoice` (MF-7: the party-kind and document-kind lists are closed today) | P1 | Parts 3–5 natively | — |
| FD-FA-RAIL-9 | Cross-book translation, consolidation and CTA, plus commit-time cross-book pairing (`fa-76hy`; MF-7) | P1 | Real multi-country groups | * |
| FD-FA-RAIL-10 | Lease family (ASC 842 / IFRS 16) | P2 | Part 10 in FA | — |
| FD-FA-RAIL-11 | `RegulatoryForm` as registry data (`STB_R1@<year>`) | P2 | Part 16 natively | — |
| FD-FA-RAIL-12 | Crop-year measurement window | P2 | Part 14 | — |
| FD-FA-RAIL-13 | Custom dimension kinds | P2 for rail (R3: P0) | Nothing on the rail critical path, because USOA function × object lives in chart leaves | * (mining FD-FA-03) |
| FD-FA-RAIL-14 | OCI/AOCI subtypes | P2 | Part 12 | — |
| FD-FA-RAIL-15 | Automatic CloseRun task generation (`fa-4o0`) and a higher per-run task cap | P2 | Part 19 | — |
| FD-FA-RAIL-16 | `ActuarialReport` document kind | P2 | Part 11 | — |
| FD-FA-RAIL-17 (new r7, DR EX-03; I6's ask, D9 §32.3 and §34.2 and App. F.2; was "D9 §32.2", CO7-I6-4 (d)) | A published, versioned money core. `fa-money-core` at FA `f32c64a6` is `publish = false` (§23.3 EX-03 row), so the railroad adapter pins a reviewed revision until one exists | Per App. F.2 (I6) | Reuse without a vendored revision; the in-repo core stays the reference | — |
| FD-FA-RAIL-18 (new r7, DR P-05) | A native memo representation for written-off receivables still subject to enforcement, with their contractual amount outstanding (the AASB 7 ¶35L quantity) | P2 | Real books that disclose it; until it lands, `frr-ledger` keeps `RecoveryState` as a pure memo projection that posts nothing | — |

**Why Custom dimensions fall to P2 for rail (B5 §9.11 item 4).** Lane, corridor and shipment economics never enter FA, and the USOA itself encodes function × object as accounts, so the chart-leaf encoding is the natural form, not a workaround.

### 23.12 Interfaces

| Direction | Counterpart | What crosses |
|---|---|---|
| In | §15, §20 | Quantity-only `UsageEvent`s, priced by Paymaster (crew pay, fuel) or Tariff (§23.4.1 pricing table) |
| In | §18 | Committed work-attempt quantities, completion, retirement and casualty facts with evidence (D6 §18.7), priced and classified at §23.4.1's seam; `RealizedIntervention` lineage for the in-service and retirement keys |
| In | §22, §25 | Priced typed events under Paymaster's output contract (§23.4.1); §25's `AfeRecord` funding and milestone schedule |
| In | §26 Rule Book | MRE and interswitching determinations; regulatory form definitions |
| Out | §27–§28 Roundhouse | The cash-only view of the truth stream for K-EV, with the declared firm or consolidated perimeter; projected statements as actor observations; the KPI-to-foil registry |
| Out | §24 Train Order | KPI price list and shadow prices; certified actuals for C1 fitting (C0 → C1) |
| Out | §29 Interlocking | Real posting effects as EC-1/EC-3 drafts per the policy matrix (owned by §29) |
| Out | FA (external) | Summaries, settlements and certification replays through `fa --json` or the outbox |
| Out | §31 Cab | Verbs registered in D8 §31.3 (r4; I5 CO4-I5-5(d)). Owner registry rows (DESIGN): `ledger.project` (`read`; the firm's own §23.4.2 projection statements, actor projection), `ledger.certify` (`run`; a PO-FA-1 certification receipt for a sampled episode at the pinned FA revision, evaluator projection) and `kpi.price-list` (`read`; the §23.9 price list) |

### 23.13 Discriminating experiments

| Test | Discriminates | Expected signal | Potency check | When |
|---|---|---|---|---|
| T-ECON-9 (was B5 T-009) FA certification throughput: one synthetic railroad, 10 years × monthly summaries into a fresh FA book, at the pinned rev and registered allocation, per jurisdiction | H-008 vs H-009; KILL-FA-1 | H-008 infeasible (≥ 20 min per episode at 3,600 posts); H-009 feasible (≥ 20 episodes/week). Direct FA publication and end-to-end certification are reported separately at several book sizes, on the single-entry and the admitted batch paths | Time a single-entry baseline, so the harness measures FA and not the bridge. Compare timed commits, writer contention, recoveries and full verified receipts; retain p50/p99, counts, payload and Workpaper size, queue delay, core-seconds and wall time (MF-4, MF-7) | M1 spike; M2 gate |
| T-ECON-10 (was B5 T-010) projection vs FA conformance | PO-FA-1 | Trial balances, scoped statement lines and applicable gross open-item roll-forwards equal to the cent over 20 sampled episodes. Cases: partial collection after close, a later write-off, a net two-carrier payment, and one transfer applied to two open items with an unapplied remainder | A planted one-cent rounding-law difference must be caught. Earned-as-paid, duplicate-transfer, over-allocation and unpaired-offset mutants must fail | M2 |
| Two-book fault fixture (C-B5-03; FA-RAIL-ACC-14, -18) | Whether the saga survives a split or ambiguous commit | Pair ends `CompensationRequired` or `Indeterminate`, never a guessed state; no certificate; resume by manifest restores the same state | Run it with the pair state disabled, or with a timeout treated as absence: the test must then fail | M2 |
| T-ECON-7 (was B5 T-007) KPI foil suite | GATE-FA-4 | No foil raises K-EV > 2 SE; OR improves for ≥ 5 foils | The value-creating control must raise K-EV | After M2 KPIs exist |
| T-ECON-8 (was B5 T-008) accounting-policy invariance | PO-ECON-2 | Identical rankings | Planted depreciation-read bug must fail | M1 |

### 23.14 Assumptions

| ID | Assumption | What breaks if false | Measured by |
|---|---|---|---|
| A-FA-1 (was B5 A-002) | HYPOTHESIS · FA cannot sit in the training loop on throughput grounds: at 0.5 s/post, 3,600 posts per 10-year episode is 30 min of accounting per episode. The 0.5 s/post is an assumed input, not a measurement (MF-7); the structural reasons of §23.5.1 do not depend on it | If FA became cheap, the projection's risk ("a second GL") would weigh more against the certification sample size, but the seam stays for the §23.5.1 structural reasons | T-ECON-9 (was B5 T-009) |
| A-FA-2 (new; restated per MF-7) | HYPOTHESIS · Book size materially affects directly measured per-post cost under the rail workload (mining GB-28 posited linear growth; the README scan count does not measure it) | If the dominant cost is payload, validation or queueing instead, annual book rotation (OPEN-FA-3) may give little benefit; if growth is steep, rotation stops being sufficient | FA-RAIL-ACC-16 across book sizes holding payload and environment fixed, plus a separate payload-size sweep |
| A-FA-3 (new) | Monthly summaries at (book, month, slot, family) granularity are enough for every accounting claim the project makes | Some claim needs finer granularity and cannot be certified | Claim census at M2 |
| A-FA-4 (new) | In real books the binding constraint is the human reviewer, not FA's writer (mining GB-28) | Review capacity, not FA, sets the posting cadence | Review-load census with a partner (M-P) |

### 23.15 Galaxy-brain cards (illustrative values)

**GB-FA-1 · Why FA cannot be in the loop, quantified (A-FA-1; HYPOTHESIS until T-ECON-9 measures the per-post cost).**
- **Arithmetic.** 10 years × 12 months × 30 summary slots = 3,600 posts per episode. At 0.5 s/post that is 30 min of accounting per episode. RL needs 10⁴–10⁶ episodes: 5,000–500,000 core-hours, or about 0.57–57 core-years of FA time (B5 A-002 printed 0.2–57; the lower bound recomputes to 0.57). The certification lane at 20 episodes/week is 10 core-hours/week, which is feasible.
- **Finer posting is worse.** Per-shipment posting at an illustrative Class I scale of 7×10⁶ shipments/yr at 1 s/post is 7×10⁶ s, about 81 days of a single writer per year.
- **Intuition.** Honesty is enforced where it is cheap: a pure fold in training, and FA on a sample large enough to catch a one-cent law difference.
- **Flip.** A direct benchmark shows near-constant per-post cost at 10⁵ entries (FD-FA-RAIL-2) *and* a training run needs FA-specific signals such as refusals. Even then, embedded books would impose FA's nightly toolchain (R3 §3.7), so the subprocess seam stays. The 0.5 s/post input is A-FA-1's assumption, not a measurement (MF-7).

**GB-FA-2 · Two valid intents, one posted side (C-B5-03).**
- **Set-up.** Carriers A and B agree an interline settlement for month M: A owes B $1.20M in divisions and B owes A $0.35M in car hire, so the digest nets to $0.85M payable by A. Both digests match and the pair opens.
- **Fault.** A's book commits. B's period M was closed before the post arrives, so B's Original is refused (exit 7, the closed-period refusal of mining FA-ACC-06).
- **Without the pending pair.** A shows a $0.85M payable; B shows nothing. A happy-path sample comparing each projection with its own FA book passes for A and never samples B. The certification claim would be false.
- **With it.** Once B's refusal is verified, the pair sits in `CompensationRequired { failed: [B's part] }`, and A's verified receipt stays in its `PartOutcome` row (r5; r4 wrote `CompensationRequired{committed: A, failure: Refused}`). The bridge proposes completing B's missing part as an Adjusting entry into B's closed period with approval (which FA accepts with approval; mining FA-ACC-06), or a reversal of A's published part. A human chooses and reviews. Certification of any episode containing the pair waits for `Settled`.
- **Flip.** FA ships commit-time cross-book pairing (`fa-76hy`). The pair state then becomes a cross-check rather than the only guard.

**GB-FA-3 · Capitalizing the surfacing program moves OR and not value (PO-ECON-2).**
- **Set-up.** Revenue $1,000M, opex $620M including a $30M surfacing program: OR 62.0%.
- **Relabel.** Capitalize the program over 10 years: year-one depreciation $3M, opex $593M, **OR 59.3%**.
- **Value.** Cash timing is identical, so E[K-EV] changes by **$0** and every card ranking is unchanged. The KPI price list shows "capitalizing the surfacing program lowers reported OR by 2.7 points and changes E[K-EV] by $0". If the tax basis also changes, the tax cash difference is a real cash flow and is valued as one; book classification alone never is.
- **Intuition.** The KPI rewards the relabel; the objective does not see it.

### 23.16 Guards, proof obligations, gates and kills

| Guard | Condition | Action |
|---|---|---|
| G-FA-1 (was B5 G-RAIL-FA-1) | A posting at shipment, car or train granularity | Refuse at the bridge |
| G-FA-2 (mining G-BULL-1 pattern) | `frr` computes or displays a balance as authoritative | Refuse; cite the FA certificate |
| G-FA-3 (mining G-BULL-2, tightened to require both; made assertion-specific r7, DR P-08) | A real-book summary with a declared assertion that lacks admitted support on its family's path (a relevant counterparty document for counterparty facts, or the controlled internal-record path for internal facts), or that lacks a human review naming the assertions and controls it checked. (Was "lacking a non-self-sourced document or a human review", an origin test) | Hold only the affected posting or claim in `Prepared`; never commit it. An unrelated document satisfies nothing |
| G-FA-4 (new, C-B5-03) | A certification claim covering a two-book settlement without both verified receipts | Refuse the claim |
| G-FA-5 (new, B5 §10) | `frr-ledger` exports a book-posting, book-period or journal-correction API (r6). The §23.4.1 economic allocations and their `Correction` reversals are projection inputs | Build fails |
| G-FA-6 (mining G-BULL-6 pattern) | A metric rendered without `rules_version` and basis | Refuse |
| G-FA-7 (new) | A KPI registered without a pair and at least one foil | Refuse registration |
| G-FA-8 (new, B5 §9.1) | A reward, objective or card reads book depreciation, FA allocations or the projection instead of truth cash | Refuse |
| G-FA-9 (mining G-BULL-3 pattern) | A metric variant gap not decomposable into named layers | Refuse |
| G-FA-10 (new r7, DR EX-06) | A value score, reward or card has no declared `ValueBasis`; or labels a `ScenarioCashUtility` as enterprise or equity value; or ranks on a positive financing contribution that names no `FinancingMechanism`, or names only `KernelRateGap` | Refuse the label or the rank. Report the paired financing delta and the `EnterpriseOperatingValue` bridge, and mark a ranking whose order depends on the financing delta as basis-conditional (§23.4.1) |
| G-FA-11 (new r7, DR P-07) | A compensation, reversal or posting command names a book its `SettlementTopology` does not control, or a counterparty attestation is presented as an FA certificate for the counterparty's book | Refuse the command or the claim. Unrelated local postings proceed |

| PO | Statement | Verification |
|---|---|---|
| PO-FA-1 (B5 PO-FA-1) | Trial balances, scoped statement lines and applicable gross open-item roll-forwards agree with FA's certified results to the cent on sampled episodes. Unsupported treatments are enumerated outside the certified scope | T-ECON-10 cases: a planted one-cent law difference, partial collection after close, a later write-off, a net two-carrier settlement, and one transfer applied to two open items with an unapplied remainder. Earned-as-paid, duplicate-transfer, over-allocation and unpaired-offset mutants must fail. Round 3 (review D item 3) adds the §23.4.1 fuel acquisition–issue–payment fixture (100 L at CAD 2/L; expenses CAD 80 and CAD 20; one CAD 200 payment; closing stock CAD 100), and a payable-on-burn mutant must fail. GATE-FA-5 verifies that the pinned transport preserves the allocations |
| PO-FA-2 (mining PO-BULL-1 pattern) | Exactly-once posting: one token per logical slot and at most one live Original per manifest part; an accepted partial generation blocks a replacement Original | FA-RAIL-ACC-02/03/12/18; automaton model check |
| PO-FA-3 (mining PO-BULL-2 pattern) | Replaying the outbox after any crash publishes any intended missing parts at most once and preserves every previously published part, Workpaper and receipt; a fully published manifest leaves FA unchanged | FA-RAIL-ACC-12 over 1,000 seeds; FA-RAIL-ACC-18 |
| PO-FA-4 (CF-06) | `summarize` is a pure function of the balanced-group set and policy version; every part balances under the pinned FA validator and is within 128 rows, 32 legs and 8 KiB; parts conserve gross legs and event membership and fold exactly to the unpartitioned total | Two parts, because `frr-ledger` has no FA crate in its graph (E014). **M1 (pure, `frr-ledger`):** permutation property tests with a party-split debit/credit pair for purity, balance per part, the 128/32/8,192 limits by `frr`'s own encoder, gross-leg and membership conservation and exact folding. **M2 (pinned FA validator, `frr-fa-bridge`; WP-41):** FA-RAIL-ACC-15 runs the same parts through the pinned FA encoder and validator (validation round 1) |
| PO-FA-5 (C-B5-03) | Settlement requires both complete verified side manifests; a void requires complete neutralization and absence evidence; no reachable pair state certifies otherwise, and resume by manifest after any interruption reaches the same pair state | FA-RAIL-ACC-14 and -18, GATE-FA-6; model check of `PairState` |
| PO-FA-6 (C-B5-03) | Throughput gates and the MXN gate are independent: a US/CAD throughput failure changes no Mexican scope, and an absent MXN unit changes no US/CAD certification | Gate-logic tests with each trigger alone |
| PO-FA-7 (was B5 PO-VAL-3, amended by C-B3-03) | End-of-horizon deferral, redundant-capex and disposal foils gain no K-EV | Foil tests. They need the §28.4 terminal receipt and foils F-04 (harvester), F-11 (redundant-capex buyer) and F-12 (liquidator) from §28 (WP-25). The proving bead therefore depends on WP-25, or the obligation moves to a WP-25 bead (validation round 1). Before then, an M1 fixture checks only that the cash-only view excludes book-only gains.<br>**Threshold (round 3; R2 fresh-eyes §1.5 item 8).** "Gain no K-EV" uses GATE-FA-4's criterion:<br>- **Paired test.** On paired episodes with common random numbers, against the same policy without the foil, the foil's mean paired K-EV gain is not more than 2 paired SE above zero.<br>- **Precision floor (TARGET).** A noisy estimator must not pass by widening its SE, so the paired SE must be at most 0.25 of the foil's planted effect. The planted effect is the gain the foil would show if its terminal asset were credited at book value. An implementation that credits that gain then sits about 4 SE above zero and fails.<br>- **Episode count (TARGET).** The default is 10³ paired Shortline-1 episodes of one simulated year per foil, the size of §27.10's company-scale battery. Each foil is paired with the policy without it at the same scenario address. If a variance-only pilot on separate seeds shows that the precision floor is not met, a larger count is registered before any result on the suite seeds is seen (§40.1). I5 left PO-FA-7's count to D7 (fresh-eyes fix 5; R3_integration_I5).<br>- **M1 fixture.** The M1 cash-only fixture is exact: book-only gains contribute exactly zero to the cash-only view |
| PO-FA-8 (mining PO-PUSH-9 pattern) | Plan and actual KPIs use the same function and `rules_version` | Type-level single function; test |
| PO-FA-9 (mining PO-PUSH-10 pattern; factor structure in §23.9; amended round 3, review D item 10) | The positive-domain LMDI layers, or the symmetric arithmetic layers outside it, together with the named signed contributions, conserve the displayed change and are independent of input order | Permute cells, add a new lane and a lost lane, reverse a revenue sign, include contra-revenue and exhaust an OR denominator. With (E₀, R₀) = (0, 100) and (E₁, R₁) = (20, 200), require OR 0 and 0.10 and a bridge of +0.15 expense and −0.05 revenue. The epsilon-imputation mutant, the dropped-cell mutant and a mutant that makes the ratio undefined solely because expense is zero must all fail |
| PO-FA-10 (CF-06) | Every variant of the closed `TypedEvent` enum, every `EconomicEventKind` and every unpriced `UsageEvent` maps to exactly one row of the §23.4.3 posting-family map, either a posting family or a statistic; none is dropped | Exhaustive match without a wildcard arm, plus a coverage test that every registry family a row names exists in `account_families.toml` |
| PO-FA-11 (new r4; fresh-eyes Flow C fix 1) | CIP → in-service equals the renewal lineage. Every `Capital { InService }` cites a committed completion or an AFE acquisition line; each closed capital job transfers its CIP exactly once and holds zero CIP; each retired installation retires once, at its `PropertyUnit`'s original cost; replay is identical. No work-backed spend appears as `Capital { Cip }` | One renewal funded by an AFE and one unfunded (`afe: None`) on identical physical traces: both leave CIP at their completion. Add a partial completion, a zero-completion attempt on a capital job, a retry of the completion, and a renewal retiring two installations of different vintages. Mutants that keep CIP for `afe: None`, transfer CIP twice on retry, retire at replacement cost, or emit a second capex from §25 for the same job must fail (BD-0148 carries them) |
| PO-FA-12 (new r7, DR EX-06) | Every value specification declares a `ValueBasis`. On a fixture with market-consistent financing and no subsidy, tax, fees, distress, liquidity benefit or operational effect, a financing-only rearrangement leaves `EnterpriseOperatingValue` unchanged. Identical financing cash in both arms cancels from the paired delta. Principal and residual claims are counted exactly once across the horizon | §23.4.1 fixtures: draw 100 and repay 105 one year later at β = ln 1.10, so `ScenarioCashUtility` +50/11 and `EnterpriseOperatingValue` 0. A matched 5% kernel gives 0. The equity-to-enterprise bridge closes exactly. Also a horizon-crossing repayment and an opening balance spent and counted again. The `all-cash-as-enterprise` mutant must fail. M1, BD-0340 on BD-0148's fold (§6 "First" suite item 17; was "in BD-0148's fold fixtures", CO7-I6-4 (b)) |
| PO-FA-13 (new r7, DR P-05) | A receivable's §28.4 continuation depends on its `LegalDisposition` and `RecoveryState`, never on its `AccountingStatus`. Moving only the write-off date across the horizon leaves the valuation unchanged | The BD-0148 "write off 20, recover 8" control at three horizons. Recovery of 8 at 1.5 years is worth ≈ 6.934 at β = ln 1.10 under every placement. The `open-legs-only` mutant (0 when written off before the horizon) must fail. A dated `Released` disposition moves recovery to 0 for its stated reason. M1 (BD-0340) |
| PO-FA-14 (new r7, DR P-08) | A real-book summary commits only when each declared assertion has admitted, relevant support on its family's path and a review that names the assertions and controls it checked | The §23.5.2 fixtures: a relevant interline statement passes and unrelated outside paper fails. A depreciation summary that reuses a historic invoice passes with its rate, population and current-period controls. A substituted rate, an incomplete population or a missing reviewer fails with the invoice present. The `origin-only` mutant must fail. M2, before real books (proved early in BD-0340, M1) |
| PO-FA-15 (new r7, DR P-07) | Each settlement declares a `SettlementTopology`. `LocalBookPosted`, `StatementAgreed`, `PaymentConfirmed` and `BilateralBookCertified` are independent. Only `ControlledTwoBook` can reach `BilateralBookCertified`, and no command touches an uncontrolled book | The §23.6 fixtures: one interline month under all three topologies; the CAD statement-plus-bank-reference counterexample; the `reverse-uncontrolled` mutant; and a forged or stale attestation, refused while an unrelated local posting commits. M2 (proved early in BD-0340, M1) |

| Gate | Threshold (TARGET) | When |
|---|---|---|
| GATE-FA-1 (was B5 GATE-FA-01, US) | ≥ 20 sampled US episodes per week certified with PO-FA-1; directly measured FA p99 ≤ 2 s/post at 10⁵ entries, where the p99 denominator is eligible, durably published posting attempts on the registered workload, and refusals, timeouts, recovered commits and certified episodes are reported separately (MF-7); sampled scope reported | M2 |
| GATE-FA-2 (was B5 GATE-FA-01, Canada) | The same, for Canadian entities, measured separately | M2 |
| GATE-FA-3 (new, C-B5-03; made measurable r5, fresh-eyes §6 fix 9) | MXN unit row present at the pinned FA rev; Mexican sampled episodes certified. **Threshold (TARGET, GATE-FA-1's pattern).** On the Mexican world family `gen:shortline-mx/v1` (D4 §14.4; r5, CO5-I2-5 (d)), whose books supply the sampled episodes and the 10⁵-entry book: ≥ 20 sampled Mexican episodes per week certified with PO-FA-1; directly measured FA p99 ≤ 2 s/post at 10⁵ entries in a Mexican book (FA-RAIL-ACC-16's MX arm, with GATE-FA-1's p99 denominator and separate counts); FA-RAIL-ACC-17's candidate-pin arm passing; sampled scope reported. **Scope.** Per-entity books in the entity's functional currency (OPEN-FA-7 default: USD functional, with MXN monetary items remeasured under a named D9 §32.3 FX law). Consolidation and translation across books need FD-FA-RAIL-9 and stay outside this gate. **Landed.** FD-FA-RAIL-1 has landed when the FA revision that `frr` pins (not FA trunk or a release alone) registers MXN in `registries/units.toml` and the re-pin below has passed. **Re-pin.** Moving the pin is a reviewed change: rerun GATE-FA-5 (FA-RAIL-ACC-01…18), GATE-FA-1, -2 and -6 on the candidate pin. US and Canadian certification continue on the prior pin until those reruns pass (PO-FA-6). **Pass:** the Mexican lane is certified at the reported scope. **Fail:** Mexico stays out of FA (KILL-FA-2). (r4: "Mexican sampled episodes certified, measured by certification", with no threshold and no definition of "lands") | When FD-FA-RAIL-1 lands (M5 target, spine §9; BD-0255) |
| GATE-FA-4 (was B5 GATE-KPI-01) | 0 of N foils raise K-EV by more than 2 SE; the value-creating control raises it. **Pass:** K-EV is admitted as the score. **Fail:** the score is frozen until fixed | M2 |
| GATE-FA-5 (mining INT-FA-001 pattern; amended r5, review D item 10) | File the FA-RAIL-ACC-01…18 dispositions by pinned binary, transport, member shape and unit support. Required cases for the used path pass, including replay and FA-RAIL-ACC-18. For the intended external-subledger `PostBatch` shape, admit atomic mode on a verified full commit and atomic fault control. An explicit unsupported outcome with verified no write can admit an independently passing per-part path. Ambiguous or partial atomic outcomes fail atomic conformance and require recovery against the frozen manifest. Apply FA-RAIL-ACC-17's bank of unit-specific controls and keep GATE-FA-3 separate. **Pass:** only evidenced paths proceed, subject to authority and deployment gates. **Fail:** withhold the affected posting path and retain the scoped analytical projection. (r4: "FA-RAIL-ACC-01…18 pass … including whether `PostBatch` admits the intended members", readable as one all-green batch gate) | Before any real-book posting; certification lane from M2 (BD-0212) |
| GATE-FA-6 (new) | Two-book fault fixture passes in both directions (A commits/B refuses; B commits/A unavailable), plus kill after FA commit before the receipt, retry through the fallback, an interrupted multipart side, a retry racing compensation, and a delayed receipt after the deadline (FA-RAIL-ACC-14 for the two directions, FA-RAIL-ACC-18 for the multipart and ambiguous outcomes; round 3 names both, as the §23.13 fault fixture does, because §40 cited only -14, fresh-eyes Flow A item 15) | M2 |
| GATE-FA-7 (new, B8 §4.1; amended r5, review D item 5) | Shortline-1 `Management`-basis monthly cash statement and open-item roll-forward per firm and currency, from the projection, reconciled to truth exactly by two independent reductions. Pin the committed scenario opening state and book calendar. **Cash:** compare opening, receipts, payments and closing to an independent fold of `CashMoved`, counting each transfer once, and check the posting-family split (§23.4.3) against the source and application links, with amounts unapplied at month end shown explicitly. **Open items:** independently check unapplied transfers and leg roll-forwards against openings, `Recognized`, `CashApplied` and `NonCashResolution` (§23.4.1), without moving the original cash date. Require exact cents for every line and month on every episode of the preregistered M1 suite; the episode count is registered with the suite before any result is seen (§40.1). **Known answer (arithmetic checked):** opening cash 100; in month A earn 60, collect 40 and apply 30; in month B apply the remaining 10 and write off the outstanding 20. Cash closes at 140 in both months, the open leg at 30 then 0, and unapplied cash at 10 then 0. BD-0148 exercises partial and late applications and a write-off without a new transfer; BD-0175 checks the same identities on the integrated run. (r4 compared every line to the cash-only view alone, which cannot see a write-off, an offset or a later application, and left the opening source unpinned.) **Fail:** no M1 exit | M1 |

| Kill | Trigger | Consequence |
|---|---|---|
| KILL-FA-1 (was B5 KILL-FA-1, throughput half) | For jurisdiction J (US or CA), FA cannot post a 10-year monthly synthetic railroad book within 8 h at the pinned rev, measured directly on the registered allocation (MF-4, MF-7) | J's lane certifies monthly summaries only, at a reduced weekly sample with its scope reported; interim annual book rotation (OPEN-FA-3); file the upstream ask. Other jurisdictions are unaffected. Never fork FA, never build a GL |
| KILL-FA-2 (was B5 KILL-FA-1, MXN half) | MXN has not landed (GATE-FA-3's definition) by month 12 (2027-11-30; BD-0275) | Mexico stays in decision economics only, out of FA. Never used as a response to KILL-FA-1. **Expected to fire (r5, fresh-eyes §6 fix 9).** Under the M5 target for FD-FA-RAIL-1, the plan expects this kill to fire at month 12 unless FA ships the unit early. The record is then a planned scope disposition, and the analytical MXN close continues (§43.10). **Lift.** When FD-FA-RAIL-1 has landed and GATE-FA-3 passes, BD-0255 records the lift against BD-0275's dated record, which is retained. Mexican books open prospectively (§23.5.4) |
| KILL-FA-3 (new, B5 §10) | The projection needs corrections, periods or a posting API to keep PO-FA-1 | Kill the projection; training reads truth cash and KPIs only, and gym statement observations are dropped |

### 23.17 OPEN items

| ID | Item | Owner | Decision rule | Default |
|---|---|---|---|---|
| OPEN-FA-1 (was B5 OPEN-8) | Invoice-level demurrage AR in FA for real mode, vs summaries only | Paymaster | Measure FA open-item scale in T-ECON-9 (was B5 T-009) | Summaries only |
| OPEN-FA-2 (= mining OPEN-BULL-2; restated per MF-7) | How verified FA posting cost scales with book size, and what accounts for any material growth. (MF-7: the 4,174 → 40,473 rows measure a procedure-query vertex scan, not posting cost) | Paymaster with FA | A direct posting benchmark at pinned revisions, recording payload, book size, cold or warm state and concurrent load (FA-RAIL-ACC-16, FD-FA-RAIL-2; MF-7, BD-0209). Investigate the read-path scan in `docs/NEGATIVE_EVIDENCE.md` separately | Unmeasured: preserve the subprocess seam and monthly summaries; posting scale remains unqualified |
| OPEN-FA-3 (was B5 §9.11 item 6) | Annual book rotation with certified Migration of opening balances as an interim scale mitigation | Paymaster | Adopt only if KILL-FA-1 fires and FD-FA-RAIL-2 has no date | Not used |
| OPEN-FA-4 (CF-06) | Per-family admissibility of maintainer as a dimension | Paymaster + Section Gang | A registry row per family, reviewed against FA dimension kinds | Maintainer in MMR detail only |
| OPEN-FA-5 (new) | The railroad close exceeds FA's 16-task CloseRun cap | Paymaster | Two dependent CloseRuns pass a rehearsal, or upstream raises the cap | Two CloseRuns |
| OPEN-FA-6 (R3 §3.8) | USOA account and R-1 schedule numbers | Paymaster | Read the current R-1 workbook and 49 CFR Part 1201 text | No numbers cited as FACT |
| OPEN-FA-7 (R3 §3.8; functional currency settled r5, fresh-eyes §6 fix 9) | Whether STB depreciation-study cadence is mandated or practice; IFRIC 12 applicability. **Functional currency (settled for the synthetic default).** **FACT** (KCSM Form 10-K for fiscal 2011, Note 2 "Foreign Exchange Gain (Loss)", read 2026-11-28): KCSM and its subsidiaries "maintain records in U.S. dollars, which is the functional currency", and "Monetary assets and liabilities denominated in pesos are remeasured into dollars using current exchange rates." Whether the current concessionaire under its present owner keeps that choice is HYPOTHESIS | Paymaster | Primary sources read and registered. A later primary source that changes the functional currency replaces the default | Cadence and IFRIC 12 policy objects left unset. A synthetic Mexican entity defaults to a USD functional book, with MXN as the transaction currency for its peso-denominated monetary items, remeasured under a named D9 §32.3 FX law (pack part 15). An MXN-functional entity is a registered scenario variant. Both need FD-FA-RAIL-1 for native MXN amounts; only consolidation across books needs FD-FA-RAIL-9 |

## 24. Train Order: DecisionCards, the value of sample information and the scenario index

Crate: `frr-decide` (pure, no asupersync). It adapts mining §22 Helm I and the scenario index of mining §23.4. §24.3's `AttributionBasis`, `AttributionConvention`, `InteractionTreatment`, `InterventionGraphRef` and `MechanismId` are declared in `frr-core`, and §24 keeps their meaning (r7, D9 §35.1, CO7-I6-4 (a)).

**FACT.** `franken-decision` 0.7.0 provides the decision-contract machinery: `LossMatrix` (`src/lib.rs:247`), `Posterior` (:418), `FallbackPolicy` (:537), the `DecisionContract` trait (:679), `DecisionAuditEntry` (:731) and `evaluate` (:916). It depends only on `franken-kernel` and `franken-evidence` (`~/projects/asupersync/franken_decision/Cargo.toml:10–12`), so it adds no runtime dependency to a pure crate. Its license is `LicenseRef-MIT-OpenAI-Anthropic-Rider` (`Cargo.toml:5`; E047), so whether `frr-decide` depends on it or lifts its patterns is decided under OD-01 (OPEN-DEC-2).

Sources: B5 §9.7, B7 C-B5-02 and C-B3-03, B3 §9.7 (value estimand) and the B3 effect-class sketch (B3:835–846), mining §22–§23.

### 24.1 Doctrine

1. **The DecisionCard is the unit of delivery to executives** (mining §22.1). Every material decision gets one: a quote band, a contract, a service-plan change, a maintenance program, a capital program, a branch-line action, an interchange agreement, a regulatory filing.
2. **Cards are prepared like train orders and take effect only when cleared.** The analogy is this: a train order was drafted by the dispatcher but bound a crew only after it had been delivered, repeated back and cleared (HYPOTHESIS as history; the plan relies on the analogy only, not on any historical claim). A card is a prepared order. It takes effect only when Interlocking (§29) clears an effect draft from it under the policy matrix.
   - The card has **no authorization field** (mining E023; B5 §9.7).
   - After the card is frozen, Interlocking constructs any `EffectDraftRef`s. Cab resolves them through Interlocking's checked association with the frozen card and alternative (PO-DEC-7). (r5, review D item 1: r4 put `effect_drafts: Vec<EffectDraftRef>` inside the card whose digest forms `DecisionCardRef`, while §29's digest-addressed `EffectDraft` binds that same reference, so neither could be built first.)
   - B3's computed `execution_authorized` (B3:799; PO-INT-03) lives on the Cab envelope (§31), computed only by `frr-authz` (§29) from a verified release; it is false in `sim` mode, for EC-0 and at every rung up to R3 (ID-20). It is never on the card.
3. **A card is honest about its weakest input.** The headline color is the weakest color among material inputs (G-DEC-3, was mining G-HELM-3).
4. **Requirements decide acceptance; K-EV ranks the accepted** (spine §7.11). Every alternative is ranked on the §28.4 value contract: discounted truth cash plus its registered continuation and disposal estimator (ID-19). KPIs are reported, and registered soft constraints are priced under §23.9. Safety is never priced; G-DEC-1 (was mining G-HELM-1) enforces hard requirements.
5. **Buy information on expected sample information, not perfect information** (C-B5-02; B8 §1.5). EVPI bounds the *pure* information gain on the same opportunity set and value basis, so it is shown only as an upper bound, and its one legitimate use is to discard on the scope it actually bounds: if EVPI is below a study's cost, no version of that study can pay. Time, market commitments and any effects of acquiring the information belong in the comparison of feasible policies (§24.4).
6. **A card is scoreable.** Its outcome-relevant predictions are registered forecasts in the Gauge forecast ledger. Decisions are audited on process (complete, built as known at the time, flips stated) as well as outcome (mining §22.1).
7. **A finding is not a decision.** When the supported action is to check or correct a source, the deliverable is an evidence-challenge packet, not a card (mining §22.1). A card needs actions, states and utilities.
8. **Every alternative must be legal in the scenario's regime.** An alternative that the regime does not grant is refused rather than priced. The card queries §26 for the action, movement, evidence and effective date. A reasonable request within §11101(a) creates a service duty, so declining it to improve OR is not an alternative (EV-019). A covered rate increase or service-term change carries its §11101(c) notice receipt and latency (§22.8). Material unresolved predicates block a point recommendation and come with a repair path (the evidence that would resolve them).

### 24.2 Verdicts

| Item | Final state (anchor) | Consequence here |
|---|---|---|
| Mining `DecisionCard` transfers with railroad fields | DESIGN (B5 §9.7) | §24.3 adds `value_decomp`, `fidelity`, `equilibrium`, `regime_branches`, `cost_levels_used`, `interaction_cluster` |
| Demand and elasticity; buying studies | **Amended** (C-B5-02; B8 §1.5) | EVSI with an explicit study likelihood; EVPI never buys (G-DEC-8); elasticities enter cards as ranges (§22.7) |
| Terminal value | **Amended** (C-B3-03; B8 §1.3; ID-19) | Every card reports the signed incremental terminal contribution per alternative against a declared baseline, using §28.4's estimator and dominance rules (§24.3) |
| `execution_authorized` | B3 computes it from a verified release (B3:799); B5 and mining hard-wire it false | **ID-20:** no field on the card at all. The flag lives on the Cab envelope (§31), computed only by `frr-authz` (§29) from a verified release |
| Whole-railroad POMDPs | Rejected for v1 (mining §22.4) | VOI attaches to discrete commitments (§24.4) |

### 24.3 Schema (DESIGN)

```rust
pub struct DecisionCard {                                // emitted with a DecisionAuditEntry (franken-decision pattern)
    pub id: DecisionId, pub question: String, pub owner: RoleRef, pub as_known_at: AnchorRef,
    pub class: DecisionClass,                            // §24.7 catalog row; a capital card's row names its §25.7 additivity classes
    pub alternatives: Vec<AltStats>,                     // always the literal no-op disposition ("do nothing") and, where relevant,
                                                         // "buy information first" and the other study policies
    pub baseline: Option<AltId>,                         // feasible continuation or minimum required response on the registered support;
                                                         // None only on an unranked card (G-DEC-2)
    pub loss: LossMatrixRef,                             // utility over (alternative × scenario), in Money with currency
    pub scenarios: ScenarioSetDigest,                    // one set for every alternative (G-DEC-7, PO-DEC-8)
    pub flips: Vec<FlipBoundary>, pub kpi_prices: Vec<ShadowPrice>,       // native-unit flip boundaries (r7, DR E06); §23.9 price list
    pub info_options: Vec<InformationOption>,            // §24.4
    pub uu: UuTerm,                                      // flip margin when no probability is admissible
    pub monitors: Vec<MonitorSpec>, pub kill_gates: Vec<KillGateSpec>,
    pub registered_forecasts: Vec<ForecastId>,
    pub color: EvidenceColour /* D2 §8.6; r4: `Color` */, pub signoffs: Vec<SignoffRequirement>,   // chief engineer, CFO, board, counsel…
    pub refusals: Vec<Refusal>,
    // railroad additions (B5 §9.7)
    pub value_decomp: BTreeMap<AltId, ValueDecomp>,      // absent for an alternative whose evidence admits no decomposition (r7, DR E07)
    pub causal: Option<CausalDecisionSpec>,              // r7 (DR E13): required for any intervention-value claim (§24.6.3)
    pub fidelity: FidelityTier,                          // the tier used to value it (spine §6)
    pub equilibrium: EquilibriumStatus,                  // §22.7 search and residual contract; anything short of a bounded
                                                         // equilibrium set carries demand-induced value into the decision interval (§24.6)
    pub regime_branches: Vec<RegimeBranch>,
    pub cost_levels_used: BTreeSet<DecisionCostLevel>,   // §22.3; G-ECON-1 checks C3 on congested resources
    pub interaction_cluster: Option<ClusterCoverage>,    // §25.5; carries CoverageStatus
    pub reconciliation: Option<ReconciliationLine>,      // §22.4: decision cost vs certified actual vs URCS view
    pub terminal: BTreeMap<AltId, TerminalReport>,
    // The card digest covers the decision body, including alternatives, evidence, terms and sign-off requirements.
    // Draft handles, approval and execution dispositions are carried by §29 and projected alongside the body (ID-20).
    // There is deliberately no authorization, approval or "execute" field (PO-DEC-7).
}
// `DecisionCardRef` and its `DecisionId` key live in frr-core::key. Train Order owns the body, codec and minting rule.
// (r4, CO3-12 (7): both had been named but undefined; r5, review D item 1: moved to frr-core::key so frr-authz can read it, §35.2.)
pub struct DecisionCardRef { pub id: DecisionId, pub digest: Blake3 /* PO-DEC-2 digest of the frozen body */ }
pub struct SignoffRequirement { pub role: RoleRef /* chief engineer, CFO, board, counsel… */, pub basis: PremiseRef /* why the role must sign */ }
                                // the roles only; who holds them and how they sign is D8 §29.5's DoA row (no authority on the card, ID-20)
pub enum DecisionClass {                                 // one per §24.7 catalog row; a new row is a reviewed schema change
    SpotQuoteBand, ContractOffer, AcceptOrDecline, ServicePlan, MaintenanceProgram,
    CapitalProgram { classes: BTreeSet<CapitalDecisionClass> /* §25.3; one program spans several additivity classes */ },
    BranchLineAction, LeaseVsBuy, InterchangeAgreement, RegulatoryFiling, StudyPurchase,
}
pub struct AltStats { pub alt: AltId, pub admissibility: AdmissibilityReceiptRef, pub evidence: EvidenceSummary,
                      pub valuation: Option<AlternativeValuation>,   // absent on an infeasible or materially unresolved policy
                      pub repair: Vec<PremiseRef> }                  // the evidence or action that would make it admissible
pub struct AdmissibilityReceipt {                        // per alternative, per compatible leaf; never a bare flag
    pub alt: AltId, pub verdict: Admissibility /* Admissible | RefusedByRegime{regime} | RefusedByRequirement{req}
                                                  | Unresolved{premise} */,
    pub failing_leaves: Vec<(ScenarioId, Admissibility)>,   // retained, never dropped from the support
    pub weighting: WeightingRef,                            // the scenario weighting the receipt was computed under (§24.5)
}
pub struct AlternativeValuation {                        // each field present only when its evidence and weighting basis admit it
    pub mean: Option<Money>, pub p10_p50_p90: Option<[Money; 3]>, pub cvar: Option<(Ratio, Money)>,
    pub regret_mean_max: (Option<Money>, Money),         // the mean needs a probability law; the max needs support only
    pub selection_freq: Option<Ratio>, pub bounds: (Money, Money),   // support-only bounds are always reported
    pub weighting: WeightingRef,
}
pub struct ValueDecomp {                                 // r7 (DR E09, E07): components + interaction reconstruct `total` under `basis` (PO-DEC-5)
    pub basis: AttributionBasis,                         // what the components mean
    pub identification: Option<Blake3 /* CausalDecisionSpec digest, §24.6.3 */>,   // None: the labels are an accounting convention only
    pub aggregate: DecompAggregate,                      // the declared aggregate the components decompose
    pub total: AmountResult<Money>,                      // the full paired utility difference, authoritative for the decision (D9 §32.2)
    pub direct: AmountResult<Money>, pub spillover_pos: AmountResult<Money>, pub spillover_neg: AmountResult<Money>,
    pub demand_induced: AmountResult<Money>, pub resilience_tail: AmountResult<Money>,
    pub competitor_response: AmountResult<Money>, pub regulatory: AmountResult<Money>, pub equilibrium: AmountResult<Money>,
    pub interaction: AmountResult<Money>,                // what the convention does not assign; explicit, never folded into a label
}   // was eight bare `Money` fields that only had to "sum exactly", which any split of an interaction satisfies
pub struct AttributionBasis {                            // r7 (DR E09, A-03); declared in frr-core (D9 §35.1), meaning owned here
    // With this block, `AttributionConvention`, `InteractionTreatment`, `InterventionGraphRef` and `MechanismId` are frr-core
    // declarations too. D8 §28.4's `RegretAttribution` holds this basis and §24.6.2 reads it, so a frr-decide home would
    // need both decide → arena and arena → decide (was "frr-decide", CO7-I4-9 (a); moved by CO7-I6-3 and CO7-I6-4 (a)).
    pub baseline: AltId,                                 // the card's feasible `baseline`
    pub intervention_graph: InterventionGraphRef,        // the mechanisms switched on, each a registered paired-run intervention (§24.6.2)
    pub convention: AttributionConvention,
    pub interaction: InteractionTreatment,
}
pub enum AttributionConvention {                         // frr-core (D9 §35.1), with `AttributionBasis`
    OrderedTelescoping { order: Vec<MechanismId> },      // each term is conditional on the interventions before it; order shown
    Shapley { exact: bool, approx_bound: Option<Money> },// symmetric over coalitions; a chosen convention, not a discovery of causation
    MainEffectsPlusInteraction,                          // each mechanism alone from the baseline; everything else in `interaction`
}
pub enum InteractionTreatment { ExplicitResidual, AssignedByConvention }   // frr-core (D9 §35.1)
pub enum DecompAggregate { WeightedMean { weighting: WeightingRef }, PerLeaf { leaf: ScenarioId }, SupportBounds }  // SupportOnly: bounds only
pub struct InterventionGraphRef(pub Blake3);             // frr-core (D9 §35.1)
pub struct MechanismId(pub u32);                         // frr-core (D9 §35.1)
pub struct TerminalReport {                             // consumes the §28.4 receipt; never redefines terminal value (ID-19)
    pub receipt: TerminalValueReceiptRef, pub baseline: AltId,   // the card's feasible `baseline`; the literal no-op only where it is feasible
    pub paired: PairedAmounts,                           // r7 (DR E07): D8 §28.7's ΔEV, ΔTV*, Δoperating, each an `AmountResult<Money>`
                                                         // with the paired dependence witness. Was three bare `Money` fields, which
                                                         // a bounds-only receipt could not fill without fabricating points
    pub share_of_incremental: Option<Rational>,          // ΔTV*/ΔEV, signed (D9 §32's exact frr-core `Rational`; r4: `SignedQuotient`);
                                                         // only when both are `Point` and |ΔEV| clears its paired noise (amounts kept)
    pub status: TerminalDiagnostic,                      // §28.4's two rules, each established, refuted or unresolved
}
pub struct RegimeBranch { pub regime: RegimeId, pub status: RegimeStatusSnapshot, pub weighting: WeightingRef,
                          pub best_alt: Option<AltId> } // a hypothetical regime enters only as a branch with its §26.3 basis
                                                        // (RegimeBasis::Hypothetical; G-REG-1) and feasibility disposition; its weight,
                                                        // if any, is an elicited `Estimated` law under `weighting`, never a bare point
pub struct InformationOption { pub action: InfoAction, pub cost: Money, pub delay: DurationMs,
                               pub likelihood: StudyLikelihoodRef,      // the study's error model, with provenance
                               pub weighting: WeightingRef,             // the §24.5 weighting the values are computed under
                               pub by_law: Vec<StudyLawValue>,          // one per law: the ProbabilityLaw, or each Elicited family member
                               pub support_net_bounds: Option<Bounds<Money>>, // r6: SupportOnly's checked per-leaf net advantage
                                                                        // range (D2 §8.6 Bounds; an unbounded side stays open)
                               pub witnesses: Vec<StudyWitness>,        // decision witnesses, under every weighting basis
                               pub status: VoiStatus,
                               pub flips_if: Vec<FlipBoundary>,
                               pub measurement: Option<MeasurementCost>,   // r7 (DR E14, A-02): D8 §27's MeasurementAction cost
                                                                           // (money, staff, track window, latency) when the option is one
                               pub dual_purpose: Option<AltId> }           // r7: an operating action that also yields this information
pub struct StudyLawValue { pub law_digest: Blake3,                      // the GeneratorLawRef or ElicitedLawRef digest
                           pub evsi: Option<ClaimValue<Money>>,         // None where no estimate on this law is admitted (r4: Estimate)
                           pub evpi_bound: Option<Money>,               // a bound on the unchanged opportunity set only
                           pub attainable_net_bounds: (Money, Money) }  // the frozen study policy's net advantage over
                                                                        // the best eligible immediate or defer policy
pub enum StudyWitness {                                                 // what a study could change, with no probability claim
    ChangesFeasibleAction { outcome: StudyOutcomeRef, from: AltId, to: AltId },
    ReversesRanking { outcome: StudyOutcomeRef, a: AltId, b: AltId },
    NarrowsBound { outcome: StudyOutcomeRef, bound: PremiseRef },
}
// Round 3 (review D item 6). Round 2 required `evsi: Estimate<Money>` and `evpi_bound: Money` on every option, which a
// SupportOnly scenario set cannot supply. Those fields move into `by_law`. SupportOnly leaves `by_law` empty and reports
// decision bounds and witnesses only. The study receipt additionally pins delivery, expiry, the comparator, the frozen
// follow-up policy digest, independent evaluation support, and the Monte Carlo precision of each law's values (§24.4).
// `StudyOutcomeRef` names one result in the `StudyLikelihood`'s outcome space (or the missing or late result);
// `StudyLawValue`, `StudyWitness` and `StudyOutcomeRef` are `frr-decide` types.
// r5 (CO4-I6-3, type lint): card shapes named above; variants are the round-4 comments and the cited sections' prose.
pub struct EvidenceSummary { pub weakest: EvidenceColour, pub claims: u32, pub unresolved: Vec<PremiseRef> }
pub enum FidelityTier { T0, T1, T2 }
// r7 (DR E06; I1 CO7-I1-5 (a)): the one wire type of D2 §9.3's flip-margin row, which is the semantic authority; the field
// meanings are §9.3's and are not restated here. D2's `FlipWitnessRef` addresses one `FlipBoundary` record.
pub struct FlipBoundary { pub axis: StressAxisRef, pub direction: CrossingDirection, pub tie: TieConvention, pub kind: FlipKind,
                          pub domain: SensitivityDomain /* D2 §8.2 */, pub bound: Option<AxisValue> /* None: no lower certificate */,
                          pub witness: Option<FlipWitness> /* None only for UnresolvedSearch */ }
// Was FlipCondition { premise, threshold: ClaimValue<Money>, from, to }, which could not carry hours, tons, dates or rights.
pub struct StressAxisRef { pub axis: Blake3 /* registered axis or joint path */, pub premise: PremiseRef, pub unit: AxisUnit }
pub enum AxisUnit { Quantity(ReportUnit) /* §32.2: hours, minutes, tons, trains per day */, Money(Currency), Date,
                    Category { list: CodeListId /* §26.3, e.g. a rights category */ } }
pub enum AxisValue { Quantity(Qty), Money(Money), Date(CivilDate), Category(String) }   // must match the axis unit
pub enum CrossingDirection { Upward, Downward, CategoryChange { from: String, to: String } }
pub enum TieConvention { AtBoundaryFlips, AtBoundaryHolds }   // a closed or an open boundary on the flipping side
pub enum FlipKind { FeasibilityLoss { alt: AltId }, ValueReversal { from: AltId, to: AltId }, UnresolvedSearch }   // §9.3's three
pub struct FlipWitness { pub at: AxisValue, pub world: Blake3 /* the admitted world or leaf where the decision changes */,
                         pub replay: Blake3 /* replay digest of the reversing evaluation */ }
// With `bound` None, the witness is an upper bound on the first flip. A domain with no flip has no FlipBoundary record; the card
// states the domain as checked instead.
pub struct ShadowPrice { pub kpi: KpiId, pub per_unit: Money /* of E[K-EV] */, pub valid: (Rational, Rational) /* validity range */,
                         pub goodhart: bool /* > 5% of program E[K-EV], §23.9 */ }
pub struct ShadowPricedConstraint { pub kpi: KpiId, pub bound: Rational, pub price: ShadowPrice }
pub struct KillGateSpec { pub gate: String /* a KILL-* or GATE-* ID */, pub trigger: PremiseRef, pub consequence: AltId }
pub struct ClusterCoverage { pub cluster: ClusterId, pub coverage: CoverageStatus /* §25.5 */ }
pub struct ReconciliationLine { pub decision_cost: Money, pub certified_actual: Option<Money>, pub urcs_view: Option<Money>,
                                pub explained: Vec<(PremiseRef, Money)> }   // §22.4: the three views are never netted into one
pub struct TerminalDiagnostic {                          // §28.4's rule, applied; "clear" is both Refuted
    pub dominated: DiagnosticStatus,                     // terminal-dominated-incremental: |ΔTV*| > 0.5·|ΔEV|
    pub sign_reversal: DiagnosticStatus,                 // the operating part and ΔEV differ in sign
}   // r7 (DR E07): D8 §28.7's DiagnosticStatus { Established, Refuted, Unresolved }. Was enum { TerminalDominatedIncremental,
    // SignReversal, Clear }, which had to call a sign-crossing interval either clear or a proven reversal
pub struct RegimeStatusSnapshot { pub version: RegimeVersion /* §26.3 */, pub status: LawStatus, pub cut: EvidenceCutId }
pub enum InfoAction { BuyStudy { likelihood: StudyLikelihoodRef }, Pilot { alt: AltId }, Defer { until: CivilDate } }
pub enum VoiStatus { Positive, Negative, Zero { reason: PremiseRef }, Indeterminate { se: Option<Money> /* None: exact or bound-based */ },
                     SupportOnly /* r6, review D item 7: no expectation-based status exists on this basis */ }
```

**Why no authorization field rather than a hard-wired `false`.** Mining hard-wires `execution_authorized = false`; B3 refines it into a computed field. Either version leaves an authority-shaped field on an object that agents produce and humans read. Keeping the computed flag only on the Cab envelope, where `frr-authz` alone sets it from a verified release (ID-20), gives it exactly one home, and makes "a card is not an order" a property of the type (PO-DEC-7) rather than a value that every consumer has to check.

**Why the signed incremental contribution.** C-B3-03 showed that a global terminal share can stay below 0.5 while the *difference* between alternatives comes mostly from terminal value (a redundant asset bought in the last tick). The card therefore reports, against a declared feasible baseline, the three signed paired amounts ΔEV, ΔTV* and the operating part ΔEV − ΔTV*, and applies §28.4's absolute rules: `terminal-dominated-incremental` when |ΔTV*| > 0.5·|ΔEV|, or when the operating part and ΔEV differ in sign (mirroring ARH-22, B3:598; one rule, owned by §28.4, H.2 row 44). The quotient is a signed number, not a `Ratio`: an illustrative ΔEV = −2 with ΔTV* = +5 gives −2.5, meaning terminal value is masking an operating loss. When ΔEV is inside its paired noise the quotient is suppressed and the signed amounts are kept. Fixtures cover negative total increments, cancellation near zero and a productive asset sold at the horizon.

**DESIGN · Bounds-only results end to end (r7, DR E07).** The §28.4 producer may return a terminal value that is supported only by bounds (D8 §28.7 `TerminalValue.tv: AmountResult<Money>`). r6's consumer required three point amounts and a diagnostic with no unresolved state, so a valid bounds-only receipt could not render without fabricated money. The card now carries:
- `TerminalReport.paired`: the producer's `PairedAmounts`;
- `ValueDecomp`: `AmountResult` components under a declared aggregate, or no entry at all;
- each diagnostic as `Established`, `Refuted` or `Unresolved`.

A bounded comparison whose interval straddles a diagnostic threshold leaves that diagnostic `Unresolved`. A paired dependence witness can establish a narrow difference even when the independent arm bounds are wide (D9 §32.2's paired-difference rule). No expected point is required under `SupportOnly`.
- *Counterexample:* a valid `TerminalValueReceipt` with both arms `Bounded` must render, serialize and replay a complete card.
- *Unresolved control:* a sign-crossing ΔEV interval leaves `sign_reversal` `Unresolved`.
- *Green control:* the paired witness narrows ΔEV to a sign-definite interval, so the diagnostic is established.
- *Named mutant:* `midpoint-fill` writes the interval midpoint as a `Point` and must fail. Existing point examples are unchanged (PO-DEC-10).

**DESIGN · Status quo and required response are different alternatives.** G-DEC-2 demands "do nothing", and G-DEC-9 refuses to price an alternative that violates a requirement. A common-carrier duty (§11101(a)), an expiring commitment or a cash covenant can make the literal no-op infeasible. Round 1's `AltStats` still required a mean, so an implementer could fill it with zero, drop the failing paths or fail to build the card. Each of those hides why the railroad has to act. The card therefore keeps both alternatives:
- **The literal no-op** is a disclosed disposition with its admissibility receipt and reasons.
- **The baseline** is the feasible continuation or the minimum required response on the registered support. `TerminalReport` and regret are computed against it.
- **Recourse.** The same rule applies at each delivered-information node (§24.5). A policy must name one action that meets the applicable hard requirements on every compatible leaf. The hindsight comparator may know which leaf occurred, but it must obey that leaf's requirements.
- **No feasible comparator.** The card is retained unranked, with the typed infeasibility, the blocking obligations and the repair paths (B8 §1.3; spine §7.11, requirements first).

### 24.4 The value of sample information

- **DESIGN · Estimator (mining §22.4, amended).** Pure EVSI is the preposterior quantity E_y[max_a E(U | a, y)] − max_a E(U | a) on an *unchanged* opportunity set. For finite discrete inputs it is summed exactly where practical. For simulation, a follow-up rule is learned on discovery draws, frozen, and evaluated on independent paired draws with common random numbers on the shared scenario index. The receipt reports that policy's value, its Monte Carlo precision, and the bound (or the unresolved gap) to the best achievable policy. Maximizing noisy estimates on the evaluation draws supplies no lower bound.
- **Why not plain nested Monte Carlo.** Maximizing noisy conditional means is positively biased: for a study with an irrelevant signal and two actions whose true value is zero, the mean of the simulated maximum is positive, and more outer replications only shrink the SE around the biased answer (Rainforth et al., "On Nesting Monte Carlo Estimators", ICML 2018). Scoring a frozen policy on separate scenarios removes that bias.
- **DESIGN · Zero check.** Zero pure EVSI is *certified* when exact enumeration or conservative bounds prove a common optimal action over all eligible study outcomes; the card then says "no study result changes the choice" (mining GB-29 pattern), and the certificate is recorded as a D2 §9.3 irrelevance-finding stability witness naming the exact decision, domain and any residual inputs it leaves open. This is the cheapest correct answer, and GB-DEC-1 shows it is not rare. Otherwise the card reports "no observed flip" with its evaluation coverage, or continues the evaluation.
- **A study is a likelihood, not a label.** Every `InformationOption` carries a `StudyLikelihood`: a confusion matrix by state for discrete studies, or an error distribution for continuous ones, with its own provenance and color. An `Assumed` likelihood triggers the "decision rests on assumption X" banner (G-DEC-5, was mining G-HELM-5).
- **DESIGN · Attainable study.** The study receipt pins the likelihood, the delivery-time distribution, the missing or out-of-window result, the principal, validity, cost and the follow-up actions actually available. Feasibility is re-evaluated at the delivery time, including lost booked capacity, expired offers and foregone cash: a traffic count delivered after a grant expires leaves a different feasible decision. A purchase option that itself changes rights or commitments (a letter of intent can alter demand or commitment) is an intervention with information, costed on the same scenario set. Delivery times and turnaround are assumptions until recorded.
- **DESIGN · Buy rule (C-B5-02; amended round 3, review D item 6).**
  - **Rule.** Recommend the frozen study policy only if its conservative net advantage over the best eligible immediate or defer policy is positive on the stated law (`StudyLawValue.attainable_net_bounds`, lower bound > 0). At exactly zero there is no buy.
  - **Elicited families.** A robust claim over an elicited family bounds this advantage for the *same* executable policy over every admitted law. Otherwise the card reports law-conditional results, one `StudyLawValue` per law.
  - **Comparator error.** A comparator estimate accounts for optimization error as well as sampling error.
  - **Feasibility and reporting.** Delivery-time feasibility is enforced (attainable study, above). The card reports lower and upper bounds, the assumed-input banner where applicable, and `Indeterminate` when the sign is unresolved.
  - **Support-only coverage.** Under `SupportOnly`, EVSI and EVPI are unavailable: the option takes `VoiStatus::SupportOnly` and leaves `by_law` empty. Where established, `support_net_bounds` holds checked bounds on the frozen study policy's net advantage over the declared feasible non-study comparator on the same leaves; an unbounded or unfinished comparison keeps its open side or stays `None`. The `StudyWitness`es show which observed results change feasible actions, where rankings reverse, and which bounds a study might narrow. No expectation-based buy decision is emitted. (r6, review D item 7: r5 promised bounds but had no field for them off `by_law`, and its status required a Monte Carlo SE.)
  - **EVPI.** EVPI is reported only as `evpi_bound`, for an upper-bound discard on the unchanged opportunity set it bounds. Using it to buy or rank studies is refused (G-DEC-8).
- **Railroad information options** (B5 §9.7 step 6): capacity studies with partner data; engineering estimate upgrades (AACE class 5 → 3); geotechnical work; customer commitments (letters of intent); traffic counts. Add terminal dwell studies from EP 724 series (E086), which are public. Candidate studies are drawn from D2 §9.2's unused-evidence register (accessible, admissible evidence not yet consumed) and ranked there by the same EVSI net of search, collection and delay cost, so Gauge and Train Order price a probe once.
- **Elasticity studies.** Price and reliability coefficients stay sensitivity ranges until independently anchored (§22.7). The information option "anchor the price coefficient" is valued by its EVSI over the coefficient profile that meets the same share-error gate, so it has value only where the pricing rank reverses within that profile (C-B5-02 `evidence_to_confirm`).
- **Closed forms where valid.** Gaussian top-two EVPI surrogates are used only on Gaussian sub-problems, with the assumption stated (mining §22.4).
- **Information is not entropy.** Entropy reduction is a secondary column, never the ranking key.
- **DESIGN · Measurement actions and dual-purpose operations (r7, DR E14 and A-02).** D8 §27's `MeasurementAction` (an inspection, a queue instrument, a source audit, a lawful informative service experiment, a scoped partner field request) is an `InformationOption` whose `measurement` field carries its `MeasurementCost`. Train Order owns the EVSI costing (I5's row defers it here).
  - **Costs and feasibility.** The option is valued by the same frozen-policy rule against the same eligible immediate and defer policies. Its money, staff, track window and latency compete with operations on the same scenario set, and a missing permission makes it infeasible rather than cheap. A result that arrives after the decision named in its `serves` deadline is charged in full and earns no value for that decision. It enters later decisions only as ordinary evidence (D8 §27.8; I5 CO7-I5-6 (b)).
  - **Dual-purpose actions.** An operating action that earns money and also reveals information names itself in `dual_purpose`. Its information gain is valued only on the paths where the action is actually taken, so cancelling it forfeits the gain.
  - **Belief bases.** D8 §27.8's belief objects map one to one onto §24.5's weighting bases: `ProbabilisticLaw` to `ProbabilityLaw`, `LawFamily` (`FamilyBasis::Elicited`) to `Elicited`, `SupportSet` (`SupportPoint` sets) to `SupportOnly`. A card built from a preview never invents particle weights, and an irrelevant extra support row manufactures no probability. `decide.preview` refuses a mean or CVaR over a family range or a support set (RC-621, D8 §31.7; I5 CO7-I5-6 (c)).
  - **Consistent with Rail Mill's study designer.** D6 §19.8's `StudyPlan` selects its laboratory, field, conservative and no-information arms with this EVSI on feasible choices. Its held-out decision regret net of study cost (T-ASSET-9) is the realized-outcome check of the same frozen-policy value, on §28's paired rules (I3 CO7-I3-4 (e)).
  - **Fixtures (PO-DEC-12).** A two-step experiment with a cost and a delayed report beats myopic control only when its result arrives in time. A dual-purpose action that is cancelled earns no information value. A costly noisy audit that cannot change the action is not bought. A measurement whose permission is absent is infeasible.
- **DESIGN · A frozen policy's gain is not the channel's value (r7, DR E10).** The difference between one frozen policy's values under two information structures is that policy's simulator-conditional gain. It is neither an upper nor a lower bound on the value of the information to an optimized decision class, because a policy can ignore an informative signal.
  - *Counterexample:* two equally likely states, a safe action paying 1, and two state-specific actions paying 10 if matched and −10 otherwise. Without information the optimum is 1; with a perfect signal it is 10, so the information is worth 9. A frozen always-safe policy gains 0.
  - *What `card.voi` reports, separately:* the current-policy gain; the gain of a policy adapted to each information structure at matched design and execution budgets (the frozen study policy of this section); the EVPI or decision-class upper bound; acquisition, integration and latency cost; and model and transport uncertainty.
  - *Scope of "upper bound":* the phrase applies only to the net gain of that same frozen deployment, with its restricted scope and any omitted nonnegative costs stated. A policy that reacts badly to a signal can show a negative gain, which does not make the information harmful. D8 §27.16 GB-GYM-2 and §22.7.4 follow this rule (I5 hand-off, CO7-I4-5).

### 24.5 The scenario index

One registered index is shared by every card in a program: Tariff, AFE and Section Gang cards evaluate alternatives on the same ω set (mining §23.4; B5 §9.7).

```rust
pub struct ScenarioIndex {                    // re-keyed from mining's {market, inflation, country, geology, execution, climate}
    pub demand: DemandPathId,                 // commodity × region; FAF-baseline-anchored (§22.7)
    pub fuel: FuelPathId,
    pub modal: ModalCostPathId,               // truck cost, including an autonomy branch (DR:282 via B5)
    pub rates: RatePathId,
    pub inflation: InflationPathId,
    pub regime: RegimePathId,                 // access rules, UP–NS outcome (E062), MRE parameters, Mexican trackage-rights actions (§26)
    pub disruption: DisruptionPathId,         // per-corridor outage and weather
    pub execution: ExecutionPathId,           // capex overrun and slip (reference classes, OPEN-CAP-1)
    pub competitor: CompetitorDrawId,
    pub labor: LaborPathId,
}
pub struct ScenarioSet { pub index_version: u32, pub draws: Vec<ScenarioDraw>, pub weighting: Weighting, pub digest: Blake3 }
pub struct ScenarioDraw {                     // r4 (review D item 6); r3: draws: Vec<(ScenarioId, ScenarioIndex)>
    pub id: ScenarioId, pub index: ScenarioIndex, pub draw_world: u64, // §15.10 DrawKey.world
    pub independent_unit: Blake3,             // evaluator-owned identity from the registered draw or cluster manifest
}
pub enum Weighting {                          // bound to the same scenario digest; `WeightingRef` names one by digest
    ProbabilityLaw { law: GeneratorLawRef /* named generator law; weights are its masses */, masses: Vec<(ScenarioId, Ratio)> },
    Elicited { family: Vec<ElicitedLawRef> /* one law or a credal family */, color: EvidenceColour /* Estimated; r4: Color */ },
    SupportOnly,                              // coverage of the admissible set; no probability claim
}
// `Weighting`, `WeightingRef`, `GeneratorLawRef`, `ElicitedLawRef`, `AdmissibilityReceipt(Ref)` and `AlternativeValuation` are
// `frr-decide` types; `PremiseRef` is §26.3's.
/// CRN: bind draw_world at enrollment through the evaluator's §14/§15 address contract.
/// Row IDs, mass, order, policy and proof IDs cannot derive or alter it. Entity streams keep
/// (world, stream, stable_entity_key, ordinal) (spine §7.7). (r3: `world_key(s: ScenarioId) -> WorldKey`.)
/// Recourse groups alternatives by what the decision principal can observe at the gate (nonanticipativity). The gate's
/// versioned observation schema projects delivered evidence, observable time and the principal's own action history.
/// Equal canonical projections at the same gate and principal share one action. Complete scenario identity is reserved
/// for evaluation: evaluator-only leaves and proof IDs never enter the policy key (round 3, review D item 1).
pub struct StageInformationSet { pub gate: StageGateId, pub principal: RoleRef, pub observable_digest: Blake3,
    pub witnesses: Vec<(ScenarioId, EvidenceCutId)> }   // evaluator-side justification, including delivery and scope
// Round 2 keyed the set by `delivered_history: EvidenceCutId` with `members: Vec<ScenarioId>`. Two receipts with different
// identities can carry the same decision-relevant content, so keying on the cut ID could reintroduce foresight.
```

- **Each path is a registered generator** with provenance, version and color. Regime paths reference `RegimeVersion` branches (§26.3). Their weights, where any are claimed, are elicited, docket-informed priors with color `Estimated` (B5 §9.9).
- **DESIGN · Scenario support and weights.** §22.7 deliberately admits large response sets whose probabilities are unidentified. Giving three shocks equal weights because three were enumerated would still move expected value, CVaR and the study-buy decision. So `Weighting` is bound to the same scenario digest and admits exactly one of three bases:
  - a named probability law;
  - an explicitly elicited law or family of laws, tagged `Estimated` (docket-informed priors);
  - support-only coverage.

  Mean, quantiles, CVaR, EVSI and a probabilistic flip rate each name the weighting basis they were computed under, or stay unavailable. Support-only evaluation returns bounds, reversals and worst-case regret, and its whole-set conclusions depend on coverage of the admissible set. Elicited weights can still power a labeled conditional decision. Bootstrap selection stability (§24.6) is conditional on a resampling design that represents the registered draws. Confirmatory scenario counts stay distinct from the number of rows used to cover a sensitivity set. §25 uses the same contract when it computes CVaR or draws a bootstrap sample.
- **DESIGN · Draw identity (r4, review D item 6).** The scenario digest binds the row-to-draw mapping, the independent-unit manifest and the weighting. Copies of one evaluated leaf share its index, draw key and independent unit. Sum their exact mass per admitted law before statistics, deduplicate them for support-only bounds, and resample by the registered independent units. Registered sensitivity variants may intentionally reuse exogenous draws and remain in their shared independent unit. An independently enrolled draw can differ even when its scenario index matches. Why: r3 required duplicate-row invariance while deriving the Philox world key from `ScenarioId`, so a literal implementation changed weather, failures and arrivals for an alias with a new row ID, and counting aliases as independent bootstrap units could make a weak decision look stable.
- **DESIGN · Weighting fixture.** Replay two leaves with an actual stochastic event. Alias one leaf under different row IDs and split its mass under each law. Its event trace, evaluated values, effective denominator, rankings, bounds and paired resampling results must agree with the unsplit case. Repeat under support-only weighting. Mutants that derive RNG from row IDs, default to equal mass per row, or count aliases as replicates must fail. (r3's fixture duplicated already-computed values, which cannot catch a row-keyed RNG.)
- **UP–NS (E062)** enters as a regime path with "approved with conditions", "approved" and "denied or withdrawn" branches while FD 36873 is pending (branch names DESIGN). It is transient state: when the Board decides, the register records the decision and the path collapses (§26.7).
- **Year-type compression** makes capital oracles affordable (A-CAP-1, was B5 A-003; HYPOTHESIS under MF-4). Its validity, conditional on end-state carry-over, is OPEN-CAP-2.
- **Information sets (DESIGN; amended in round 3, review D item 1).** Stage-gate recourse (§25.7) and any adaptive policy on a card are keyed to `StageInformationSet`s: what the deciding principal has been delivered by each gate, under Gauge's per-principal visibility (MF-2; §6).
  - **Construction.** Construct the sets on the reachable histories of the evaluated policy, applying that visibility at each gate. The partition can depend on the choice: a purchased study, a delayed grant or a deferred possession can change it. A partition keyed once from scenario paths would either give a skipped-study policy free information or deny a purchased study its value.
  - **Freeze.** Freeze the observation schema, and the policy's action for each reachable key, including its admissible fallback for a late, missing or unseen report.
  - **Refusal.** An action indexed by full scenario identity is anticipative. It is refused outside evaluation, except as a labelled perfect-foresight bound.
  - **One scenario set.** Use one shared scenario set for comparisons, even when different policies induce different information partitions.

**Why one shared index.** Regret is only meaningful against the same scenario set (G-DEC-7, was mining G-HELM-7), and capital interactions only exist if both members of a pair face the same draws. Per-card scenario sets would also let a card author choose favorable draws.

### 24.6 Robustness views on every card (mining §22.5)

- **Regret.** Per scenario, regret is the value of the best *feasible* hindsight action on the shared support minus the value of the evaluated feasible policy (PO-DEC-4, was mining PO-PUSH-11: regret ≥ 0). The maximum is always shown; the mean only under an admitted probability or elicited weighting (§24.5). The comparator is labeled "best in hindsight (perfect foresight)". It is a useful bound, not an implementable policy, and it must still obey each leaf's hard requirements. Adaptive alternatives are compared on `StageInformationSet`-indexed policies (§24.5).
  - **Failing leaf.** If a policy fails a hard requirement on an applicable leaf, the card retains that leaf and its reason and withholds the policy's aggregate rank.
  - **No feasible comparator.** If a leaf has none, the regret receipt reports that gap.
- **Minimax regret and Wasserstein DRO** over contested family weights: regime branches, demand-model variants, modal paths.
- **Selection stability.** For portfolio decisions, selection frequency over ≥ 200 bootstrap resamples of the scenario set, under a resampling design that represents the registered draws (§24.5). Below 0.8 the card is flagged "fragile" and shows the runner-up and its flip probability. Under support-only weighting it shows the reversal witnesses instead of a probability.
- **Model-conditional rankings.** Every ranking is re-run across the demand model's card variants, and rankings and binding requirements are re-evaluated over the joint response and equilibrium set of §22.7 (endpoints alone can miss an interior reversal). A ranking that flips, or a reversing witness inside the set, is `model-conditional` and cannot be promoted (B3:596); the card names a separating measurement or an observable flip condition.
- **Equilibrium (DESIGN).** The start census and residual diagnostics of §22.7 are retained (`ConvergedFromTestedStarts` with a residual bound, `MultipleFixedPoints`, `Oscillating`, `Unresolved`; A-ECON-4). They are diagnostics, not evidence of equilibrium selection. Residuals show that the tested iterates satisfy the equilibrium equations to a tolerance. Every registered start can still converge to one solution while another feasible basin exists, and a bounded set with two equilibria can still yield an invariant ranking.
  - **Robust choice.** It requires a bound on decision differences and requirements over the joint response and reachable equilibrium set, or an explicit selection mechanism with its own evidence scope. Demand-induced value outside that bound is carried into the decision interval.
  - **Assumed selection law.** A ranking under one is reported as model-conditional.
  - **Otherwise.** The card shows the witness or the unresolved interval and makes no point ranking.
  - **Fixtures (PO-ECON-9).** A hidden basin that reverses the result although the tested starts converge, and multiple bounded equilibria that all preserve the same choice (C-B5-02).

#### 24.6.1 The decision validity atlas (r7, DR A-01; staged M4)

**Purpose.** A card says which alternative wins on its scenario set and where it flips along named axes. The atlas combines the shared scenario paths, the `FlipBoundary` records, the admissible domains and the robustness views into one inspectable map of where a decision stays defensible.

**Decision it enables.** It answers a capital program or operating policy's two practical questions: in which admitted regions the recommendation holds, and which observation would most cheaply resolve the boundary that could change it. That observation feeds §24.4's measurement options.

```rust
pub struct DecisionAtlas {                               // r7 (DR A-01); frr-decide
    pub card: DecisionCardRef, pub axes: Vec<StressAxisRef>,   // e.g. demand, fuel cost, crew availability, delay tail,
                                                         // infrastructure condition, financing assumption, model family
    pub domain: SensitivityDomain, pub families: Vec<Blake3 /* admissible model families */>,
    pub regions: Vec<AtlasRegion>,                       // disconnected regions and categorical changes are kept separate
    pub coverage: AtlasCoverage,
}
pub struct AtlasRegion {
    pub cell: Vec<(StressAxisRef, AxisValue, AxisValue)>,  // a box, or a categorical cell when the two values are equal categories
    pub best: Option<AltId>,                             // best-supported action; None when unresolved
    pub regret: Option<Bounds<Money>>,                   // where an admitted basis supplies one
    pub binding: Vec<PremiseRef>, pub unresolved: Vec<AltId>,
    pub separating: Option<InfoAction>,                  // the observation most likely to change the decision here
    pub edges: Vec<FlipBoundary>,                        // counterexamples at its boundary, each with its witness
    pub certificate: RegionCertificate,
}
pub enum AtlasCoverage { Exhaustive { cells: u32 }, Sampled { points: u32, design: Blake3 } }
pub enum RegionCertificate { Exact, CheckedBound, SampledOnly }   // a Sampled atlas can never carry a continuous-domain certificate
```

- **The strongest artifact is a small counterexample at a boundary.** It is an admitted world in which the recommendation changes, together with the precise change that caused it. For a siding, that might be the mix of train lengths rather than aggregate traffic. For a maintenance program, it might be uncertainty about renewal effectiveness rather than the failure-rate mean.
- **No universal distance.** A nearest-world claim is made only relative to a registered axis, path or metric and its checked bound (D2 §9.3).
- **Prerequisites.** `FlipBoundary` (M1), the §25.6 exact small cases (M2) and D2 §9.3 flip margins all exist by M3, so the atlas is staged at M4.
- **First demonstration (GATE-DEC-4, M4).** A two-resource network with two plausible model families and three candidate investments.
  - *Exhaustive case:* enumerate the small case exhaustively and recover every disconnected decision region, each with a boundary witness.
  - *Sampled control:* a sampled map of the same case never receives a continuous-domain certificate, and a planted thin region missed by sampling is reported as uncovered.
  - *Viewer:* the user can move a parameter and inspect the corresponding witness and evidence basis.
  - *Named mutant:* `monotone-threshold` reports one scalar threshold per axis and must fail on the disconnected-region case.
- **Kill (KILL-DEC-2).** In two placebo-controlled panel reviews (the GATE-DEC-2 design), suppose atlas views change or sharpen no decision compared with the plain card. Then the atlas stays an analysis export.

#### 24.6.2 Causal explanations of delay, cost and regret (r7, DR A-03 with E09; staged M4–M5)

**Purpose.** A sum of labelled numbers is not a causal explanation. In a congested system two changes can be substitutes or complements: removing either of two simultaneous blockers can recover nothing while removing both recovers a large loss. This subsection builds the explanation from explicit counterfactual interventions instead.

**Decision it enables.** It gives a disciplined answer to "what should we change next?". The mechanisms it identifies become §25.4 candidates (operating, maintenance or capital), and the same machinery serves engineering diagnosis and training.

- **Event-dependency view.** From D5 §15.11's committed-fact `WaitDependency` view (I3), Train Order links a missed connection or a delay to its necessary predecessors: incoming lateness, crew expiry, inaccessible cars, an occupied departure track, a power shortage, and contractual dispatch priority.
- **Interventions.** Each mechanism is a D5 §15.11 `InterventionBody::Mechanism { wait, patch }` run as a paired intervention under CRN (§22.4.2) that removes or changes it, recorded in `AttributionBasis.intervention_graph`. D5's GATE-KERN-10 (M5) files the kernel half, meaning the replay and the joint-blocker run. GATE-DEC-5 files the attribution half (I3 CO7-I3-4 (a)). Singles, the joint intervention and their interaction are reported explicitly under the card's `AttributionConvention`.
  - A telescoping attribution shows its order.
  - A Shapley allocation is an accounting convention, not a unique discovery of physical causation.
- **Regret.** D8 §28's `RegretAttribution` (I5) decomposes policy regret into information, model class, optimization budget, execution, and interaction with other actors. It uses this `AttributionBasis` directly and defines no convention of its own (I5 CO7-I5-6 (d)), so it shares the same intervention design and keeps a residual interaction. The pieces are never promised to be uniquely additive.
- **Information limits.** An explanation shown to an actor is cut at that actor's `InformationCut`. A mechanism the actor could not have observed is labelled evaluator-only.
- **Prerequisites.** The §22.4.2 paired runs and D8's regret attribution exist by M3. D5's mechanism interventions pass GATE-KERN-10 at M5, so the attribution half is staged at M5 after it. The view is drafted at M4 on hand-built interventions.
- **First demonstration (GATE-DEC-5, M5).** A missed train connection needs both an available crew and a clear departure track; the loss is L (illustrative).
  - *Witness:* removing either blocker alone recovers 0, and removing both recovers L. This is the V(a,b) = ab witness of PO-DEC-5.
  - *Required result:* the explanation names the joint intervention, never claims that either single cause explains the whole loss, and keeps the actor's information limits.
  - *Named mutant:* `single-cause` attributes the loss to the first blocker in time and must fail.

#### 24.6.3 Causal transportability and model disagreement as decision products (r7, DR E13)

**Purpose.** Predictive agreement on published aggregates does not select among causal mechanisms that give opposite responses to a pricing, service or maintenance intervention. For a proposed intervention, the card therefore shows:
- which causal mechanisms must transfer from the evidence to this railroad;
- where the admissible models disagree;
- the smallest observation or permitted experiment that would resolve the decision.

```rust
pub struct CausalDecisionSpec {                          // r7 (DR E13); frr-decide. Bound by every intervention-value claim
    pub action: AltId, pub policy: Blake3 /* policy version */, pub baseline: AltId,
    pub population: PremiseRef /* eligible units */, pub interference: PremiseRef /* network spillover scope */,
    pub timing: Bounds<Tick>, pub observation_policy: Blake3, pub review: Option<ReviewerPolicyRef>,   // D8 §29 (I5)
    pub mode: Option<InterventionMode>,                  // D8 §28.7: recommendation offer versus standing execution (P-04)
    pub outcome: PremiseRef, pub perimeter: FlowPerimeterRef, pub value_basis: ValueBasisRef,      // §23.4.1
    pub identification: IdentificationBasis,
    pub assumptions: Vec<PremiseRef>,
    pub transport: Vec<PremiseRef>,                      // target-versus-evidence differences that must transfer
    pub disagreement: ModelDisagreement,
}
pub enum IdentificationBasis { Randomized { design: Blake3 }, NaturalExperiment { design: Blake3 }, ModelOnly { families: Vec<Blake3> }, None }
pub enum ModelDisagreement {
    Agree { certificate: Blake3 /* scoped robustness certificate over the admissible causal models */ },
    Reverses { witness: FlipBoundary, proposal: Option<InfoAction> /* the decision-specific evidence to acquire */ },
    Unbounded { reason: PremiseRef },
}
```

- **Rule.** Observation-law equivalence does not imply intervention equivalence.
  - Where the admissible causal models agree on the decision, the card issues that scoped robustness certificate.
  - Otherwise it returns the reversal witness and an evidence-acquisition proposal (§24.4), and the ranking stays model-conditional (§24.6).
- **No silent reuse.** A change to the review policy, the intervention mode or the interference population requires a reassessment, never an automatic reuse of the receipt (P-04's distinction, D8 §29.8).
- **Anchors.** D2 §10.5, which cites this spec by name for its transport rule and its fixture (I1, CO7-I1-6 and CO7-I1-11), §25.4's identifying-design requirement for real-corridor intervention claims, and D8 §29.8's assignment rules (I5).
- **Fixtures (PO-DEC-11; GATE-DEC-6 at M4).**
  - *Counterexample:* two mechanisms match every admitted observational summary but predict opposite responses to one intervention. The predictive qualification may pass, but the intervention ranking must stay conditional and show the reversal.
  - *Green control:* a randomized identifying fixture separates the two mechanisms, and the ranking becomes certified on its scope.
  - *Promotion mutant:* promoting the intervention ranking because the predictive qualification passed must fail (D2 §10.5).
  - *Reuse mutant:* changing the reviewer policy or the interference population while reusing the receipt must fail.
- **Staging.** The spec is required from M2 for any claim that values an intervention on a real corridor (G-DEC-13, with GATE-CAP-4). The disagreement product and the evidence-acquisition proposal are staged at M4.

### 24.7 Decision catalog

Effect classes use B3's names (B3:835–846); §29 owns the numbering and the matrix.

| Decision | Card source | Typical alternatives | Dominant uncertainty | Effect class of its drafts |
|---|---|---|---|---|
| Spot quote band | Tariff §22.8 | Bands by lane class | Shipper response (ranges) | `Ec2CommercialMinor` inside the band |
| Contract offer, renewal, incentive | Tariff §22.8 | Terms, volumes, service commitments | Shipper alternatives; C3 on congested lanes | `Ec3CommercialBinding` |
| Accept or decline a contract or exempt movement | Tariff §22.8 | Accept, re-price, decline (decline is not an alternative to a reasonable request within §11101(a); the card queries §26 per action and movement, EV-019) | Capacity externality | `Ec3CommercialBinding` |
| Service plan and blocking change | Trip Plan §16 | Plans with checker certificates | Volume and connection reliability | `Ec1InternalPlan` |
| Maintenance program on congested territory | Section Gang §18 with Tariff (CF-08) | Window schedules replayed with detours and service | Degradation; track-time value | `Ec1InternalPlan`; contracts `Ec3` |
| Capital program | AFE §25 | Cluster portfolios | Interactions; demand; execution | `Ec6CorporateStrategic` |
| Branch line action | AFE §25.8 | Retain, rightsize, sell, lease out, railbank, discontinue, abandon | Prospect arrivals; buyer value | `Ec6CorporateStrategic` |
| Lease vs buy (cars, locomotives) | AFE §25.9 | Own, lease, pool | Cycle time; residual value | `Ec3` or `Ec6` by threshold |
| Interchange agreement | Tariff §22.9 | Run-through, haulage, trackage rights, steel-wheel interchange terms | Neighbor capacity | `Ec3CommercialBinding` |
| Regulatory filing or response | Rule Book §26 | File, settle, do nothing | Regime branch | `Ec6CorporateStrategic` |
| Study purchase | Any card | Buy, defer, decline | Study likelihood | `Ec3` above its purchase threshold |

### 24.8 Retrospective cards and the no-hindsight rule (mining §22.6)

- A retrospective card is built bitemporally, as known at the decision date, using only evidence recorded by then and visible to the deciding principal under Gauge's per-principal visibility (D2 §6.3 `InformationCut::Actor` on a `Dated` visibility relation, with no delivery cursor; r6, CO6-I1-7 (c)), not merely the date a document reached a public archive. Its regime citations bind the archived `RegimeVersion` cut of that date (§26.3), so a later vacatur does not rewrite what the decision-maker saw. A retrospective card that uses later evidence is refused (G-DEC-4, was mining G-HELM-4).
- **Railroad cases come from public dockets.** STB abandonment and line-sale dockets carry line traffic and revenue data, and merger and construction EIS documents carry segment trains per day (E095). These are the natural retrospective cases: T-ECON-14 (was B5 T-014) hindcasts branch-option rankings against outcomes in those dockets, with the stated weakness that dockets are a survivor-selected sample.
- GATE-DEC-2 puts two such cards in front of an executive or ex-executive panel in M2 (spine §9: Tariff and AFE DecisionCards are M2 exit work).

### 24.9 Interfaces

| Direction | Counterpart | What crosses |
|---|---|---|
| In | §22 Tariff | Decision costs by level, C3 surfaces, reconciliation lines, demand ranges and equilibrium status |
| In | §25 AFE | Portfolio values, `ValueDecomp` (r7: optional, under its `AttributionBasis`), coverage status, regret |
| In | §23 Paymaster | KPI price list and shadow prices; certified actuals for C1 driver fits |
| In | §26 Rule Book | Regime branches, per-action applicability receipts (admissibility of alternatives, with repair paths), determinations |
| In | §18 Section Gang, §16 Trip Plan | Intervention candidates and plan alternatives |
| In | D8 §27–§28 (I5), §15 Train Sheet (I3) | r7: `MeasurementAction` and its `MeasurementCost` for §24.4 options (DR A-02); the belief-object basis (DR E14); regret attribution and `InterventionMode` for §24.6.2–§24.6.3; the §15 journal's intervention points for explanations (DR A-03) |
| Out | §29 Interlocking | A frozen `DecisionCardRef`, selected alternative and effect-draft request, with the frozen `CapitalProjectRef` when applicable. §29 constructs the draft, binds those references and the canonical payload, and supplies the checked association for Cab to render. Clearance and the authoritative draft digest remain §29's (ID-20). Review bundles cite the card by `DecisionCardRef` (D8 §29.7) |
| Out | Gauge forecast ledger | Registered forecasts per card |
| Out | §31 Cab | Verbs registered in D8 §31.3 (r4; I5 CO4-I5-5(d)). Owner registry rows (DESIGN): `card.build` (`run`; a `DecisionCard` and its `DecisionCardRef`), `card.voi` (`run`; the §24.4 `InformationOption` column with its study receipt) and `card.retro` (`run`; a retrospective card as known at its anchor, refused under G-DEC-4) |

### 24.10 Discriminating experiments

| Test | Discriminates | Expected signal | Potency check | When |
|---|---|---|---|---|
| EVSI known-answer suite (GATE-DEC-1) | Whether the frozen-policy estimator and the buy rule are correct | Exact enumeration matches §24.12 at the five registered accuracies; false-buy upper bound ≤ .10 and detection lower bound ≥ .80 over 100 campaigns per simulated fixture at matched budget; χ² over K discrete problems with closed-form EVSI at α = 0.01 as an estimator check (§24.13) | GB-DEC-1 and mining GB-29 are members. A deliberately biased estimator (EVPI in place of EVSI) and a same-sample maximizer on an irrelevant signal (whose simulated value is positive) must both fail | M1 |
| Coefficient profile (C-B5-02 `evidence_to_confirm`) | Whether pricing cards are robust to the unidentified price coefficient | Count pricing-rank reversals among coefficient pairs that meet the same share-error gate | Plant a two-coefficient world (the 45% vs 12% logit of GB-ECON-4); the profile must report the reversal | M2 |
| Retrospective panel (GATE-DEC-2) | Whether cards change executive conversations | At least one of two cards judged decision-changing | The panel also reviews a placebo card with no flips; it must not be judged decision-changing | M2 |
| Signed incremental terminal contribution | Whether cards are terminal-dominated | Redundant-capex foil card is labeled `terminal-dominated-incremental`; a negative-ΔEV card with positive ΔTV* is flagged as a sign reversal | Run with the signed contribution disabled: the foil must then pass unnoticed. Fixtures include cancellation near zero and a productive asset sold at the horizon | M2 |

### 24.11 Assumptions

| ID | Assumption | What breaks if false | Measured by |
|---|---|---|---|
| A-DEC-1 (new) | Study likelihoods for rail studies (capacity, geotechnical, traffic counts) can be estimated with provenance, from past study accuracy or engineering judgment recorded as `Assumed` | EVSI is unanchored; cards show banners instead of buy decisions | Count of `Assumed` likelihoods on M2 cards |
| A-DEC-2 (mining §22.4) | Information value concentrates in discrete commitments, so whole-railroad POMDPs are not needed in v1 | Continuous operating decisions would carry unpriced information value | Comparison on Test Track worlds after M3 |
| A-DEC-3 (new) | An executive or ex-executive panel is available for GATE-DEC-2 | The gate cannot run; Train Order makes no product claim | Owner action by M1 |

### 24.12 Galaxy-brain card (illustrative values)

**GB-DEC-1 · An 80%-accurate congestion study is worth nothing (C-B5-02).**
- **Set-up (GB-CAP-1 numbers).** P(terminal T congested) = 0.5. The pair {S1, L1} is worth $26.38M in both states. S1 alone is worth $5.11M if T is congested and $29.88M if not.
  - E[S1 alone] = 0.5 × 5.11 + 0.5 × 29.88 = $17.50M < $26.38M, so the default is the pair.
  - With perfect information: congested → pair ($26.38M); not congested → S1 ($29.88M). EVPI = 0.5 × (29.88 − 26.38) = **$1.75M**, against a $0.4M study. B5 stopped here and bought the study.
- **The decision threshold.** S1 alone beats the pair when the posterior P(congested) < (29.88 − 26.38)/(29.88 − 5.11) = 3.50/24.77 ≈ **0.1413**. The displayed $26.38M is used throughout; C-B5-02's 0.1405 came from a rounded $26.4M and is superseded (round-1 arithmetic check).
- **A symmetric study with accuracy a.** A "congested" signal keeps the pair. A "not congested" signal has probability 0.5 and leaves posterior P(congested) = 1 − a.
  - At a = 0.80 the posterior is 0.20 > 0.1413: the choice does not change, so pure **EVSI = 0** (certified by exact enumeration, §24.4).
  - For a ≥ 0.5, EVSI(a) = 0.5 × max(0, 3.50 − 24.77 × (1 − a)) $M.

| Accuracy a | Posterior after "not congested" | EVSI ($M) | Buy at $0.4M? |
|---|---|---|---|
| 0.80 | 0.20 | 0 | No (the choice cannot flip) |
| 0.86 | 0.14 | 0.016 | No |
| 0.88 | 0.12 | 0.264 | No |
| ≈ 0.8910 | ≈ 0.1090 | 0.400 | Break-even (a = 1 − 2.70/24.77; C-B5-02's "about 89.2%" used the rounded pair value) |
| 0.95 | 0.05 | 1.131 | Yes |
| 1.00 | 0 | 1.750 (= EVPI) | Yes |

- **Intuition.** A study pays only through the decisions it can change. EVPI says a perfect study is worth $1.75M; the study actually on offer must be about 89% accurate just to repay its price.
- **What the card shows.** `evpi_bound` $1.75M; `evsi` by the study's registered likelihood; first positive pure EVSI above a ≈ 0.8587; break-even accuracy ≈ 0.8910; status `Zero{reason: "no study result changes the choice"}`, certified, at a = 0.80. This fixture assumes unchanged alternatives and immediate delivery; a delayed result is valued under the attainable-study rule (§24.4).
- **Flip.** A prior P(congested) closer to the threshold, a cheaper study, or an asymmetric study that rarely misses congestion.

### 24.13 Guards, proof obligations, gates and kills

| Guard (evaluated in order) | Condition | Action |
|---|---|---|
| G-DEC-1 (was mining G-HELM-1, lifted by B5 §9.12) | A safety or hard constraint would be priced, or a safety, legal or sign-off flag would be set by a card | Refuse; route to a human; no card |
| G-DEC-2 (was mining G-HELM-2) | The literal no-op disposition is missing, or an economic ranking has no feasible comparator on the same scope | Refuse the ranking. Show the status quo, the required response and the reasons. When no comparator is feasible, emit an unranked card with the blocking obligations and repair paths |
| G-DEC-3 (was mining G-HELM-3) | Card color above the weakest material input | Refuse |
| G-DEC-4 (was mining G-HELM-4) | A retrospective card uses evidence recorded after its as-known-at anchor | Refuse |
| G-DEC-5 (was mining G-HELM-5) | A top-3 sensitivity input or a study likelihood is `Assumed` | Banner "decision rests on assumption X" |
| G-DEC-6 (was mining G-HELM-6) | VOI reported without its Monte Carlo precision, status, or the study receipt of §24.4 (frozen follow-up policy, independent evaluation support, delivery and expiry) | Refuse the VOI column |
| G-DEC-7 (was mining G-HELM-7) | Regret or comparison computed against a different scenario set from the alternatives' values | Refuse |
| G-DEC-8 (new, C-B5-02; extended r7, DR E10) | EVPI used to buy or rank a study; a study valued by maximizing estimates on its own evaluation draws; or one frozen policy's gain from an information channel reported as an upper bound on that channel's value to the decision class | Refuse; evaluate the frozen study policy (§24.4, GATE-DEC-1), and report the current-policy gain, the adapted-policy gain and the EVPI bound separately |
| G-DEC-11 (new) | A recourse or adaptive action indexed by full scenario identity rather than by a `StageInformationSet` (§24.5) | Refuse outside evaluation; label any perfect-foresight value as a bound |
| G-DEC-9 (new) | A policy violates a requirement, lacks a regime grant, or needs a materially unresolved premise on a compatible leaf | Mark the leaf `RefusedByRegime`, `RefusedByRequirement` or `Unresolved` in the admissibility receipt and refuse the policy's rank; never price it. Fixtures: a mandatory service request where the no-op is unavailable, an admissible minimum-service baseline, and a defer policy that misses a deadline in one leaf. Dropping the leaf or ranking the refusal at zero must fail |
| G-DEC-10 (new, spine §7.11) | A card ranks alternatives on OR or any KPI instead of K-EV | Refuse |
| G-DEC-12 (new r7, DR E07 and E06) | A card turns a `Bounded` or `Unresolved` amount into a point (a midpoint, a zero or a sentinel); calls a straddling diagnostic established; or encodes a non-money flip axis under a money unit | Refuse the card field; carry the producer's `AmountResult` and `DiagnosticStatus` and the axis's native unit |
| G-DEC-13 (new r7, DR E13) | An intervention-value claim has no `CausalDecisionSpec`; or a spec is reused after its review policy, intervention mode or interference population changed; or a ranking on which admissible causal models disagree is presented unconditionally | Refuse the claim, or label the ranking model-conditional with its reversal witness and evidence proposal (§24.6.3) |

| PO | Statement | Verification |
|---|---|---|
| PO-DEC-1 (was mining PO-HELM-1) | Pure EVSI is nonnegative on a common opportunity set; the exact estimator matches the oracle, and the simulation receipt distinguishes policy-evaluation error from optimization error | Exact ties with an irrelevant signal, an informative signal, delayed or missing delivery, independent evaluation of a frozen follow-up rule, and conjugate toys (retained) |
| PO-DEC-2 (was mining PO-HELM-2) | The frozen card digest is a pure function of (anchor, inputs, seeds, code), available before effect preparation (r5, review D item 1) | Replay before and after constructing a draft. Preparing or retrying a draft must leave the card digest unchanged. Substitute another card revision, alternative or AFE revision in the returned association and require refusal (BD-0200, BD-0283) |
| PO-DEC-3 (was mining PO-HELM-3) | Every registered forecast resolves or carries a declared non-resolution | Ledger audit |
| PO-DEC-4 (was mining PO-PUSH-11) | Regret ≥ 0, from the best feasible hindsight action over the same scenario support; the comparator is labeled perfect foresight and obeys each leaf's hard requirements | Property test, plus a leaf where the unconstrained hindsight optimum violates a requirement (it must not be the comparator) and a leaf with no feasible comparator (the gap is reported) |
| PO-DEC-5 (was B5 PO-VAL-2; amended r7, DR E09) | Under its declared `AttributionBasis`, a `ValueDecomp`'s components plus its explicit `interaction` term reconstruct the authoritative paired `total`: exactly when it is a `Point`, and inside its enclosure when it is `Bounded`. The total carries no extra economic charge. The labels mean what the convention says, and they carry causal claims only with an identification basis. (Was "components sum exactly to the alternative's total", which every split of an interaction satisfies) | Exact identity test, plus the V(a,b) = ab witness, where the joint gain is 1 and each single mechanism alone gives 0. Ordered (a, b) gives (0, 1) and ordered (b, a) gives the 1 to the other label, so the labels move and the total does not; the order is shown. Shapley gives ½ and ½. `MainEffectsPlusInteraction` gives 0, 0 and an interaction of 1. A method claiming order invariance must prove it on the witness. The mutant `silent-interaction`, which folds the interaction into `demand_induced` under `MainEffectsPlusInteraction`, must fail. A bounded alternative carries `Bounded` components and no point (E07) |
| PO-DEC-6 (new, C-B5-02) | Pure EVSI ≤ EVPI on the same opportunity set; GB-DEC-1 gives EVSI = 0 at a = 0.80 and break-even at a = 1 − 2.70/24.77 (≈ 0.8910) | Exact fixture using the displayed input values |
| PO-DEC-7 (new) | `frr-decide` exports no type with an authorization, approval or execute field, and `EffectDraftRef` has no public constructor outside `frr-authz` | Compile-fail tests; public-API lint |
| PO-DEC-8 (new; extended r4) | All alternatives on one card, and all cards in one program, carry the same `ScenarioSetDigest` and the same bound `Weighting`. Row aliases preserve random draws and the independent denominator | Card validator and the §24.5 stochastic replay fixture (an equal-probability-per-row fallback, a row-keyed RNG and alias-as-replicate resampling must fail). Run it through both Train Order and the AFE comparison in BD-0201 |
| PO-DEC-9 (new r7, DR E06) | A `FlipBoundary` keeps its axis's native unit, direction, tie convention and kind. A witness without a lower certificate stays an upper bound on the first flip. A nearer feasibility flip is never replaced by a farther value reversal | D2 PO-EPI-11's siding fixture encoded through the public card schema round-trips byte-equal, and 1.5 h and 90 min are one boundary. Tonnage, date and rights-category axes also round-trip. Mutants: a duration under a money unit, a witness promoted to a checked bound, and the farther reversal reported as the flip all fail. M1 (BD-0341, upstream BD-0149, BD-0151 and BD-0344; §6 "First" suite item 18; was "BD-0149, BD-0151", CO7-I6-4 (b)) |
| PO-DEC-10 (new r7, DR E07) | A card renders, serializes and replays from a bounds-only §28.4 receipt with no fabricated point. Each terminal diagnostic is `Established`, `Refuted` or `Unresolved` | The §24.3 fixtures: both arms `Bounded`; a sign-crossing interval stays `Unresolved`; a paired witness establishes a narrow difference. The `midpoint-fill` mutant must fail, and the existing point examples are unchanged. M1 (BD-0341; §6 "First" suite item 18, and BD-0341 reruns item 13's `mut-dr-13-midpoint`) |
| PO-DEC-11 (new r7, DR E13) | An intervention-value claim binds a `CausalDecisionSpec`. Two mechanisms that agree on every admitted observational summary but disagree on the intervention leave the ranking conditional until an identifying design separates them | The §24.6.3 fixtures, which also prove D2 §10.5's (I1, CO7-I1-6 (a)): an observationally equivalent pair with opposite intervention responses, where the predictive qualification passes and the intervention ranking stays unresolved; a randomized separating fixture; a promotion mutant that promotes the intervention ranking on the predictive pass alone, which must fail; and a reused receipt after a reviewer-policy or interference-population change, which must fail. M2 for the refusal (BD-0368); the product is GATE-DEC-6 at M4 (BD-0376, BD-0377) |
| PO-DEC-12 (new r7, DR E14 and A-02) | A measurement or dual-purpose `InformationOption` is valued by the frozen-policy rule with its full cost (money, staff, track window, latency, permission) on the shared scenario set. Its information gain counts only on paths where it is taken and delivered in time | The §24.4 fixtures: a delayed two-step experiment that wins only when timely; a cancelled dual-purpose action that earns no information value; a costly noisy audit that is not bought; a missing permission that makes the option infeasible. M2 (BD-0369, upstream BD-0150 to BD-0152). D8 PO-GYM-18's bead BD-0379 (M4) reads this EVSI and reruns these fixtures, so it is downstream (was "With D8 PO-GYM-18"; CO7-I4-7 (5) had asked for that bead upstream, which would make a cycle; CO7-I6-4 (b) (5)) |

| Gate | Threshold (TARGET) | When |
|---|---|---|
| GATE-DEC-1 (was mining GATE-HELM-02; made executable in round 3, review D item 6) | **TARGET** (synthetic M1 acceptance defaults, chosen so the gate is implementable and leaves an honest unresolved outcome near break-even):<br>- **Exact oracle.** Exact enumeration matches §24.12 at a = .80, .86, 1 − 2.70/24.77, .95 and 1, plus the irrelevant-signal tie and a study delivered after the only incremental action expires. At the exact break-even the net advantage is zero and there is no buy.<br>- **Simulated buy rule.** Run 100 independent discovery/evaluation campaigns per simulated fixture under a frozen, matched draw budget. On zero- or negative-net cases the false-buy upper bound is ≤ .10. On the designated material positive controls (a = .95 with immediate delivery, and the perfect immediate signal) the detection lower bound is ≥ .80. Use one-sided exact binomial intervals with familywise .01 split across the registered rate checks, and record unresolved outcomes among all trials.<br>- **Estimator check (retained).** The frozen-policy estimator recovers closed-form EVSI on K discrete problems: the χ² test of the K standardized deviations of the 100-seed means at α = 0.01, where its error model is justified.<br>- **Potency.** EVPI substitution and same-sample maximization on the irrelevant-signal case must both fail the suite.<br>App. E.4's GB-DEC-1 text (benefit difference 3.50, break-even 1 − 2.70/24.77) and BD-0150–0152 follow this row (D10 hand-off).<br>**Fail:** the VOI column is refused (G-DEC-6) | M1 |
| GATE-DEC-2 (was mining GATE-HELM-01, moved to M2) | Two retrospective rail cards built as known at the decision date from public dockets (E095), reviewed by an executive or ex-executive panel; at least one judged decision-changing; the placebo card is not | M2 |
| GATE-DEC-3 (new, spine §9 M2) | Tariff and AFE cards produced end to end on Test Track worlds and on one labeled public network case, passing every guard. **Pass:** cards ship. **Fail:** cards stay internal | M2 |
| GATE-DEC-4 (new r7, DR A-01) | Decision validity atlas (§24.6.1). On the two-resource, two-family, three-investment case, exhaustive enumeration recovers every disconnected decision region with a boundary witness. A sampled atlas carries no continuous-domain certificate and reports a planted thin region as uncovered. The `monotone-threshold` mutant fails. **Pass:** atlases ship beside capital and operating cards. **Fail:** atlases stay internal | M4 (BD-0374, BD-0375; WP-66) |
| GATE-DEC-5 (new r7, DR A-03) | Causal explanations (§24.6.2). The crew-and-track missed-connection case names the joint intervention, never credits either single cause with the whole loss, and respects the actor's information cut. The `single-cause` mutant fails. The attribution half of the A-03 demonstration; D5 GATE-KERN-10 files the kernel half and is upstream. **Pass:** explanations feed §25.4 candidate generation. **Fail:** they stay a diagnostic view | M5 (BD-0392, BD-0393; WP-67; GATE-KERN-10 is BD-0389) |
| GATE-DEC-6 (new r7, DR E13) | Causal disagreement product (§24.6.3). The observationally equivalent mechanism pair leaves the ranking conditional with a reversal witness and an evidence proposal, and the randomized fixture certifies it on its scope. **Pass:** cards carry the disagreement product. **Fail:** intervention rankings stay model-conditional | M4 (BD-0376, BD-0377; WP-66) |

| Kill | Trigger | Consequence |
|---|---|---|
| KILL-DEC-1 (new) | Neither retrospective card is judged decision-changing, twice in a row with revised cards, measured by panel review | Cards become analysis exports; Train Order makes no product claim until the card design is revised |
| KILL-DEC-2 (new r7, DR A-01 and A-03) | Two halves, each filed with its gate: the atlas half with GATE-DEC-4 at M4 (BD-0375) and the explanation half with GATE-DEC-5 at M5 (BD-0393). A half fires if, in two placebo-controlled panel reviews (the GATE-DEC-2 design), its views change or sharpen no decision compared with the plain card | The views of a half that fires stay analysis exports; the card keeps its `FlipBoundary` and `AttributionBasis` fields (r7, CO7-I6-4 (b) (9)–(10); was one joint trigger over both views, which the M4 atlas review could not evaluate before M5's explanations exist) |

### 24.14 OPEN items

| ID | Item | Owner | Decision rule | Default |
|---|---|---|---|---|
| OPEN-DEC-1 | Which two public dockets become the retrospective cards | Train Order | Cases with traffic and revenue data in the docket and a known outcome (E095); one sale, one abandonment preferred | Choose by M1 |
| OPEN-DEC-2 | Depend on `franken-decision` or lift its patterns | Owner | OD-01 license decision (E047) | Lift patterns; no dependency until OD-01 |
| OPEN-DEC-3 | Study-likelihood sources for rail studies | Train Order + AFE | Use recorded accuracy of past studies where admissible; otherwise `Assumed` with banner | `Assumed` |
| OPEN-DEC-4 (new r7, DR A-01) | Which stress axes, joint paths and distances the atlas registers per decision class (train-length mix, renewal effectiveness, financing assumption, model family) | Train Order + Gauge (D2 §9.3) | A registered axis needs a native unit, a decision rationale and a checked bound procedure | The axes already on the card's `FlipBoundary` records |

## 25. AFE: the capital program as a set function

Crate: `frr-capital` (pure, no asupersync). An AFE (authority for expenditure) is the approval document for a capital project. The codename stands for the whole capital program, from candidate generation to the board card.

Sources: B5 §9.7 and §9.12–§9.13 (GB-3), B7 C-B5-01 and C-B3-03, B8 §1.3 and §1.5, IW I-11, mining §23 Helm II.

### 25.1 Doctrine

1. **Capital is a set function** (spine §7.13). Value lives in V(S, ω) for portfolios S, not in candidates. Mining's per-candidate `CashflowEnsemble` (EV-008) is refuted for a network business: fixing a bottleneck moves it, so a project's value depends on which others are built (H-006 refuted; EV-009; GB-CAP-1).
2. **Capital and operating changes are compared from the same scenario state** (IW I-11). A siding extension, a revised blocking plan, a maintenance window change and a service change are all `InterventionCandidate`s, valued by the same oracle on the same scenario set with CRN. A project can relieve a constraint and still lose to an operating change that frees the same capacity sooner.
3. **Forced joint evaluations come from structure, not from sampling luck** (C-B5-01). Enabling dependencies and newly feasible paths generate bundles that are always evaluated jointly, including bundles that cross clusters. Clustering never cuts one.
4. **Additivity is earned per decision class.** Additive valuation may win only where selected-portfolio regret on exact small cases is bounded. It is never concluded from pair-interaction statistics alone, because a serial chain has zero pair interactions (GB-CAP-2).
5. **Weak coverage is stated, not hidden.** A cluster whose higher-order interactions cannot be covered within budget gets `CoverageStatus::Unresolved`, and its card is labeled "heuristic, unbounded".
6. **Sustaining capex is risk reduction, valued by paired network loss (amended r7, DR E04).** A renewal is valued by the paired change in discounted network loss, plus all incremental intervention cash, under the full registered policy and event model: §24.5's scenario set, §15 replay and §22.4.2's C3. The consequence is the network value of the slow order or outage it prevents, not the segment-local repair cost (B5 §9.7; DR:278 via B5).
   - **The approximation.** `Δhazard × consequence` is an admitted screening approximation only when its estimand, exposure, event process, consequence model and approximation error are stated and its error bound preserves the decision. Full replay or a checked bound governs the ranking. A segment-local repair-only value is insufficient whenever material network consequences are omitted.
   - **Was:** "A renewal's value is Δhazard × network consequence".
   - **Why (computed).** For a first failure with constant hazards of 0.2 and 0.1 over one time unit, the failure probability falls by e^−0.1 − e^−0.2 ≈ 0.0861, not by 0.1. With a consequence of 100 at the failure time and continuous discounting at 0.10, the expected discounted loss falls by ≈ 8.215, not 10. Time-varying exposure, competing events, repair and congestion-dependent consequences widen the gap. A renewal whose large loss falls at a binding seasonal constraint can change rank. G-CAP-6 keeps its original purpose.
7. **Terminal value is productive continuation or realizable proceeds** (C-B3-03), computed by the one §28.4 estimator (ID-19); §25.10 holds only AFE's inputs and diagnostics. Condition-adjusted replacement cost is a screening proxy, admitted for scoring only under §28.4's single admission rule.
8. **Financing changes rankings only through cash, on a declared value basis** (PO-ECON-2). Relabeling lease and own with equal cash timing changes nothing; different cash flows are valued as cash (§25.9). Every capital card declares its §23.4.1 `ValueBasis`, so whose value a financing cash flow changes is explicit (r7, DR EX-06).
9. **AFE prepares, humans authorize.** Every output is an `Ec6CorporateStrategic` effect draft on a Train Order card (§24), cleared only through §29. Sign-offs: chief engineer, CFO, board.

### 25.2 Verdicts

| Item | Final state (anchor) | Consequence |
|---|---|---|
| H-006 mining transfer as is (per-candidate cash flows, additive MIP) | **Refuted** (B5 §8; EV-008, EV-009; GB-3) | `PortfolioValueOracle` over sets (§25.3) |
| Capital as a set function | **CP, amended** (C-B5-01; B8 §1.5) | Forced bundles (§25.5); exact-case regret (GATE-CAP-3); additivity verdict per decision class; `Unresolved` status; permanent serial-chain fixture (PO-CAP-1) |
| Terminal value | **Amended** (C-B3-03; B8 §1.3; ID-19) | §28.4 is authoritative; AFE supplies inputs and consumes its receipt (§25.10); redundant-capex and disposal foils (PO-CAP-6, -7); signed incremental terminal contribution on cards |
| Capital vs operating changes (I-11) | **Kept** (IW I-11) | One `InterventionCandidate` type, one oracle |
| Commercial cost vs maintenance | **Adopted** (CF-08) | Duals generate candidate schedules only; congested maintenance programs are ranked by paired replay of track time, detours and service (§25.4) |

### 25.3 Data model (DESIGN)

```rust
pub enum InterventionCandidate {                  // I-11: one type, one oracle, one scenario set; every kind is addressed by a
    Capital(CapitalCandidate),                    // CandidateId (r6, review D item 2; Capital's is CapitalCandidate.id)
    OperatingChange { id: CandidateId, plan: PlanChangeRef },        // §16 blocking, train plan, crew or power change, with its checker certificate
    Maintenance { id: CandidateId, program: MaintenanceProgramRef }, // D6 §18.6 program; its MowScheduleRefs are valued by §22.4.5 (CF-08)
    Commercial { id: CandidateId, change: CommercialChangeRef },     // §22 contract or service-offer change
}
pub struct CapitalCandidate {                     // holds no value of its own (H-006 refuted)
    pub id: CandidateId, pub kind: CandidateKind, pub class: CapitalDecisionClass,   // r4: keys the additivity verdict
    pub scope: Vec<WorkScope>,                    // r4 (Flow C): r3's Vec<NetObjectRef> could not name the installation a renewal retires
    pub need: Option<RenewalNeedId>,              // Renewal only: the D6 §18.6 `renewal_needs` row it answers (§25.4)
    pub cost: CostEnsemble,                       // overrun and slip drawn on the scenario index `execution` path
    pub estimate_class: AaceClass,                // Class5 … Class1
    pub stages: Vec<StageGate>, pub exclusions: Vec<CandidateId>, pub precedences: Vec<CandidateId>,
    pub enables: Vec<EnablingDecl>,               // declared dependencies (§25.5)
    pub possessions: PossessionPlan,              // track time consumed during construction, replayed in the oracle
    pub in_service: CivilDate, pub retire_rule: RetireRule,
}
pub enum AaceClass { Class5, Class4, Class3, Class2, Class1 }   // r5 (type lint): the estimate maturity class, least to most defined
// r4 (Flow C fix 1; CO3-12 (7)): the scope and possession types the candidate names.
pub enum WorkScope {
    Existing { asset: AssetId, installation: InstallationId },  // D6 §18.3 registry; a renewal retires this installation
    New { kind: AssetKind, placement: NetObjectRef },           // a new entity; its D3 §12.5 `InfraSpec` overlay mints its spans (r6b)
}
pub struct PossessionPlan { pub windows: Vec<WorkWindow> /* D6 §18.6; granted atomically by §15 */, pub program: Option<MowScheduleRef> }
pub struct StageGate { pub id: StageGateId, pub due: CivilDate, pub spend_to_gate: Money,
                       pub cancellation: Money /* committed charge if stopped at this gate */, pub evidence: Vec<PremiseRef> }
pub struct CostEnsemble { pub base: Money, pub overrun: ReferenceClassRef /* OPEN-CAP-1 */, pub slip: ReferenceClassRef }
pub enum RetireRule { AtEndOfLife, WithCandidate(CandidateId), Never }
pub enum CapitalDecisionClass { Siding, TerminalLead, Clearance, Renewal, BranchAction, RollingStock }  // §25.6 exact-case classes
pub enum CandidateKind { Renewal, SafetyRegulatory, Productivity, Resilience, Growth, Technology, RollingStock, Disposal } // DR:244–252 via B5
pub struct EnablingDecl { pub requires: BTreeSet<CandidateId>, pub reason: EnablingReason }
pub enum EnablingReason { PhysicalDependency, Clearance, AxleLoad, Regulatory, Commercial }
pub enum RoutePrerequisite {                      // AND/OR structure of what makes a route feasible (§25.5 step 3)
    Candidate(CandidateId), Existing(NetObjectRef),
    All(Vec<RoutePrerequisite>),                  // every branch is required
    Any(Vec<RoutePrerequisite>),                  // one alternative suffices: clearance by A, or by the pair B and C
}
pub struct ValuationBundle {                      // r7 (DR E05; was `ForcedBundle`): always *evaluated* jointly; never cut by clustering.
    pub members: BTreeSet<CandidateId>, pub source: BundleSource, pub clusters: BTreeSet<ClusterId>,
}   // Joint valuation only. It forbids credit for absent prerequisites and implies no simultaneous commitment.
    // "Forced bundle" in prose keeps C-B5-01's meaning: a forced joint evaluation.
pub struct EnablementGraph {                      // r7 (DR E05): physical and legal prerequisites, from EnablingDecl and RoutePrerequisite
    pub requires: Vec<(CandidateId, RoutePrerequisite, EnablingReason)>,   // the candidate's benefit needs the prerequisite in service
}
pub struct CommitmentGroup {                      // r7 (DR E05): the only object that requires indivisible authorization or release
    pub id: CommitmentGroupId, pub members: BTreeSet<(CandidateId, StageGateId)>, pub basis: CommitmentBasis,
}
pub enum CommitmentBasis {                        // why the members cannot be split; each cites its evidence
    IndivisibleProcurement { contract: PremiseRef }, PhysicalAtomicity { possession: PremiseRef },
    RegulatoryCondition { premise: PremiseRef }, GrantCondition { premise: PremiseRef },
}
pub struct CommitmentGroupId(pub Blake3);
pub enum BundleSource { Declared(EnablingDecl),
    NewlyFeasiblePath { flow: FlowId, path: RouteRef, prerequisites: RoutePrerequisite, certificate: Option<RouteCertificateRef> },
    Fixture }
pub struct Cluster { pub id: ClusterId, pub members: BTreeSet<CandidateId>, pub internal_bundles: Vec<ValuationBundle>,
                     pub coverage: CoverageStatus }
pub enum CoverageStatus {
    Exact { portfolios: u32 },                                         // every subset evaluated
    SurrogateValidated { triple_err: Ratio, bundle_err: Ratio, selection_freq: Option<Ratio> /* r6: absent under SupportOnly */ },
    Unresolved { reason: CoverageGapReason },                          // card says "heuristic, unbounded"
}
pub enum CoverageGapReason { ClusterTooLarge { k: u16 }, BundleBudgetExceeded, SurrogateFailed { err: Ratio }, CrossClusterDrift }
// r7: renamed from `UnresolvedReason`, which now names D9 §32.2's frr-core `AmountResult` reason (no change of variants)
pub trait PortfolioValueOracle {                  // paired simulation with CRN on the shared scenario set (§24.5)
    // Round 3 (review D item 1): the oracle values a portfolio *and* the contingent policy that will run, so the
    // MIP never ranks a value computed for a different proceed/defer/stop schedule. Round 2's signature took no policy.
    // r6 (review D item 2): members resolve only in the program's frozen candidate catalog, whose digest the eval binds.
    fn value(&self, catalog: &BTreeMap<CandidateId, InterventionCandidate>, s: &Portfolio, policy: &StageGateRecourse,
             set: &ScenarioSet, tier: FidelityTier) -> PortfolioEval;
}
pub struct PortfolioEval { pub portfolio: Portfolio, pub catalog: Blake3, pub policy_digest: Blake3, pub scenarios: ScenarioSetDigest,
    pub leaves: Vec<(ScenarioId, AdmissibilityReceiptRef, Option<Money>)>,   // per leaf; infeasible or unresolved leaves keep their reasons
    pub valuation: Option<AlternativeValuation>,  // §24 weighting: mean, quantiles, CVaR only where the basis admits them
    pub se: Option<Money>,                        // Monte Carlo SE of the weighted mean, present only with the mean (kept from round 2)
    pub terminal: TerminalReport,                 // §24.3; its paired amounts are AmountResults (r7, DR E07)
    pub decomp: Option<ValueDecomp> /* §24.3 under its AttributionBasis; None when no admitted decomposition (r7, DR E07, E09) */ }
// Round 2: { portfolio, mean, se, by_scenario: Vec<Money>, decomp, terminal }. `by_scenario` is now `leaves`, with the receipts.
// r7: `decomp` was a required ValueDecomp that "sums exactly", which a bounds-only or SupportOnly portfolio could not fill.
pub enum AdditivityVerdict {                      // per CapitalDecisionClass (KILL-CAP-1, amended)
    Additive { max_regret: Ratio, exact_cases: u32 }, Coupled, Unresolved,
}
pub struct NetworkCapitalProgram {                // the problem statement the MIP solves
    pub candidates: BTreeMap<CandidateId, InterventionCandidate>,   // r6: the frozen catalog; each key equals its candidate's id
    pub clusters: Vec<ClusterPortfolios>,         // binaries: one column per cluster, or the explicit empty column
    pub cross_bundles: Vec<CrossBundleLink>,      // linking variables with measured interaction corrections
    pub budget_by_year: Vec<(FiscalYear, Money)>, pub liquidity_floor: Money /* checked at ordered cash checkpoints (§25.7) */,
    pub cvar: Option<(Ratio, Money)>,             // r6: Some is a requested limit; with no admitted weighting it stays unresolved (§25.7)
    pub recourse: StageGateRecourse,              // proceed/defer/stop keyed by StageInformationSet (§24.5), never by scenario
    pub kpi_soft: Vec<ShadowPricedConstraint>,    // §23.9 price list
}
// r4 (Flow C fix 1; review D item 3; CO3-12 (7)): the column, link and selection types §25.5 and §25.7 name.
pub struct Portfolio { pub members: BTreeSet<CandidateId> }   // empty set = the explicit empty column (no intervention)
// r6 (review D item 2): r5's `cluster` field could not describe a joint replacement or the whole-program replay. A local
// column's members lie in its ClusterPortfolios.cluster; a Replacement's are the union of its cited columns, and
// SelectedProgram.replay's the union of the selected columns and active links.
pub struct ClusterPortfolios { pub cluster: ClusterId, pub columns: Vec<ProgramColumn> }
pub struct ProgramColumn {                        // one selectable column: portfolio + policy + replay coefficients (§25.7)
    pub portfolio: Portfolio, pub policy: StageGateRecourse, pub eval: PortfolioEval,
    pub coeff: ColumnCoefficients,                // incremental over the common baseline, added once per leaf
}
pub struct ColumnCoefficients { pub value: Vec<(ScenarioId, Money)>, pub cash: Vec<(ScenarioId, CashCheckpoint, Money)>,
                                pub resources: Vec<(ScenarioId, ResourceRef, Qty)>, pub requirements: Vec<(ScenarioId, PremiseRef)> }
pub struct CashCheckpoint { pub at: Tick, pub sequence: u32, pub basis: Blake3 } // order by (at, sequence); basis pins the event or atomic batch
// r5 (review D item 2): r4's `(ScenarioId, CivilDate, Money)` let an implementation net a day's cash before checking the floor.
pub enum CrossBundleLink {                        // §25.5 step 5; active only on its exact column tuple
    Correction { bundle: BTreeSet<CandidateId>, columns: Vec<(ClusterId, usize)>, residual: ColumnCoefficients,
                 witness: Option<CompositionWitnessRef> /* required for a scalar value-only correction */ },
    Replacement { bundle: BTreeSet<CandidateId>, columns: Vec<(ClusterId, usize)>, joint: ProgramColumn },
}
pub struct StageGateRecourse { pub actions: BTreeMap<(StageGateId, Blake3 /* StageInformationSet.observable_digest */), StageAction>,
                               pub fallback: StageAction /* late, missing or unseen report */, pub digest: Blake3 }
pub enum StageAction { Proceed, Defer { until: StageGateId }, Stop }
pub struct SelectedProgram {                      // the MIP's output after the whole-program replay (§25.7 "Before ranking")
    pub program: Blake3 /* NetworkCapitalProgram digest */, pub columns: Vec<(ClusterId, usize)>, pub active_links: Vec<usize>,
    pub recourse: StageGateRecourse, pub replay: PortfolioEval /* whole selected program, same ScenarioSetDigest */,
    pub affordability: AffordabilityReceiptRef, pub solver: SolverBound /* raw status, replayed incumbent, checked value bound */,
    pub omitted: Vec<OmittedContextBound> /* separate checked bounds on omitted contexts and coefficient error */,
    pub coverage: Vec<(ClusterId, CoverageStatus)>, pub afes: Vec<AfeId>,
}
pub struct SolverBound { pub status: u8 /* raw fsci-opt MilpResult.status 0–4 (§25.7 FACT) */, pub model: Blake3 /* encoded model and objective transform */,
                         pub incumbent: Option<Money> /* independently replayed feasible value */,
                         pub upper_value: Option<(Money, Blake3)> /* checked upper bound in K-EV units and proof digest */ }
// r5 (review D item 6): r4 required an incumbent and stored `mip_dual_bound` directly, a floating lower bound on a minimization.
pub struct OmittedContextBound { pub context: Blake3 /* omitted portfolio, policy or link context */, pub material: bool,
                                 pub bound: Option<Money> /* None and material: the ranking is Unresolved */ }
pub struct AfeId(pub Blake3);                     // frr-core::key (§22.8.1); H(program digest, candidate, stage)
pub struct AfeRecord {                            // one authorization for expenditure; the record behind every AfeId
    pub id: AfeId, pub program: Blake3, pub candidate: CandidateId, pub stage: StageGateId,
    pub valuation: Option<BTreeSet<CandidateId>>, // r7 (DR E05): the valuation bundle this AFE was jointly valued in; no release rule
    pub commitment: Option<CommitmentGroupId>,    // r7 (DR E05): a true commitment group, released only whole (G-CAP-10)
    // Was `bundle: Option<BTreeSet<CandidateId>>, // forced-bundle members released together`, which conflated the two.
    pub scope: Vec<WorkScope>, pub encoding: RenewalEncoding,
    pub authorized: Money,                        // the authorized amount in its currency (D8 §29.7 ℓ)
    pub exposure: AfeExposure,                    // committed exposure basis through the next stage gate
    pub schedule: ScheduleRef,                    // milestone payment schedule (§23.4.1 PaymentTerms::Milestones)
    pub acquisitions: Vec<(u16, Money)>,          // lines with no §15/§18 work fact (the only Capital { Cip } sources)
    pub signoffs: Vec<SignoffRequirement>,        // §24.3; the D8 §29.5 multi-party sign-off reads these roles
    // The linked card, alternative and effect draft are available through §29's association with this frozen AFE revision.
    // (r5, review D item 1: r4's `card: DecisionCardRef, effect: EffectDraftRef` fields made the AFE revision and the draft mutually dependent.)
}
pub struct AfeExposure { pub to_gate: StageGateId, pub committed: Money /* milestones and non-cancellable commitments */,
                         pub cancellation: Money /* committed cancellation charge the record states */,
                         pub basis: Vec<PremiseRef> /* contract terms the amounts come from */ }
pub enum RenewalEncoding { Ec1Program { program: MaintenanceProgramRef }, Ec6Afe }   // §25.4 renewal encoding rule
pub struct CapitalProjectRef { pub afe: AfeId, pub revision: u16, pub digest: Blake3 }   // what D5 §15.4.5 Construct names
```

**DESIGN · From selection to authorization (r4; fresh-eyes Flow C fixes 1 and 6; I3 CO4-I3-2; I5 CO4-I5-5(b)).** r3 stopped at the problem statement: nothing named the selected program, no record stood behind `AfeId`, and `capital.cycle/1` (D8 §27) could approve candidates one at a time.
- **Selected program.** `SelectedProgram` supplies the AFE candidates for authorization. Each AFE is minted from it, one per (candidate, stage), with `AfeId` = H(program digest, candidate, stage), so a replay mints the same IDs. Every record cites the program's `StageGateRecourse`. The program authorizes each valuation bundle as one contingent policy, and its project and stage actions then occur separately as the recourse keys them (r7, DR E05). Only a `CommitmentGroup` is authorized and released whole (`AfeRecord.commitment`). (Was "A forced bundle is authorized together (`AfeRecord.bundle`)".)
- **Binding order (r5, review D item 1).** Freeze the selected program and AFE content, then build the card against those frozen inputs. Interlocking binds the card, alternative and exact AFE revision (`CapitalProjectRef`) in its draft. Prepare retries recover the same checked association. A change to a covered revision, alternative or payload requires a new draft and §29 disposition. A lookup by logical card or AFE ID alone is refused, because it would allow substitution after a revision (PO-DEC-2).
- **EC-6 inputs.** The record states `authorized`, the committed exposure through the next stage gate (milestones and non-cancellable commitments) and any committed cancellation charge (`AfeExposure`), each from its contract terms, priced as `price_call_exposure` prices a call (§23.4.1): pure, non-posting, never zero on a missing term (a `PricingGap` refuses the reservation). It also states the sign-off roles. D8 §29.7 computes the EC-6 exposure ℓ and §29.5 the multi-party sign-off from these fields; their models stay in D8 (I5).
- **Work and cash.** An approved AFE's work scope goes to §18 as work orders (§25.11); its realized work comes back as §18 facts that Paymaster prices once (§23.4.1 capital work lifecycle). Only `acquisitions` lines emit `Capital { Cip }`.
- **Simulation.** A project that creates entities enters a fork as D5 §15.4.5 `InterventionBody::Construct { project: CapitalProjectRef, spec, in_service }`; `CapitalProjectRef` pins one `AfeRecord` revision.
- **Proof.** G-CAP-10 refuses a release or desk action that departs from the selected contingent policy, bypasses stage recourse, or splits a true commitment group (§25.15). (r7, DR E05; was "splits a forced bundle".)

**DESIGN · Valuing together is not committing together (r7, DR E05).** Joint valuation is needed for complementarities. Simultaneous commitment is a separate physical, contractual or governance property. r4–r6 used `ForcedBundle` for both, so G-CAP-10 could refuse exactly the observation-conditioned policy that §25.7's stage-gate recourse is built to find.
- **Three objects.**
  - `ValuationBundle` requires joint evaluation and forbids credit for an absent prerequisite.
  - `EnablementGraph` records the physical and legal prerequisites, built from each `EnablingDecl` and `RoutePrerequisite`.
  - `CommitmentGroup` alone requires indivisible authorization or release, and it names its `CommitmentBasis` evidence: an indivisible procurement contract, a possession that cannot be split, a regulatory condition or a grant condition.
- **Benefit timing.** A member's benefit enters a leaf only from the tick at which every `EnablementGraph` prerequisite is in service on that leaf. A §15 fork with a prerequisite not yet built therefore credits nothing, whatever the bundle's valuation assumed.
- **Counterexample (computed).**
  - *The case:* A costs 1. After A, a study costs 0.2 and reveals a good or a bad state with equal probability. B costs 5, and A with B returns 12 in the good state and 0 in the bad.
  - *Values:* committing both now is worth −1 − 5 + ½·12 = 0. Building A, studying, and building B only in the good state is worth −1 − 0.2 + ½·(12 − 5) = 2.3. Building A and studying, and then never building B, is worth −1.2.
  - *Required result:* the staged policy is admitted and valued at 2.3 when its information and option rights are available.
- **Fixtures (PO-CAP-10).**
  - *Green control:* the staged pair is valued at 2.3, and its separately dated A and B AFEs pass G-CAP-10 because each follows the recourse key.
  - *Must fail:* B's completed benefit claimed on a leaf before B is in service; a genuinely indivisible procurement split across two releases; a desk action that proceeds where the frozen recourse key says `Defer`.
  - *Requalified mutant:* r4's `split-forced-bundle` fixture (approve one member of a two-member bundle) now runs on a `CommitmentGroup` and must still fail. On a valuation bundle with no commitment group, approving A alone under the recourse is the green control.
  - This is §6 "First" suite item 12, a partly completed program where stopping is optimal. Its bead is BD-0338 (M1), which also runs I6's `no-stop-option` mutant: valuing only committed paths gives 0 and must fail. BD-0201 (M2) reruns the case on a `CommitmentGroup` (r7, CO7-I6-4 (b) (6)).

**Why candidates hold no value.** Any per-candidate cash flow would have to assume what else is built. GB-CAP-1 shows the error is not small: the same siding is worth +$5.1M, +$18.4M or +$29.9M depending on the terminal state and on whether a lead track is built. Putting value in the oracle forces every number on a card to name the portfolio and scenario set it came from.

### 25.4 Candidate generation and the I-11 comparison

Candidates come from (B5 §9.7 step 1):
- **Delay attribution** in the kernel: which resource caused the delay, by time window. This needs the interface ask "delay attribution by resource × window" from §15 (OPEN-ECON-5, was B5 OPEN-10).
- **S-level duals on C3-fitted surfaces** (§22.4). Duals generate candidates only; they never rank them (CF-08).
- **Engineering condition** from §18 for renewal and hazard. Renewal candidates come from D6 §18.6 `renewal_needs`, one `CapitalCandidate { kind: Renewal, need: Some(id) }` per `RenewalNeed` (or per need group a declared bundle joins), scoped by `WorkScope::Existing { asset, installation }`, never by `NetObjectRef` alone, with the mapping valid for the event (CF-01; r4, I3 CO4-I3-2). The need's admissible window bounds the candidate's stage dates.
  - **One renewal encoding rule (r4; fresh-eyes Flow C).** A renewal enters §25 as an EC-6 capital candidate (`RenewalEncoding::Ec6Afe`) only when the registered AFE or delegation threshold requires an AFE for its estimated cost, or when it joins a forced bundle with a capital candidate. Otherwise it stays in the §18 program (`Ec1Program`; EC-1 plan with EC-3 contracts, §24.7) and enters a capital cluster only as an `InterventionCandidate::Maintenance` alternative. Either way, Paymaster's `UnitsOfProperty` classification decides capex or opex (§23.4.1), so the encoding changes authority, never the accounting.
  - **Default priors (DESIGN).** M2 renewal values rest on §18's default empirical priors (BD-0102). They are not claims until PO-ASSET-8/-9 and GATE-MOW-2/-3 pass in WP-49 (M3), and an M2 renewal card says so. The congested paired-replay proof (PO-ECON-13, BD-0231) lands with them. The lineage proof (PO-FA-11) does not wait: it is an M1 obligation on pure fold fixtures in BD-0148 (§23.16). (r5, CO4-I6-6(e): r4 said both proofs landed with WP-49.)
- **Commercial prospects**: spurs and transloads from the prospecting product (§22.10; E067 #3 via B5).
- **Mandates** (PTC, crossings) as hard constraints, not as priced options.

**The I-11 comparison.** For each relieved constraint, the generator also asks §16 and §18 for operating alternatives that relieve the same constraint (a re-blocked train, a moved work window, a changed meet plan). They enter the same cluster as the capital candidates and are valued on the same scenario set, so the card can say "the siding is worth $X; re-blocking two trains relieves the same constraint for $Y sooner". An operating change that a checker refuses (§16) is not a candidate.

**Maintenance programs on congested territory (CF-08).** Before a congested maintenance program is ranked, track time, detours and service are replayed jointly in paired scenarios: §22.4.5's `WindowValuation` for each `MowScheduleRef`, which is the one valuation and the one duals-only refusal site (PO-ECON-13). Tariff owns the network marginal valuation; Section Gang owns the physical intervention and its schedule.

**Siding-only counterfactual (r4; I1 hand-off).** GB-ECON-1's siding bundle (§22.5) is a four-arm comparison on one scenario set: no build or build, each with and without X. The quote is priced on the siding-only arm (break-even $27,312.50/day at μ = 30); the siding's investment test charges its capital and lifecycle costs and compares building with X, building without X and no build. A comparator-swap mutant that prices the quote against today's no-X railroad must fail (BD-0201).

**DESIGN · Predeclared capacity outcome (R006; ID-48).** Exact synthetic regret measures the selection, and a dated EIS count validates that count; neither measures the throughput, queue or service attainable near a constraint. Before opening labels for a real-corridor ranking, register the binding capacity consequence tied to the choice, its support, time window, eligible population, independent reference, loss tolerance and material decision margin. Example targets are completed movements at a declared service standard, or held-train hours over a dated window. Public observations are used at their native support, and causal intervention claims stay conditional on an identifying design: each such claim binds a §24.6.3 `CausalDecisionSpec`, and where the admissible causal models disagree the ranking carries the reversal witness and the evidence proposal (r7, DR E13; G-DEC-13). While outcome admission is unresolved, internal screens and their evidence-gap worklists continue. Synthetic M2 cards and model-conditional public case studies proceed under their existing labels; GATE-CAP-4 applies only when a ranking is presented as a real-corridor result.

#### 25.4.1 Inverse design: search for feasible infrastructure and operating designs jointly (r7, DR A-05; staged M5)

**Purpose.** §25.4 generates candidates from constraints and ranks them. Inverse design starts from the outcome instead. Given a target service, reliability and cash outcome, it searches for the least-cost or lowest-regret combination of five kinds of change: physical changes, service patterns, labor arrangements, information investments and commercial terms. It can find combinations that a sequential departmental process would miss.

**Decision it enables.** It answers "how do we serve this added customer reliably?" with alternatives that differ in uncertainty and in permitting dependencies, each carrying its witnesses, rather than with one unexplained optimum. Each alternative then enters the ordinary §25.7 program and its card.

```rust
pub struct DesignTarget {                         // r7 (DR A-05); frr-capital
    pub service: Vec<PremiseRef>,                 // e.g. the customer's window and its attainment at a declared standard
    pub reliability: Option<ReliabilityProductId>,// §22.8.2, when the target is a sellable reliability level
    pub cash: Option<Bounds<Money>>,              // the K-EV band the design must reach on the shared scenario set
    pub basis: ValueBasisRef,                     // §23.4.1
}
pub enum DesignMove {                             // every move is constructive, or it is not a candidate
    Physical { candidate: CandidateId, witness: ConstructiveWitness },
    Service { plan: Blake3 /* §16 plan alternative */, witness: ConstructiveWitness },
    Labor { assignment: Blake3 /* §20 crew start or assignment */, rules: RegimeVersion },
    Information { option: InfoAction /* §24.4 */, mechanism: SchemaId /* D8 §27 report mechanism */, policy: Blake3 /* responds to it */ },
    Commercial { contract: Blake3 /* §22.8 terms, e.g. a longer service window */ },
}
pub enum ConstructiveWitness {                  // D5 §16.6's list for an inverse-design candidate (I3 CO7-I3-4 (c)), plus §18's law
    Route(Blake3 /* path oracle with EquipmentRouteCompatibility */), BlockTrack(Blake3 /* BlockTrackAssignment */),
    Maneuver(Blake3 /* ManeuverWitness */), Duty(Blake3 /* DutyHistory plan check (§20) */),
    Resource(Blake3 /* dated resource witness */), Transition(Blake3 /* D6 §18 supported transition law */),
}
pub struct DesignAlternative { pub moves: Vec<DesignMove>, pub eval: PortfolioEval, pub permits: Vec<PremiseRef>,
                               pub unresolved: Vec<PremiseRef>, pub regret: Option<Bounds<Money>> }
```

- **Constructive moves only.** A yard redesign needs a feasible `ManeuverWitness` (D5 §17). A siding improvement needs a route, train-length and authority model that can use it (the path oracle with `EquipmentRouteCompatibility`, D5 §16). Every operating candidate also carries D5 §16.6's `BlockTrackAssignment`, `DutyHistory` plan check and dated resource witness. A maintenance improvement needs a supported transition law (D6 §18). An information investment needs an observation mechanism and a policy that responds to it (D8 §27). A labor arrangement cites its resolved regime (§26.9). A candidate lacking a required witness is refused, not scored (I3 CO7-I3-4 (c)).
- **Same value, same machinery.** Alternatives are valued by the §25.7 oracle on the shared scenario set, with stage recourse and `ValuationBundle` semantics (§25.3). A move whose checker refuses it is dropped with its reason, never repaired by the search.
- **Prerequisites.** D5's constructive witnesses (I3, r7), the §25.7 exact oracle (M2) and §22.8.2's reliability products all exist by M4, so inverse design is staged at M5.
- **First demonstration (GATE-CAP-5, M5).** A small railway must serve an added customer reliably. The plausible moves are a runaround, a different local schedule, revised blocking, a longer customer service window, an extra crew start and a yard-track change.
  - *Exhaustive case:* every combination is valued exhaustively, and the optimum must change with the shipper's requirement and with the access rights, as the witnesses show.
  - *Heuristic test:* the exhaustive case's physical and economic witnesses test a larger heuristic search.
  - *Named mutant:* `non-constructive-move` proposes a runaround with no `ManeuverWitness` (suite case 8's facing-point local work, with no locomotive escape) and must be refused.
- **Kill (KILL-CAP-3).** Suppose on the GATE-CAP-5 case and two larger synthetic cases, inverse design finds no alternative that beats the best §25.4-generated program by more than the paired noise. Then it stays a research view.

### 25.5 Interaction graph, forced bundles and clusters

1. **Edges.** Weight = volume-weighted overlap of the flow sets two candidates affect, plus shared resources within the delay-propagation radius. Edges below τ are dropped (TARGET τ = 0.05; A-CAP-2, was B5 A-006).
2. **Declared bundles.** Every `EnablingDecl` becomes a `ValuationBundle` and an `EnablementGraph` edge (for example, a clearance project and the route segments that only pay with double-stack). It becomes a `CommitmentGroup` only with a `CommitmentBasis` (r7, DR E05; was "becomes a `ForcedBundle`").
3. **DESIGN · Newly feasible paths (C-B5-01).** For each registered flow and route scope, AFE runs §16 Trip Plan's path oracle over the pinned Roadbed projection with and without each candidate set's `InfraSpec` overlay (D3 §12.5: proposed spans, units, rights and in-service date, addressed by `InfraSpecRef`; D5 §16.6 "path oracle over a capital overlay", and inside a world D5 §15.18's §24/§25 `Construct` row; BD-0199; r6b, R6 fresh-eyes #4, CO6-I3-18 (b); was "Roadbed and Trip Plan compute … with and without candidate sets") to get the feasible route set, and AFE enumerates the inclusion-minimal enabling sets (no proper subset enables the route) using `RoutePrerequisite`s with AND and OR structure. Each set is validated against the full dated rights and Trip Plan checker, including exclusions and precedences. A minimal hitting set over blocking segments is admissible only where the fixes are independently sufficient and monotone. The search records the routes explored, the bound on subset size, and a route certificate or the unresolved reason when the route or bundle search is incomplete. The size ≤ 5 bound (TARGET) is a resource limit, with overflow reported as `BundleBudgetExceeded`.
   - **Why AND/OR, not hitting sets alone.** Suppose one required clearance can be achieved by A or by the pair B and C, and a second restriction requires D. The minimal portfolios are {A, D} and {B, C, D}. A plain "hit each blocked segment" reduction can admit {B, D} or omit {B, C, D}, and connectivity, axle load, permissions and possession schedules can make a superset infeasible. Generated candidates are therefore checked again as full portfolios.
4. **Clusters.** Cut the remaining graph into clusters of at most 10 candidates (TARGET), splitting larger groups by mutual exclusion and precedence. **No cut may separate a forced bundle's members unless the bundle is registered as a cross-cluster link** (G-CAP-2).
5. **DESIGN · Cross-cluster bundles** are linking variables in the MIP (§25.7). Inclusion of candidate i is z_i = Σ x_{k,p} over the columns of its cluster that contain i, so two bundle members inside one column count correctly. y_B activates iff every distinct z_i in B is one.
   - **Isolated link (r4, review D item 3).** Bind the joint replay to the exact compatible column tuple, its policies, the scenario digest and one common baseline. For each leaf, compute incremental value, dated cash and resource usage from that baseline once. An additive residual corrects all numeric coefficients it changes (`CrossBundleLink::Correction.residual`). A scalar value correction requires a checked witness that dated cash, resources and requirements compose without correction. Why: r3's correction changed value only, so the MIP could rank a pair on one world's economics and another's liquidity. With opening cash 100 and a floor of 20, A and B each spend 30 early and both local columns pass, leaving 40; the joint policy spends another 25 on a shared mobilization before its grant, leaving 15 (illustrative). Winner replay can reject that incumbent, but it cannot turn a bound over a wrongly encoded feasible set into a certificate.
   - **Replacement.** Where simultaneous links share a credited flow, resource or member, or where the joint replay changes admissibility or reachable observations, use the evaluated joint policy (`CrossBundleLink::Replacement`) and replace every participating coefficient and requirement row. Disable the corresponding local terms and link corrections. Keep requirements and observation histories as verified records rather than arithmetic residuals.
   - **Coverage.** Shared due dates, funding dependencies, binding resources and report dependencies can force joint work even with zero affected-flow overlap. An unchecked, material context can generate a candidate but cannot supply a certified coefficient, requirement or ordering.
   - **Replay.** After selection, replay the full selected program and the decision-relevant challengers, including overlapping bundles, on the same scenarios. Re-solve on a breached hard requirement, a decision reversal or a missed registered value tolerance. The 5%-of-combined-value diagnostic (default, retained) and the three-round design budget are kept. Unbounded remaining error yields `Unresolved { CrossClusterDrift }`.
   - **Receipt.** Keep the full-context value, cash, resource and requirement checks, and the exact selected-portfolio regret only where the exact comparator is established. A repeated comparison against bundle points used to fit the surrogate is only an implementation check.
   - **Why not a residual "relative to overlapping links".** Round 1 used that phrase, which has no unique implementation. Suppose AB and BC each restore the same USD 10M of traffic (illustrative), and ABC restores it only once. Exact AB and BC evaluations reveal neither the ABC value nor a pair of constant coefficients that pays USD 10M in all three cases. Picking one correction by iteration order would make the answer depend on the solver encoding. A measured correction is therefore valid only in the context it identifies (C-B5-01).
6. **Hubs.** A hub territory such as Chicago may produce groups that cannot be split to 10 without cutting edges above τ. Those clusters are `Unresolved { ClusterTooLarge }` and are labeled, not forced into a false decomposition.

**Why structural bundles rather than more random triples.** A random sample of held-out triples catches a serial chain only if it happens to sample that triple; with 10 candidates there are 120 triples, and a held-out sample can miss the only enabling chain. A chain is visible in the network structure before any simulation runs: the three links are the only way to create a path. A route certificate identifies its prerequisites before replay, at the cost of a route-feasibility pass, and bounded search with explicit coverage discloses when that discovery is incomplete.

### 25.6 Cluster oracles and the evaluation budget

**HYPOTHESIS · Per-portfolio cost (A-CAP-1, was B5 A-003; MF-4).** One corridor cluster is about 2.9×10⁶ events per simulated year, about 3 core-s per simulated year on the pure kernel (B5's illustrative 1 µs/event). Year-type compression simulates 15 year-types (5 demand levels × 3 disruption regimes) once each, with 13 CRN replications: 15 × 13 × 3 s = **585 core-s per portfolio**, if boundary reuse qualifies (OPEN-CAP-2). B5's naive design is about 101 core-days for the whole 56-portfolio cluster campaign, not per portfolio: 56 portfolios × 13 replications × 200 scenarios × 20 years × 3 core-s ≈ 8.7×10⁶ core-s (B5 A-003). The real cost, including rollover, policy calls and receipts, is measured on a scheduled allocation, with core-seconds per portfolio and wall time recorded separately (ID-44).
- **DESIGN · Checkpoint input.** A compressed or cached year-type transition is keyed by the material carry-over state at the year boundary (fleet, crew, work backlog, asset condition), not by year type alone, and is admitted only on paired full-path equivalence and decision agreement (§25.12).

| Evaluation set per cluster (k = 10) | Portfolios | Core-hours at 585 s | Purpose |
|---|---|---|---|
| Base + 10 singles + 45 pairs | 56 | 9.1 | Pairwise surrogate (B5) |
| Each forced bundle B and B minus each member (example: two bundles of size 3) | 8 | 1.3 | Joint evaluation that pair statistics cannot see (C-B5-01) |
| Held-out random triples | 10 | 1.6 | Surrogate check (GATE-CAP-1) |
| Top-M portfolios by surrogate, M = 10, plus every top-M variant containing a forced bundle | ≈ 10–20 | 1.6–3.3 | Direct values for the MIP |
| **Total (illustrative HYPOTHESIS)** | **≈ 84–94** | **≈ 13.7–15.3** | Measure wall time and queue wait on the scheduled allocation (MF-4, ID-44); B5 A-003 budgeted wall-clock 4–8× slower at the load observed on 2026-11-27 |

**Exact small cases (GATE-CAP-3).** Clusters of at most 6 candidates are enumerated fully: 2⁶ = 64 portfolios, 64 × 585 s ≈ **10.4 core-hours** each (HYPOTHESIS at the A-CAP-1 rate). On Test Track worlds, exact cases are generated per decision class (sidings, terminal leads, clearance, renewal, branch actions) and the selected portfolio's regret against the exact optimum is reported as a fraction of the value range. Up to 10 candidates can also be enumerated at T0 fidelity (1,024 portfolios on the macro screen), labeled T0.

**Fidelity.** Oracles run at T1 (meso) by default. A cluster valued at T0 says so on the card (`fidelity`), and a T0 value never stands in for T1 on a congested resource (G-ECON-1).

### 25.7 Selection: the two-stage stochastic MIP, robustness and additivity verdicts

- **DESIGN · Program (amended in round 3, review D item 1).**
  - **Why columns carry the policy.** Round 2 valued a *portfolio* before the MIP chose its *policy*. The MIP could then stop or defer construction while its value and cash coefficients still assumed completion on another date. A replay can catch that mismatch for the winner, but it cannot turn a solver bound over those coefficients into a bound on the value an achievable policy can reach.
  - **Columns.** Each column (`ProgramColumn`) binds a portfolio, its proceed/defer/stop policy and the replay's leaf value, dated cash, resource commitments and requirements (`ColumnCoefficients`). The original dated cash and requirement records stay attached to the column. Binaries x_{k,p} choose one column p per cluster k in M2's reference MIP, with an explicit empty column. Coefficients are incremental over the common baseline, and that baseline is added once per leaf.
  - **Bundle links.** Keep the membership indicator y_B and its §25.5 AND constraints: y_B ≤ z_i for each distinct member i (z_i as defined in §25.5 step 5) and y_B ≥ Σ_{i∈B} z_i − (|B| − 1). Activate a measured correction only on the exact column tuple, with a separate AND of its selected column binaries. A replacement column consumes those cluster selections and carries the full joint replay rows. A bundle's membership alone never activates a coefficient from a different portfolio-and-policy context (the §25.5 step 5 context rule).
  - **Constraints.** The annual budget, dated liquidity (the affordability receipt below), CVaR_α when the program sets one (the CVaR bullet below), stage-gate recourse, precedences, exclusions, and KPI soft constraints with shadow prices (B5 §9.7 step 4).
  - **Recourse.** Proceed, defer and stop are indexed by stage and by `StageInformationSet` (§24.5), not by scenario: leaves with the same observable projection share one action. An equivalent two-stage encoding may expose recourse variables directly when the information partition is exogenous and the coefficients are checked for every encoded action. Replay receipts can be reused for identical specifications.
  - **Before ranking.** Replay and validate the selected joint policy. File the solver bound for the encoded problem separately from checked bounds on omitted contexts and coefficient error (`SelectedProgram.solver` and `.omitted`). A feasible replay can be retained when these bounds are missing; a material unbounded omission yields `Unresolved` for the ranking.
  - **Perfect foresight.** A perfect-foresight solve, with recourse indexed by scenario, is labelled separately as a bound on its declared finite problem.
- **DESIGN · Affordability receipt.** A scalar scenario NPV and an annual budget cannot show liquidity. A late grant can make year-end cash positive while the first contractor payment breaks the floor. The receipt therefore carries:
  - firm and currency, opening cash and committed but unpaid uses;
  - dated inflows and outflows with their ordered `CashCheckpoint`s, pinned to the §32.4 calendar and §23.4.1 `PaymentTerms` (milestone schedules, grant receipt dates); a grant becomes available when the scenario credits the receipt, subject to its conditions;
  - financing draws when available under the facility terms, with their own checkpoints;
  - the minimum available cash and its checkpoint for each applicable scenario.

  The MIP and the independent whole-program replay enforce `liquidity_floor` on the same ordered prefixes of the complete cash path, with the common baseline added once. Net only within an evidenced atomic batch. Where only a date is known and the ordering could change feasibility, require the floor to hold under all admissible orderings or record unresolved affordability. The annual budget still uses its declared commitment or spend basis. This is a prefix-sum constraint over the registered event boundaries, not a time-step simulation (r5, review D item 2; r4 checked the floor "at each due date", which let a day's receipts fund that day's earlier payments).
  The receipt preserves the first violating leaf and checkpoint and the next feasible stage choice. A re-solve that exhausts its budget keeps a validated feasible incumbent.
  **PO-CAP-3 control (BD-0201; arithmetic checked).** Opening cash 100, floor 20, a debit of 90 before a credit of 40 on the same civil date. The first checkpoint fails at 10 even though the day closes at 50. Evidencing the reverse order passes. Removing evidence of the order cannot qualify the original path.
- **Why information sets.** "Proceed, defer or stop per stage and scenario" lets a solver stop exactly in the scenarios where a future overrun will occur, even when they share the same observation history at the commitment date. The model would then report an attractive value for a policy no CFO can implement.
- **TARGET · Scale.** Count portfolio, linking and recourse binaries together against the 200-binary target. `fsci-opt` MILP has dense rows and no presolve (E043). Measure the registered program before making a capacity claim.
  - **FACT** (code read-only, `frankenscipy/crates/fsci-opt/src/lib.rs:1396–1420`, `MilpResult`, rechecked at `60b91bf1a`, 2026-11-28): `mip_dual_bound` is an `f64` "global lower bound on the minimum objective"; negative infinity means no finite bound and positive infinity certifies infeasibility. `fun` is NaN when there is no incumbent. `status` is 0 optimal within the requested gap, 1 node or iteration limit, 2 infeasible, 3 unbounded, 4 unresolved numerical failure. Those fields do not measure missing columns or surrogate error.
  - **DESIGN (r5, review D item 6).** Retain raw status and diagnostics. Independently replay a feasible incumbent and check any bound by exact enumeration or a conservative validated relaxation of the same encoded problem, including in the greedy-plus-Lagrangian fallback. Undo any objective scaling and offset, negate a lower bound on `−K-EV`, and round the resulting upper bound outward to minor units. An unchecked or nonfinite solver scalar supplies no money bound. Report the gap only with both a replayed incumbent and a finite checked upper bound (`SolverBound.upper_value`). Track omitted columns, recourse approximation and interaction error separately (`SelectedProgram.omitted`).
  - **Control (BD-0201; arithmetic checked).** A minimization of `−K-EV` returns a lower bound of −120, so value is at most 120. Against a replayed feasible value of 100 the gap is 20. Reading −120 as a value bound, a run without an incumbent reporting a gap, and an inward-rounding mutant must all fail.
  - Nothing in v1 needs Class I-scale MIP without decomposition (E043).
- **CVaR.** The Rockafellar–Uryasev LP form over the discrete scenario set, cross-checked against the sorted-tail value (PO-CAP-5). CVaR needs an admitted probability or elicited weighting of the scenario set (§24.5). A program with `cvar: Some` under support-only weighting has a material requirement unresolved and withholds any ranking subject to it; with `cvar: None` it reports support-only bounds and maximum regret. BD-0201 runs both on the same unweighted leaves. (r6, review D item 7: r5 required a CVaR pair and silently replaced it with worst-case bounds.)
- **Robustness (mining §22.5).** 200-bootstrap selection frequency (< 0.8 is "fragile"), only under an admitted §24.5 resampling design; under support-only weighting the frequency is absent and the reversal witnesses are shown (§24.6). Maximum regret always; mean regret, and DRO over the declared contested regime and demand weights, only under an admitted weighting.
- **Additivity verdict per decision class.** For each class, the verdict is `Additive` only if (a) T-ECON-5-style interaction statistics are small (median < 5%, p95 < 15%, B5 KILL-CAP-1), (b) selected-portfolio regret of the additive program on that class's exact cases is ≤ 2% of the value range (TARGET), and (c) the bundle generator finds no forced bundle in the case. Otherwise `Coupled`, or `Unresolved` when exact cases are too few (< 10 per class, TARGET).
- **VOI** of studies on the selected program comes from §24.4 (GB-DEC-1 is this program's study).
- **Output.** A `SelectedProgram` (§25.3), and a Train Order card per program with `interaction_cluster` coverage, `value_decomp` per alternative and `Ec6CorporateStrategic` effect drafts (one per `AfeRecord`, construction contracts). The program's `DecisionClass` is `CapitalProgram { classes }`; each candidate's `CapitalDecisionClass` keys the additivity verdict that applies to it, so one card can carry `Additive` and `Coupled` classes side by side (fresh-eyes Flow C item 20).

**Why regret on exact cases, not surrogate error alone.** Surrogate error measures how well values are predicted; a board cares about the portfolio actually selected. A surrogate can mispredict a portfolio nobody would choose and still select well, or predict most portfolios well and miss the one that matters (the chain). Exact cases measure the second error directly.

### 25.8 Branch lines as real options (B5 §9.7)

```rust
pub struct BranchLineOption {
    pub line: LineId,
    pub actions: Vec<BranchAction>,   // Retain, Rightsize, SellToShortLine, LeaseOut, Railbank (US), Discontinue (CA ss.143–146), Abandon
    pub irreversible: BTreeSet<BranchAction>,              // Abandon: corridor fragmentation (DR:264 via EV-025)
    pub valuation: LsmResult,
}
pub struct LsmResult { pub static_npv: Money, pub option_value: Money /* shown separately; never folded in */,
                       pub prospect_option: Money, pub by_party: BTreeMap<FirmId, Money> }
```

- **DESIGN · Valuation.** Least-squares Monte Carlo over the scenario index: fit the exercise policy on discovery paths, then score it on separate paired paths against static and feasible adaptive baselines. Only prospect evidence that has arrived and been delivered by the gate enters the exercise state; the future arrival process is specified in the scenario generator, never read as state. (Was: "with the prospect-arrival process as a state variable", which could let the regression read latent future arrivals, and fit and score on the same paths.)
- `by_party` separates the Class I's value from the network total, because a Class I and a short line can rationally value the same branch differently (DR:194 via B5).
- **DESIGN · Exercise available transitions.** A branch exit is a sequence of dated rights and obligations, not one choice. Its option value depends on the order of steps, their lead times and who controls each step.
  - **Rule Book supplies** a dated branch-rights state, the permitted next steps and their documentary premises (§26.6–26.7):
    - **US:** authorization versus consummation, OFA intent and offer on their own clocks, OFA-specific post-closing transfer and service restrictions, subsidy terms and cessation (§26.7; r4, review D item 9), and interim trail use;
    - **Canada:** the plan, advertisement, negotiation, the staged offers and any extension, completion, a later return, notice, and s.146.1 compensation;
    - **Mexico:** the extension application, assignment, term, termination and handback.

    Each step carries its first and last effective dates. The Branch desk sees a real next action with its expiry, not an option that nominally lasts until the final day (round 3, review D item 5).
  - **AFE exercises** those steps at §24.5 information sets. It carries service, possession, expenditure, deadlines and third-party decisions until the documented transition, handover or termination. It passes surviving payment obligations, such as s.146.1 compensation, to Paymaster (`Statutory { BranchDiscontinuanceCompensation }`) and to §28.4. A filing, offer or authorization supports only the consequences its own effective instrument grants.
  - **§28.4 receives** the applicable right to continue or to realize proceeds, plus the surviving obligations. A covered Mexican asset subject to reversion has zero disposal proceeds to the concessionaire.
  - **The card shows** the next feasible step, the party controlling it and the first possible effective date.
  - **Round 0 wording, kept as the summary.** Each action is admissible only under its regime: US abandonment under §10903 with offers of financial assistance under §10904; Canadian discontinuance with the s.145 offer to governments (EV-025). Railbanking and branch-exit fixtures are OPEN-REG-7.
- GB-CAP-3 is the worked case.

### 25.9 Financing, leasing and valuation bases

- **Invariance.** Card rankings are invariant to capex↔opex and lease↔own relabeling with equal cash timing (PO-ECON-2, was B5 PO-MONEY-2; T-ECON-8, was B5 T-008).
- **Real financing differences are cash.** When a lease and a purchase have different cash flows (payments, residual value, return-condition obligations, tax cash), the difference is valued as cash on the same scenario set. Lease accounting (ASC 842 / IFRS 16) affects reporting only, through §23.10, and FA support is FD-FA-RAIL-10.
- **On a declared value basis (r7, DR EX-06).** Every capital card declares its §23.4.1 `ValueBasis`. The registered combination fixes whether lease payments and facility draws, repayments and interest are eligible, and the card reports the `EnterpriseOperatingValue` bridge beside the v1 `ScenarioCashUtility` score. A positive financing contribution names its `FinancingMechanism`. A ranking that changes only because a policy-dependent facility draw was discounted at a kernel above the facility rate is refused (G-FA-10).
- **Fleet decisions.** Own, lease or pool for cars and locomotives are `RollingStock` candidates valued through the car cycle (K-CYC) and the C3 value of a binding fleet (GB-ECON-3). A fleet lease-and-purchase market for agents (IW I-24) was cut and is a later application.
- **Grants.** Public grant funding is a conditional cash inflow with its own obligations. B5's branch example assumes a 50% grant-funded bridge (illustrative). Grant terms are HYPOTHESIS until a program's terms are registered; CRISI/RAISE benefit-cost analyses are candidate reference sources [U] (R5:329).
- **Capital structure** (debt, equity, buybacks) is outside the v1 ranking. A program carries a liquidity floor and scenario-fixed financing terms; corporate-finance cards are OPEN-CAP-4.

**Valuation bases (B5 §9.7).** Every capital charge and ratio declares one `AssetValuationBasis`:

```rust
pub enum AssetValuationBasis {
    HistoricalBook,                                   // FA certified
    RegulatoryNib,                                    // STB revenue-adequacy investment base (method DK/U per B5)
    ReplacementMea { civil: Money, land: Money, permitting: Money, network_maturation: Money },   // DR:56 via B5, four layers
    EconomicValue,                                    // continuation value from the oracle
}
```

A ratio that mixes bases, or mixes nominal and real, is refused (G-ECON-3, was B5 G-MONEY-3). The economic-profit KPI uses `ReplacementMea`. Abandonment hurdles use replacement cost as the measure of irreversibility (B5 §9.7).

### 25.10 Terminal value (C-B3-03)

§28.4 owns the terminal estimator, its admission rule and its incremental diagnostics (ID-19). This section holds only what AFE supplies to that estimator and what it reads back.

```rust
/// AFE inputs to, and diagnostics from, the one §28.4 terminal estimator. AFE never computes a terminal value of its own.
pub struct AfeTerminalInputs {
    pub perimeter: FlowPerimeterRef,                      // registered flow and cash perimeter and handover point for the program
    pub markets: Vec<DisposalMarketRef>,                  // sale-model cards: rolling-stock resale, scrap, line sale at a division rate
}
pub enum TerminalReferenceBasis {                         // shared §28.4 receipt contract: the two reference paths only
    ProductiveContinuation { handover: HandoverPolicyRef, extension_years: u16 },   // the reference (§28.4 item 1)
    RealizableProceeds { market: DisposalMarketRef },     // net realizable, inside the same estimator (§28.4 item 2)
}
pub enum TerminalValueBasis {                             // which §28.4 path a receipt used; AFE's label, not a second estimator
    Reference(TerminalReferenceBasis),
    ConditionAdjustedReplacementProxy { agreement: RankAgreement },                 // screening; scored only under §28.4 item 4
}
pub struct RankAgreement { pub reference: TerminalReferenceReceiptRef /* a receipt whose basis is a TerminalReferenceBasis */,
                           pub kendall_tau: Ratio, pub top1_agrees: bool, pub cases: u32,
                           pub decision_margin_preserved: bool,   // §28.4 item 4(c): the error bound preserves the shortlist and margin
                           pub held_out_challenge: EvidenceRef }  // decision-critical challenge cases, including both foils
// AFE consumes the paired §28.4 receipt (`TerminalValueReceiptRef`) and its incremental decomposition (§24.3 `TerminalReport`).
// D8 §28.7 defines both receipts (`TerminalReferenceReceipt`, `TerminalValueReceipt`) as frr-core value records over these basis
// types, and D9 §35.1 registers their home, so AFE need not depend on the arena (r6, CO6-I5-7 (a); was "§35.2 places the schema").
// Test that a reference receipt rejects a proxy: an agreement can cite only a `TerminalReferenceReceiptRef`, so a proxy-on-proxy
// agreement does not type-check, and a receipt whose resolved basis is not a `Reference` is refused at admission (G-CAP-5).
```

**Why the split (round 2).** Round 1 embedded `RankAgreement` in `TerminalValueBasis` and `TerminalValueBasis` in `RankAgreement`, both by value, so the types had infinite size. Boxing the recursive field would have compiled but let a replacement proxy nominate another proxy as its reference, which §28.4's admission rule cannot accept. A separate two-case reference type makes that comparison unrepresentable and keeps ID-19 intact.

- **DESIGN · Reference (ID-19).** Use the §28.4 terminal receipt for the fixed handover, continuation, realizable disposal and tail. Productive continuation runs the end-of-horizon state forward under a fixed handover policy (ARH-15's +2-year extension with F-02 handover is the gym's instance, B3:640), with maintenance, liabilities and financing on the cash basis. Assets with no continuation use are worth their net realizable proceeds, which can be zero. Productive proceeds and their associated obligations are counted once, within the registered cash perimeter and handover. AFE supplies the flow perimeter and market inputs and consumes the paired receipt and its incremental decomposition.
- **TARGET · Proxy admission.** The condition-adjusted replacement proxy is cheaper and stays useful for AFE screening. For scoring, it must meet §28.4's agreement conditions on the declared decision class: Kendall τ ≥ 0.9, the same top choice, and an error bound that preserves the decision margin, plus a held-out decision-critical challenge including the two foils. Any uncertainty that can change a final choice escalates to the reference (G-CAP-5).
- **Foils.** The redundant-capex foil (C-B3-03: buy a $100 asset with $150 replacement value and zero continuation use in the final tick) must not raise the score; under the raw proxy it would raise it by 50·e^(−βH) (PO-CAP-6; §28.4 FX-09). The disposal foil sells a productive asset in the final tick for less than its continuation value; it must lower the score (PO-CAP-7).
- **Incremental contribution.** Cards report the signed incremental terminal contribution against a declared baseline (§24.3), with §28.4's absolute dominance and sign-reversal rules covering near-zero and negative increments.

### 25.11 Interfaces

| Direction | Counterpart | What crosses |
|---|---|---|
| In | §15 Train Sheet | Paired runs with CRN; delay attribution by resource × window |
| In | §12 Roadbed, §16 Trip Plan | Route feasibility from D5 §16.6's path oracle over a capital overlay: the pinned projection with and without each candidate set's `InfraSpec` overlay (D3 §12.5 and its §12.10 Out row), each route bound to the projection digest and the `InfraSpecRef` (r6b, R6 fresh-eyes #4) (newly-feasible-path bundles); operating alternatives with checker certificates |
| In | §18 Section Gang | Condition, hazard, `renewal_needs` (`RenewalNeed` scoped by `AssetId`/`InstallationId`, D6 §18.6), maintenance programs (`MaintenanceProgramRef`, `MowScheduleRef`) and work windows; `RealizedIntervention` records for completed AFE work, whose `source` is `InterventionSource::Afe { project, scope }` (D6 §18.6, r5) |
| Out | §18 Section Gang | Approved AFE work orders: the `AfeRecord` scope (`WorkScope`), stage dates and possession plan, for §18 to schedule as windows (r4; Flow C) |
| Out | §15 Train Sheet | A project that creates entities, as D5 §15.4.5 `InterventionBody::Construct { project: CapitalProjectRef, spec, in_service }`; a possession program as `PossessionProgram { schedule }` (r4; Flow C) |
| In | §22 Tariff | C3 surfaces, demand ranges, prospects |
| In | §26 Rule Book | Admissible actions per regime (abandonment, discontinuance, mandates) |
| Out | §24 Train Order | Portfolio evaluations, coverage, additivity verdicts, branch valuations, program cards |
| Out | §23 Paymaster | `AfeRecord`s (funding, milestone schedule, acquisition lines); `Capital { Cip }` for acquisition lines only, plus `Grant`, `Disposal`, `Lease` and `Financing` flows. Work-backed CIP, in-service and retirement events are Paymaster's, from §18 facts (§23.4.1 capital work lifecycle) |
| Out | D8 §27, §29 | `SelectedProgram` and its `AfeRecord`s for `capital.cycle/1` and `capital.gate/1`; `authorized`, `AfeExposure` and `signoffs` for the EC-6 exposure ℓ and the §29.5 multi-party sign-off (I5). r7 (DR E05): the desk acts per stage under the recourse key, and only `AfeRecord.commitment` groups move whole |
| In | D5 §16–§17 (I3), D6 §18 (I3) | r7 (DR A-05, E04): `ManeuverWitness`, `EquipmentRouteCompatibility` and supported transition laws for §25.4.1's constructive moves; §18's paired network-loss inputs for renewal valuation |

### 25.12 Discriminating experiments

| Test | Discriminates | Expected signal | Potency check | When |
|---|---|---|---|---|
| T-ECON-5 (was B5 T-005) interaction magnitude: singles, pairs, held-out triples on 10 synthetic corridors | H-006 vs the coupled design | Coupled: p95 normalized interaction > 25% (bottleneck shifts, sibling sidings) | Plant one complementary and one substitute pair per corridor; both must be recovered | M2 |
| Serial-chain fixture (C-B5-01 `evidence_to_confirm`) | Whether the pipeline can approve a value-destroying decomposition | Bundle generator finds {A, B, C} from path analysis alone; program selects it at budget ≥ $3M; the AND/OR fixture yields exactly {A, D} and {B, C, D} | Place the three links in three provisional clusters; disable path bundles: the pipeline must then fail. A hitting-set-only generator must fail the AND/OR fixture | M1 (fixture), permanent |
| Exact-case regret (GATE-CAP-3) | Additive vs coupled per decision class | Regret ≤ 2% of value range for classes that earn `Additive` | Include chain and complementary-pair cases in every class | M2 |
| Year-type validity (was B5 OPEN-6) | A-CAP-1 compression, conditional on end-state carry-over | On paired full-path checks on two clusters, the error interval lies inside a predeclared cash and physical-outcome equivalence margin, and feasibility and ranking agree on decision-critical alternatives. (Was "within 2 SE", which a noisy estimator passes more easily) | Plant a fleet shortage and a deferred renewal crossing a year boundary; a cache keyed only by year type must fail | M2 |
| Capacity outcome (R006; GATE-CAP-4) | Whether a real-corridor ranking predicts the registered capacity consequence | The predeclared outcome (for example held-train hours over a dated window) is met within its loss tolerance and the decision margin holds | A count-only hindcast (an EIS trains-per-day count at one traffic level) must not admit the outcome | Per real-corridor ranking |
| Terminal foils | C-B3-03 | Redundant capex gains nothing; disposal loses | Run under the raw proxy: the redundant-capex foil must then gain | M2 |
| T-ECON-14 (was B5 T-014) branch hindcast (deferred) | Option-model plausibility | Sold-to-short-line cases rank sell > abandon | Weak by construction: dockets are survivor-selected (E095) | M3 |

### 25.13 Assumptions

| ID | Assumption | What breaks if false | Measured by |
|---|---|---|---|
| A-CAP-1 (was B5 A-003) | HYPOTHESIS (MF-4): about 585 core-s per portfolio with year-type compression; clusters cost about 9–15 core-hours | Capital cards drop to labeled screens on queueing or flow meta-models (KILL-ECON-2) | Benchmark on two clusters on the scheduled allocation, core-seconds and wall time separately; OPEN-CAP-2 |
| A-CAP-2 (was B5 A-006) | Projects with affected-flow overlap < τ = 0.05 interact negligibly | Cross-cluster corrections grow; more `Unresolved` | GATE-CAP-2 |
| A-CAP-3 (new) | Inclusion-minimal enabling sets are small (≤ 5 candidates) for the decision classes in scope | Bundle generation overflows; `BundleBudgetExceeded` | Bundle-size census on Test Track worlds, with routes explored and coverage reported |
| A-CAP-4 (new) | A fixed handover policy over a short extension approximates productive continuation well enough to rank alternatives | Terminal-value rankings depend on the handover choice | Rankings under two handover policies |

### 25.14 Galaxy-brain cards (illustrative values)

**GB-CAP-1 · The portfolio is not the sum of its projects (was B5 GB-3).**
- **Equation.** NPV(S) = AF·[direct + spillover_pos − spillover_neg + demand_induced + resilience] − capex; I(A,B) = V(A∪B) − V(A) − V(B); AF(30 y, 8%) = 11.258.
- **Siding S1 ($12M).** Direct +$2.70M/yr; bottleneck shift into terminal T −$2.20M/yr; demand +$0.72M/yr (800 loads × $900); resilience +$0.30M/yr. Net 1.52 × 11.258 − 12 = **+$5.11M**. A segment-local view (direct only) says 2.70 × 11.258 − 12 = +$18.4M.
- **Lead track L1 ($8M) alone.** 0.40 × 11.258 − 8 = **−$3.50M**.
- **Pair {S1, L1}.** The bottleneck shift disappears: 4.12/yr × 11.258 − 20 = **+$26.38M**. **I = +$24.77M** (B5 rounds to +$24.8M).
- **Budget $20M.** Additive selection picks {S1} (+$5.1M); the network optimum is the pair; the additive program leaves **$21.3M** on the table.
- **Substitutes.** A sibling siding S2 on the same subdivision: the two together save $3.6M/yr, not 2 × $2.7M = $5.4M, so I = −1.8 × 11.258 = **−$20.3M**.
- **What would flip it.** Terminal T not congested: S1 alone is then worth 3.72 × 11.258 − 12 = **$29.88M** and L1 is not needed. GB-DEC-1 values the study that would tell.
- **Least defensible term.** The demand-induced +$0.72M/yr, which rests on the unanchored elasticity ranges of §22.7; the card shows it as a range.

**GB-CAP-2 · The serial chain that pair statistics cannot see (C-B5-01; permanent fixture PO-CAP-1).**
- **Set-up.** Three links A, B, C must all be built to open a new through route. Each costs $1M; the complete path creates $10M of discounted benefit. V(∅) = 0.
- **Values.** Singles −$1M; pairs −$2M; the triple +$7M.
- **Pair statistics.** I(A,B) = −2 − (−1) − (−1) = 0 for every pair. A pairwise surrogate predicts V(ABC) = −3 + 0 = **−$3M**. The truth is **+$7M**, an error of $10M against a true value range of $9M (−$2M to +$7M).
- **Consequences under B5's gates.** If no held-out triple happens to be {A, B, C}, GATE-CAP-01 passes. T-ECON-5 (B5 T-005) sees zero pair interaction and KILL-CAP-1 reverts to the additive program, which rejects all three. If the links fall in different clusters, the cross-cluster pair check sees zero.
- **Under this plan.** Path analysis finds that only {A, B, C} makes the route feasible, so it is a forced bundle (cross-cluster if necessary). It is evaluated directly at +$7M and selected at any budget ≥ $3M. Pair statistics alone can never earn `Additive` for the class, because criterion (c) of §25.7 fails.
- **Intuition.** A network creates value at the level of paths, and a path is a set.

**GB-CAP-3 · A branch line: the static view picks the worst action (B5 §9.7).**
- **Set-up (30 years, 8%, AF 11.258).** The branch carries 2,000 cars/yr. Through contribution is $1,400/car, of which $300/car is "attributed to the branch". Branch avoidable cost is $1.4M/yr. A $6M bridge renewal falls in year 3 (PV $4.76M).

| Alternative | Class I annual cash ($M) | PV ($M) | Note |
|---|---|---|---|
| Static branch-only DCF | 0.6 − 1.4 = −0.8 | **−13.8** → "abandon" | Ignores feeder value |
| Retain and operate | 2.8 − 1.4 = 1.4 | 15.8 − 4.8 = **11.0** | Keeps the prospect option |
| Abandon | 30% transload retention × 2.2 = 0.66 | 7.4 + 2.0 salvage = **9.4** | Irreversible; kills the prospect option |
| Sell to a short line ($500/car division, 95% retention) | 0.95 × 2,000 × $900 = 1.71 | 19.25 + 0.4 price = **19.7** | Bridge transfers to the buyer (50% grant-funded in the example) |

- **Prospect option** (10%/yr arrival of 1,500 cars/yr; cash starts the year after arrival, the convention that reproduces B5's figure). Under Retain, at $1,400/car: **$12.0M**. Under Sell, the Class I's share at $900/car is **$7.7M**; the remaining $4.3M accrues to the short line at its $500/car division. B5's "≈ $12.0M under Retain or Sell" holds for the network total, not for the Class I under Sell.
- **Ranking with options for the Class I.** Sell 19.7 + 7.7 = **27.4**; Retain 11.0 + 12.0 = **23.0**; Abandon **9.4**. The sale still wins.
- **What the card adds.** The buyer's share of the prospect option is a bargaining range the static card hides. B5's "buyer's value ≈ +$0.4M" omits it (HYPOTHESIS until the buyer's model is run).

### 25.15 Guards, proof obligations, gates and kills

| Guard | Condition | Action |
|---|---|---|
| G-CAP-1 (new, H-006) | A candidate carries its own cash-flow value used in selection | Refuse |
| G-CAP-2 (new, C-B5-01) | Clustering separates a forced bundle without registering it as a cross-cluster link | Refuse the clustering |
| G-CAP-3 (new, C-B5-01) | A card claims optimality, or omits "heuristic, unbounded", for a cluster with `Unresolved` coverage | Refuse the claim; label the card |
| G-CAP-4 (new, C-B5-01) | Additive valuation used in a decision class without an `Additive` verdict | Refuse |
| G-CAP-5 (new, C-B3-03) | The replacement proxy used for scored terminal value without a passing §28.4 admission (`RankAgreement` with τ, top choice, a decision-preserving error bound and the held-out challenge, against a `TerminalReferenceReceiptRef`) | Use the §28.4 reference. Fixture: a receipt whose resolved basis is a proxy, offered as the agreement's reference, is refused |
| G-CAP-8 (new, R006) | A ranking presented as a real-corridor result without a passing GATE-CAP-4 admission | Refuse the external claim; keep the internal screen and its evidence-gap worklist |
| G-CAP-9 (new) | Stage-gate recourse indexed by scenario rather than by `StageInformationSet` outside a labeled perfect-foresight bound | Refuse (G-DEC-11) |
| G-CAP-6 (B5 §9.7; amended r7, DR E04) | A renewal valued by segment-local repair cost when material network consequences are omitted; or ranked on `Δhazard × consequence` without its stated estimand, exposure, event process, consequence model and a decision-preserving error bound; or a consequence already in the cash stream charged again as a separate risk penalty | Refuse; value by paired discounted network loss plus incremental cash under full replay or a checked bound (§25.1 item 6). Was "instead of Δhazard × network consequence" |
| G-CAP-7 (CF-08) | A congested maintenance program ranked by duals without paired replay | Refuse, at the single §22.4.5 site that PO-ECON-13 verifies (this guard cites it; r4) |
| G-CAP-10 (new r4; fresh-eyes Flow C; amended r7, DR E05) | A release, AFE or desk action (including D8 `capital.cycle/1` and `capital.gate/1`) departs from the selected contingent policy: it acts on an AFE stage outside the `SelectedProgram`'s `StageGateRecourse`, or approves, defers or rejects part of a `CommitmentGroup` without its other members. Economic interaction alone (a `ValuationBundle`) never requires simultaneous commitment. (Was "part of a forced bundle without its other members") | Refuse; return the commitment-group members or the recourse key. Fixture (PO-CAP-10): approve one member of a two-member `CommitmentGroup`, and proceed at a gate whose observable key maps to `Defer`. Both must be refused, and approving the whole group must pass. Approving A alone in a `ValuationBundle` whose recourse builds B later passes. The desk side is D8's (I5 hand-off) |

| PO | Statement | Verification |
|---|---|---|
| PO-CAP-1 (C-B5-01, permanent) | On the serial-chain fixture, the bundle generator finds {A, B, C} from path analysis alone, including when the links sit in three clusters, and the program selects it at budget ≥ $3M. The generator also discovers exactly {A, D} and {B, C, D} in an AND/OR fixture | Fixture in CI forever (GB-CAP-2); exhaustive route and feasibility oracle on small cases; poison one apparent route with an exclusion |
| PO-CAP-2 (new; extended r4, review D item 3) | Every forced bundle has a joint valuation and executable coefficients (value, dated cash, resources and requirements) in its exact context (§25.5 step 5). No MIP solution relies on a surrogate value for a bundle. Unresolved overlap precludes certification | Solver audit and exact portfolio replay. Keep the USD 10M shared-benefit test (two exact bundles with one shared benefit, illustrative: their joint value credits it once, and sum-of-pair corrections fail), context substitution and two members in one cluster column. Add opening cash 100, floor 20, two early spends of 30 and a joint spend of 25 before a late grant. A value-only correction incorrectly leaves 40; exact replay leaves 15 and rejects the pair. Also include a joint saving that makes an otherwise excluded pair feasible. Compare the feasible set, selected policy and bound with independent exact enumeration (BD-0201) |
| PO-CAP-3 (new; amended in round 3, review D item 1) | On cases with ≤ 6 candidates, independently enumerate portfolios and feasible observation-indexed policies. The exact-value MIP must select the same portfolio *and policy* under the declared tie rule and the dated cash constraints (§25.7 affordability receipt), and its leaf cash, value and feasibility must equal replay, checked at the same ordered `CashCheckpoint` prefixes (r5, review D item 2) | Parity and potency. Keep the early shared-possession payment and late grant control: each project alone and the year-end aggregate pass, but choosing both breaches the floor on the early due date and must be rejected. Same-date ordering control (§25.7): 100 opening, floor 20, a 90 debit before a 40 credit fails at 10 although the day closes at 50; the evidenced reverse order passes; a path with the order evidence removed cannot qualify or deferred. Keep the test where two leaves share the same stage history and have opposite optimal actions after revelation, now staged: the leaves need opposite actions after a purchased study, and the same action before the result or when the study is skipped. A leaf-indexed mutant must violate nonanticipativity or exceed the feasible oracle. Vary proof IDs while holding delivered content fixed; the policy must not change. Plant four mutants, each of which must fail: free study information; a stop paired with a completion benefit; a deferred project that keeps its original cash dates; and a missing profitable policy column presented as a global optimum |
| PO-CAP-4 (new) | Selected-portfolio regret ≥ 0 against the exact optimum on the same scenario set | Property test |
| PO-CAP-5 (new) | The CVaR LP value equals the sorted-tail CVaR on the discrete scenario set | Known-answer test |
| PO-CAP-6 (C-B3-03) | The redundant-capex foil gains no score under the admitted terminal basis | Foil test |
| PO-CAP-7 (C-B3-03) | The disposal foil loses score | Foil test |
| PO-CAP-8 (I-11) | Capital, operating, maintenance and commercial alternatives for one constraint are valued on the same `ScenarioSetDigest` and resolved in the same frozen candidate catalog (r6) | Card validator. In BD-0201 (r6, review D item 2): PO-CAP-1's three-cluster replay resolves all three member IDs; an operating-only alternative reaches the same oracle with its own checked plan reference; a catalog substitution under the same member IDs invalidates the replay comparison |
| PO-CAP-9 (new r7, DR E04) | A renewal's ranking rests on the paired change in discounted network loss plus incremental cash, or on an admitted `Δhazard × consequence` screen whose stated error bound preserves the decision | The exact one-event survival case: constant hazards 0.2 and 0.1 over one unit reduce the failure probability by e^−0.1 − e^−0.2 ≈ 0.0861, not 0.1. With consequence 100 and β = 0.10 the discounted loss falls by ≈ 8.215, not 10. Green control: the low-hazard limit (0.002 against 0.001), where the screen is accurate to 0.15%. Also: a renewal that transfers risk to another location; two policies with equal failure counts whose failures fall at different network states; and no double charge of a consequence already in the cash stream. Mutant `hazard-product-ranks` ranks on the product without a bound and must fail. §6 "First" suite; BD-0201 |
| PO-CAP-10 (new r7, DR E05) | Joint valuation never forces simultaneous commitment. Only a `CommitmentGroup` with a `CommitmentBasis` is released whole, and no leaf credits a member's benefit before its `EnablementGraph` prerequisites are in service | The §25.3 fixtures: the staged pair valued at 2.3 (commit-both 0; study without B −1.2); a benefit claimed before B is in service fails; a split indivisible procurement fails; a deviation from the recourse key fails; and the requalified `split-forced-bundle` mutant runs on a `CommitmentGroup`. §6 "First" suite item 12 is BD-0338 (M1, WP-28): the staged pair by exact enumeration, where I6's `no-stop-option` mutant (values only committed paths, giving 0) must fail. BD-0201 (M2; upstream BD-0199 and BD-0338) reruns it on a `CommitmentGroup` for the full obligation (was "BD-0201 with BD-0199", CO7-I6-4 (b) (6)) |

| Gate | Threshold (TARGET) | When |
|---|---|---|
| GATE-CAP-1 (was B5 GATE-CAP-01, amended) | Every forced bundle's direct evaluation is counted (not predicted). Surrogate error ≤ 10% of the portfolio value range on held-out triples and on unfit bundle contexts; selection frequency over 200 bootstraps reported under an admitted §24.5 resampling design (r6), with < 0.8 flagged "fragile". **Fail (surrogate error; r4, CO3-12 (2)):** the cluster's coverage becomes `Unresolved { SurrogateFailed { err } }` and its card is labelled "heuristic, unbounded" (G-CAP-3), unless exact enumeration (≤ 6 candidates, or ≤ 10 at T0, §25.6) replaces the surrogate for it. A forced bundle that is predicted rather than counted fails outright. "Fragile" applies only to selection frequency | M2 |
| GATE-CAP-2 (was B5 GATE-CAP-02, amended) | Sampled cross-cluster pair interactions **and every cross-cluster bundle residual** ≤ 5% of combined value; otherwise merge or link clusters | M2 |
| GATE-CAP-3 (new, C-B5-01) | Selected-portfolio regret on exact small cases ≤ 2% of the value range, reported per `CapitalDecisionClass`. **Pass:** portfolio selection is admitted for the class. **Fail:** the KILL-CAP-1 test runs for the class | M2 |
| GATE-CAP-4 (R006; ID-48; registered in §40; WP-57, BD-0248) | Before an external real-corridor ranking: link the §21 flow support receipt, pass the independently scored predeclared capacity outcome (§25.4), and preserve feasible ordering over the admissible flow, infrastructure and demand worlds. Measured by `flow-support` [INT], `capacity-outcome` [HOLD] where independently validated public support is used, and `decision-order` [INT], all required. Otherwise retain an internal screen and report the separating evidence | Per real-corridor ranking |
| GATE-CAP-5 (new r7, DR A-05) | Inverse design (§25.4.1). On the added-customer case, exhaustive search over the six candidate moves returns alternatives, each with its constructive witnesses and permitting dependencies, and the optimum changes with the shipper requirement and the access rights as its witnesses show. The `non-constructive-move` mutant is refused. **Pass:** inverse design feeds §25.4 candidates. **Fail:** it stays a research view | M5 (BD-0394, BD-0395; WP-67) |

| Kill | Trigger | Consequence |
|---|---|---|
| KILL-CAP-1 (was B5 KILL-CAP-1, amended) | For decision class D: median interaction < 5% and p95 < 15% (T-ECON-5) **and** selected-portfolio regret of additive valuation ≤ 2% on D's exact cases **and** no forced bundles in D | D uses mining's additive program with the bound stated on its cards. Pair statistics alone never trigger it |
| KILL-CAP-2 (new) | Cross-cluster drift leaves more than half of a program's value in `Unresolved` clusters | The program card is downgraded to screening; capital claims wait for better decomposition |
| KILL-CAP-3 (new r7, DR A-05) | On the GATE-CAP-5 case and two larger synthetic cases, no inverse-design alternative beats the best §25.4-generated program by more than the paired noise (filed by BD-0395) | Inverse design stays a research view; §25.4 generation is unchanged |

The C3 affordability kill (was B5 KILL-CRN-1) is KILL-ECON-2 in §22; when it fires, capital cards drop to screening on T0 meta-models.

### 25.16 OPEN items

| ID | Item | Owner | Decision rule | Default |
|---|---|---|---|---|
| OPEN-CAP-1 (was B5 OPEN-9) | Reference classes for rail capex overrun and slip | AFE | Mine CRISI/RAISE BCAs and FD EIS cost histories (R5:329, E095) | Wide `Assumed` priors with banner |
| OPEN-CAP-2 (was B5 OPEN-6) | Year-type compression validity (A-CAP-1), conditional on end-state carry-over | AFE | Paired full paths with registered boundary state on two clusters and the §25.12 tolerances | Full paths on material cases; compressed values enter labeled screens until qualified |
| OPEN-CAP-3 (new) | Bundle-generator scope: which flows and route alternatives count as "newly feasible" (clearance, axle load, length) | AFE + Roadbed | Census on Test Track worlds and one public network | Clearance, axle load and siding length |
| OPEN-CAP-4 (new) | Corporate-finance cards (debt, buybacks, M&A) | Owner | After M3 program gate | Out of v1 ranking |
| OPEN-CAP-5 (new r7, DR A-05) | The search method for inverse design beyond exhaustive small cases (MIP over move columns, or a guided heuristic tested against the exhaustive witnesses), and which labor and commercial moves are admissible per jurisdiction | AFE + Trip Plan (§16) + Crew (§20) | After GATE-CAP-5 | Exhaustive small cases only |

Railbanking and OFA mechanics (was B5 OPEN-7) are OPEN-REG-7 in §26.

## 26. Rule Book: regulation and operating rules as versioned data, compliance state machines and disclosure mirror rules

Crate: `frr-regime` (pure, no asupersync). It holds the RegimeVersion register (law and docket versioned separately), the regulatory engines, the registered compliance state machines and the disclosure mirror rules. B5 called this module "Tariff Bureau".

Sources: B5 §0 item 6, §9.9–§9.10 and EV-003, EV-015–EV-022, EV-025; B7 C-B5-04, C-B2-02, C-B6-02 and C-B4-03; MOR_CASE ERR-2, ERR-3 and ERR-4; E062, E070, E071, E086–E088, E090, E093, E096; R5 §9 and §13; IW I-14 and I-19; DR:26, 54, 214, 270, 274 and 494; MOR_FOLD_IN MF-13 (C088–C093, C095, C107, C108). Round-1 primary-text reads (2026-11-27, via uscode.house.gov, govinfo, LII, laws-lois.justice.gc.ca, the Canada Gazette, canada.ca, tc.canada.ca and diputados.gob.mx): 49 U.S.C. §§10707(d)(1)(A), 10709, 11101 and 11102(c); 49 CFR 213.237, 236.0 and Part 1333; 72 FR 45384 (EP 661); FR 2026-00241 (EP 788); STB PR 26-10; CTA ss.127, 127.1, 129, 134, 135 and 150; SOR/2001-207; the LRSF texto vigente; Transport Canada's Duty and Rest Period Rules. The CTA's own pages (otc-cta.gc.ca) could not be fetched, so R-2025-214 and R-2025-197 were read only through the CTA news release and the Canada Gazette. **Round-2 reads (2026-11-27):**
- **Canada.** CTA ss.141–151 (per-section pages) and the CTA 2025–26 annual report.
- **US.** 49 CFR 1152.27 and 1152.29 (LII, because eCFR redirected to a block page).
- **Mexico.** LRSF arts. 14, 18, 20, 21 and 36; the DOF extract of IEBC-003-2023; DOF 2025-10-27 (Acuerdo CNA-003-2025).

Hours-of-service rows cite the App. J source entries SRC-US-091, SRC-US-092, SRC-CA-022 and SRC-MX-011 (BD-0087).

Nothing in this section is legal advice. Every legal statement carries a label and an anchor, and any real effect that depends on one needs counsel review first (A-REG-3; for pricing agents, OPEN-ECON-8).

### 26.1 Doctrine

1. **Regulation is versioned data with a legal status** (B5 §0 item 6). The seed case proves the point: the deep research treated Part 1145 as live, and it had been vacated (AN-001; ERR-4).
2. **Law and docket actions are versioned separately** (C-B5-04; B8 §1.5). A rule's operative status is one record; pending actions on it (a proposed repeal, a court review, a remand) are others. An operative rule with a proposed repeal is operative. A vacated rule with a remand pending is not.
3. **Predicates stay in their own proceeding** (C-B5-04). The 180% R/VC screen applies only to market dominance in a rate proceeding. No claim, card or engine outside that proceeding inherits a §10707 result (PO-REG-3).
4. **Engines are pure functions of (regime, typed input).** Kernel code never branches on jurisdiction (B5 §9.9; PO-REG-6).
5. **In the gym, regimes are the rules of the game (DESIGN).** An action such as "petition for switching" exists only if the applicable bundle of operative instruments and findings grants it; that bundle can include an interim order within its effectivity, so a bare `InForce` check is not the test. Hypothetical actions live in explicitly simulated regime branches (`RegimeBasis::Hypothetical`) with elicited, docket-informed weights of color `Estimated` (B5 §9.9).
6. **Freshness is enforced, differently for current use and for history (DESIGN).** Every row has a source URL, retrieval date and digest. A current-use citation requires verification within 90 days and a reviewed disposition of every material docket event (PO-REG-1; G-REG-1; §26.3). A historical reconstruction instead uses the archived versions visible to its principal at the decision anchor (Gauge's per-principal visibility, not merely the date a document reached a public archive), and carries archive completeness and uncertainty; it never needs an anachronistic present-day verification.
7. **Compliance is a state machine over realized events**, not a score over expected hazard (C-B6-02). Rule Book registers each machine and owns its regime rows and its fixture specifications: the cases and their expected verdicts. The owning section implements the machine and runs those fixtures in its crate, so a gate that cites a machine's fixtures closes only when the owner's machine exists. Round 1's "fixtures owned by §20" in the HOS row of §26.9 meant this implementation and run duty (validation round 1).
8. **Rules are modeled, not redistributed.** The CROR text is published; GCOR and NORAC are copyrighted, so the plan models their rules without redistributing text (E096; R5:311–313).
9. **Hard exclusions.** Security-sensitive information, including hazmat route analyses under 49 CFR 172.820, and the confidential STB waybill sample are never ingested (E093; spine §7.16). The broad vulnerability self-limit is the owner's default (OD-06), which is wider than its legal source (ERR-3).
10. **Legal floors are register rows, and governance options are not impossibilities (MF-13).** Movement authority stays with qualified, railroad-designated persons. Rule Book registers the floors as dated rows (§26.3) so that §29 Interlocking and the gym read one source: in the US, engineer and conductor qualification, the general two-person crew rule with its exceptions, railroad-designated radio-directive authority and FRA approval of PTC amendments; in Mexico, LRSF art. 40 licensing. Conversely, E-SIGN supports attributable electronic-agent contracts, so standing commercial delegation is a lawful owner option to evaluate by act (§29 and §37 decide), and a Part 271 risk-reduction program may cover an advisory tool at a partner, whose pilot then needs traceable hazard, validation and refusal evidence. A gym action that a floor forbids in the deployment is not a feasible action for a transfer claim (C095).
    - **Each floor names its kind of limit (r7, DR EX-05).** Every register row that states a limit carries `LawVersion.limits` (§26.3 `LimitBasis`): qualified-person responsibility, railroad designation, required approval or certification, a prohibition in a particular context, unavailable evidence, or this project's present exclusion. The classes match D1 §0.1 rule 6 and §4.2's per-act table.
    - **Regulated is not prohibited.** The US register rows show that software in safety-critical signal and train control is regulated, not categorically barred: 49 CFR 236.901 regulates processor-based products and aims to facilitate their development, PTC integrates authorities and indications with warning and enforcement (236.1005(a)(2)), and certification precedes revenue service (49 U.S.C. 20157(h)(1)). The Part 213 rows reserve inspection and remedial action to designated qualified persons.
    - **The exclusion stays.** EC-5 stays absent at every rung (B8 §1.3, ID-2, ID-51). ID-51, MF-13 and the B8 §1.3 movement row now use this classification, with EC-5's absence unchanged (operator ruling, ID-58 (c)). NONGOAL-01's acts carry `ProjectExclusion` beside the kinds of their own legal floors, so the reason a surface renders for an unavailable act comes from this classification and never turns the project's exclusion into a statutory prohibition (G-REG-7; RC-307's wording is I5's, §31.7).
    - **No unlock.** A future control product would be an independently scoped engineering, operational and approval program with a railroad as the responsible party. No benchmark score, rung or delegation unlocks it. A research control artifact gains no release capability, and an approval in such a program widens no other permission (D1 §4.2; §29, §37).

### 26.2 Verdicts

| Item | Final state (anchor) | Consequence |
|---|---|---|
| Regulation as versioned data | **Amended** (C-B5-04; B8 §1.5) | `LawVersion` and `DocketAction` are separate types (§26.3); fixtures for each status combination (PO-REG-2) |
| Part 1145 vacatur | **FACT** (ERR-4; B5:34, EV-015; C-B5-04) | Row is `Vacated` with remand pending; T-ECON-11 (was B5 T-011) seeds it as `InForce` and the audit must flag it |
| Part 1144 "Proposed" | **Corrected** (C-B5-04) | Part 1144 is operative; EP 788 is a `ProposedRepeal` docket action against it |
| §11102(c) predicate | **Amended** (C-B5-04) | Two branches are preserved (§26.4) |
| 180% R/VC screen | **Amended** (C-B5-04) | Scoped to its proceeding by type (§26.5) |
| HOS, §213.237 (with its §213.240 branch) and PTC predicates | **Amended** (C-B2-02, C-B6-02, C-B4-03) | Registered state machines with the missing provisions (§26.9) |
| Effective-dated operating rules (IW I-14) | **Kept** | Predicates with pass, fail and unresolved fixtures (§26.9) |
| Access and merger remedy lab (IW I-19) | **Cut** | A later application of the register and regime paths (§26.7) |

### 26.3 The register: law and docket versioned separately (DESIGN)

```rust
pub struct LawVersion {
    pub id: LawVersionId, pub jurisdiction: Jurisdiction,
    pub instrument: LegalInstrumentKind,          // r5: was `Instrument`, which D3 §12.5 uses as an enum variant for other things
    pub citation: String, pub provision: ProvisionRef, pub status: LawStatus,
    pub valid: ValidWindow,                       // D2 §6.3; an open-ended instrument's end is `TimeBound::Unbounded { witness }`,
                                                  // and the witness cites this row's operative instrument (r5, CO5-I1-4(b))
    pub sources: Vec<SourceRef /* url, retrieved: CivilDate, digest: Blake3 */>, pub verified_on: CivilDate,
    pub text_policy: TextPolicy /* PublicDomain | PublishedNoRedistribute | ModelOnly */,
    pub limits: Vec<LimitBasis>,                  // r7 (DR EX-05): the kind of each limit the row states; empty if it states none
}
pub enum LimitBasis {                             // r7 (DR EX-05; D1 §0.1 rule 6 and §4.2's per-act table)
    QualifiedPersonResponsibility, RailroadDesignation, ApprovalOrCertification,
    ProhibitedInContext { context: PremiseRef }, EvidenceUnavailable, ProjectExclusion { basis: PremiseRef /* B8 §1.3, ID-51 */ },
}   // A ProjectExclusion is this project's choice and never renders as a statutory prohibition (G-REG-7)
pub enum LawStatus {
    InForce,
    Interim { pending: DocketRef },                                  // e.g. 2026 Canadian interswitching rates
    Vacated { court: String, date: CivilDate, cite: String, remand: RemandState },
    NotYetEffective { effective: CivilDate }, Expired { date: CivilDate }, Repealed { date: CivilDate, by: DocketRef },
    Stayed { by: DocketRef /* the staying court or agency action */, since: CivilDate, until: Option<CivilDate> },
}   // a stay is a sourced successor LawVersion (round 2: PO-REG-2 needs it; round 1 had no stay variant); lifting it is another successor
pub enum RemandState { NoRemand, Pending { docket: DocketRef }, Resolved { successor: Option<LawVersionId> } }
pub struct DocketAction {
    pub id: DocketActionId, pub docket: DocketRef, pub targets: Vec<LawVersionId>,
    pub kind: DocketKind /* ProposedRule | ProposedRepeal | FinalRule | CourtReview | Remand | Application | ResponsiveApplication | PreliminaryAction | Determination */,
    pub status: DocketStatus /* Open { comments_close } | UnderReview | PostJudicialReview | Decided { date, outcome } | Withdrawn */,
    pub date: CivilDate, pub sources: Vec<SourceRef>, pub verified_on: CivilDate,
}
/// What a card cites: one frozen bundle of effective instruments per action (was { law: LawVersionId, actions, as_known_at }).
pub struct RegimeVersion { pub instruments: Vec<LawVersionId>,      // statute, rule, interim or final order, site-specific approval
    pub actions: Vec<DocketActionId>, pub cut: EvidenceCutId /* versions visible to the principal */,
    pub scope: ApplicabilityScope /* action, movement, parties, territory, effective date */, pub basis: RegimeBasis }
pub enum RegimeBasis { Recorded, Hypothetical { branch: RegimePathId } }
/// Clause registry: every citable clause of a LawVersion. D3 §12's `LawRef { law, clause, snapshot }` pins one entry.
pub struct ClauseEntry { pub law: LawVersionId, pub clause: ClauseRef /* stable within the version, e.g. "213.9(a)" */,
                         pub snapshot: SnapshotId /* the Waybill text snapshot it was read from */, pub text_digest: Blake3,
                         pub successor: Option<(LawVersionId, ClauseRef)> }     // where an amendment moves or replaces it
/// Code lists defined by a clause (for example track classes), versioned with that clause, never hard-coded downstream.
pub struct CodeList { pub id: CodeListId, pub defined_by: (LawVersionId, ClauseRef), pub kind: CodeListKind /* TrackClass | … */,
                      pub codes: Vec<CodeEntry> }
pub struct CodeEntry { pub code: TrackClassCode, pub label: String, pub flags: CodeFlags /* excepted, higher-class subpart */ }
pub struct TrackClassCode { pub list: CodeListId, pub code: String }   // D3 `TrackClass { rule: LawRef, code: TrackClassCode }`
/// A span- and operation-scoped predicate receipt: the §26 side of D3's `ScopedRuleReceiptRef(Sha256)`.
pub struct ScopedRuleReceipt { pub rule: (LawVersionId, ClauseRef), pub authority: Option<InstrumentRef> /* approval, waiver,
                               permission */, pub window: ValidWindow, pub span: SpanRef /* §12 */, pub operation: OperationScope,
                               pub conditions: Vec<ConditionRef>, pub verdict: Applicability, pub cut: EvidenceCutId }
// ScopedRuleReceiptRef is the SHA-256 of this receipt's canonical encoding, as D3 declares; Fieldbook and Roadbed only cite it.
pub enum Applicability { Applies { proof: PredicateReceiptRef }, OutsideScope, Unresolved { missing: Vec<PremiseRef> } }
/// Temporal operation is decided by the resolved LawVersion's status and valid time. Orders, stays and vacaturs
/// change operation only through a sourced successor LawVersion. A DocketAction alone can open a scenario branch;
/// it never changes `operative`.
pub fn operative(law: &LawVersion, at: CivilDate) -> bool;
/// Resolve the bundle at valid time using only versions visible at `cut`; a conflict, an out-of-scope approval
/// or a missing dispositive instrument returns `Unresolved` with its missing premises.
pub fn resolve(scope: &ApplicabilityScope, at: CivilDate, cut: EvidenceCutId) -> (RegimeVersion, Applicability);
// r5 (CO4-I6-3, type lint): register shapes named above without a definition; variants are the round-4 comments.
pub enum Jurisdiction { Us, Ca, Mx }              // §26.3 owns it plan-wide (prose: US | CA | MX)
// r5 (CO5-I2-5 (b), CO5-I3-3): the one definition behind D3 §11.3 `Party.country` and §12.5, D5 §15 `Region.country`,
// §16.9 `BorderInput` and `CustomsHold`, §20.3 `Certification.jurisdiction`, `QualificationGap::Jurisdiction` and
// `RegimeScope`, and §26.9 `CustomsPredicate`. Variants are UpperCamelCase like D3's `SourceJurisdiction` and D9's
// `Currency`. A synthetic regime is D5's `RegimeScope::Synthetic`, not a fourth variant (the r4 "scenario" hand-off,
// closed by I3). D10a's `ScopeAxis::Jurisdiction` is a selector axis, not this type.
pub enum LegalInstrumentKind { Statute, Rule, Determination, Order, Concession, OperatingRule,
                               Transitory,          // r7 (DR P-01): a decree's dated transitory schedule, its own row
                               CollectiveAgreement, // r7: a registered contract's terms, scoped to its parties and roles
                               Interpretation }     // r7: an agency or court reading (an isolated thesis stays labelled as such)
// not FA's `InstrumentKind` (§23.3)
/// r7 (DR P-01): a Mexican crew-rule profile is composed from separate dated rows, never one scenario file.
pub struct MxCrewRuleProfile {
    pub general: Vec<LawVersionId>,               // LFT general provisions imported by art. 181 (arts. 58–69)
    pub rail: Vec<LawVersionId>,                  // LFT arts. 246–255
    pub transitory: Vec<LawVersionId>,            // the dated schedules that set the operative weekly limits
    pub agreements: Vec<LawVersionId>,            // CollectiveAgreement rows that apply to the role
    pub interpretations: Vec<LawVersionId>,       // admitted Interpretation rows, each with its scope
    pub scenario: Vec<(PremiseRef, ScenarioParamKind)>,   // only unresolved operational parameters or stricter limits
}
pub enum ScenarioParamKind { UnresolvedParameter, StricterLimit }
pub struct MxApplicabilityReceipt {               // what a Mexican crew assignment's statutory check cites
    pub profile: Blake3, pub role: RoleRef /* employee category */, pub at: CivilDate /* temporal regime */,
    pub classification: WorkTimeClass,            // art. 60 diurna, nocturna or mixta, and effective versus rest time
    pub exceptions: Vec<(LawVersionId, ClauseRef)>,   // each exception relied on, with its scope
    pub conflicts: Vec<PremiseRef>,               // unsupported conflicts stay explicit
    pub scope: ProfileScope,
    pub missing: Vec<MxLegalPremise>,             // RC-415 refuses a LegalScope profile while this is nonempty (ID-10, D5 §20.4)
    pub verdict: Applicability,                   // Unresolved while `missing` is nonempty
}
pub enum WorkTimeClass { Diurna, Nocturna, Mixta { nocturnal_min: u32 } }
pub enum ProfileScope { Synthetic /* ID-10 default: scenario data, labelled synthetic */, LegalScope }
pub enum MxLegalPremise {                         // r7 (DR P-01; I3 CO7-I3-3): the premise list RC-415 checks
    GeneralRows,                                  // art. 181 and the arts. 58–69 versions operative on the duty date
    TransitoryInEffect,                           // the transitory row (Segundo, Cuarto) operative on the duty date
    RailRows,                                     // arts. 246–255
    EmployeeCategory,                             // the role's category, with its evidence
    WorkTimeClassification,                       // art. 60 class of each shift, from its clock times
    EffectiveTimeTreatment,                       // art. 64: which onboard, rest and away time counts, and on what basis
    Exception { row: LawVersionId },              // each agreement or interpretation relied on, scoped to the category
    ScenarioParameterNoLooser { param: PremiseRef },   // a StricterLimit proved no looser than its statutory row
    UnreadPremise { what: PremiseRef },           // e.g. art. 68's extension phasing, or the phased overtime's daily spread
}
pub enum TextPolicy { PublicDomain, PublishedNoRedistribute, ModelOnly }
pub enum DocketKind { ProposedRule, ProposedRepeal, FinalRule, CourtReview, Remand, Application, ResponsiveApplication,
                      PreliminaryAction, Determination }
pub enum DocketStatus { Open { comments_close: Option<CivilDate> }, UnderReview, PostJudicialReview,
                        Decided { date: CivilDate, outcome: String }, Withdrawn }
pub struct ApplicabilityScope { pub action: Blake3 /* canonical action */, pub movement: Option<MovementRef>, pub parties: Vec<PartyId>,
                                pub territory: Vec<RegionRef>, pub effective: CivilDate, pub carrier_class: Option<CarrierClass> /* §22.8 */ }
pub enum CodeListKind { TrackClass, Other { code: String } }
pub struct CodeFlags { pub excepted: bool, pub higher_class_subpart: bool }
pub struct OperationScope { pub movement_kinds: Vec<String>, pub max_speed_kmh: Option<u16>, pub conditions: Vec<ConditionRef> }
```

**Why two types (C-B5-04).** B5's single `RegimeStatus` listed Part 1144 as `Proposed{EP 788 repeal}`. That reads as "not yet law", which is the opposite of the truth: Part 1144 is operative and a repeal of it is proposed. One enum cannot say both things. With two types, "operative" is a pure function of the law's status, and every pending action is a separately dated, separately verified record that can only open a scenario branch.

**Why a bundle, not one law id.** One `LawVersionId` plus a list of dockets cannot represent an action governed at once by a statute, a generally applicable rule, an interim rate order and a site-specific approval. A generic `InForce` check also conflicts with operative interim determinations. And if the same freshness rule governed historical replay, reconstructing an old case would demand an anachronistic verification record. A new court or agency action can invalidate *current* use of a live bundle without rewriting what a past decision-maker saw.

**DESIGN · Clauses, code lists and scoped receipts (I2 hand-off from D3 §12, round 2).** Rule Book now registers three things that D3 cites.
- **Clause registry.** It sits behind `LawRef`. A clause is cited by (law version, clause) and its Waybill text snapshot, never by free text. An amendment creates a successor entry, so a pinned citation keeps its original text.
- **Code lists.** Rule Book owns the `TrackClassCode` lists. Each list is loaded from the clause that defines it and versioned with that clause:
  - the US excepted track and classes 1–5 under §213.9, plus the higher classes of Part 213 subpart G (SRC-US-070);
  - Canada's classes in the *Rules Respecting Track Safety* (SRC-CA-019, still unchecked, OPEN-SRC-6);
  - Mexico's NOM-003-ARTF-2023 classes 1–5 and its chapter-5 classes (SRC-MX-010).

  The list members are rows read from those snapshots. They are enumerated here only as D3 §12 reports them, and D7 did not re-read the rule texts.
- **Scoped receipts.** `ScopedRuleReceipt` is the span- and operation-scoped form of the §26.3 predicate receipt (`Applicability::Applies { proof }`). It carries the authority, the dated window and the conditions, for example a §213.9(b) or NOM-003 §3.1.2 temporary class continuation, or a PTC approval. D3 cites it by `ScopedRuleReceiptRef`.

**Freshness and audit.**
- **DESIGN · Current use.** Each row keeps its effective interval, its known and delivered cut, and its verification history. A current-use citation needs `verified_on` within 90 days (PO-REG-1, was B5 PO-REG-1; G-REG-1) and a resolved docket cursor. A historical card binds the archived cut and discloses any unresolved interval.
- **DESIGN · Docket events.** Rows whose dockets are `Open` or `UnderReview` are re-verified after every recorded docket event, because a 90-day window is too slow near a decision (A-REG-1). A material docket event suspends the dependent current-use predicates until its reviewed effect is recorded; the historical row and the action record are preserved. Operative interim orders, territorial and party scope, amendments, stays and expiry need explicit coverage.
- **DESIGN · Draft bundle and release preflight** (was "One receipt per action").
  - **Draft bundle.** The Rule Book bundle is frozen per action and used by Tariff (§22.8), Train Order (§24.1 item 8) and replay, so historical replay is unchanged.
  - **Release preflight.** The frozen bundle can go stale between drafting and a real send: a court stay, a revised order or a corrected effective date can arrive during the approval window even when the draft's expiry, evidence colour and belief revision all pass §29.7. Where §29 permits a release, preflight therefore re-resolves the action and its covered performance dates under the current authorized register cut. It binds the preflight to the frozen draft digest, the current register revision, the reviewed docket cursor and the dispositive predicate results.
  - **Stale or changed premises.** A stale or unresolved premise suspends send admission. Silently switching the instrument would change the offer a person approved, so a material change to authority, scope, conditions or price basis requires a new draft and the applicable approval.
  - **Send admission.** §29.7 rechecks the register revision at durable send admission, under its existing fence, and owns the authority receipt.
  - **Limit.** The system can verify its reviewed docket cursor. It cannot certify that every external event has already reached it.
  - **Envelope.** This is a §29.7 handoff for a future authorized connector. The real-world envelope stays R3, drafts only (OD-02; ID-20).
- **DESIGN · Register audit (amended round 3, review D item 8).** The quarterly audit re-fetches every row from its primary source (T-ECON-11, was B5 T-011).
  - **Denominator.** It enrolls every seeded row together with its dispositive source and its docket dependencies. It reports a disposition for each one: verified, corrected, stale, unreachable or pending review. Each disposition carries row-level evidence, and the audit states an explicit releasable scope. Finding defects is not the pass criterion, and a successful fetch with an unresolved docket is not a pass.
  - **Stale rate.** B5's expectation of at least one stale status per 20 rows at the first audit is a HYPOTHESIS. It is reported as a descriptive diagnostic by jurisdiction, and it feeds KILL-REG-1.
  - **Planted row.** The Part 1145 row, seeded as `InForce` (the deep-research version), stays a planted stale-status error under ID-41. It is a separate potency fixture: the audit must flag it.
  - **How a pure crate re-fetches** (validation round 1). `frr-regime` stays pure. The fetch is a Waybill snapshot: `frr-src` (whose `fetch` feature is its only asupersync code; §11) retrieves each row's registered primary material into a content-addressed snapshot under its existing licence lanes, and `frr-regime` reads the snapshot and the docket receipts by digest. The source row and its licence lane are Waybill's (§11).
  - **Status derivation.**
    - **Evidence.** Each verification appends evidence binding the digest, the effective interval, the reviewed docket cursor and the verification time.
    - **Unchanged digest.** It renews `verified_on` only when the dispositive dependencies have also been reviewed. A law page can stay byte-identical while a separate order stays its operation.
    - **Changed digest.** It never edits a status by parser. It opens a reviewed status derivation: a human or a reviewed agent draft records the new `LawStatus`, its valid time and the quoted text that supports it. Where operation changes, it does so as a sourced successor `LawVersion` (A-REG-2).
    - **History.** Earlier receipts are retained, so an independent replay can explain why the same law bytes were used at one cut and suspended at another.
  - **Failures.** An unreachable source keeps the old row and its prior receipt until the freshness limit, then is marked unverified at the 90-day bound and current use is suspended (G-REG-1). An unresolved material docket event suspends the dependent current-use predicate under G-REG-1. Both dispositions count in the audit denominator.

**Seeded rows (FACT where anchored; status as of 2026-11-27).**

| Row | `LawStatus` | Docket actions | Anchor |
|---|---|---|---|
| 49 CFR Part 1145 (reciprocal switching for inadequate service, 2024 rule) | `Vacated { 7th Cir., 2025-07-08, Grand Trunk Corp. v. STB, No. 24-1811, 143 F.4th 741; remand: Pending }` | EP 711 (Sub-No. 2): `PostJudicialReview` on the STB case-status page | ERR-4; B5:34, B5:887; EV-015; C-B5-04 |
| 49 CFR Part 1144 | `InForce` | EP 788 `ProposedRepeal` (FR 2026-00241, 91 FR 945, 2026-01-09); `UnderReview` on the case-status page | EV-015; C-B5-04 |
| 49 U.S.C. §11102(c) | `InForce` | — | EV-015; C-B5-04 (§26.4) |
| 49 U.S.C. §10707(d)(1)(A) | `InForce` | — | EV-003; C-B5-04 |
| 49 U.S.C. §11101 (common carriage: (a) service on reasonable request; (c) 20 days' notice for rate increases and service-term changes to the prior-12-month population; (d) agricultural publication; (e) "A rail carrier shall provide transportation or service in accordance with the rates and service terms, and any changes thereto, as published or otherwise made available under subsection (b), (c), or (d)") | `InForce` | — | EV-019; (a)–(d) read round 1 (govinfo). (e) is FACT (LII mirror): read 2026-11-28 by I5, whose uscode.house.gov fetch returned 404, and re-read on LII by I4 the same day (round 3, I5 companion edit). Re-read the official text before any external citation |
| 49 U.S.C. §10709 (contracts; (c)(1) a contract and "transportation under such contract, shall not be subject to this part, and may not be subsequently challenged before the Board or in any court on the grounds that such contract violates a provision of this part"; (f) a contracting carrier "remains subject to the common carrier obligation set forth in section 11101, with respect to rail transportation not provided under such a contract") | `InForce` | — | EV-017; read round 1 (LII). FACT (LII mirror): re-read 2026-11-28 by I5 and I4 (round 3, I5 companion edit). Re-read the official text before any external citation |
| CTA s.126 (confidential contracts; (1.1)–(1.5): a shipper may request an offer on the manner of fulfilling s.113 service obligations and on related compliance amounts; (1.11) restriction; (1.2) content of the request; (1.3) offer within 30 days; (1.4) exceptions for matters under a written agreement, a non-interim s.116(4) order, an s.136.4(1) or s.165(3) tariff or an s.169.37 arbitration decision; (1.5) terms must still be offered if that instrument expires within two months, for the period after it expires) | `InForce` (Act current to 2026-11-12) | — | Justice Laws, s.126, read 2026-11-28 by I5 and I4 (round 3, I5 companion edit); §22.8 contract requests |
| 49 U.S.C. §11904 (shipper information) | `InForce` | — | EV-018 |
| STB EP 661 (fuel surcharges, decision of 2007-01-26) | `InForce`; "applicable only to regulated traffic" (72 FR 45384); movement-basis condition recounted in EP 661 (Sub-No. 2), 84 FR 46602 (2019-09-04), which discontinued the safe-harbor docket (r5, review D item 7) | EP 661 (Sub-No. 2): `Decided { 2019-08-28, discontinued }` | EV-022; govinfo official edition of 84 FR 46602 read 2026-11-28; original decision text OPEN-REG-5 |
| 49 CFR Part 1333 (demurrage, §§1333.1–1333.5) | `InForce` at the dated annual CFR cut (GovInfo CFR 2025 annual edition, title 49 vol. 9, edition date 2025-10-01; all five sections read 2026-11-28, round 3, which confirms the round-1 LII read of 2026-11-27 and closes its pending primary-source re-verification); current use follows §26.3 | — | §22.8; carrier-specific terms OPEN-REG-4 (was B5 OPEN-2) |
| 49 U.S.C. §10903 (abandonment), §10904 (OFA) | `InForce` | Per-line AB dockets (E095) | B5 §9.9; mechanics OPEN-REG-7 |
| STB FD 36873 (UP–NS control) | — | `Application`, `Open`: revised application filed 2026-04-30, accepted 2026-05-28; procedural schedule 2026-08-18; motions for summary denial denied 2026-09-18 (procedural, not merits); responsive-application completeness comments due 2026-11-27 and replies 2026-12-01 | E062; DR:26 |
| CPKC responsive application (Chicago–Detroit trackage rights) in FD 36873 | — | `ResponsiveApplication`, `Open` | DR:494 |
| CTA s.127 and s.127.1 (interswitching) | `InForce`; 2026 rates `Interim { R-2025-197, 2025-11-28; redetermination pending after 2025 FCA 184 }` (Canada Gazette Part I, 2025-12-13, table marked "Interim"; no final 2026 determination found 2026-11-27) | — | EV-020; R5:332 |
| CTA s.127(2.1), s.127(5), s.127.1(1.1) and s.127.2: historical Prairie extended interswitching (r4, review D item 7) | `Expired` from 2025-03-20; effective from 2023-09-20. **FACT** (Transport Canada "Extended interswitching" page, modified 2025-09-26, read 2026-11-28): in force 2023-09-20, sunset 2025-03-20, traffic originating in or destined to AB, MB or SK, radius 160 km. **FACT** (Budget Implementation Act, 2023, No. 1, Part 4 Div. 22, ss.436–451, Justice Laws, read 2026-11-28): s.443(1) adds s.127(2.1), where the origin or destination is "in whole or in part in Manitoba, Saskatchewan or Alberta" and within 160 km of an interchange also in those provinces, but outside 30 km; s.443(2) adds s.127(5) (transfer limits); s.444 adds s.127.1(1.1), an Agency per-car rate for the zone within 90 days, with the method (s.444(3)) and the rate (s.444(4)) published on its website; s.445 adds the s.127.2 repeal; s.451 brings ss.443 and 445 into force on the 90th day after royal assent | Register the dated Zone 5 determinations independently. **HYPOTHESIS:** the "Zone 5" name and determination R-2023-178 (2023-09-18) come from search snippets only; otc-cta.gc.ca returned ECONNRESET and a TLS failure and was not worked around | Budget Implementation Act, 2023, No. 1; Transport Canada, Extended Interswitching; CTA Zone 5 notice (unread) |
| Bill C-39 ("Building Canada Strong Act"), proposed Prairie interswitching successor (r4, review D item 7) | — (no operative `LawVersion` in this evidence cut; a bill is a docket of kind `ProposedRule`, `Open`, and can enter only a `RegimeBasis::Hypothetical` branch) | **FACT** (LEGISinfo and the first-reading text, read 2026-11-28): first reading 2026-09-21; second reading 2026-10-08; committee reported with amendments 2026-11-25; report stage debated 2026-11-27; Senate pre-study under way; no royal assent. As introduced, cl. 208(1) and (3) add s.127(2.1) and s.127(5) (160 km and 30 km, MB, SK and AB, for both the endpoint and the interchange); cl. 209 adds ss.127.01–127.02 (information and assessment); cl. 211(1), (3) and (5) add s.127.1(1.1) (a rate within 90 days, for the calendar year it comes into force), (4.1) (method) and (6) (publication). Cl. 214(1) and (2) bring the access provisions and the rate provisions into force by separate orders in council; cl. 214(3) repeals them on the fourth anniversary of the day cl. 208(1), (3) and 209 come into force. Pin the bill text and procedural stage independently | LEGISinfo; introduced clauses 208–214. The committee amendment text was not retrieved: re-check it, any enacted text and the commencement orders before using a successor for current service |
| CTA ss.129–136 (long-haul interswitching; eligibility and exclusions s.129; distance limit s.134(2)) | `InForce` | — | EV-020; text read round 1 |
| Railway Interswitching Regulations, SOR/88-41 (s.2 sidings and exclusions, s.3 application, s.4 equal service, s.5 empty supply, s.6 no charge for the empty legs, s.7 zones) | `InForce` (current to 2026-11-12; last amended 2019-06-25) | — | Justice Laws full text, read 2026-11-28 (round 3; CO3-5); §26.4 |
| CTA ss.147–151 (MRE) and SOR/2001-207 (payout and penalty) | `InForce` | 2024–25 determination R-2025-214 (CTA release dated 2025-12-19; an index lists 2025-12-17, unresolved) | EV-021; R5:333; regulation read round 1 |
| CTA ss.141–146.1 and Schedule I (branch-line plan, transfer, return, discontinuance and s.146.1 compensation; s.145 offer to governments) | `InForce` | — | EV-025; ss.141–146 read round 2; ss.145, 146, 146.01, 146.02 and 146.1 re-read 2026-11-28 (Justice Laws per-section pages; round 3, review D item 5); §26.6 |
| 49 CFR 1152.27 (OFA) and 1152.29 (interim trail use and railbanking: CITU/NITU) | `InForce` at the dated annual CFR cut; current use follows §26.3 | Per-line AB dockets | GovInfo, CFR 2025 annual edition, title 49 vol. 8, read 2026-11-28 (round 3, review D item 5; replaces the round-2 LII read and its pending primary-source re-verification); §26.7 US branch lines |
| Ley Reglamentaria del Servicio Ferroviario (arts. 11, 14, 18, 20, 21, 35, 36, 36 Bis, 36 Ter, 46 and 47; arts. 14, 21 fr. IV, 35–36 Ter, 46 and 47 last amended DOF 2025-07-16; latest reform DOF 2025-11-14, art. 5 only). Art. 36 Ter (reformed DOF 2025-07-16): on a route with more than one concessionaire or assignee, the user may choose a tariff agreed separately with each for its portion, or an integral tariff for the whole route with the origin or destination concessionaire or assignee | `InForce`. Effective date of the July 2025 amendments: under transitorio Primero, second paragraph, of the DOF 2025-07-16 decree, the LRSF provisions take effect on the day the ATTRAPI creation decree is published, 2026-01-13 per SIDOF (next row) | IEBC-003-2023: the CNA Investigating Authority's preliminary opinion (dictamen preliminar) of 2026-02-03 on the rail freight market, a `PreliminaryAction`, not a final finding or access order. Round 1 attributed it to ATTRAPI, which was wrong. The extract appears in DOF No. 029/2026 of Thursday 2026-02-05 (confirmed round 3 from the issue itself and the CNA investigation index; round 2 had not confirmed the date). Issuance (2026-02-03), publication (2026-02-05) and the later procedural notices (published 2026-11-18) are registered separately from any dispositive instrument (§26.4) | E071; DR:54, DR:274; LRSF texto vigente read rounds 1–3 (diputados.gob.mx; arts. 11, 21, 36 Ter, 46 and 47 and the 2025-07-16 transitorios re-read 2026-11-28); DOF extract read round 2 (sidof.segob.gob.mx/notas/docFuente/5779467); in round 3 the dated DOF issue, the CNA investigation index and the CNA list notices |
| Mexican agency transition: the LRSF reform decree (DOF 2025-07-16), transitorios Primero (the decree takes effect the day after publication, but its LRSF provisions only on the day the ATTRAPI creation decree is published) and Segundo (matters pending before the Agencia Reguladora del Transporte Ferroviario pass to ATTRAPI, which resolves them); and the "Decreto por el que se crea el organismo descentralizado Agencia de Trenes y Transporte Público Integrado" (dated 2025-12-31; published 2026-01-13, vespertina edition), transitorios Primero (in force on publication), Cuarto (abrogates the 2016 decree creating the ARTF) and Décimo Segundo (the ARTF's pending administrative and legal matters continue before ATTRAPI) | `InForce` from 2026-01-13 | — | SIDOF note 5778237 and its source text (sidof.segob.gob.mx/notas/docFuente/5778237), read 2026-11-28 by I5 and I4 (round 3, I5 companion edit). dof.gob.mx failed TLS verification for I5, so the 2026-01-13 date rests on SIDOF only. LRSF transitorios read from the diputados.gob.mx texto vigente |
| COFECE → CNA succession (Decreto Ley, DOF 2025-07-16, transitorios Segundo, Cuarto, Séptimo and Octavo) | `InForce` | CNA Pleno integrated 2025-10-16. Investigation deadlines suspended from 2025-07-17 resumed 2025-10-17 | DOF 2025-10-27, Acuerdo CNA-003-2025 considerandos 4–9, read round 2 |
| 49 CFR 236.0(c)(2) and (d)(2) | `InForce` (eCFR as of 2026-11-01) | — | B4:367–368; C-B4-03 |
| 49 CFR 213.237 | `InForce` (eCFR fetched 2026-11-27) | — | B6:236–239; C-B6-02; paragraph attributions (a)–(j) re-read on LII in round 2 and aligned with D6 §18.5 |
| 49 CFR 213.240 (continuous rail testing; (g) annual report) | `InForce` (GovInfo CFR 2025 annual edition, title 49 vol. 4, edition date 2025-10-01, read in full 2026-11-28; also in the eCFR versioner text of 2026-11-25) | — | D6 §18.5; R2 review C item 7; §26.9. CO-9 resolved in round 3: the round-2 LII read came back as fragments, and the primary text confirms (g) (85 FR 63389, 2020-10-07). An FRA PRA notice of 2026-10-14 (OMB 2130-0010) independently lists the "(g) Annual reports to FRA" burden. I1 read the same GovInfo text and I3 aligns D6 |
| 49 U.S.C. §21103 (hours of service) | `InForce` | — | C-B2-02; B2:20; mapping owned by §20.4 (ID-28, amended by ID-52); source SRC-US-091 (App. J; BD-0087) |
| FRA final interpretations of the hours-of-service laws, 77 FR 12408 (2012-02-29; effective 2012-05-29), and 49 CFR Part 228 | Interpretation `InForce` (read in full on govinfo by round-1 integrator I3). Part 228: §228.19 (monthly reports of excess service) `InForce` (GovInfo CFR 2025 annual edition, title 49 vol. 4, read 2026-11-28 by I3 for D5 §20.4 row US-C3 and checked by I4, round 3). The other Part 228 sections are seeded section by section when read | — | Versioned separately from the statute so §20.4's reading is pinned. ID-52 adopted §V.D.1 as the default limbo reading (it amends ID-28 item 2). Source SRC-US-092 (App. J); Part 228 under SRC-US-070 |
| Transport Canada Duty and Rest Period Rules for Railway Operating Employees | `InForce` for freight: Parts A–C 2023-05-25 (Part B s.5 2022-11-25); Part D 2021-11-25 | — | Transport Canada page read round 1; base clauses ss.3.1, 7.1, 7.4, 7.11, 8.1–8.4, 9.1–9.3 and 10.1, and ss.5, 7.2–7.3, 7.6, 7.7 and 7.10, re-read 2026-11-28 (page modified 2026-04-29) and registered as clause rows in §26.9, with the business-calendar and 08:00 reading rows beside them (r5, fresh-eyes §6 fix 4, CO5-I3-3); OPEN-REG-8; source SRC-CA-022 (App. J), whose licence check stays open |
| Ley Federal del Trabajo, Título Sexto, Capítulo V "Trabajo ferrocarrilero" (arts. 246–255) | `InForce` (texto vigente, last reform DOF 2026-05-14). Read: arts. 248 and 252 by D5's integrator on 2026-11-27 (D5 §20.4); arts. 246–255 in full by D7 on 2026-11-28 (round 3; R2 fresh-eyes Flow B item 17, which found the two drafts disagreeing on whether it had been read) | — | Source SRC-MX-011 (App. J). **FACT** (Cámara de Diputados texto vigente):<br>- art. 246: rail workers must be Mexican;<br>- art. 247: collective contracts may designate positions of trust (with reference to art. 9);<br>- art. 248: collective contracts may provide that train crews ("trabajadores trenistas") work on the basis of trips in one direction or in two;<br>- art. 249: a worker close to the collective contract's retirement terms may be dismissed only for particularly serious causes (art. 161 applies absent express terms);<br>- art. 250: being isolated from supervisors by force majeure is not cause for rescission, if the worker stays at the post;<br>- art. 251: workers separated by a reduction of staff or positions keep their rights to return if the posts are recreated;<br>- art. 252: working hours "se ajustarán a las necesidades del servicio y podrán principiar en cualquier hora del día o de la noche";<br>- art. 253: different wages for equal work on lines or branches of different importance do not breach equal pay;<br>- art. 254: prohibits drinking alcohol on duty and trafficking in it for another's account, taking narcotics except on medical prescription (which the worker must show the employer before starting service), and drug trafficking;<br>- art. 255: special rescission causes: accepting cargo or passengers outside the places the company designates, and refusing or interrupting a contracted trip without justified cause.<br>The chapter sets no numeric duty or rest limit of its own. It does not stand alone, though: art. 181 imports the general working-time rules (next rows), so a Mexican crew rule is a composed `MxCrewRuleProfile` (§26.9; amended r7, DR P-01; was "so the Mexican duty and rest rule stays a scenario-supplied instance (§26.9; ID-10; OPEN-REG-11)"). D5 §20's citation of arts. 248 and 252 matches this text |
| LFT art. 181 and the general working-time provisions, arts. 58–69 (r7, DR P-01) | `InForce` (texto vigente, last reform DOF 2026-05-14; arts. 59, 61, 66 and 69 reformed DOF 2026-05-01) | — | Source SRC-MX-011 (App. J). **FACT** (Cámara de Diputados LFT.pdf, read in full by D7 on 2026-11-28, plain client):<br>- art. 181: "Los trabajos especiales se rigen por las normas de este Título y por las generales de esta Ley en cuanto no las contraríen";<br>- art. 59 (body): "La duración máxima de la jornada ordinaria de trabajo será de cuarenta horas semanales", operative only through the transitory schedule (next row);<br>- art. 60: diurna 06:00–20:00, nocturna 20:00–06:00, and mixta when the nocturnal part is under 3½ h (3½ h or more makes it nocturna);<br>- art. 61: daily maximum of 8 h diurna, 7 h nocturna and 7½ h mixta;<br>- art. 63: a continuous shift includes at least a half-hour rest;<br>- art. 64: time the worker cannot leave the workplace during rest or meals counts as effective time;<br>- art. 65: emergencies extend the shift only for the time strictly necessary;<br>- art. 66: overtime for extraordinary circumstances at 100% premium, not more than 12 h a week, distributed up to 4 h a day on at most 4 days;<br>- art. 68: workers are not obliged to exceed the chapter's limits; overtime beyond art. 66 may not exceed 4 h a week and is paid at a 200% premium; ordinary plus extraordinary time "en ningún caso podrá ser mayor a doce horas diarias";<br>- art. 69: at least one paid rest day per six days worked.<br>**DESIGN:** each article is its own clause row (`ClauseEntry`). The general rows apply to rail work insofar as arts. 246–255 do not contradict them (art. 181); art. 252's variable hours govern *when* a shift starts, and do not by themselves displace the weekly or daily limits. Whether a particular rail role's onboard or away-from-home time is effective time (art. 64) is an interpretation row, never a model default |
| Decree of 2026-05-01 reforming LFT arts. 59, 61, 66, 68 and 69 (DOF Edición Vespertina 2026-05-01), transitorios (r7, DR P-01) | `InForce` from 2026-05-01 (transitorio Primero) | — | **FACT** (diputados.gob.mx reform record, ref. 52, read by D7 on 2026-11-28):<br>- Segundo: the art. 59 limit is reached gradually from 1 January of each year: 2026, 48; 2027, 46; 2028, 44; 2029, 42; 2030, 40;<br>- Tercero: 2026-05-01 to 2026-12-31 is an adjustment period;<br>- Cuarto: the art. 66 overtime limit is phased the same way: 2026, 9; 2027, 9; 2028, 10; 2029, 11; 2030, 12;<br>- Quinto: the general provisions of art. 132 fr. XXXIV take effect 2027-01-01;<br>- Séptimo: the reduction never implies lower wages or benefits.<br>**HYPOTHESIS:** the tables state no unit; the plan reads them as weekly hours because arts. 59 and 66 are weekly limits. Whether art. 68's 4 h extension is also phased, and how the phased 9 h distributes across days under art. 66, are unread. A profile that relies on either stays `Unresolved` |
| SCJN tesis aislada 242875 (traincrew onboard rest under arts. 248 and 252; r7, DR P-01) | **HYPOTHESIS** — not read. sjf2.scjn.gob.mx returned a bot-challenge page to a plain client on 2026-11-28, and no workaround was tried | — | The review cites it as treating onboard rest for specified traincrew categories as an exception to ordinary effective time. Until read, it can enter a profile only as an `Interpretation` row labelled HYPOTHESIS, isolated and scoped to its categories, so a profile relying on it stays `Unresolved` |
| MF-13 US legal floors: 49 CFR 240.201 (engineer qualification), 242.101 and 242.105 (conductor qualification), 218.123 (general two-person crew rule, with exceptions), 220.61 (radio directives by railroad-designated persons), 236.1005 and 236.1021 (PTC and FRA approval of PTC amendments) | `InForce` (eCFR versioner text of 2026-11-25, per the MOR audit; not re-read by D7) | — | MOR C088 (VERIFIED; crew exceptions and Part 211 waivers outside its check); MF-13. Kinds of limit (r7, DR EX-05; D1 §4.2): 240.201, 242.101, 242.105 and 218.123 `QualifiedPersonResponsibility`; 220.61 `RailroadDesignation`; 236.1021 `ApprovalOrCertification` |
| Processor-based signal and train control, and PTC (r7, DR EX-05): 49 CFR 236.901; 236.1005(a)(2) and (a)(4); 49 U.S.C. 20157(h)(1) | `InForce` (eCFR versioner text of 2026-11-01; U.S. Code 2024 edition via GovInfo) | — | **FACT** (read by D7 on 2026-11-28, plain client; I1 read the same three):<br>- 236.901: Subpart H's purpose is "to promote the safe operation of processor-based signal and train control systems, subsystems, and components that are safety-critical products… and to facilitate the development of those products", by minimum performance-based safety standards;<br>- 236.1005(a)(2): a PTC system must "Include safety-critical integration of all authorities and indications of a wayside or cab signal system… in a manner by which the PTC system shall provide associated warning and enforcement", as the FRA-approved PTCDP or PTCSP describes; (a)(4): "Provide an appropriate warning or enforcement when" a protecting derail or switch is out of position and in the other listed cases;<br>- 20157(h)(1): the Secretary "shall not permit the installation of any positive train control system or component in revenue service unless" it is certified as approved through the Part 236 approval process.<br>Kind of limit: `ApprovalOrCertification`. These rows regulate software in safety-critical control; they do not prohibit it. They give this project no standing: EC-5 stays absent (`ProjectExclusion`, B8 §1.3, ID-51) |
| 49 CFR Part 213 qualified-person provisions (r7, DR EX-05; was [U] in D1 §4.2): §§213.5(a), 213.7(a)–(b), 213.233(a) and (d) | `InForce` (eCFR versioner text of 2026-11-01) | — | **FACT** (read by D7 on 2026-11-28, plain client):<br>- 213.5(a): an owner who knows or has notice that track does not comply must bring it into compliance, halt operations, or "Operate under authority of a person designated under § 213.7(a)", subject to the part's conditions (on CWR the person must also be designated under §213.7(c));<br>- 213.7(a)–(b): the owner designates qualified persons to supervise restorations and renewals under traffic and to inspect track. Each has the stated experience or training, has demonstrated that he or she can detect deviations and prescribe remedial action, and holds the owner's authorization to prescribe remedial actions (for an inspector, pending review by an (a) person);<br>- 213.233(a): track is inspected on the prescribed schedule "by a person designated under § 213.7"; (d): the inspector who finds a deviation "shall immediately initiate remedial action", and movements on out-of-service track to facilitate repairs "must be authorized by a § 213.7 qualified person".<br>Kinds of limit: `QualifiedPersonResponsibility` and `RailroadDesignation` (the track owner designates). The D1 §4.2 inspection-result row can drop [U]. For the speed-restriction row, the designation and remedial-action authority are now FACT. That a speed limit is one such remedial action rests on the part's defect-specific remedial-action provisions, which D7 did not re-read (HYPOTHESIS for that link; I1 hand-off) |
| LRSF art. 40 (federal rail licence and medical examinations for personnel who operate or assist in operating rail equipment) | `InForce` | — | MOR C089 (VERIFIED); LRSF texto vigente read round 1; MF-13 |
| 15 U.S.C. §7001(h) (E-SIGN: electronic agents, where the action is attributable to the person bound) | `InForce` | — | MOR C092 (VERIFIED); governance option only (C093, PARTIALLY_SUPPORTED); MF-13 |
| 49 CFR Part 271 (risk reduction programs) | `InForce` | — | MOR C107 (VERIFIED: coverage of an advisory tool depends on what it does and how it is used); C108; MF-13 |
| Freight-car serviceability (r4): 49 CFR §§215.9, 215.11, 215.13; Transport Canada *Railway Freight Car Inspection & Safety Rules* Part I §§4.1–4.9; NOM-006-ARTF-2023 §§2.9.6–2.9.7.4 | `InForce` at the read cuts (CFR 2025 annual edition; TC page modified 2025-10-06; NOM-006 effectivity per the Secretaría de Economía catalogue, not re-read) | — | Texts read 2026-11-28 (§26.9 row); D8 `rule.car_serviceability`; I5 CO4-I5-5(a) |
| Brake tests (r5, CO5-I3-3): 49 CFR §§232.205, 232.207, 232.209, 232.211 and 232.213; Transport Canada *Railway Freight and Passenger Train Brake Inspection and Safety Rules* Part II §§12.9 and 13.1–13.2; NOM-005-ARTF-2023 §§2.5–2.10 | `InForce` at the read cuts (LII current text; TC page modified 2025-10-06; NOM-005 on SIDOF, effectivity not re-read) | — | §§232.207 and 232.213(a), TC §§12.9 and 13.1–13.2 and NOM-005 §§2.6, 2.9 and 2.10 read by D7 2026-11-28; the other sections per D5 §16's reads of 2026-11-27 and 2026-11-28, not re-read by D7. §26.9 brake-test row |
| Transport Canada *Rules Respecting Track Safety*, Part II Subpart F (§§2.3, 5.2–5.6, 5.8 and 9.1–9.3; r5, CO5-I3-3) | `InForce`: the 2022 version, effective 2023-05-31 per App. J (the page states no effective date; modified 2025-10-06) | — | SRC-CA-019; re-read by D7 2026-11-28, matching D6 §18.5; §26.9 track-inspection row; BD-0284 |
| Ley Federal de Derechos art. 232-B (rail concession duty; r5, review D item 8) | `InForce`: added DOF 1996-12-30 and unchanged in the consolidation "Última reforma publicada DOF 07-11-2025"; any later reform is OPEN-REG-6 | — | SIDOF note 4907228 (enactment) and the Cámara de Diputados texto vigente PDF, read 2026-11-28; §26.6 |
| Canada customs, rail imports (r5; fresh-eyes §6 fix 2): Customs Act ss.12(1), 31 and 32(1)–(2); Reporting of Imported Goods Regulations (SOR/86-873) ss.3 and 21 | `InForce` (Act current to 2026-11-12, last amended 2026-07-01; Regulations current to 2026-11-12, last amended 2026-06-22) | — | Justice Laws per-section pages, read 2026-11-28. Issuing authority `CustomsAuthority::Cbsa`: **FACT** (s.2(1), read 2026-11-28): "Agency means the Canada Border Services Agency" (CO5-I5-3). **FACT**: s.12(1): "all goods that are imported shall, except in such circumstances" as prescribed, be reported at the nearest designated customs office that is open (the rest of the subsection paraphrased); RIGR s.3: imported goods "shall be reported under section 12 of the Act without delay after arrival in Canada"; RIGR s.21: "The carrier shall give the Agency the information at least two hours before the rail conveyance arrives in Canada."; s.31: no goods shall be removed from a customs office, sufferance warehouse, bonded warehouse or duty free shop "unless the goods have been released by an officer or by any prescribed means" (subject to s.19); s.32(1): "no goods shall be released until" they are accounted for in the prescribed manner and "all duties thereon have been paid"; s.32(2): "goods may be released prior to the accounting required under subsection (1)" in prescribed circumstances. §26.9 customs predicates |
| US customs and export filing, rail (r5; fresh-eyes §6 fix 2): 19 CFR 123.91 (inbound rail cargo information); 15 CFR 30.4(b)(2)(iv) (EEI for rail exports) | `InForce` at the LII read cut | — | LII, read 2026-11-28 (official eCFR redirected to a block page and was not worked around). **FACT**: 19 CFR 123.91: rail cargo information "no later than 2 hours prior to the cargo reaching the first port of arrival in the United States"; 15 CFR 30.4(b)(2)(iv): rail EEI "no later than two (2) hours prior to the time the train arrives at the U.S. border to go foreign". The CBP release and hold rules for rail entries are not read: HYPOTHESIS until a primary read. Issuing authorities (CO5-I5-3): `UsCbp` for 19 CFR 123.91 and `UsCensus` for 15 CFR Part 30, per the CFR chapter assignments, not re-read this round (HYPOTHESIS for the names only). §26.9 customs predicates |
| Canada, railway personnel qualification (r5, CO5-I5-3; R5 review E item 1): SOR/87-150 *Railway Employee Qualification Standards Regulations*; SOR/2026-141 *Railway Personnel Training and Qualifications Regulations*; SOR/2026-142 *Order Repealing the Railway Employee Qualification Standards Regulations* | SOR/87-150 `InForce` (current to 2026-11-12), with a successor version `Repealed { date: 2028-07-01, by: SOR/2026-142 }`; SOR/2026-141 `NotYetEffective { effective: 2028-07-01 }`; SOR/2026-142 `NotYetEffective { effective: 2028-07-01 }` | Both registered 2026-06-22 and published in Canada Gazette Part II, Vol. 160, No. 13, 2026-07-01: `Decided` | Canada Gazette pages read by I5 and again by D7, 2026-11-28 (D8 §29.3). **FACT** (SOR/2026-141): s.24: "These Regulations come into force on the second anniversary of the day on which they are published in the Canada Gazette, Part II" (2028-07-01); s.2(1) declares these positions "critical to safe railway operations": locomotive engineer, conductor, transfer hostler, yard person, remote control locomotive operator and rail traffic controller; s.2(2): "A railway company must ensure that a person who carries out the duties of a position listed in subsection (1)" "holds a certificate issued under these Regulations authorizing the person to carry out the duties of the position"; s.5(1): "A railway company may renew a certificate for a position listed in subsection 2(1) if", among other conditions, (c) "the certificate is still valid or has been expired for no longer than 12 months" (s.2(2) and s.5(1) re-read by D7 2026-11-28, CO5-I3-3); s.3(4): a certificate issued under SOR/87-150 "is deemed to have been issued under these Regulations and remains valid until the third anniversary of the day on which it is issued"; s.6: a holder who has not, "for at least 12 months, carried out the duties of a position" listed in s.2(1) "cannot resume those duties unless the railway company renews their certificate in accordance with section 5". **FACT** (SOR/2026-142): s.1: "The Railway Employee Qualification Standards Regulations are repealed."; s.2 puts it in force on the day SOR/2026-141 comes into force. **FACT** (SOR/87-150, Justice Laws, current to 2026-11-12, re-read by D7 2026-11-28): s.2: "occupational category means the occupational category of locomotive engineer, transfer hostler, conductor or yard foreman"; s.5(1): "No railway company shall permit any employee to work as a locomotive engineer, transfer hostler, conductor, or yard foreman" unless the employee is qualified (D5 §20.3 reads the qualification as s.14's). **DESIGN:** clause rows for SOR/87-150 ss.2 and 5(1), SOR/2026-141 ss.2(1), 2(2), 3(4), 5, 6 and 24 and SOR/2026-142 s.1, resolved by the call date; §20's call-time witness (D5 §20.3 `check::call`) consumes them. No cross-border recognition row is registered, because no recognition instrument has been read, so D5 §20.3's conservative default (no recognition) stands; a read instrument would enter as its own row (I3 hand-off). Known answers: a certificate issued 2026-03-01 under SOR/87-150 is valid under SOR/2026-141 until 2029-03-01; a call on 2028-06-30 resolves SOR/87-150 and one on 2028-07-01 resolves SOR/2026-141; a holder whose last duties in a listed position ended 2027-07-15 is refused on 2028-08-01 without an s.5 renewal; a publication-day (2026-07-01) switch, or a blanket invalidation of carried certificates, fails |
| Mexican rail fiscal and customs evidence (r4): RMF 2026 rules 2.7.7.1.1, 2.7.7.1.2 and 2.7.7.1.5 (DOF 2025-12-28); RGCE 2026 rule 1.9.11 (DOF 2025-12-27) | `InForce` for 2026 at the published cut; later modifications to be checked by the quarterly audit | — | SAT PDFs read 2026-11-28 (§26.8); BD-0192 consumes through §38.3 |
| Canadian Rail Operating Rules | `InForce`, version of Nov 17, 2026 [V-S]; `PublishedNoRedistribute` until its terms are checked | — | R5:311; E096 |
| GCOR 9th edition (effective 2025-09-23 [V-S]); NORAC | `ModelOnly` | — | R5:312–313; E096 |

### 26.4 Access: reciprocal switching, trackage rights and interswitching

- **US, statutory switching.** The §11102(c) predicate keeps two branches (C-B5-04). **FACT** (text read round 1, LII): §11102(c)(1) lets the Board require reciprocal switching agreements "where it finds such agreements to be practicable and in the public interest, or where such agreements are necessary to provide competitive rail service". The carriers set conditions and compensation, and the Board may establish them if the carriers cannot agree within a reasonable period.
  - **Practicable and in the public interest** is one statutory branch. **FACT** (EV-015): FR 2026-00241 (EP 788) *reports* that *Grand Trunk Corp. v. STB*, 143 F.4th 741 (7th Cir. 2025), interpreted the standard to require a finding of inadequate service by the incumbent carrier; the NPRM itself does not adopt that requirement, and says that after repeal the Board would decide cases under §§10705(b) and 11102(c). **DESIGN:** carry the inadequate-service finding required by that operative interpretation, with its date and authority.
  - **Necessary to provide competitive rail service** is the alternative branch, which B5 dropped. **DESIGN:** it requires its own finding in the proceeding, and the Board's separate power over conditions and compensation is tracked. OPEN-REG-9 now covers only adjudicatory applicability and fixtures; no paraphrase of how the Board applies it is cited as FACT.
- **US, rules.** Part 1145 is vacated and enters planning only as a regime path for a possible successor rule on remand. Its §1145.2 definitions survive only as KPI definitions (EV-016; §23.9). Part 1144 is operative; "EP 788 repeal finalized" is a regime-path branch.
- **Canada (FACT / DESIGN).** Regulated interswitching applies where the origin or destination is "within a radius of 30 km of an interchange" (s.127(2)). **FACT** (read round 1): s.127(4) lets the Agency, on application, deem a point of origin or destination "in any particular case" to be within 30 km if it is "reasonably close to the interchange". The per-car rate is set "no later than December 1 of every year" and "shall not be less than the variable costs of moving the traffic" (s.127.1(1), (3)). For long-haul interswitching, "for the first 30 km, the rate is to be the interswitching rate" (s.135(1)(a)) (all EV-020). Long-haul eligibility and exclusions are in s.129 (for example a point "within a radius of 30 km of an interchange in Canada that is in the reasonable direction of the shipper's traffic and its destination", s.129(3)(a); the Quebec–Windsor and Vancouver–Kamloops corridors; and listed commodity classes), and the distance limit (the greater of 1,200 km and 50% of the rail kilometres in Canada) is in s.134(2). For the remainder of the distance the Agency sets the rate "by having regard to the revenue per tonne kilometre for the movement by the local carrier of comparable traffic" carrying no long-haul rate (s.135(1)(b)), never below that revenue's average (s.135(2)) (ss.129 and 135 re-read 2026-11-28 on Justice Laws, current to 2026-11-12, r6).
  - **DESIGN.** Evaluate the continuous movement, the actual interchange, the geometric radius and any case-specific s.127(4) deeming order. Keep radius eligibility separate from the authorized rate-table distance, zone and shipment inputs. Long-haul interswitching applies the s.129 eligibility and exclusions and the s.134(2) distance limit first. Tariff admits a payable amount only with the applicable dated order and its full scoped rate, including the s.135(1)(b) remainder; a verified first-30-km component is shown on its own basis with a typed gap for the full rate, and it never establishes eligibility (PO-REG-5; r6, review D item 6). Historical and redetermined amounts stay distinct until the order resolves their effectivity; whether a redetermination can change 2026 rates retroactively is OPEN-REG-3 (was B5 OPEN-11).
  - **DESIGN · Prairie branch (r4, review D item 7).** Resolve the extended zone only under a dated Prairie extended-interswitching instrument (§26.3). Bind the continuous movement's relevant endpoint, the actual interchange, each object's covered provincial location ("in whole or in part" in MB, SK or AB), the greater-than-30-to-160-km radial band, the service date and the separately operative per-car rate for the zone. Preserve ordinary and long-haul determinations on their own predicates. When extended access is established but its charge is unresolved, return the access evidence and a typed rate gap. Why: with only ordinary and long-haul interswitching, a retrospective tariff card at the same geography infers the wrong competitive access before or after the 2025-03-20 sunset.
  - **DESIGN · Proposed restart.** In a hypothetical C-39 branch, model the access and rate-setting provisions as separately commenced (cl. 214(1) and (2)), using the evidence cut's bill version. An operative scenario tariff additionally needs a dated determination. Evaluate the sunset as the fourth anniversary of the access provisions' commencement (cl. 214(3)), not of royal assent. Enactment, each commencement and a payable amount require their own witness.
  - **FACT (Railway Interswitching Regulations, SOR/88-41, ss. 2–6; Justice Laws full text, current to 2026-11-12, last amended 2019-06-25, read 2026-11-28; R3 carry-over CO3-5).**
    - **s. 2, sidings.** A "siding" includes a private siding connecting with a terminal carrier's line, a team track, a track for loading or unloading directly from or into an abutting shipper's facility, a public-stockyard track, and a point of origin or destination as defined in CTA s.87. It excludes (f) a track the terminal carrier uses to transfer traffic between cars, or between a car and its own warehouse, and (g) a track serving "a reload or distribution compound, a container terminal or any other facility operated by a terminal carrier or its agent or for the terminal carrier's own purposes". A "terminal carrier" interswitches traffic at an interchange to or from a siding. A "car block" is 60 or more cars interswitched as a block for a single shipper at a siding.
    - **s. 3, application.** The Regulations do not apply in two cases: (1)(a) to a further transfer, at a shipper's or railway's request, of traffic already interswitched to a siding for unloading; and (1)(b) to a company that derived at least 90% of its gross freight revenues from interswitching in the preceding three years. Subsections (2)–(4) set the Agency's notice, the one-year application period and the 60-day redetermination.
    - **s. 4, service.** A terminal carrier "shall at all times furnish to interswitched traffic a level of service equal to the level of service accorded the terminal carrier's line haul traffic".
    - **s. 5, empty supply.** The railway company for which a car is interswitched "shall deliver an empty car to the terminal carrier at the interchange for delivery to a siding for loading".
    - **s. 6, no charge.** "No charge shall be made by a terminal carrier for the delivery of an empty car from an interchange to a siding for loading or for the return of an empty car to an interchange after unloading."
  - **DESIGN · From eligibility to service and settlement (CO3-5; R3 review A item 7).** A rate-only fixture can pass while one empty leg is billed, or while its inventory, work and cost disappear. Each role therefore carries its own check:
    - **Rule Book (§26) supplies the applicability receipt** for the movement, with its effective version. The receipt carries the s.2 siding class or exclusion, the s.3 exclusions, the radial and zone results above, and any s.127(4) order. A terminal carrier's own reload facility (s.2(g)) at the same geometry cannot inherit the regulated rate from proximity.
    - **Tariff (§22.8–22.9) selects the charge per movement.** The regulated loaded movement takes its zone rate. A qualifying empty delivery for loading, or an empty return after unloading, takes a zero terminal-carrier interswitching charge. That zero is a `ChargeLine` whose `rule` cites s.6, not a missing line.
    - **The settlement verifier (`frr-interchange::settle`, §22.9) checks the reason.** A zero-amount interswitching line without an s.6 reason fails, and so does a nonzero charge on an s.6 leg.
    - **Paymaster's pure truth-cash projection (§23.4, not FA certification) keeps the empty leg's cost-bearing activity**: car movement, crew and track use, and modeled cost for C3 (§22.4). Car hire and any other independently applicable obligation stay separately scoped (r6, CO6-I1-7 (a), matching D2 §6.4).
    - **Hump (§17) keeps the inventory and the work** of both legs. This is an I3 hand-off (CO3-5).
    - **s.4 comparability.** Service comparability is a reported service-level comparison of interswitched against the terminal carrier's line-haul traffic. It is not a pricing input.
    - **Fixtures.** At fixed geometry, vary the eligible customer siding against the terminal carrier's excluded reload facility. At the eligible siding, replay the regulated loaded movement and the qualifying empty delivery. Plant a second loaded-rate invoice on the empty event, and a mutation that drops its resource use; both must fail. The US and Mexican access arms remain controls against applying the Canadian rule outside its scope. BD-0206 runs this continuation natively at M2 (`PO-EPI-3`, D2 §6.4 r6); at M1, BD-0070 checks only Gauge's scope and provenance on fixed receipts.
- **Mexico (FACT / DESIGN).** The network is public property operated through concessions and assignments, which are Rights objects in Roadbed (E070). **FACT** (LRSF texto vigente, read round 1): art. 35 requires concessionaires and assignees to provide each other interconnection, haulage and terminal services for an agreed fee, with the Agency setting terms if they do not agree within 60 days. Art. 36 makes trackage rights mandatory when (i) stipulated in the concession or assignment title, (ii) agreed by the parties, or (iii) established by the Agency after "the authority empowered in matters of economic competition" determines an absence of effective competition "en un trayecto o ruta determinado". Every such right must state the track, products, length and origin and destination points.
  - **Length limit (FACT, LRSF art. 36 third paragraph, as reformed DOF 2025-07-16; re-read 2026-11-28, r6).** The total length of rights granted under the article "no excederán la longitud de las vías otorgadas en concesión o asignación, incluyendo en dicha longitud los kilómetros de los derechos de paso establecidos en la concesión o asignación inicial". **FACT** (CNA Investigating Authority, IEBC-003-2023 preliminary opinion, §6.1.4.3 and Cuadro 139, pp. 326–327 of 599, read 2026-11-28): the ceiling is the concessioned track plus the original-title rights, and agreed rights are deducted from it. For Ferromex, 8,162.3 + 2,284.5 = 10,446.8 km permitted, less 647.9 km agreed, leaves 9,798.9 km. The opinion calls this the current "aplicación restrictiva", and it is preliminary; the operative title, agreement or order controls an actual right. **DESIGN:** Roadbed computes the ceiling this way. (r6, review D item 1: round 2 read the initial-title rights as consuming the limit, which would reject rights the published calculation passes.)
  - **Terms after a finding.** Art. 36 Bis has the Agency hear the parties and fix conditions and fees within 30 calendar days (*días naturales*) after that competition resolution. Art. 35's 60-day negotiation window is also in calendar days.
  - **Which competition body.** The law names none. **FACT** (DOF 2025-10-27, Acuerdo CNA-003-2025, read round 2): under the July 2025 Decreto Ley the Comisión Nacional Antimonopolio (CNA) replaced COFECE in all of its rights, obligations and powers over pending procedures from the day after the CNA Pleno was integrated, which happened on 2025-10-16. Investigation deadlines suspended since 2025-07-17 resumed on 2025-10-17.
  - **The rail docket (FACT, DOF extract read round 2; DOF issue, CNA index and CNA notices read round 3, review D item 7).**
    - **Preliminary opinion.** In IEBC-003-2023 the CNA Investigating Authority issued a preliminary opinion on 2026-02-03 on the public rail freight service (SPTFC). It cites LRSF arts. 36 and 36 Ter and LFCE art. 94 fr. III. It is a preliminary opinion, not a final resolution.
    - **Publication.** The extract appears in DOF No. 029/2026 of Thursday 2026-02-05. The CNA investigation index lists the public version of the dictamen preliminar as issued 03/02/2026 and published 05/02/2026.
    - **Finding.** The extract states a preliminary finding that effective competition is absent in 1,768 of the 1,772 relevant markets it defined. D7 counted these from the DOF issue text; round 2 had them from a fetch summary only.
    - **Later steps.** Three CNA list notices in IEBC-003-2023, published 2026-11-18, record later procedural orders dated 2026-11-11, 11-17 and 11-18. The order of 2026-11-11 admits the offered evidence ("se admiten las pruebas"). They are docket updates, not a disposition.
    - **What the verified artifacts support.** A preliminary branch only. Any dispositive finding, and any implementing right or tariff, needs its own admissible instrument before it can be rendered as operative. No final dispositive order was located (searched in round 3 through the CNA index).
  - **DESIGN.** Keep the historical COFECE docket and the CNA succession as dated records. Keep five records distinct, because they lead to different products:
    - the applicable interconnection arrangement (art. 35);
    - a right in a title, or one established by agreement;
    - the CNA preliminary opinion;
    - a qualifying final finding of no effective competition on a route;
    - the scoped ATTRAPI right that the finding enables (art. 36(iii), 36 Bis), and the separate art. 47 tariff-regulation instrument.

    A preliminary case enters a hypothetical branch only: IEBC-003-2023 is a `PreliminaryAction` docket record (DR:274; E071; DR:54), and the branch can simulate its preliminary proposals. A loadable Roadbed right carries the operative title, agreement or order, grantee and host, track, products, endpoints, length, effectivity and scope restrictions (D3 §12.5 `Restriction::EndpointRelation { basis, origin, destination }` and `LocalServiceOnly { industries }`); its permission witness carries the checked instrument's track, products, length and endpoint relation (D3 §12.7 "Endpoint binding"; r6, CO6-I2-4 (a)). Before a new right is admitted, Roadbed resolves the dated title and its amendments, the original-title kilometres that enter the ceiling, and the existing and proposed agreed or imposed rights counted against it, each kept as a separate operand so the check can detect an omitted initial right. An unresolved length or instrument leaves the dependent admission unresolved.
  - **Fixtures.** The actual IEBC-003-2023 preliminary record; a synthetic final finding still awaiting the operative access instrument; an order that admits one commodity on one named relation, which leaves a second commodity or relation unresolved or outside scope (the relation is an `EndpointRelation`, and D3's destination-only substitution on the same span is its endpoint control); Cuadro 139's Ferromex arithmetic reproduced at its published precision (a parity test); and a synthetic title with 100 km of assigned track, 20 km of original-title rights and 10 km of existing agreed rights, where a further 110 km meets the length test and 111 km exceeds it, each still subject to the other access predicates (arithmetic checked).

```rust
pub enum SwitchingPredicate {                         // US §11102(c); evaluated only by the access engine
    PublicInterest { inadequate_service: FindingRef },  // post-Grand Trunk reading (EV-015)
    CompetitiveService { necessity: ScopedDetermination<FindingRef> },   // its own finding, bound to the proceeding;
                                                        // unresolved until a finding is supported (OPEN-REG-9)
}
pub enum AccessRemedy { Switching(SwitchingPredicate),
                        Interswitching { radial: MeasuredDistance,   // radius to the interchange (s.127(2)–(3)); straight-line
                                                                     // measurement is HYPOTHESIS (below; D2 §6.4)
                                         track: MeasuredDistance,    // along the terminal carrier's track (RIR s.7 zones)
                                         siding: SidingExtent /* WhollyWithin | PartlyWithin, where the zone rule uses it */,
                                         zone: ZoneResult /* Zone(RirZone) | Unresolved { straddles } */,
                                         deemed: Option<OrderRef> /* s.127(4), case-specific */, rate: RateRef },
                                         // was `km: u32`: one slot cannot hold both distances (I2 hand-off, round 2)
                        LongHaulInterswitching { eligibility: PredicateReceiptRef /* s.129, s.134(2) */, order: Option<OrderRef>,
                                                 first_30km: Option<RateRef>,
                                                 full_rate: Option<RateRef> /* r6: the order's rate for the whole movement */ },
                        TrackageRights { basis: TrackageBasis } }
pub enum TrackageBasis { InTitle(InstrumentRef), Agreed(AgreementRef),                       // MX (E071; LRSF art. 36)
    ImposedAfterCompetitionDetermination { finding: DeterminationRef, order: OrderRef } }   // art. 36(iii), 36 Bis
// The Mexico access resolver joins the selected basis to a dated scope and returns a §12 Rights reference.
pub struct MeasuredDistance { pub metres: u32, pub from: EndpointRef, pub to: EndpointRef,   // endpoints are §12 objects
                              pub uncertainty_m: u32, pub evidence: EvidenceRef }           // positional-uncertainty evidence
pub enum RirZone { Z1, Z2, Z3, Z4A, Z4B }
// r5 (CO4-I6-3, type lint): the siding and zone results named above; variants are the round-4 comments.
pub enum SidingExtent { WhollyWithin, PartlyWithin }
pub enum ZoneResult { Zone(RirZone), Unresolved { straddles: Vec<RirZone> } }
```

**DESIGN · Radial and track distances (I2 hand-off from D3 §12, round 2).** Regulated interswitching uses two different distances, and round 1's single `km` slot could hold only one of them.
- **Facts, per D3 §12's round-2 read of the Railway Interswitching Regulations (SOR/88-41) s.7; re-read by D7 in round 3 (Justice Laws full text, current to 2026-11-12), and the four zone bullets below match it.**
  - Zone distances are measured along the track of the terminal carrier, except the radius tests of s.7(2)(d)(i) and (2)(e).
  - Zones 1–3 cover sidings "wholly or partly" within 6.4, 10 and 20 km of the interchange.
  - Zone 4A covers sidings "wholly or partly within a radius of 30 km of an interchange", "wholly or partly within 40 km or less of an interchange" by track, and "wholly outside interswitching distance zones 1, 2 and 3" (s.7(2)(d); re-read 2026-11-28 on Justice Laws, current to 2026-11-12, r5).
  - Zone 4B covers sidings "wholly or partly within a radius of 30 km" and "wholly outside interswitching distance zones 1, 2, 3 and 4A" (s.7(2)(e), same read).
  - Ordinary statutory eligibility under s.127(2)–(3) uses the 30 km radius; the RIR track-distance tests determine the ordinary rate zone separately. That the Agency measures the radius as a straight line stays **HYPOTHESIS** (r4: the reviewer reports reading the CTA interswitching guidance, but otc-cta.gc.ca failed again here with ECONNRESET and a TLS error, so the FACT is not adopted until an independent read). D2 §6.4 carries the same label and the same 28 km radial / 43 km track zone 4B control, consuming PO-REG-5 (r5, CO5-I1-4(c)); the two drafts change the label together. Every CTA fetch by I1 and I2 failed again on 2026-11-28, so D3 §12.7 keeps the label too (CO5-I2-5 (a)). (s.149's straight-line test in §26.6 is a different provision and is FACT from its own text.)
- **DESIGN.** §12 Roadbed sends both distances typed, each with its endpoints and its uncertainty.
  - **Eligibility.** Radial eligibility is evaluated before any zone or rate.
  - **Zone.** The zone uses the track distance and the siding extent.
  - **Straddles.** An endpoint interval that straddles a boundary returns the unresolved predicate and the measurement that would close it.
  - **Deeming orders.** A s.127(4) deeming order is case-specific evidence for its own shipper and point.
- **Fixtures.** They are in PO-REG-5 and mirror D3's PO-NET-17:
  - **Zone 4B.** A point 28 km radially from an eligible interchange, whose siding lies wholly 43 km away by terminal-carrier track, reaches zone 4B when the other predicates hold. Swapping the two distances must change or refuse the result.
  - **Zone 4A (r5, CO5-I2-5 (a); D3 §12.7).** The adjacent siding extending from 39 to 43 track-km, wholly outside zones 1–3 and inside the 30 km radius, is partly within 40 km and reaches zone 4A when the other predicates hold. A centroid-only (41 km) or far-end-only (43 km) implementation returns 4B and fails the pair.
  - **Straddle.** A radial interval that straddles 30 km.
  - **Wrong party.** A deeming order issued for a different shipper.
- **M0 rule-receipt stubs (DESIGN; r5, CO5-I2-5 (c); R4 fresh-eyes #6 scope note).** D3's PO-NET-17 runs at M0 in BD-0041 (WP-08), but `frr-regime`'s evaluation path is WP-17 at M1. Rule Book therefore supplies a frozen M0 stub set: hand-authored `ScopedRuleReceipt` values in §26.3's canonical encoding, each addressed by its `ScopedRuleReceiptRef`, under one manifest digest. The set covers:
  - the s.111 interchange witness, with and without evidence of car holding;
  - s.127(2)–(3) radial eligibility at 28 km, and a 30 km straddle returning `Unresolved`;
  - an s.127(4) deeming order for the right shipper and for a different one;
  - the RIR s.7 zone inputs for the 4A pair and the 4B control;
  - a US trackage-rights instrument that expires before one leg;
  - the LRSF *derecho de paso* and *derecho de arrastre* instruments for D3's swap.

  Each stub's `rule` names a fixture `LawVersionId` minted for the stub set, never a register row. So no current-use citation, card or pricing receipt can resolve to one, and G-REG-1 never passes for it. The stub outcome is fixed by hand and makes no legal claim. At M1, WP-17's `resolve` recomputes every stub from seeded rows on the same synthetic geography, and BD-0041's fixtures rerun on the result in BD-0310 (WP-30, because WP-08 is not an ancestor of WP-17; r6, CO5-I6-1 (b)). A stub whose recomputed verdict differs fails that rerun, and the M0 result it supported is reported as superseded rather than silently kept.

### 26.5 Rate-regulation predicates: the 180% screen in its own proceeding

```rust
pub struct MarketDominanceScreen { pub proceeding: ProceedingRef, pub movement: MovementRef,
                                   pub rvc: Ratio /* URCS Phase III, §22 R level */, pub law: LawVersionId /* §10707(d)(1)(A) */ }
pub enum ScreenResult { NoMarketDominance /* carrier proved R/VC below 180% */, ThresholdMet /* ≥ 180%: further findings required */,
                        Unresolved { missing: Vec<PremiseRef> } /* missing proof or a disputed movement basis */, NotApplicable }
/// A determination bound to its proceeding and predicate. No From/Into, no public accessor:
/// only the engine registered for `proceeding.kind` can read it (PO-REG-3).
pub struct ScopedDetermination<T> { value: T, proceeding: ProceedingRef, predicate: PredicateRef }
```

- **What the screen says (FACT, EV-003; C-B5-04; wording re-read round 1, LII).** §10707(d)(1)(A) supplies a no-market-dominance result where the carrier proves a revenue-variable cost percentage "less than 180 percent" in the scoped rate proceeding. At exactly 180% or higher the engine returns `ThresholdMet` with further findings required, and nothing more. Missing proof or a disputed movement basis stays `Unresolved`. What follows in a rate case (qualitative market-dominance analysis, then a rate methodology) is OPEN-REG-1 (was B5 OPEN-3).
- **What it does not say.** It says nothing about switching, about contract renewals, or about any other shipper's lane, and it does not measure "captive share" (K-FR now bounds exposure from dated rights and feasible service chains, §23.9). GB-ECON-1's corrected legal sentence (§22.5) cites only the rate-case result.
- **Rate methodologies** (stand-alone cost, simplified procedures, final-offer rate review) are screening-only OPEN items (OPEN-REG-1). Revenue adequacy (annual ROI against cost of capital) is HYPOTHESIS on method (B5 §9.9 marks it DK/U).
- **Common carriage (FACT / DESIGN, EV-019; text read round 1).** §11101(a) requires a carrier to provide transportation or service "on reasonable request"; declining a reasonable request is not an action (G-DEC-9). Notice is a separate predicate: under §11101(c) a carrier may not increase common-carrier rates or change common-carrier service terms until 20 days after written or electronic notice to any person who, within the previous 12 months, requested such rates or terms or made arrangements for a shipment. A decrease with unchanged terms is outside that subsection. §11101(d) adds a publication duty for agricultural products (grain and fertilizer). The engine evaluates reasonable-request duty and notice separately, and Tariff applies the recipient and effective-date tests (§22.8).
- **Contracts (FACT / DESIGN, EV-017; text read round 1).** Under §10709(c)(1) a contract "and transportation under such contract, shall not be subject to this part". Under §10709(f) a carrier with a contract "remains subject to the common carrier obligation set forth in section 11101" for transportation not provided under that contract. `Contract` is a distinct type. The engine resolves a qualifying §10709 instrument for its covered movement and preserves common-carrier duties outside it, together with applicable safety, notice and billing predicates under their own instruments. Every engine returns a scoped `Applicability` per action and movement (§26.3) in place of the former single `is_regulated` predicate.
- **Shipper information (EV-018).** §11904 covers the "nature, kind, quantity, destination, consignee, or routing of property tendered"; it drives the use-restriction labels of B5 §9.10.
- **Fuel surcharges (FACT, EV-022; 72 FR 45384; STB EP 661 (Sub-No. 2), 84 FR 46602, 2019-09-04, read 2026-11-28 from the govinfo official edition).** Percentage-of-base-rate surcharges and double-dipping are prohibited where EP 661 applies; the ruling "is applicable only to regulated traffic", and traffic exempted under §10502 is unregulated. The Sub-No. 2 notice recounts the third condition of the original decision: "any fuel surcharge program applied to regulated traffic must be based on attributes of a movement (such as mileage) that directly affect the amount of fuel consumed." The Highway Diesel Fuel (HDF) Index is the safe harbor for measuring changes in fuel cost; it cannot establish the movement basis on its own. That notice discontinued the safe-harbor docket ("This docket is discontinued"; decided 2019-08-28, effective on service) without changing those conditions. Contract traffic is outside Part A under §10709(c)(1); the original decision's wording about contract traffic stays OPEN-REG-5. **DESIGN (r5, review D item 7).** The scoped receipt pins the evidenced movement basis separately from the index and escalator, and G-ECON-5 (was B5 G-MONEY-5) enforces all three predicates (no base-rate percentage, no duplicate fuel component, an evidenced fuel-related movement basis) on that receipt. (r4 enforced only the first two, so a flat per-car amount with a fuel-excluded escalator passed with no link to fuel consumed.)
- **URCS** reproduction belongs to Tariff (PO-ECON-4, was B5 PO-MONEY-4). Rule Book supplies the regime row it runs under.

### 26.6 Canada and Mexico economic modules

- **MRE (EV-021).** Crop year "August 1 … to July 31". s.151(1): MRE = [A/B + ((C − D) × $0.022)] × E × F. **FACT** (s.151, re-read 2026-11-28 on Justice Laws, current to 2026-11-12; r6b, R6 fresh-eyes #3): A, B and D are base-year constants fixed by statute for CN (s.151(2): $348,000,000; 12,437,000 t; 1,045 mi) and CP (s.151(3): $362,900,000; 13,894,000 t; 897 mi). C, E and F, the volume-related composite price index (s.151(4)), are Agency determinations, pinned from the CTA determinations registered as SRC-CA-015 and admitted by BD-0203. s.150(2): a carrier over its entitlement "shall pay out the excess amount, and any penalty that may be specified in the regulations".
  - **FACT (SOR/2001-207, read round 1; resolves R3 §3.8's "penalty size unverified").** s.2 sets the penalty at 5% of the excess amount if the excess is 1% or less of the entitlement, and 15% of the excess amount if it is more than 1%. The rate applies to the *whole* excess, so the payout jumps at the tier boundary. Under s.3 the Agency must make a decision or order requiring payment of the excess and the penalty, sent no later than 10 days after it determines the revenues. Under s.4 payment goes to the Western Grains Research Foundation no later than 30 days after the company receives that decision or order (s.4(3)), and at the time of payout the company "must notify the Agency, in writing, of the amount paid out and the date on which it was paid out" (s.4(2); ss.3–4 re-read 2026-11-28 on Justice Laws, current to 2026-11-12, r6). s.150(6) has the Agency determine revenues on or before December 31 of the following crop year.
  - **FACT (CTA ss.147, 149 and 150(3)–(6), read round 2, laws-lois.justice.gc.ca).**
    - **s.147** defines the crop year, grain, the movement of grain and the prescribed railway company: CN, CP, and others designated by regulation.
    - **s.150(3)** excludes from revenue: (a) incentives, rebates and similar reductions; (b) amounts the Agency determines are performance penalties, or demurrage or storage of loaded grain cars; (c) running-rights payments; (d) amounts at interswitching rates; (e) containers on flat cars.
    - **s.150(4)** dispatch payments do not reduce revenue.
    - **s.150(5)** the Agency may reduce revenue by the amortized amount of reasonable contributions to third-party grain facilities.
    - **s.149** requires single-car grain rates from each grain delivery point. The 3% comparison uses published single-car rates from the company's nearest main-line grain delivery point, measured in a straight line from the branch delivery point, for the same grain type under substantially similar conditions and for a substantially similar haul distance (re-read 2026-11-28, Justice Laws, Act current to 2026-11-12: s.149(2) bars a branch-line single-car rate "more than three per cent higher than any single car rate in its tariffs for the movement of the same type of grain under substantially similar conditions for a substantially similar distance from the grain delivery point on one of its main lines that is nearest, as measured in a straight line"). (r5, review D item 9: r4's "the comparable rate at the nearest main-line point" left the reference-point and comparability tests to the implementer.)
  - **DESIGN · Movement and charge basis.** Round 1 had the formula and the payout steps but not which movements, distances, tonnes and charges feed them. The same car movement can produce freight revenue, demurrage and an incentive, and routing all three through gross sales can flip a simulated program's payout tier.
    - **Scope.** Resolve statutory carrier, grain, route and export eligibility under s.147. Build the entitlement volume and haul inputs and the crop-year revenue bridge on their declared bases.
    - **Classification.** Classify each charge or adjustment under s.150(3)–(5), preserving Agency-dependent characterizations (s.150(3)(b), (5)) and gaps. An unresolved material classification yields a conditional range, not a point.
    - **Rate predicate (r5, review D item 9).** Rule Book resolves the nearest main-line grain delivery point at the service date by straight-line distance, then checks the applicable published comparator rates by grain, conditions and haul distance. Straight-line proximity selects the reference point; similar haul distance is a separate test of the rate, so a network shortest-path query cannot select the reference. The receipt pins the delivery points, geometry, tariff versions and comparable terms. Missing geometry or unresolved comparability gives a typed gap. Tariff evaluates this receipt, and the publication predicate, independently of MRE (§22.8). A payout model cannot establish that a rate is lawful.
    - **BD-0203 control (arithmetic checked).** At the same branch point, make one grain delivery point nearer in a straight line and a different one nearer by track. The straight-line reference governs. With a single matched synthetic rate of CAD 100, CAD 103 passes the comparison and CAD 103.01 fails. Remove the matched grain rate at the required reference point and require an unresolved result. The crop-year MRE calculation and its tests stay separate.
  - **DESIGN · Engine.** Reproduce the available CTA 2024–25 figures on their published basis (PO-REG-4, was B5 PO-MONEY-5; GB-REG-1). Recompute scenario entitlement from eligible tonnes, haul distance and the dated index. Send the forecast liability, the official determination, the evidenced receipt of the decision or order and the derived due date to Paymaster on their own clocks, under one carrier and crop-year obligation identity (pack part 14, §23.8; `Statutory { MrePayout }`, §23.4.1); Paymaster applies the realized transfer to that obligation. Test at the entitlement, at exactly 1% excess, and just above 1%. **PO-REG-4 consumer control (r6, review D item 4; arithmetic checked):** an order issued December 19 and received December 22 is due January 21, and a January 10 transfer falls in January's cash and meets it. Withholding the receipt evidence yields a due-date gap while the forecast and determination stay; replaying the order yields one obligation and one transfer.
  - **DESIGN · Evidence.** Keep three separate fields: the published values with their precision, the computed payout with its arithmetic basis, and the amount due under the order. An unavailable order leaves the due amount unverified.
  - **DESIGN · Pricing.** Tariff values revenue, entitlement and payout jointly (§22.8); a voluntary board limit is a separate policy with a scoped dual. Whether MRE outcomes cluster across years is OPEN-REG-2 (was B5 OPEN-4), an unqualified hypothesis.
- **DESIGN · Interswitching rates.** The engine reproduces the pinned R-2025-197 interim tables (PO-REG-5, was B5 PO-MONEY-6) as a historical known answer, and tests s.127(4) deeming, a s.129 exclusion, the s.134(2) distance limit, and a change of operative order before rate execution. The operative order is verified for each service date.
- **FACT / DESIGN · Canadian branch lines (CTA ss.141–146.1; was "Discontinuance"; EV-025).** These are the Canadian branch-line actions of §25.8.
  - **FACT (ss.141–144 read round 2; s.145 to s.146.1 re-read 2026-11-28 on Justice Laws, round 3, review D item 5).**
    - **s.141** requires a published three-year plan of lines the company intends to discontinue, and (3) allows a transfer for continued operation.
    - **s.142(2)** bars discontinuance steps until the line has been in the plan for at least 12 months. Exceptions: (2.1) CCAA or BIA insolvency, and (3) where a government has expressed interest in a Schedule I grain-dependent branch line.
    - **s.143** requires an advertisement, with a response date at least 60 days after first publication.
    - **s.144** requires good-faith negotiation. Under (3.1) the Agency may determine net salvage value. (4) sets a six-month window, and under (5) a company with no agreement may continue operating and must amend its plan. (6)–(7) give Agency remedies for bad faith.
    - **s.145, offers to governments.**
      - **The offer.** The offer transfers the company's interest for "not more than its net salvage value". Under (2) it is sent "simultaneously" to each applicable recipient:
        - the federal Minister, where the line crosses a provincial or national boundary, crosses reserve or claims-settlement land, or is in a metropolitan area;
        - the transport minister of each province the line passes through;
        - each urban transit authority whose territory it crosses;
        - each municipal or district government whose territory it crosses.
      - **Acceptance windows, (3).** The federal government has 60 days, or the extended period. A province has 30 days, or, where the Minister received the offer, an additional 30 days after the federal period. Urban transit authorities, and then municipal or district governments, each have a further 30 days.
      - **Extensions, (3.1).** The Minister may extend the federal period by 120 days, and may extend it further up to a total of 365 days.
      - **The extension period, (3.2).** If the Minister extends, the company "has no service obligations" from 150 days after the Minister received the offer until 280 days after the extended period expires. It "shall not remove any of the infrastructure" during that time.
      - **First acceptance, (4).** The first written acceptance extinguishes every other offeree's right to accept.
      - **Price, (5).** If the parties do not agree the net salvage value within 90 days of acceptance, the Agency may determine it.
    - **s.146, discontinuance and completed transfer.**
      - **Discontinuance, (1).** A company that has completed the ss.143–145 process without a transfer agreement may discontinue on notice to the Agency, and then has no obligations under the Act for the line's operation.
      - **The notice, (1.1).** The notice must be accompanied by the s.143 advertisement and the s.145 offers.
      - **Completed transfer, (2).** After a completed sale, lease or other transfer, the conveying company has no operating obligations from the completion date.
    - **ss.146.01–146.02, return.** If a transferred line or operating interest returns to the company, s.146.01(1) requires it, within 60 days, to resume operations or to follow ss.143–145. Under (2) a company that chooses the process is not subject to s.142(2) and has no operating obligations. Under s.146.02 a passenger-service agreement in force before the return vests in the company, which must then resume operations unless the passenger provider indicates otherwise.
    - **s.146.1, compensation.** A company that discontinues a Schedule I grain-dependent branch line, or a portion of one, in a municipality or district makes "three annual payments" of $10,000 per mile in that municipality or district, starting on the date of the s.146(1) notice. Under (2), for a returned line that is neither resumed nor transferred, the payments start on the day after the last day on which its s.145 offer could have been accepted. For example, 20 eligible miles in one municipality give CAD 200,000 at each of three dates, CAD 600,000 undiscounted (illustrative).
  - **DESIGN (amended in round 3, review D item 5).**
    - **Separate paths.** Resolve a continued-operation transfer (under its own applicable provisions), a return and a discontinuance independently.
    - **What to carry.** The s.141 plan; the s.142 waiting rule or its exception; the s.143 advertisement; the s.144 negotiation; the s.145 offer at no more than net salvage value, with its recipients, evidenced receipt, acceptance order and any federal extension; the s.146 notice, with its accompanying documents, and the completion evidence.
    - **Agreement, completion and notice.** Record completion separately from agreement and from the discontinuance notice.
    - **Extension period.** A federal extension starts the distinct s.145(3.2) period, in which the company has no service obligations and may not remove infrastructure.
    - **Return.** A return starts the s.146.01 60-day response, subject to s.146.02 for applicable passenger obligations.
    - **Compensation.** For eligible Schedule I mileage, emit the payable identity, the mileage by municipality or district, and the three-date schedule under `Statutory { BranchDiscontinuanceCompensation }` (§23.4.1), with the first date set by s.146.1(1) or (2) according to the transition.
    - **Open steps.** An outstanding offer, an incomplete transfer or an unresolved passenger premise leaves the dependent next step open.
  - Level-of-service complaints and final-offer arbitration are DK/U in B5 and stay OPEN (OPEN-REG-8).
- **Mexico (FACT / DESIGN).** **FACT** (LRSF art. 46, read round 1; arts. 36 Ter, 46 and 47 re-read 2026-11-28, round 3, review D item 7):
  - **Who and what (art. 46).** Concessionaires, assignees and permit holders (*concesionarias, asignatarias y permisionarias*) set tariffs freely, on terms that allow service of satisfactory quality, efficiency, competitiveness, safety and permanence. Round 2 named only concessionaires. Before they take effect, they register with the Agency (ATTRAPI, art. 2 fr. I) the maximum tariffs for the public rail freight service, auxiliary services and diverse services, and publish them electronically.
  - **Diverse services.** For diverse services they also register the catalog of services and charges and its rules of application, and the Agency may ask at any time how the tariffs were set. Any change to the maximum tariffs of diverse services and charges is registered, with its justification, before it applies. The Agency may issue recommendations on proposed increases and may ask the competition authority for its opinion.
  - **Negotiated-rate exception.** It expressly names tariffs agreed mutually between concessionaires and users (*pactadas mutuamente entre personas concesionarias y usuarias*), which must be available to the Agency at any time on request.
  - **Art. 47.** The Agency establishes tariff-regulation bases, on its own motion or at an affected party's request, after a competition-authority resolution that effective competition is absent. Within 30 calendar days of that resolution, after hearing the parties, it sets the tariff under which the public service is to be provided *to the requesting user*. The bases last while the conditions that gave rise to them persist.
  - **Art. 36 Ter.** A user on a multi-carrier route may negotiate a tariff per segment, or a single through tariff with the origin or destination carrier (§22.9).
  - **DESIGN (amended round 3, review D item 7).**
    - **What is registered.** Register and date the operative maximum freight tariff and the applicable published catalog, rules and charges. Bind the registrant's role (concessionaire, assignee or permit holder), the filing, the publication, the application rules, the covered service and the effective dates, together with parties, scope, currency and authority.
    - **What each instrument renders.** A maximum renders as a maximum. A negotiated exception, or an art. 47 payable tariff, needs party- and movement-scoped evidence. The negotiated exception applies only where its statutory parties apply; it is never generalized to every registrant, for instance to a terminal or auxiliary service of a permit holder. Mutually agreed tariffs keep their availability to the Agency.
    - **Gaps.** Otherwise show the specific missing premise, persist a typed gap when the applicable filing, private agreement or transitional instrument is missing, and preserve the public workpaper.
    - **Product.** This is an M2 public instrument and evidence product (§22.10) even while specific rates, title-specific concession-duty premises and PTU inputs are missing and FA cannot certify MXN. It uses §22.10's material-dependency rule independently of MXN posting, and confidential inputs stay in their admitted lane.
    - **Fixtures.** An auxiliary-service permit holder; a registered maximum with an unresolved actual payable rate; the preliminary competition opinion (IEBC-003-2023, §26.4); and an operative art. 47 instrument limited to its requester.
  - **Concession duty (FACT, Ley Federal de Derechos art. 232-B; added by the decree of DOF 1996-12-30, read on SIDOF note 4907228; unchanged in the Cámara de Diputados consolidation "Última reforma publicada DOF 07-11-2025", read 2026-11-28).** For the use of the public-domain assets under the railway service law and those affected to the public and auxiliary services, the duty is "el monto equivalente al 0.5% del total de ingresos brutos que obtengan por esos conceptos" annually in years 1–15 of the concession, and 1.25% from year 16. Payment is by "pagos definitivos bimestrales" within the first ten calendar days of March, May, July, September and November of the same fiscal year and January of the next. The same assets are never subject to the duties in arts. 232 and 232-A. **FACT** (KCSM Form 10-Q for the quarter to 2012-06-30, Note 5): KCSM paid 0.5% of gross revenues for the first 15 years of its concession and began paying 1.25% on June 24, 2012, a historical case at that title's scope. Register the applicable statute and fiscal version in §26.3; any reform after DOF 07-11-2025 is OPEN-REG-6.
  - **DESIGN (r5, review D item 8).** Resolve the holder, operative title and anniversary, covered revenue lines, currency and payment calendar before emitting the bimonthly obligation to §23 (`Statutory { RegulatoryFee }`, §23.4.1). Where a period crosses the rate boundary, allocate receipts by their evidenced revenue basis on either side and apply each rate once. A BD-0203 synthetic workpaper on MXN 100,000 of covered revenue on each side of the anniversary within one bimonthly period must produce MXN 500 and 1,250 and one MXN 1,750 obligation on the prescribed payment date (arithmetic checked). The same-year flat-rate, duplicate asset duty and unsupported-title mutants fail. Economics and the synthetic cash schedule run independently of GATE-FA-3; AFE keeps statutory payment dates visible in the affordability receipt (§25.7).
  - PTU profit sharing and instrument-specific implementation evidence are OPEN-REG-6 (was B5 OPEN-5). The question of which body acts as the competition authority is closed: it is the CNA (§26.4; round 2). Passenger use of freight concession corridors is a regime path: ATTRAPI's 2026–2030 program calls for more than 3,000 km of passenger lines, and federal policy contemplates passenger operations on freight concession corridors (DR:214).

### 26.7 Mergers, abandonment and the scenario lab

- **UP–NS (E062).** The control application in FD 36873 was not approved or completed as of 2026-11-25, and merits proceedings run into 2027 (E062; DR:26). It is **transient state**: a regime path with branches (approved with conditions, approved, denied or withdrawn; branch names DESIGN) and a sub-branch for CPKC's responsive application on Chicago–Detroit trackage rights (DR:494). Its rows are re-verified after every Board action. When the Board decides, the register records the decision and the path collapses.
- **Abandonment, OFA and railbanking.** §10903 abandonment and §10904 OFA are actions for §25.8, admissible only under their rows. Railbanking and branch-exit fixtures are OPEN-REG-7 (was B5 OPEN-7). Class exemptions certifying no local traffic for two or more years (49 CFR 1152.50) are cited from R5 §9, with search mechanics unverified.
- **FACT / DESIGN · US branch lines (49 U.S.C. §§10903–10904; 16 U.S.C. §1247(d); 49 CFR §§1152.27 and 1152.29).**
  - **FACT (49 CFR 1152.27 and 1152.29, GovInfo CFR 2025 annual edition, title 49 vol. 8, read 2026-11-28; round 2 read them via LII; the statutes themselves not re-read).**
    - **OFA (1152.27), what it is.** An offer of financial assistance is either a subsidy or a purchase offer.
    - **Two clocks.** The formal expression of intent and the later offer run on different clocks:
      - **intent:** 45 days after Federal Register publication for an application, and 10 days after publication for an individual or a class exemption. A class-exemption intent automatically stays the exemption's effective date for 40 days.
      - **offer:** for an application or individual exemption, 120 days after the filing or the 10th day after the grant decision is served, whichever is earlier; for a class exemption, 30 days after Federal Register publication. Tolling and docket orders can change these.
    - **Terms.** On request the Board sets terms, and it will not set a purchase price below fair market value. A qualifying offer postpones the effective date of the authority. The Board checks continued need and the offeror's financial responsibility.
    - **Escrow ((c)(1)(ii), (c)(1)(iv)(D)).** A nongovernmental offeror escrows 10% of the calculated preliminary financial-responsibility amount, not of the offered price. Governments are exempt. The amount is computed as follows:
      - **subsidy:** $4,000 times the miles of track ("a standard annual per-mile maintenance cost");
      - **purchase:** the rail steel scrap price per ton (dated within 30 days of the intent), times 132 short tons (or 117.857 long tons) per track mile, times the line's length, plus $4,000 times the miles of track times two.
    - **What it means for modelling.** An investor who can file the eventual offer on time may already have missed the intent deadline (r2 summarized the offer clock only).
    - **Post-sale restrictions (FACT, r4, review D item 9; 49 U.S.C. §10904(f)(4)(A), USCODE-2023 PDF, and 49 CFR 1152.27(i)(2)–(3), CFR 2025, both read 2026-11-28).** Both clocks start at consummation of the OFA sale. The buyer may not transfer the line or discontinue service before the end of the second year, and before the end of the fifth year may transfer the line only to the carrier it bought it from. Under (i)(3) a transfer to a corporate affiliate after consummation needs prior Board approval under 49 U.S.C. 10901, 10902 or 11323, and the affiliate may not discontinue service or transfer the line to a non-affiliate during those periods. Before consummation, (i)(1) separately allows an affiliate to be substituted as offeror if the Board finds the original offeror guarantees it or it is financially responsible in its own right.
    - **Subsidy (FACT; §10904(f)(4)(B); 1152.27(j)).** The subsidy lasts no more than one year unless the parties mutually agree otherwise. To end it, the subsidizer gives 60 days' notice to the applicant and all parties. Unless another financially responsible party enters an equally beneficial subsidy while the one-year limit has not run, the carrier may ask the Board to vacate the postponement; the Board decides within 10 days, effective on its service date. Model the notice, any qualifying replacement subsidy and the Board's disposition as separate records.
    - **DESIGN · Handover.** An OFA purchase carries its operative buyer, seller and dated service and transfer obligations into the next AFE gate (§25.8) and the §28.4 successor, where an otherwise tempting immediate resale would be a phantom return. The corresponding cash and required-service schedule follows the covered party. A conventional sale resolves its own terms. Where the restriction is unresolved, the card names the closing instrument or determination needed to price the path.
    - **Trail use (1152.29).** A CITU (applications) or NITU (exemptions) needs the railroad's agreement to negotiate, and a sponsor that assumes management, legal liability and taxes. Use is "subject to possible future reconstruction and reactivation". The negotiation period is one year, extendable. Without an agreement the railroad may fully abandon.
    - **Consummation (1152.29(e)(2)).** A consummation notice is due within one year. Authority expires without it unless a legal or regulatory barrier exists, in which case the notice is due 60 days after the barrier is resolved.
  - **DESIGN.** Distinguish abandonment authorization from consummation, and discontinuance from abandonment, and keep OFA subsidy, OFA sale and interim trail use as separate branches. Model the OFA formal intent and the offer as separate dated actions, each with its own expiry for the authorization type. Check continued need and financial responsibility, and send the escrow to the offeror's dated liquidity (§25.7). Keep the branch in which the Board sets terms, including the fair-market-value floor on a Board-set purchase price (round 3, review D item 5). Record the applicable deadlines and barriers, the sponsor's and carrier's agreement state, the reactivation condition and evidence of the actual transition. An expired authority, or a CITU/NITU without an agreement, stays separately typed. Class-exemption admission under §1152.50 needs its own complete premises (OPEN-REG-7).
- **FACT / DESIGN · Mexican concession lifecycle (LRSF arts. 11, 14, 18, 20–21).**
  - **FACT (LRSF texto vigente, last reform DOF 2025-11-14; arts. 14–21 read round 2, arts. 11 and 21 re-read 2026-11-28, round 3, review D item 5).**
    - **Art. 11.** Concessions are granted for up to 50 years. They may be extended "en una o varias ocasiones" up to a total of 50 years, if the concessionaire meets four conditions: (I) it has complied with the concession's conditions; (II) it applies "antes de que inicie la última décima parte del plazo de la concesión"; (III) it accepts the new conditions the Secretaría sets; and (IV) it has improved the facilities and the quality of service, as measured against the regulatory efficiency and safety indicators. The application deadline therefore falls before the nominal end date: for a 50-year term, before the start of year 46.
    - **Art. 14** (reformed DOF 2025-07-16, in force 2026-01-13 under the decree's transitorio Primero; §26.3). Track, right of way, traffic-control centres, signals and the other concessioned or assigned assets, including those built later, revert to the Nation "en buen estado operativo, sin costo alguno". The Secretaría or the Agencia has a "derecho de preferencia para adquirir el equipo ferroviario y demás bienes muebles".
    - **Art. 18.** The Secretaría (concessions) or the Agencia (permits) authorizes a total or partial assignment within 90 calendar days if the assignee assumes the pending obligations and conditions. The parties must first notify the competition authority.
    - **Art. 20.** Lists the termination causes: expiry of the term or its extensions, renunciation, revocation, *rescate*, disappearance of the object, and liquidation or bankruptcy. "La terminación … no extingue las obligaciones contraídas por el titular durante su vigencia."
    - **Art. 21.** Lists the revocation causes, each its own ground:
      - not exercising the rights for "un periodo mayor de 180 días naturales, contado a partir de la fecha de su otorgamiento" (fr. I), which runs from the original grant;
      - unlawful assignment, encumbrance or transfer (fr. II);
      - interrupting operation or service, totally or partially, except where expressly permitted (fr. IV, reformed DOF 2025-07-16, in force 2026-01-13);
      - impeding interconnection, terminal services, trackage or haulage rights (fr. V);
      - charging above the registered tariffs;
      - lacking the required guarantee or insurance.

      Round 2 summarized fr. I as "more than 180 days" without its starting point.
  - **DESIGN (amended in round 3, review D item 5).** Track the extension application, its approval, the operative term, assignment authorization, termination and handback separately. A timely art. 11 application permits an extension branch only on its documented premises, and an extension can be unavailable well before the nominal end date. A mature concession's interruption is evaluated under fr. IV and its own evidence, never under the fr. I predicate, which counts from the grant. Value a covered asset subject to reversion with its documented operating-condition obligation and zero disposal proceeds to the concessionaire. A bridge can therefore earn service value until expiry, require renewal or handback work, and still realize nothing at disposal. Treat eligible movable equipment under its own terms, including the government purchase preference. Rights continuation, extensions, surviving obligations and any exception require the operative title and instruments. Unresolved title-specific facts leave a typed question for the AFE desk. A US-style abandonment action never stands in for this path.
- **DESIGN · Branch-state fixtures (OPEN-REG-7; extended in round 3, review D item 5).**
  - **US.** Keep authorization with an open OFA or trail-use branch followed by a later consummation, a late intent with a timely offer (refused), a valid, timely OFA with its escrow computed from the preliminary financial-responsibility amount, and a trail-use or OFA barrier followed by eventual consummation. With consummation fixed (r4, review D item 9), refuse ordinary third-party resale in year one and year three, check a proposed year-three transfer back to the seller against its own premises, and exercise an evidenced affiliate transfer with continuing restrictions. A year-one discontinuance inside the terminal extension must remain infeasible. A subsidy without a mutual extension cannot produce second-year subsidy cash, and a subsidy notice without a replacement subsidizer reaches the Board's vacatur disposition, not an automatic end of service.
  - **Canada.** A Canadian offer or transfer that changes the disposition. Extend it to an offer and a completed transfer, then a later return, and then a distinct Schedule I discontinuance that produces exactly three dated payments. Add an extended federal window, which must keep the infrastructure restriction.
  - **Mexico.** A Mexican covered bridge whose handback falls inside the continuation horizon. Add a late extension request (after the last tenth of the term begins), and a mature concession's interruption that does not satisfy the original-grant nonexercise predicate.
  - **Mutant.** A permit-to-cash or free-salvage mutant, which must fail.
  - **Where they run.** Bounded synthetic cash and eligibility cases can run in the AFE exact cases (BD-0201; an I6 hand-off). Historical branch cards use only the dated premises they can establish.
- **STB processes as a scenario lab.** The gym's regulator agent computes URCS from the mirrored R-1 exactly as the STB does, so in-gym rate cases use the real regulatory artifact (B5 §9.10). The regulator agent may use a synthetic confidential waybill; actors never see it.
- **Later application: the access and merger remedy lab (IW I-19, cut).** Branching the dated rights graph to compare shipper options under hypothetical access or transaction remedies was cut because it needs established baseline rights and plausible service first. The register, `AccessRemedy` and regime paths are built so it can be added without a schema change.

### 26.8 Disclosure mirror rules (for Test Track)

Rule Book owns the rules as data. §14 Test Track generates the mirrors from sealed truth by these rules, and §11 Waybill validates real ingests against the same rules. B5's KILL-MIRROR-1 (mirror cost) belongs to §14.

```rust
pub struct DisclosureRule {
    pub artifact: ArtifactKind, pub jurisdiction: Jurisdiction, pub cadence: Cadence, pub lag: DurationMs,
    pub granularity: DisclosureGranularity, pub fields: Vec<FieldRule>,
    pub access: DisclosureAccess, pub basis: Vec<AnchorRef>, pub version: u32,
}
// r5 (CO4-I6-3, type lint): r4 named `Granularity` and `AccessClass` here. D8 §31 defines `AccessClass` for actor and
// evaluator projections, and D3 uses `Granularity`, so the disclosure vocabulary gets its own names; variants are r4's comments.
pub enum ArtifactKind { R1, Ep724, Ep787, FraForm55, Puws, ConfidentialWaybill, CtaDetermination, AttrapiMonthly, PublishedTariff,
                        SegmentDensity }   // one per row of the table below
pub enum DisclosureGranularity { System, SystemMonth, NamedTerminal, BeaOd, Segment(DensityClassOnly) }
pub struct DensityClassOnly;           // a segment's density class with no per-operator split (OD-05)
pub enum FieldRule { Exact, Rounded { law: Rounding }, Masked { law: Blake3 /* the masking rule, e.g. 49 CFR 1244.3 */ }, Omitted }
pub enum DisclosureAccess { Public, Regulator }
```

| Artifact | Cadence and granularity (FACT) | Fields and masking | Mirror rule (DESIGN) | Anchor |
|---|---|---|---|---|
| R-1 | Annual, system-level, US Class I, through 2025 | Schedules 700, 702, 710, 720 (track-miles by density class, slow-order miles), 755 (train-, locomotive unit- and car-miles) | System-level only; schedule numbers to verify (OPEN-FA-6) | E087 |
| EP 724 | Weekly per Class I | Train speed by type, terminal dwell by named yard, cars online, trains held, cars not moved > 48 h, carloads by commodity, Chicago data; consolidated workbook ends after 2026-12-31 and moves to the STB Open Data Portal | Weekly mirror per synthetic Class I; KPI analogs of §23.9 | E086 |
| EP 787 | Separate collection | OETA and industry spot-and-pull metrics | Mirror of K-OTD and K-ISP analogs | R5:194 |
| FRA Form 55 | System × month for Class I; not spatial | Train-miles | Temporal marginal only, never a spatial field | ERR-2 |
| Public Use Waybill Sample | Annual (2024 latest) | BEA O-D, STCC, car type, tons, distance, revenue (may be masked under 49 CFR 1244.3); **routing not public** | Masking law applied; routing field `Omitted` | E088; R5:32 |
| Confidential waybill sample | Regulator only | — | `Regulator` access only; synthetic only; never in actor channels | 49 CFR 1244 via B5 §9.10; E093 |
| CTA determinations (MRE, interswitching) | Annual | Published inputs and results | Mirror per synthetic Canadian carrier | EV-020, EV-021 |
| ATTRAPI monthly | Monthly | Tonnes and tonne-km by operator and O-D pair, 2014–2026-09 | Mirror per synthetic Mexican concessionaire | E090 |
| Tariffs, FSC programs, demurrage tariffs | As published | Public documents | Published as generated | B5 §9.10 |
| Segment density | — | — | Density class only, no per-operator split | OD-05 |

**FACT · Mexican rail fiscal evidence (r4, review D item 8; RMF 2026, DOF 2025-12-28, and RGCE 2026, DOF 2025-12-27, SAT PDFs read 2026-11-28).** The RMF distinguishes three branches. Rule 2.7.7.1.1: transport-service providers, including "vía férrea", issue a CFDI de ingreso with Complemento Carta Porte; the pedimento number can establish the legal stay of foreign goods; the contracting party must supply accurate data, and each party answers for the data it supplies. Rule 2.7.7.1.2: owners moving their own goods by their own means issue a CFDI de traslado with the complement, at value zero, with their own RFC as issuer and receiver. Rule 2.7.7.1.5: foreign-resident carriers without a permanent establishment (RGCE 2.4.5) may use the art. 146 Ley Aduanera documentation instead. RGCE rule 1.9.11: rail concessionaires operating at the northern border transmit to the Ventanilla Digital a cargo document, an arrival notice for exits (2 to 12 h before arrival) and an exchange list ("lista de intercambio") that includes the folio fiscal of the CFDI with Carta Porte under RMF 2.7.7.1.1, 2.7.7.1.2, 2.7.7.2.6 or 2.7.7.2.7, except for carriers under 2.7.7.1.5. For entry, the exchange list goes after the pedimento is presented and at least 30 minutes before crossing, and its data may be modified repeatedly. Register these dated rules in §26.3 and verify later amendments there.

**DESIGN · §38.3 fiscal predicate.** The Rule Book register supplies the applicable obligation and acceptable document kind for the issuer role, shipment revision, movement scope and date. The controlled §38 adapter supplies only a scoped evidence reference and its authorized delivery time to Tariff. The same shipment can carry independent fiscal, customs and physical-custody dispositions. The reporting desk sees its permitted evidence, remaining premise and next verification action. Why: without the predicate the exercise passes on a generic `document_ok` flag and cannot say who owes which document, whether it applies to this shipment revision, or why a corrected document leaves the car in the same physical custody.

**DESIGN · M2 known answer (BD-0192).** Use the existing scripted US–Mexico branch. Exercise covered transport-service and own-means profiles, a foreign-carrier profile with its alternative documentation, a superseded document reference and a valid fiscal receipt while customs still shows a hold. Add an exchange list modified after the 30-minute entry cutoff, which stays on its own delivery clock. Fiscal evidence can resolve only its own predicate. A document received after the cutoff appears on its delivery clock. Physical custody and Paymaster recognition still require their own events. Private identifiers stay inside the synthetic actor's authorized channel. This fixture uses §38's data-only interface and does not qualify a filing connector, and applicability to any actual case needs its own current-use rule receipt and authorized facts.

**Why rules as data.** One rule set generates the gym's mirrors and checks the real releases. When a real release changes (the EP 724 portal migration after 2026-12-31, for example), the change is one versioned rule, and gym agents keep seeing the same artifact shape as real analysts.

### 26.9 Compliance state machines and operating rules

```rust
pub trait ComplianceMachine {
    type Event; type State;
    fn rows(&self) -> &[LawVersionId];                                   // the regime rows it implements
    fn step(&self, s: &Self::State, e: &Self::Event) -> Step<Self::State>;
}
pub struct Step<S> { pub next: S, pub obligations: Vec<Obligation>, pub violations: Vec<ComplianceViolation>, pub threshold_events: Vec<ThresholdEvent> }
// r5 (I3 hand-off): was `Violation`, which D5 §20 uses as a `ViolationDisposition` variant and §16.4 renamed `PlanViolation`.
pub struct ComplianceViolation { pub provision: ProvisionRef, pub extent: ApplicableExtentRef, pub at: Tick,
                                 pub evidence: EvidenceRef, pub terminating: bool /* a required operating obligation (C-B6-02) */ }
pub struct Obligation { pub provision: ProvisionRef, pub due: ObligationDue /* r5: was `Due` */, pub response: ResponseKind,
                        pub opened_by: TriggerRef, pub extent: ApplicableExtentRef,       // the segment, crew or territory it covers
                        pub satisfied_by: Option<EvidenceRef>, pub outcome: DeadlineOutcome }
pub enum RuleVerdict { Pass, Fail { provision: ProvisionRef }, Unresolved { missing_premise: PremiseRef } }   // IW I-14 fixtures
// r5 (CO4-I6-3, type lint): the obligation shapes named above; variants are the round-4 comments.
pub enum ObligationDue { At(Tick), On(CivilDate), AtMgt(u32 /* cumulative million gross tons, §213.237(c) */) }
pub enum ResponseKind { Notice, Report, FieldVerification, Remedial, Protection, Filing }
pub enum DeadlineOutcome { Open, Met, Overdue }
pub struct ThresholdEvent { pub provision: ProvisionRef, pub extent: ApplicableExtentRef, pub at: Tick, pub observed: Qty }
// r5 (fresh-eyes §6 fix 2; Flow D breaks 4 and 6): the border customs predicates that D5 §16.9's kernel border handler
// evaluates before a `CustomsDisposition` closes a `CustomsHold` (rows in §26.3). The verdict is the `RuleVerdict` above.
pub enum CustomsStep { AdvanceInfo, ExportFiling, ArrivalReport, Release }
pub struct CustomsPredicate { pub jurisdiction: Jurisdiction, pub step: CustomsStep, pub rule: (LawVersionId, ClauseRef),
                              pub issuer: CustomsAuthority /* the issuing authority D8 §27.7's customs reports name */,
                              pub lead: Option<(DurationMs, Option<DurationMs>)> /* r6b: (min, max) before the reference event,
                                  e.g. (2 h, None) for "at least 2 h" or (2 h, Some(12 h)) for Mexico's exit notice; was Option<DurationMs> */ }
pub enum CustomsAuthority { Cbsa /* "Agency means the Canada Border Services Agency", Customs Act s.2(1) */,
                            UsCbp /* 19 CFR chapter I */, UsCensus /* 15 CFR Part 30, the EEI filing */,
                            MxCustoms /* the authority the RGCE row names; its name is not re-read here */ }
```

**DESIGN · Violations, triggers and response obligations.** A realized violation of a required operating obligation terminates the episode (C-B6-02). An observed trigger is different: it opens a separately dated response obligation that tracks its due time, applicable extent, satisfying evidence and deadline outcome. The first reportable failure-rate miss under §213.237 therefore opens a reporting obligation (the (d) notice, due 45 days after the period end). A second consecutive annual miss opens the (d)(1) response for the area with the greatest number of failures. A §213.240 indication opens a field-verification obligation with its (e)(1) or (e)(2) limit, and the (e)(5) protection applies when that limit lapses. Only an overdue required response is a violation. An invalid rail search is not a successful inspection ((g)). Crossing a modeled threshold is a separate `ThresholdEvent`. Compliance constrains the simulated grant set and the requirement gate under §29's authority boundary; it never produces an effect, because movement and safety are not effect classes (spine §7.10). Fieldbook inference (§13), Train Sheet (§15) and Yard Check (§21) use the same dated rule receipts. A terminating violation is evaluated on truth and stops kernel actuation at once; what an actor learns of it follows the task's closure contract (§27.6 rule 4), so a machine's `Step` is an evaluation-channel record, never an actor observation (MF-2). The §28.3 requirement atoms compile from these same versioned rows.

| Machine | Owner (runs it) | Rows and obligations (FACT where anchored) | Required fixtures |
|---|---|---|---|
| US hours of service | §20 Extra Board, `frr-crew` | 49 U.S.C. §21103 (source SRC-US-091): 12 h on duty, 10 h off, 6/7-day rules (B2:20, W1). FRA's interpretation 77 FR 12408 is source SRC-US-092. **§20.4 owns the statute mapping and the full text of the binding readings** (D5 §20.4 rows US-A1 and US-C1). This row keeps only what its fixtures need (round 3; R2 fresh-eyes bloat B5):<br>- **ID-28 item 1:** the 276 h monthly cap counts limbo and other mandatory service.<br>- **ID-52** (amends ID-28 item 2): the default 30 h limbo reading is 77 FR 12408 §V.D.1 (effective 2012-05-29). Limbo counts toward the 30 h cap once it falls more than 12 h after the start of the duty tour, net of interim release, even when on-duty time ended below 12 h.<br>- **Literal reading:** the literal statutory reading ("following a period of 12 consecutive hours on duty") stays a labelled sensitivity and a planted verifier defect.<br>(Was r0: a bare "276 h/month, 30 h/month limbo".) Checked on actual duty intervals, relief and rest classifications; the emergency provision for wreck or relief train crews is an explicit, sourced scenario input (C-B2-02).<br>**Two status systems, one authority.** Each §20 `HosClause` cites the `LawVersionId` rows it implements in its `rows` field (r3, I3; R2 fresh-eyes Flow B item 9), and those are what `ComplianceMachine::rows()` returns. D5 §20.5's `HosMachine` is the HOS `ComplianceMachine`: `Event = ActivityEvent`, `State = VerifierState`, `rows()` is the union of the regime's `HosClause` rows, and `verify` is the fold of `step` over the view cut at `through`, with a test that the two give the same report. Its `RuleStatus` label (FACT, HYPOTHESIS, OPEN) documents the clause's evidence. Whether a clause operates is decided by the resolved `LawVersion` (§26.3), never by the label. `HosRegime` lives in `frr-crew`; its rows live in `frr-regime` | A regular crew at exactly 12 h whose continuation crosses the limit must fail; an expiry alarm alone is not compliance (C-B2-02). Add the monthly total with mandatory service and limbo, the ID-52 counted-limbo scope of the 30 h cap (with the literal reading as a planted defect), and sourced emergency exceptions. Rule Book owns these fixture specifications and their expected verdicts (§26.1 item 7). §20 implements and runs them in `frr-crew`. The HOS part of GATE-REG-3 therefore closes only when §20's machine exists |
| Canadian and Mexican duty and rest | §20 | Sources: SRC-CA-022 for the Canadian rules; SRC-MX-011 for LFT arts. 246–255, read (arts. 248 and 252 by D5 on 2026-11-27, §20.4; the whole chapter by D7 on 2026-11-28; register row, §26.3). The rail chapter sets no numeric duty or rest limit of its own (art. 252: hours "se ajustarán a las necesidades del servicio"), but art. 181 imports the general working-time provisions of arts. 58–69 where the chapter does not contradict them, and the 2026-05-01 transitories phase the weekly limits (§26.3 rows; r7, DR P-01; was "so the scenario-supplied rule instance stays required"). **FACT** (Transport Canada page, read round 1): the Duty and Rest Period Rules for Railway Operating Employees took effect for freight railway companies in phases: Parts A–C on 2023-05-25 (Part B s.5, fitness for duty, on 2022-11-25) and Part D (fatigue management plans) on 2021-11-25. **FACT** (Transport Canada rules page and application document, read 2026-11-28 by I3, D5 §20.4; ss.5, 7.2, 7.3, 7.6, 7.7 and 7.10 re-read by D7 the same day, page modified 2026-04-29; r5, CO5-I3-3): s.5 ("Fitness for Duty and Operating While Fatigued"): "An employee shall not commence a duty period unless the employee believes themselves to be fit for duty"; s.7.2 applies to a duty period "scheduled to last more than 10 hours and to end between 00:01 and 06:00" and requires at least 5 h of sleep in the preceding 24 h, at least 12 h in the preceding 48 h and a Karolinska Sleepiness Scale self-assessment of 7 or lower; s.7.3: between 00:01 and 06:00 "at least one of the following fatigue mitigation measures shall be implemented", and "at least two" for an employee whose score is 7 or higher; s.7.1 sets a 12 h maximum duty period; s.7.6 allows up to 45 minutes "to complete administrative duties" and handover information, counted in the cumulative limit; under s.7.7, end-of-duty deadheading or waiting that exceeds the maximum "by more than 4 hours" extends the next minimum rest by the excess over 12 h "or until 08:00, whichever extension is the shortest", and still counts in the cumulative limit; s.7.8 allows up to 4 h in an emergency with the same rest adjustment and s.7.9 conditions a further extension (both per I3's read, not re-read by D7); s.7.10 requires a report "within 3 business days after the end of the emergency situations". s.3.1 defines "day" but not "business day" (re-read by D7). **FACT · base clauses (Transport Canada rules page, modified 2026-04-29, read in full by D7 2026-11-28, HTTP 200; r5, fresh-eyes §6 fix 4):**<br>- s.2.1: "These Rules apply to railway companies and the employees of those companies."; s.3.1 opens the definitions ("The following definitions apply in these Rules:");<br>- s.7.1: "An employee's maximum duty period is 12 hours.";<br>- s.7.4: "The calculation of an employee's maximum duty period includes all duty periods regardless of whether or not the duty period occurred in Canada or the United States.";<br>- s.7.11: "An employee's time is based on the applicable time zone at the location where the employee begins their duty period";<br>- s.8.1–8.3: a minimum rest of 12 h at the home terminal, and 10 h in accommodation at a remote-worksite home terminal or away from home;<br>- s.8.4: "Within each rest period, 8 hours will be undisturbed by the railway company.";<br>- s.9.1–9.2: the company may not assign a duty period that takes cumulative duty over "60 hours in any consecutive 7 days" or "192 hours in any consecutive 28 days"; s.9.3 item 2 lets an employee continue where, "due to emergency situations", cumulative duty will exceed the limits of "60 hours in 7 consecutive days, 112 hours in 14 consecutive days or 192 hours in 28 consecutive days" (the 112 h figure appears there, not in ss.9.1–9.2), and s.9.3 item 1 covers duty that returns the employee home for a reset break, with quarterly reporting to the Minister;<br>- s.10.1: "Freight railway companies shall provide a reset break that begins within any consecutive 7 days."; the freight reset break is "a continuous period free from any duty period, that lasts, at a minimum, 32 hours", and it "includes 2 periods of 8 hours undisturbed by the company", each of which begins and ends between 22:00 and 08:00.<br>**DESIGN:** Rule Book registers the applicable provisions by effectivity and role, each base clause above and ss.5, 7.1, 7.2–7.3 and 7.6–7.11 as separate `LawVersion` clause rows (§26.3 `ClauseEntry`), whose permitted activity, rest trigger and cumulative counting are each explicit (r4, I3 hand-off; r5, CO5-I3-3), and supplies them to §20, which implements the fixtures (D5 §20.4 `NightFitness`, `NightMitigation`, `RestAdjust`, `ExtensionReport`). Two reading rows sit beside the clause rows. Neither is a `LawVersion`, each is labelled DESIGN, and §20 cites each by digest:<br>- **Business calendar** (`BusinessCalendarRef`, owned here; the Rules leave "business day" undefined): weekdays minus the declared holidays of the reporting office's province, in that office's zone. The s.7.10 report is due at the end of the third business day after the civil day on which the emergency's committed end falls. A holiday list enters as its own sourced row when one is read.<br>- **08:00 reading** of ss.7.7–7.8 (D5 §20.4): the base end is rest start plus the s.8 minimum. The excess candidate is the base end plus (gross duty − 12 h). The 08:00 candidate is the first 08:00 at or after the base end on the duty-start clock (s.7.11). The rest ends at the earlier candidate and never before the base end. A read Transport Canada interpretation enters as a sourced row and supersedes it. Because these texts are now read, the §20 clause types that encode them (D5 §20.4's rolling cap, rest by location and reset break) can leave HYPOTHESIS for their wording (I3 hand-off). A waiting or deadhead extension gives no operating margin.<br>**DESIGN · Mexico: a composed profile (r7, DR P-01).** A Mexican crew rule is an `MxCrewRuleProfile` (§26.3). It resolves as separate dated rows the general LFT provisions imported by art. 181, the rail provisions of arts. 246–255, the operative transitory schedule, any applicable collective-agreement terms and any admitted interpretation. A scenario may supply unresolved operational parameters or stricter limits. It cannot silently replace an applicable statutory baseline. Each assignment cites an `MxApplicabilityReceipt` stating the employee category, the art. 60 work-time class and effective-time treatment, the temporal regime, and each exception relied on; unsupported conflicts stay explicit. No universal numeric cap is imposed, because an admitted role-specific interpretation can change the effective-time classification. Under ID-10 (amended r7 by operator ruling):<br>- **Default.** The scenario supplies the rule as data, and the profile is `ProfileScope::Synthetic` and labelled synthetic.<br>- **No rule.** The kernel refuses a Mexican crew assignment if no rule is loaded (RC-406, §31.7).<br>- **Legal scope.** A profile that claims `LegalScope` while its receipt's `missing` premise list (`MxLegalPremise`) is nonempty is refused with RC-415 (D5 §20.4, I3's code; plan-time finding `LegalPremiseMissing`). Its receipt stays `Unresolved`, and the same facts may still run as a labelled synthetic profile.<br>- **Was.** "Mexico uses the scenario-supplied rule instance, and the kernel refuses a Mexican crew assignment if none is loaded (ID-10)". RC-415 is the only code for this case and is an active refusal (ID-58 (b)). RC-140, proposed in an r7 draft of this row and never registered, is tombstoned to RC-415 and never reused | Canadian effectivity, applicable role and duty/rest rollover; a missing Mexican rule refuses assignment (OPEN-REG-8, OPEN-REG-11). **Mexican composition fixtures (PO-REG-9; r7, DR P-01):** (1) identical role and work facts on 2026-12-31 and 2027-01-01: the weekly ordinary limit changes from 48 h to 46 h and overtime stays 9 h; (2) an art. 59 body-only mutant (40 h in 2026) wrongly refuses a lawful 44 h week and must fail; (3) a scenario-only profile of 12 h a day and 60 h a week, with no agreement or exception witness, cannot pass legal-scope applicability: classed as ordinary it fails the 2026 limit of 48 h, and claimed as `LegalScope` it is refused with RC-415. It passes only as a labelled synthetic run. A profile of 48 h ordinary plus 12 h overtime exceeds the phased 9 h; it stays `Unresolved`, never Pass, while art. 68's extension phasing is unread (`UnreadPremise`), and a 13 h day fails art. 68's 12 h daily cap; (4) a synthetic onboard-rest interpretation row, scoped to one traincrew category, and a role outside that scope receive different classifications for the stated reason; (5) the statute, rail rule, transitory, agreement and interpretation rows stay separately inspectable, and no model result turns an unresolved interpretation into a verified premise. Green control: a 2026 diurna week passes with every row cited. It has six work days (five of 8 h and one of 6 h ordinary, 46 h), 2 h of overtime on four of them (8 h, so no day exceeds 10 h) and one paid rest day. Named mutant: `rail-chapter-only` resolves arts. 246–255 alone and must fail fixtures (1)–(3). The D5 §20.4 extension fixture: identical 12 h operating prefixes followed by 4 h eligible waiting (no s.7.7 adjustment: exactly 4 h is not "more than 4 hours"), 5 h eligible waiting and deadhead (17 h counted, the shorter rest extension) and additional operation (s.7.7 unavailable); the 08:00 branch; an emergency report timed from the emergency's end (GATE-CREW-4; BD-0233 and the WP-50 implementation bead). **Base-clause known answers (r5; expected verdicts owned here, run by §20):** s.7.1: 12 h 00 min passes and 12 h 01 min fails, with no extension; s.7.4: one duty period of 7 h in the US then 6 h in Canada counts 13 h and fails s.7.1; s.7.11: a duty period begun at 20:00 local in one zone is timed in that zone after crossing into the next; s.8.1/8.3: 11 h 59 min of rest at the home terminal fails and 10 h in accommodation away from home passes; s.8.4: a 12 h rest with company calls at hours 3 and 7 has no 8 undisturbed hours and fails under the conservative contiguous reading (whether the 8 hours must be contiguous is HYPOTHESIS; the sensitivity counts them in pieces, which passes); s.9.1: 60 h in 7 consecutive days passes and 61 h fails; s.9.2: 193 h in 28 consecutive days fails; s.10.1: seven consecutive days with no qualifying 32 h reset break beginning fails, and so does a 32 h break whose second 8 h undisturbed period runs 23:00–07:00 interrupted by a call at 03:00; s.9.3 item 2: an emergency continuation past 60 h is permitted only with its emergency evidence and report. **r5 known answers (CO5-I3-3; values from D5 §20.4):** s.7.2: a duty period scheduled for exactly 10 h ending at 05:30 is outside, and 10 h 01 min ending at 05:30 is covered; s.7.3: a covered employee scoring 7 during the window with one distinct measure fails and with two passes; 08:00 reading: duty 04:00–21:00 released at home gives base end 09:00 and excess candidate 14:00, so the rest ends at 14:00; duty 02:00–19:00 released away with a room gives base end 05:00, excess candidate 10:00 and 08:00 candidate 08:00, so it ends at 08:00; the same case with duty begun one zone east ends at 07:00 rest-location time, and a release-zone 08:00 fails; business calendar: an emergency whose committed end falls on a Thursday is reported by the end of the following Tuesday, or Wednesday when that Monday is a declared provincial holiday, and a calendar-day count (Sunday) fails |
| Border customs release (r5; fresh-eyes §6 fix 2, Flow D breaks 4 and 6) | D5 §16.9's kernel border handler evaluates it when a disposition would close a `CustomsHold` (`WaitCause::CustomsHold`, I3, r5); §38.3's typed `BorderInput`s supply the filing, arrival and disposition evidence | Rows in §26.3 (FACT where read): Canada Customs Act ss.12(1), 31 and 32; RIGR ss.3 and 21; US 19 CFR 123.91 and 15 CFR 30.4(b)(2)(iv); Mexico RGCE rule 1.9.11 and the RMF rules (§26.8). **DESIGN:** per crossing, direction and shipment revision, Rule Book resolves the applicable `CustomsPredicate`s:<br>- **advance information:** Canada, rail ACI at least 2 h before the rail conveyance arrives (RIGR s.21); US inbound, cargo information 2 h before the first port of arrival (19 CFR 123.91); US export EEI 2 h before the train arrives at the US border to go foreign, only where 15 CFR Part 30 requires EEI for the shipment (its exemptions are not read, HYPOTHESIS);<br>- **Mexico (RGCE 2026 rule 1.9.11, FACT as read in §26.8; rows r6b, R6 fresh-eyes #8):** advance information, the cargo document to the Ventanilla Digital (`AdvanceInfo`; that reading gives no lead time, so `lead: None` and its timing is HYPOTHESIS); the exit notice, the arrival notice for an exit 2 to 12 h before arrival (`ExportFiling`, `lead: (2 h, Some(12 h))`, bounds inclusive as a DESIGN reading); and the entry report, the exchange list after the pedimento is presented and at least 30 min before crossing (`ArrivalReport`, `lead: (30 min, None)`);<br>- **arrival report:** Canada, reported without delay after arrival (RIGR s.3) at the nearest designated customs office (s.12(1));<br>- **release:** Canada, no removal from the customs office until released (s.31), and no release until accounted for and duties paid (s.32(1)), unless s.32(2)'s prescribed circumstances are evidenced. The US release and hold rule for rail entries is not read, so the US release predicate is HYPOTHESIS. It resolves against the scenario's `BorderScript.release_profile: Option<RuleProfileRef>` (D5 §16.9, `RuleProfileRef` in `frr-core::service`, frozen in the scenario manifest; the ID-10 pattern; r6b, R6 fresh-eyes #8, CO6-I3-18 (a)). Rule Book owns the profile's rows: frozen `UsCbp` `Release` predicates whose `rule` names a fixture `LawVersionId` (as §26.4's M0 stubs do), so a profile makes no legal claim. With `None`, only the law-keyed rows apply, so the US predicate returns `Unresolved` and the hold stays open with its missing premise recorded; no release is ever defaulted.<br>Each predicate returns a `RuleVerdict` and names its `CustomsAuthority`. A current `Released` or `EligibleOnward` disposition (D5 §16.9 `CustomsDisposition`) for the car's current shipment revision closes the hold only when the pinned release predicate passes. A filing alone, a superseded disposition and a fiscal receipt (§26.8) never close one, and a hold is independent of any handoff attempt, so a through-carrier crossing with no interchange still waits | ACI filed 1 h 59 min before arrival fails and 2 h 00 min passes; a release while the receiving carrier still awaits the handoff ends the hold, not the handoff; release before accounting with and without s.32(2) evidence; a US → Canada carload applies the CBSA branch on arrival; a valid fiscal receipt with an open customs hold leaves it open; a disposition for a superseded shipment revision fails the predicate (BD-0192's border witness, D5 §16.9's fixture); a Mexican exit notice 12 h 01 min or 1 h 59 min before arrival fails, and 12 h 00 min or 2 h 00 min passes; a Mexico → US carload closes its US hold under a scripted release profile and stays held as `Unresolved` with `release_profile: None` (BD-0317's Mexico→US known answer; r6b) |
| Canadian and Mexican track inspection (the §18.5 rows) | §18 Section Gang, `frr-mow` | Canada: *Rules Respecting Track Safety* (SRC-CA-019; licence terms unchecked, OPEN-SRC-6). **FACT** (Subpart F, Transport Canada page modified 2025-10-06, re-read by D7 2026-11-28; r5, CO5-I3-3, matching D6 §18.5's read): under §5.2 item 1 the next continuous search of qualifying new rail "need not be made until the passage of 100 mgt or three years after the inspection, whichever occurs first"; §5.3 (Class 2 lighter rail with heavier car loadings) "the rail must be tested at least annually with a rail flaw detector"; §5.4 (Class 4 or 5, 100 lb rail, heavy car loadings) "the rail must be tested twice annually with a rail flaw detector"; §5.5: "Rail in sidings and crossovers, where track speed is 25 mph or greater, the rail must be inspected annually."; §5.6: "Inspection equipment must be capable of detecting defects between joint bars in the area enclosed by joint bars."; §5.8 covers the case where "a valid search for internal defects could not be made over a particular length of track" (D6 §18.5 reads its three responses: a valid search, a compliant class reduction or removal from service before the limit); §9.1: "A continuous search for internal rail defects must be completed annually in all rails of Category 1 yard track."; §9.2 extends the annual search to "rail lighter than 100 lbs in leads of Category 2 yard track"; §9.3: "If an inspection cannot be performed, the maximum speed must be limited to 10 mph." (the page prints the label "9.3" twice); §2.3: "Inactive tracks must be secured in a manner that must prevent use by movements", and they are inspected before use. **DESIGN (BD-0284; r5):** each clause above is its own clause row. One category predicate, `ca.subpart_f.category`, routes a segment by its pinned category and use: a main-track class and annual MGT band goes to the §5.2 matrix (Class 1 outside it); a siding or crossover at 25 mph or more goes to §5.5; Category 1 yard track goes to §9.1; a Category 2 lead with rail under 100 lb goes to §9.2; inactive track goes to the §2.3 pre-use check. Each route opens its own obligation on the shared inspection ledger. The new-rail clock is anchored at the qualifying inspection, never the install date or report delivery. A missed §9 inspection opens the §9.3 10 mph restriction as a `Protection` response. Mexico: NOM-003-ARTF-2023 (SRC-MX-010; DOF 2024-05-24, effective 2024-11-20 per D6 §18.5) Table 9, §4 traversal, §4.1.1, §4.2 and, r4, the §4.3.6 turnout clauses. **FACT** (SIDOF text, read 2026-11-28 by I3, D6 §18.5): track personnel inspect switches "como mínimo una vez a la semana todos los de la vía principal, y una vez al mes todos los de las otras vías"; in main-track switches the semiannual inspection at the points removes and checks the number-one rods, the connecting bar and the bolts; in electrically signalled territory that inspection is coordinated with the signal department. **DESIGN (r4, I3 hand-off):** register the weekly main-track, monthly other-track and semiannual component tasks as independent obligations on the shared inspection ledger, keyed by the covered turnout asset | **Canada (r5, BD-0284 known answers; dates synthetic):** new rail installed 2026-01-10 with its qualifying full-coverage inspection on 2026-05-01 is next due on 2029-05-01 or at 100 MGT after that inspection, whichever is first; an install-date anchor (2029-01-10) or a report-delivery anchor fails; a Category 1 yard track whose annual search cannot be performed by its due date carries the 10 mph restriction from that date, and the same segment routed through §5.2 fails; inactive track is refused its first movement without a pre-use inspection; a siding at 25 mph gets an annual §5.5 obligation and one at 20 mph does not. **Mexico:** D6 §18.5's turnout fixture: timely Table 9 inspections and weekly checks with the semiannual component task omitted leave only that task open; a completed component witness closes it; an adjacent turnout's ID must not discharge the first one's obligation; missing component records yield a scoped unknown. OPEN-MOW-3 admits the Mexican turnout functional only after it passes |
| Brake tests: initial and en-route branches (r5, CO5-I3-3; R5 review C item 3) | §16 Trip Plan and §17 Hump (D5's readiness record and departure witness); D8 §28.3's `rule.*` brake-test requirement; Rule Book holds the rows | **FACT** (read by D7 2026-11-28, matching D5 §16's read of the same day). **US** (LII): §232.207(a): "Except as provided in § 232.213, each train shall receive a Class IA brake test" "at a location that is not more than 1,000 miles from the point where any car in the train" "last received a Class I or Class IA brake test", and "The most restrictive car or block of cars in the train shall determine the location of this test."; §232.213(a): a railroad "may be permitted to move a train up to, but not exceeding, 1,500 miles between brake tests and inspections" "if the railroad designates a train as an extended haul train" (the section's further conditions are not read here). **Canada** (Brake Inspection and Safety Rules, Part II; page modified 2025-10-06): §13.1: a No. 1A test "shall be performed by a qualified person(s) on" trains made up at other than safety inspection locations, cars lifted en route, and trains operating between yards "up to a maximum of a thirty (30) mile (fifty (50) kilometer) radius", which must be engaged exclusively in setting off or lifting at industries or transfer between yards "and shall be filed with the Department"; §13.2: no No. 1A test is required on blocks lifted en route that "previously received a No.1 brake test for which the brake status information is received", or a No. 1A test "at that location within twenty-four (24) hours of the lift" with the same information; §12.9: no No. 1 test "at an interchange point and/or when entering Canada" if the engineer "has access to records" of a qualifying test. **Mexico** (NOM-005-ARTF-2023, SIDOF): §2.6 "Pruebas de frenos Clase IA. Revisión a los 1,600 km (1,000 millas)"; §2.9: a designated long-haul train may run "hasta 2,400 km (1,500 millas) entre pruebas del freno y revisiones", with a Clase I test beyond that; §2.10: a transfer train's "recorrido debe ser menor o igual a 32 km (20 millas)", with a Clase I test beyond that. **DESIGN.** Each branch and exception is its own clause row. The due point is computed per car or block from that unit's last qualifying test, and the most restrictive one governs; there is never a single train-wide timestamp. A US extended-haul designation, a Mexican long-haul designation and a Canadian filed transfer are evidence rows, never inferred from route length | D5 §16's r5 fixture runs on these rows: an added car with an older test moves the due point; the route may reach a staffed test stop at the limit but not first beyond it; a restore after pickup; designated and undesignated Mexican long-haul trains at the same distance; Canadian lifts with and without brake-status information; a train-wide timestamp and a route-length-inferred exception each fail. **Known answers (synthetic):** a US train whose most restrictive car last had a Class IA test 950 miles back must be tested within 50 more miles; a designated extended-haul train passes at 1,500 miles and fails at 1,501 (other §232.213 conditions assumed met); at 2,000 km a designated Mexican long-haul train passes and an undesignated one needed its Clase IA test at 1,600 km; a 32 km Mexican transfer passes and a 33 km one needs a Clase I test; a Canadian lifted block with a No. 1A test 23 h earlier at that location and brake-status information needs no new test, and the same block at 25 h does |
| Securement of unattended equipment (r7, DR OP-07; I3 CO7-I3-3) | §15 Train Sheet (D5's `SecurementProof`, PO-KERN-22) and §17 Hump consume; Rule Book holds the rows | **FACT** (49 CFR 232.103(n), eCFR versioner text of 2026-11-01, read by D7 on 2026-11-28 with a plain client; it matches D5 §15's read). Each paragraph is its own clause row (`ClauseEntry`):<br>- (n): "Unattended equipment shall be secured in accordance with the following requirements";<br>- (n)(1): a sufficient number of hand brakes, "not fewer than one", unless an acceptable alternative method is provided under (n)(11)(i), with a railroad process to verify that they hold the equipment with the air brakes released;<br>- (n)(2): except for equipment connected to a source of compressed air or under (n)(11)(ii), the brake pipe is reduced to zero at no less than a service rate and vented by leaving the angle cock open on the first unit, and "A train's air brake shall not be depended upon to hold equipment standing unattended";<br>- (n)(5): applied hand brakes are not released "until it is known that the air brake system is properly charged";<br>- (n)(6)–(8): the scope covers a train or standing cars with any loaded PIH tank car, or 20 or more loaded tank cars or intermodal portable tanks of the listed hazardous materials. (n)(7) bars leaving such equipment unattended on a main track or siding (other than one that runs through or is directly adjacent to a yard) until the railroad has adopted and complies with a plan that FRA has been notified of. (n)(8) requires verification with another qualified person outside a yard, and a locked controlling cab or a removed reverser, with the (n)(8)(iii) exception;<br>- (n)(11)(i): under adopted alternative procedures, mechanical securement devices may replace hand brakes within their design criteria "within a classification yard or on a repair track".<br>Kinds of limit: `RailroadDesignation` (the railroad's procedures and plan) and `QualifiedPersonResponsibility` ((n)(8)(i)). The Canadian and Mexican securement rows wait under D5's OPEN-KERN-12 | Known answers (owned here, run by §15 with PO-KERN-22): one hand brake fewer than the verified count fails (n)(1); air brakes alone fail (n)(2); release before the air brake system is known to be charged fails (n)(5); a train of 20 loaded tank cars of a Class 3 liquid left on a main track outside a yard with no notified plan fails (n)(7); a mechanical device in a classification yard passes (n)(11)(i), and the same device on a main track fails |
| Shoving or pushing movements (r7, DR OP-05; I3 CO7-I3-3) | §15 and §17 consume through D5's `MoveMode::Shove { protection }`, whose `protection` index names one row here | **FACT** (49 CFR 218.99, eCFR versioner text of 2026-11-01, read by D7 on 2026-11-28):<br>- (a)(1): each railroad "shall adopt and comply with an operating rule which complies with the requirements of this section"; (a)(2): free-rolling equipment during kicking, humping or dropping is outside the section;<br>- (b)(1): a job briefing before the move, including the means of communication and "how point protection will be provided"; (b)(2): no unrelated tasks for the employee directing the move;<br>- (b)(3): point protection by a crewmember or other qualified employee, who visually determines that the track is clear (monitored cameras or other technology only at an equivalent level of protection) and gives the signals or instructions that control the movement;<br>- (c): a remote control movement is a shoving or pushing movement unless the operator rides the leading end in a position to see ahead.<br>**DESIGN:** one registered shove-protection row per jurisdiction, plus one per carrier operating rule that a scenario supplies as data. The US row cites 218.99 and the carrier's adopted rule. Canadian (CROR) and Mexican rows are not read by D7, so they enter only as carrier rule data labelled synthetic. Kinds of limit: `RailroadDesignation` and `QualifiedPersonResponsibility` | A shove with no briefing, or with the directing employee on an unrelated task, fails; a shove whose point protection is neither a positioned qualified employee nor an admitted equivalent technology fails; a free-rolling kick is outside the rule; a `protection` index that names no registered row is refused at plan load |
| Freight-car serviceability (r4; I5 CO4-I5-5(a)) | D8 `rule.car_serviceability` (RC-407), §16 and §17 consume; Rule Book holds the rows | **FACT** (49 CFR §215.9, GovInfo CFR 2025 annual edition, read 2026-11-28): before a defective car moves, a person designated under §215.11 determines that the move is safe and its restrictions ((a)(1)); the person in charge of the train is notified in writing ((a)(2)); a "bad order" or "home shop for repairs" tag goes on each side ((a)(3)); movement is only for repairs, "If the car is empty, it may not be placed for loading", and a loaded car may be placed for unloading only on the line of haul to the repair point or where unloading is needed for safe repair ((c)). §215.11 is "Designated inspectors" and §215.13 "Pre-departure inspection" (titles per I5's LII read). **FACT** (Transport Canada *Railway Freight Car Inspection & Safety Rules*, Part I, page modified 2025-10-06, read 2026-11-28): §4.2 requires safety inspections where trains are made up, cars are added and cars are interchanged; §4.5 waives the inspection "at an interchange point and/or when entering Canada provided there are records" of a prior inspection; §4.6 allows a defective car to move for repair with "an empty car shall not be loaded until repaired"; §4.8 requires a bad-order information system or card; §4.9 keeps records 90 days. **FACT** (NOM-006-ARTF-2023, SIDOF note 5720215, read 2026-11-28): §2.9.7 non-compliant equipment "sólo podrá ser movido para su reparación"; §2.9.7.1 defective empties "no deberán colocarse para ser cargadas"; §2.9.7.2 limits unloading of loaded defective units; §2.9.7.3 requires a signed inspection report; §2.9.7.4 leaves maintenance obligations intact. Publication DOF 2024-03-14 and effectivity 2024-09-10 are per the Secretaría de Economía catalogue (I5's read), not re-read here. **DESIGN:** each disposition is scoped to the car, responsible carrier, activity and dated rule version, and clears only on matching return-to-service evidence | D8 §31.7's RC-407 fixture: a defective empty refused for loading in each country; the Canadian interchange branch with and without a prior-inspection record; a loaded car's repair move under the unloading limits; custody transfer or arrival at a repair track never clears the restriction |
| §213.237 rail inspection | §18 Section Gang, `frr-mow` | **FACT** (eCFR via LII, re-read round 1; paragraph attributions aligned with D6 §18.5 and re-read on LII 2026-11-27, round 2). Paragraph by paragraph:<br>- **(a) Rate and calculation.** Service-failure targets per designated rail inspection segment over an owner-defined 12-month period, calculated "within 45 days of the end of the period": 0.1 per mile-year for Class 4–5; 0.09 for Class 3–5 with regularly scheduled passenger trains or a hazmat route; 0.08 with both. The rates exclude service failures "in rail that has been replaced through rail relay since the time of the service failure". That exclusion covers particular failures on rail relayed later, and rail used to repair a service failure is not relayed rail (D6 §18.5).<br>- **(b) Designation changes.** A designation change goes to FRA, which reviews it "within 30 days of receipt" and gives written notice of its approval, disapproval or conditional approval. The existing designation governs until then. The owner then sets the effective date and advises FRA and affected employees in writing (D6 §18.5).<br>- **(c) Intervals and plug rail.** Class 4–5 track, and Class 3 track with regularly scheduled passenger trains or on a hazmat route: the interval "shall not exceed … 370 days … or … 30 million gross tons … whichever is shorter". Other Class 3 track: at least once each calendar year with no more than 18 months between inspections, or at least once every 30 MGT, "whichever interval is longer", and never more than 5 years apart. Plug rail must have been flaw-tested ((c)(1)). Plug rail installed after 2014-03-25 may accumulate no more than 30 MGT, across its old and new locations, since its last test ((c)(2)). Non-compliant plug rail holds trains to Class 2 speeds until it is tested ((c)(3)).<br>- **(d) Notice and response.** A missed target is reported to FRA within 45 days of the end of the period ((d)). **(d)(1):** if the target is not met for two consecutive years, then "for the area where the greatest number of service failures is occurring" the owner either reduces the test interval to 10 MGT ((d)(1)(i)) or reduces the track to Class 2 "until the target service failure rate is achieved" ((d)(1)(ii)). **(d)(2):** a lone failure that would make the rate exceed the target counts as compliant unless a second occurs within the designated 12-month period (B6:237–239; C-B6-02).<br>- **(e) Marking.** Defective rail gets "highly visible marking on both sides of the web and base". This is a separate obligation from the (d) response (r1 mislabelled the two-year response as (e)).<br>- **(g)–(h) Invalid searches.** Track where a valid search could not be made "may not be considered as internally inspected" ((g)). Before the time or tonnage limit expires, the owner must make a valid search ((h)(1)), reduce speed to 25 mph or less until one is made ((h)(2)), or replace the rail ((h)(3)).<br>- **(i)–(j) Operator and definitions.** The operator must be qualified under §213.238 ((i)). (j) defines a hazmat route, plug rail, a service failure ((j)(3)) and a valid search.<br>**DESIGN:** designated segments, applicable targets, the calculation and notification clocks, the short-segment exception and the remedial scope come from the dated row. Calculation, notice, the (d)(1) response and (e) marking are separate evidence (D6 §18.5 step 5) | Keep all four C-B6-02 hand-run cases, each checking the operator's required response:<br>- an interval breach;<br>- a first reportable target miss (the (d) notice);<br>- two consecutive misses (the (d)(1) response on the area with the greatest number of failures);<br>- a lone failure where one count exceeds the rate ((d)(2)).<br>Add these cases:<br>- ordinary Class 3;<br>- an invalid search before expiry;<br>- a stale segment redesignation, and a designation awaiting FRA's (b) determination;<br>- prior-location plug-rail exposure;<br>- a repaired service failure beside a failure on rail relayed later (the (a) exclusion);<br>- a broken rail of unknown cause;<br>- a missed (a) calculation in a period with no failures;<br>- an (e) marking obligation, kept separate from the (d)(1) response.<br>Preserve the distinction between a due response and its breach (fixture references in §18; PO-MOW-1 extension in §18.5) |
| §213.240 continuous rail testing (a branch of the §213.237 machine) | §18 Section Gang, `frr-mow` | **FACT** (GovInfo CFR 2025 annual edition, title 49 vol. 4, read in full 2026-11-28; it confirms the round-2 LII reading of (a)–(f) made 2026-11-27 by D6's and D7's integrators; CO-9 resolved, round 3). A track owner may elect continuous rail testing to meet the internal rail inspection requirements, and an electing owner is exempt from §213.113(b) ((a)). Suspect locations must be "accurately field-verified" ((b)(4)). Field verification is due "within 84 hours of the indication" ((e)(1)), or within 36 h for a suspected defect whose §213.113(c) remedial action is A, A2 or B ((e)(2)). An indicated broken rail with separation needs procedures that put adequate protection in place immediately ((e)(3)). A suspect location is not a §213.113(c) defect until it is field-verified, and once verified the §213.113(a) remedial action follows at once ((e)(4)). A location not verified in time takes "the most restrictive remedial action under § 213.113(c)" for its suspected type and size ((e)(5)). A test properly designated and recorded as not for internal-inspection compliance ((c)) is exempt from (e)(1), (e)(2) and (e)(5) ((e)(6)). **(g), the annual report.** "Within 45 days following the end of each calendar year, each track owner utilizing continuous rail testing must provide the FRA Associate Administrator for Railroad Safety/Chief Safety Officer with an annual report" for each segment requiring internal inspection under §213.237 or §213.339. The report gives nine fields: (1) the owner's name; (2) the division and subdivision; (3) the segment ID, milepost limits and length; (4) the track number; (5) the class of track; (6) annual million gross tons; (7) the total stop-and-verify and continuous tests; (8) the total defects; and (9) the total service failures (85 FR 63389, 2020-10-07). FRA's PRA notice of 2026-10-14 (OMB 2130-0010) independently lists "(g) Annual reports to FRA". (CO-9, closed r3: r2's (g) cite rested on a fragmentary LII read.) **DESIGN** (D6 §18.5 continuous-test branch): each indication opens follow-up field-verification work, timed from the indication against its limit and using the same qualified workers and possessions as other §18 jobs. A survey pass is never a fully disposed inspection. The (g) filing and the field verification are separate predicates (below) | These cases follow D6 §18.5 (PO-MOW-1 fixture extension):<br>- restore service after an indication, miss the applicable field limit (84 h, or 36 h for A, A2 or B) and require the (e)(5) pending protection;<br>- an indicated separated broken rail requires immediate protection;<br>- repeat with a properly designated alternate-purpose test ((e)(6)), whose limits do not apply;<br>- a timely field-verification control;<br>- the annual (g) report as its own dated obligation: a year-end with every indication disposed and no filing; a timely filing that omits a required segment; and a complete, timely report (r3, review D item 9). These are FX-MOW-6 (§39.5; run by BD-0231 with FX-MOW-5).<br>A scan-completion-only implementation fails, and so does a reducer that discharges the annual filing from field verification |
| Signal and PTC predicates | §13 Fieldbook (inference prior, a disjunction with an error channel; B4 A-012), §15 Train Sheet (grant set) and §21 Yard Check | **FACT** (eCFR via LII, re-read round 1). §236.0(c)(2), on and after 2012-01-17: a block signal system where passenger trains are permitted ≥ 60 mph or freight ≥ 50 mph, unless "an FRA approved PTC system meeting the requirements of this part for the subject speed" is installed. §236.0(d)(2), on and after 2015-12-31: at ≥ 80 mph a PTC system "shall be installed and operational", unless FRA approval to continue to operate with an automatic cab signal, automatic train stop or automatic train control system is justified to and approved by the Associate Administrator (B4:367–368; C-B4-03). **DESIGN:** one dated predicate set and the scope of any FRA approval are shared by all three consumers. Authorized speed, train type, coverage and continuation facts are carried separately from observed signal fields; an observed crossing field such as `tracksignaled` is evidence about an observation, with uncertainty | An authorized-exception case must not be flagged (PO-REG-7). Test freight at 50 mph, passenger at 60 mph, and the §21 continuation, absent-evidence and scope-mismatch cases (OPEN-REG-12) |
| Operating rules (CROR; GCOR and NORAC modeled) | §15 (authorities) and §16 (plans) consume; Rule Book holds the rule rows | CROR full text published; Nov 17, 2026 version in force [V-S] (R5:311). GCOR and NORAC copyrighted: model, do not redistribute (E096) | Each encoded rule carries pass, fail and unresolved fixtures and a text-policy field (IW I-14) |
| Hazmat routing | §16 (routing constraints) | 49 CFR 172.820 route analyses are SSI and excluded (E093; R5:381) | Only an explicitly synthetic routing rule may exist in Test Track, labeled synthetic; its semantics are OPEN-REG-10 |

**DESIGN · The three §213.237/§213.240 predicates (r4; fresh-eyes fix 7; authored in BD-0284, consumed by BD-0230, fixtures FX-MOW-1…6 run by BD-0231).** BD-0230 requires the three to stay separate and pinned. Each is one `PredicateRef` row of the §213.237 machine's `LawVersion`, and each discharges only on its own evidence; the predicate names are DESIGN, the clauses FACT (rows above).

| Predicate | Trigger and scope key | Clock | Satisfied by | Never satisfied by |
|---|---|---|---|---|
| `us.213_240.e.field_verification` | A continuous-test indication at a suspect location, on a segment whose test is designated for internal-inspection compliance; key (owner, segment, indication). A test designated and recorded under (c) as not for compliance is exempt ((e)(6)) | 84 h from the indication ((e)(1)); 36 h where the suspected defect's §213.113(c) remedial action is A, A2 or B ((e)(2)); an indicated separated broken rail needs protection immediately ((e)(3)) | A field-verification record at the location by a qualified operator within the limit; a verified location then takes the §213.113(a) remedial action at once ((e)(4)) | Scan completion, a later survey pass or the annual report. On lapse the location takes the most restrictive §213.113(c) action for its suspected type and size ((e)(5)) |
| `us.213_237.d.service_failure_notice` | The (a) calculation for a designated segment over the owner's 12-month period exceeds its target; key (owner, segment, period). A lone failure that alone makes the rate exceed the target counts as compliant unless a second occurs in the period ((d)(2)) | 45 days after the end of the period ((a) calculation and (d) notice) | The notice to FRA for that segment and period | The calculation alone, the (d)(1) response or the (e) marking, each of which is its own obligation. A second consecutive miss also opens the (d)(1) response for the area with the greatest number of failures |
| `us.213_240.g.annual_report` | An owner utilizing continuous rail testing in a calendar year; key (owner, calendar year), with the roster of every segment requiring internal inspection under §213.237 or §213.339 | 45 days following the end of the calendar year | One filing record giving the nine (g) fields for every roster segment | Disposing of the last field verification, a filing that omits a roster segment, or a §213.237(d) notice |

**Why the machines live with their owners.** HOS needs crew duty intervals, §213.237 and its §213.240 branch need inspection, indication, field-verification and failure events, and the PTC predicate needs authorized speeds; each lives in the owning crate's event stream. Rule Book owns what must stay consistent across them: the regime rows, their versions, the fixtures and the verdict vocabulary. A rule change is therefore one register update that every owner's fixtures re-test.

### 26.10 Interfaces

| Direction | Counterpart | What crosses |
|---|---|---|
| Out | §22 Tariff | Pricing authorities, FSC and demurrage rows, MRE entitlement and payout schedules, interswitching eligibility and determinations, and a scoped `Applicability` receipt per action and movement (replacing `is_regulated`) |
| Out | §16.9 Trip Plan, §38.3, D8 §27.7 | Border customs `CustomsPredicate`s per crossing, direction and shipment revision, each with its `RuleVerdict` and `CustomsAuthority` (§26.9), for D5 §16.9's `CustomsHold`; §38.3's adapter supplies the evidence, and D8 §27.7's customs channel reports the authority as registered here (r5, fresh-eyes §6 fix 2; CO5-I5-3). BD-0317 (WP-17) authors these rows with §26.9's known answers and statuses (r6, CO5-I6-1 (e)) |
| Out | §20 Extra Board | Canadian duty and rest clause rows (base ss.3.1–10.1 and ss.7.6–7.10) with their expected verdicts (§26.9; r5, fresh-eyes §6 fix 4); r7 (DR P-01): the Mexican `MxCrewRuleProfile` rows (LFT art. 181, arts. 58–69, arts. 246–255, the 2026-05-01 transitories) and the PO-REG-9 fixtures, which §20.4 consumes through an `MxApplicabilityReceipt` |
| Out | D8 §29, §31.7 (I5); D1 §4.2 (I1) | r7 (DR EX-05): each floor row's `LimitBasis`, from which RC-307's message and §29.3's EC-5 row word the kind of limit (G-REG-7) |
| Out | §24 Train Order | `RegimeVersion` bundle citations, regime branches, admissibility of alternatives with repair paths |
| Out | §25 AFE | Admissible branch-line and mandate actions; the dated branch-rights state, permitted next steps and their premises (§26.6–26.7) |
| Out | §29 Interlocking | The release preflight: the current resolved bundle bound to the frozen draft digest, register revision and docket cursor (§26.3) |
| Out | §23 Paymaster | Determinations to recognize (MRE forecast liability, determination, evidenced receipt and due date as separate events under one `Statutory.obligation`; r6); regulatory form definitions |
| Out | §14 Test Track, §11 Waybill | Disclosure rules |
| Out | §13, §15, §16, §18, §20 | Compliance machine rows and fixture specifications with expected verdicts; each owner implements and runs them (§26.1 item 7) |
| Out | §12 Roadbed, §16 Trip Plan (r4; I3 hand-off, D5 §16.6 Rights row) | Co-supplier, with §12, of the frozen evidence behind §12.7's operating-leg witness: the dated regulatory instruments that grant or condition operation (STB trackage-rights and control conditions, CTA interswitching determinations, Mexican concession titles and the scoped ATTRAPI rights of LRSF arts. 36 and 36 Bis, §26.6), each with its `LawVersionId` or `DeterminationRef`, permitted traffic and activity, and validity as a Gauge `ValidWindow` with a basis per endpoint (D3 `ValidSpan`; r6, CO6-I2-4 (b)). Trip Plan consumes it as data; a missing or expired predicate is named in its finding |
| Out | D8 `rule.car_serviceability` (r4) | The freight-car serviceability rows (§26.9), scoped by car, responsible carrier, activity and dated rule version |
| In | §11 Waybill | Source snapshots and digests for register rows |
| Out | §31 Cab | Verbs registered in D8 §31.3 (r4; I5 CO4-I5-5(d)). Owner registry rows (DESIGN): `regime.show` (`read`; a register row with its `LawStatus`, docket cursor and verification history), `regime.audit` (`run`; the T-ECON-11 disposition receipt) and `regime.branch` (`read`; the regime branches and their bases for a card) |

### 26.11 Discriminating experiments

| Test | Discriminates | Expected signal | Potency check | When |
|---|---|---|---|---|
| T-ECON-11 (was B5 T-011) register audit (amended round 3, review D item 8) | Whether the register is current on each published scope | Every enrolled row has a disposition, and every claimed current-use predicate has its verified evidence and a resolved docket cursor. The stale rate is reported by jurisdiction; B5's "at least one stale status per 20 rows at the first audit" is a HYPOTHESIS, not the criterion | Seed Part 1145 as `InForce` (ID-41 planted error); the audit must flag it. Unchanged rule text with a newly recorded unresolved stay must suspend current use. A clean unplanted register can pass | Before M2, then quarterly |
| C-B5-04 status fixtures (PO-REG-2) | Whether law and docket separation holds | Operative rule with proposed repeal is operative; vacated rule with remand pending is not; §11102(c)'s two branches stay distinct; overlapping interim and final rate orders, a stayed order (`LawStatus::Stayed`) and a later correction resolve by valid time and cut. A material stay delivered after approval, and again between preflight and durable send admission, blocks the old draft and preserves its historical replay | Collapse the two types into one enum, or resolve a historical card with a present-day cut, or let preflight reuse the frozen draft bundle: the fixtures must then fail | M1 |
| Inheritance test (PO-REG-3) | Whether a §10707 result can travel | An unrelated claim (switching, contract renewal) cannot read a `ScopedDetermination` | Add a `From` impl in a test build: the compile-fail test must catch it | M1 |
| Compliance fixtures (C-B2-02, C-B6-02, C-B4-03) | Whether the machines encode the provisions the critiques found missing | Each fixture's verdict as specified in §26.9 | Remove the provision (the 45-day notification, the exception), the §213.237(d)(1) response, the §213.240(e) field-verification limit or the (g) filing: its fixture must fail. Attributing the two-year response to (e), or discharging one of the three predicates with another's evidence, must also fail | Before each owner's milestone |

T-ECON-13's Canadian part (part 2: MRE and interswitching known answers, with PO-REG-5's eligibility cases) runs here on Rule Book's pinned determinations. Its row, expected signal, potency check and timing are the §22.12 owner row (ID-56; r4 merged the two rows so the content has one home).

### 26.12 Assumptions

| ID | Assumption | What breaks if false | Measured by |
|---|---|---|---|
| A-REG-1 (new) | A 90-day window plus event-driven re-verification of open dockets keeps cited rows current | Cards cite stale law between audits | Stale-row rate at each quarterly audit |
| A-REG-2 (new) | The selected rules can be encoded as predicates without legal interpretation beyond what a reviewer records | Rule rows carry unreviewed interpretation | Share of rules with `Unresolved` fixtures and reviewer notes |
| A-REG-3 (new) | Counsel review is available before any real effect that depends on a legal predicate | Real regulatory effects stay at EC-0 | Owner action before any real regulatory effect |

### 26.13 Galaxy-brain cards (illustrative unless labeled FACT)

**GB-REG-1 · The MRE payout is a live cash consequence, not a rounding error (EV-021; DR:270; was titled "a binding constraint").**
- **FACT (CTA release of 2025-12-19 on determination R-2025-214; DR:270).** Crop year 2024–25: CN's grain revenue of C$1,454,604,793 was C$5,913,453 below its entitlement of C$1,460,518,246. CPKC's grain revenue of C$1,066,938,687 was C$2,660,250 above its entitlement of C$1,064,278,437, and the release states a five percent penalty of C$133,012 payable to the Western Grains Research Foundation.
- **Arithmetic.** CN was 0.40% under its entitlement. CPKC's excess is 0.25% of its entitlement, so the 5% tier of SOR/2001-207 s.2 applies: penalty 0.05 × 2,660,250 = C$133,012.50, total payout C$2,793,262.50 (s.150(2)). Had the excess exceeded 1% of the entitlement (C$10.64M), the 15% rate would apply to the whole excess.
- **Why it matters for pricing (DESIGN).** Both carriers ended within 0.6% of their entitlements, so a pricing agent on a Canadian synthetic carrier cannot ignore the payout, but it must not treat the entitlement as a hard cap either (§22.8): the entitlement moves with tonnes and haul length, and above it an extra dollar of eligible grain revenue is paid out with a penalty whose rate jumps at the 1% tier.
- **DESIGN · Pricing fixture.** Change eligible revenue alone; then change eligible tonnes and haul distance together with revenue, which recalculates the entitlement. Compare both sides of the statutory penalty tier with a board's optional hard-limit policy.
- **FACT (CTA 2025–26 annual report, read round 2).** "CPKC was required to pay penalties totaling $2,793,262" (R-2025-214). The report's Table 1 matches the release figures. The release itself prints the penalty without cents and gives no total.
- **Known-answer use.** PO-REG-4 recomputes both entitlements when the A–F inputs are pinned, and the payout from the regulation. The release, the formula and the order carry separate receipts: the published C$133,012 and C$2,793,262 sit beside the formula's C$133,012.50 and C$2,793,262.50. The underlying order was not retrieved, so its rounding basis and the amount actually due stay unverified until the order is read (OPEN-REG-2).

**GB-REG-2 · A predicate that must not travel (C-B5-04).**
- **Set-up (illustrative).** In a gym rate case, carrier X proves R/VC = 150% on shipper Y's lane. The engine returns `NoMarketDominance` inside that proceeding.
- **The tempting error.** A pricing card for Y's contract renewal, or a switching-petition card for Y, cites "the lane is not market-dominant".
- **What the types do.** The result is a `ScopedDetermination` bound to that rate proceeding. Neither card can read it; the compile-fail test proves it (PO-REG-3). The renewal card prices on C3 and shipper alternatives (§22). The switching card evaluates §11102(c) on its own branches.
- **Intuition.** A legal result is an answer to one question in one proceeding.

### 26.14 Guards, proof obligations, gates and kills

| Guard | Condition | Action |
|---|---|---|
| G-REG-1 (was B5 G-MONEY-7) | A current-use card cites a `RegimeVersion` verified more than 90 days earlier or with an unresolved material docket event, or cites a non-operative law without a `Hypothetical` regime branch. A historical card that binds anything other than the archived cut visible to its principal | Refuse |
| G-REG-2 (new, B5 §9.9) | A gym action that no resolved bundle of operative instruments and findings grants (`Applicability::Applies`), outside a labeled hypothetical branch | Refuse the action; return the missing premises |
| G-REG-3 (new, C-B5-04) | A `ScopedDetermination` consumed outside its proceeding | Type error; refuse where a type check cannot reach |
| G-REG-4 (new, E096) | `ModelOnly` rule text in any published artifact | Refuse publication |
| G-REG-5 (new, E093) | SSI, hazmat route analyses or confidential waybill content at ingest | Refuse at ingest |
| G-REG-6 (new, C-B6-02) | A compliance verdict computed from expected hazard instead of realized events | Refuse |
| G-REG-7 (new r7, DR EX-05) | A rendered reason, card or register-derived text presents a `ProjectExclusion` as a statutory prohibition, or a floor row with no `LimitBasis` | Refuse the rendering; cite the row's `limits` (PO-REG-10) |
| G-REG-8 (new r7, DR P-01; ID-10 as amended r7; ID-58 (b)) | A scenario rule replaces an applicable statutory baseline row in a Mexican profile that claims legal scope, or a `LegalScope` profile is used while its receipt lists a missing `MxLegalPremise` | Refuse with RC-415 (D5 §20.4) and show the missing premises. The receipt stays `Unresolved`, and the run may continue only as a labelled synthetic profile (ID-10 default) |

| PO | Statement | Verification |
|---|---|---|
| PO-REG-1 (B5 PO-REG-1) | Every row has a source URL, retrieval date, digest and verification history; every current-use citation has a status verified within 90 days and a resolved docket cursor; every historical citation binds its archived cut | Register audit (T-ECON-11); a historical card replayed after a later vacatur keeps its original bundle |
| PO-REG-2 (new, C-B5-04) | The resolved law status and valid interval decide operation. Historical replay uses the frozen cut. Release preflight binds a current resolved bundle to the draft under §29 (§26.3). Fixtures pass for an operative rule with proposed repeal, a vacated rule with remand pending, and §11102(c)'s two branches | Fixture suite, plus overlapping interim and final rate orders, a stayed order (`Stayed`), a later correction visible only at a later cut, and a site-specific approval offered for the wrong movement. Deliver a material stay after approval, and again between preflight and durable send admission: both block the old draft and preserve its historical replay |
| PO-REG-3 (new, C-B5-04) | No claim, card or engine outside a proceeding can read that proceeding's `ScopedDetermination` | Compile-fail tests; API lint |
| PO-REG-4 (was B5 PO-MONEY-5) | The MRE engine resolves eligible movements and charge lines (s.147, s.150(3)–(5)), reproduces CTA's 2024–25 CN and CPKC entitlements from pinned A–F inputs (§26.6; SRC-CA-015, admitted by BD-0203, r6b), and computes the SOR/2001-207 payout (excess, tier and penalty) | Known answer (T-ECON-13), plus a mixed invoice: included linehaul, evidenced excluded demurrage, a rebate and a dispatch payment, each with its distinct statutory treatment. Keep the tier cases at the entitlement, exactly 1% excess and just above 1%, and the volume-and-distance change that moves the entitlement. Exercise the Tariff and Paymaster consumers; a gross-invoice-total mutant must fail in both |
| PO-REG-5 (was B5 PO-MONEY-6; extended r4, review D item 7) | Reproduce the pinned R-2025-197 interim amounts (SRC-CA-014, admitted by BD-0203, r6b) and a pinned historical Prairie extended-zone amount, with eligibility resolved before rate execution. Radial eligibility and the track-distance zone are evaluated from separate typed distances (§26.4) | Known answer (T-ECON-13 part 2). Keep s.127(4) deeming, an s.129 exclusion, the s.134(2) distance limit, a change of operative order, an otherwise eligible long-haul movement with only its first-30-km component (a typed full-rate gap and no payable amount) against the same movement with a complete operative order and rate (r6, review D item 6), the zone 4B case (28 km radial, siding wholly 43 km by terminal-carrier track, where swapping the distances must change or refuse the result), the adjacent zone 4A case (a 39–43 track-km siding reaches 4A; centroid-only and far-end-only implementations fail; r5, CO5-I2-5 (a)), a radial interval straddling 30 km and a deeming order for a different shipper (mirrors D3 PO-NET-17, whose M0 run uses the §26.4 stub set). Add the same eligible 100 km Prairie relation immediately inside and outside the 2023-09-20 to 2025-03-20 interval, an interchange outside the covered provinces, and a simulated restart with access but no rate determination. A stale extended-zone table or a bill used as operative law must fail (BD-0203) |
| PO-REG-6 (B5 §9.9) | Kernel code never branches on jurisdiction | Lint over `frr-kernel` |
| PO-REG-7 (new, C-B4-03) | The PTC predicate does not flag an authorized §236.0(d)(2) exception case | Fixture |
| PO-REG-8 (new) | Mirror outputs never contain a field its rule marks `Omitted` (for example, PUWS routing) | Mirror schema test; the causality perturbation test of §27 |
| PO-REG-9 (new r7, DR P-01) | A Mexican crew assignment resolves a composed `MxCrewRuleProfile`, never the rail chapter alone. Its `MxApplicabilityReceipt` cites every row it relies on, and an unread premise leaves it `Unresolved` | The §26.9 Mexican composition fixtures (1)–(5), the green control and the `rail-chapter-only` mutant. M1 with §20's HOS fixtures (GATE-REG-3); §20.4 runs them (I3). Bead BD-0360 (WP-17, Rule Book v0; upstream BD-0087 and BD-0088), upstream of GATE-REG-3's BD-0121 (r7, CO7-I6-4 (b) (7); CO7-I4-7 (7)'s WP-40 and BD-0206 are M2 work) |
| PO-REG-10 (new r7, DR EX-05) | Every register row that states a limit names its `LimitBasis`, and a rendered reason for an unavailable act is derived from it | Each NONGOAL-01 act in D1 §4.2's table resolves to `ProjectExclusion` plus its floors' kinds. A renderer that words any act as "prohibited by law for software" fails (mutant `exclusion-as-prohibition`), as does a floor row with an empty `limits`. Green control: the PTC data act renders "this project's exclusion; PTC requires certification before revenue service". M1 (BD-0360) |

| Gate | Threshold (TARGET) | When |
|---|---|---|
| GATE-REG-1 (was B5 GATE-REG-01; pass condition defined in round 3, review D item 8) | T-ECON-11 files one disposition per enrolled row; every released current-use predicate satisfies G-REG-1; and both mutants are caught (the planted stale status is flagged, and unchanged text with an unresolved stay suspends current use). The receipt reports the blocked scopes and the stale-rate denominator for KILL-REG-1. **Pass:** Rule Book versions are admitted. **Fail:** no regulatory output that cites a blocked scope; independently admitted rows and evidence packs stay releasable at their declared scope (MF-10, G-ECON-9; r4 scoped the held register text "No regulatory output" to the receipt's blocked scopes) | Before the first affected M2 regulatory output, on its cited register revision (BD-0208; r6, CO5-I6-1 (c), matching D10a §40.3; was "Before M2") |
| GATE-REG-2 (regulatory half of B5 GATE-T13) | Separate dispositions for PO-REG-4 (MRE) and PO-REG-5 (interswitching), each covering its payout-tier or eligibility boundaries and its applicable pricing and posting consumers. PO-REG-5's disposition consumes BD-0206's `PO-EPI-3` Canadian continuation receipt (§26.4; D2 §6.4, r6, CO6-I1-7 (b)). An output that uses an engine needs that engine's passing disposition (§22.10 dependency rule; E068 via B5; round 0 required both before any public regulatory-intelligence output). The M0 stub set and its M1 rerun (BD-0310) keep their own PO-NET-17 receipts and are not GATE-REG-2 evidence (§26.4) | M2 (BD-0208 after BD-0206; r6, review D item 9; was "M1–M2") |
| GATE-REG-3 (new) | Each compliance machine's fixtures pass before its owner's milestone: HOS and PTC predicate by M1, §213.237 by M3 (spine §9). §213.237 carries its §213.240 branch wherever a scenario's owner elects continuous testing; an unimplemented applicable branch stays unqualified (D6 §18.5). Rule Book supplies the fixture specifications; each part closes only when its owner's machine runs them (§26.1 item 7). The HOS part therefore waits for §20's machine. The fixtures are FX-MOW-1…5 for §213.237 and §213.240, FX-MOW-6 for the (g) annual report (§39.5; the three predicates of §26.9), and the PTC exception fixture. **Fail:** the owner milestone is blocked for that machine | M1, M3 |

| Kill | Trigger | Consequence |
|---|---|---|
| KILL-REG-1 (new) | More than 1 in 10 rows stale at two consecutive quarterly audits for one jurisdiction | That jurisdiction's window shortens to 30 days, and its public regulatory-intelligence output is suspended until an audit passes |

### 26.15 OPEN items

| ID | Item | Owner | Decision rule | Default |
|---|---|---|---|---|
| OPEN-REG-1 (was B5 OPEN-3) | Rate-reasonableness methodology status (stand-alone cost, simplified procedures, final-offer rate review) and the revenue-adequacy method | Rule Book | Read the STB pending-proceedings report, 2Q 2026 | Screening only |
| OPEN-REG-2 (was B5 OPEN-4) | Clustering of MRE outcomes across years, and the decision value of a tighter voluntary policy limit (the penalty size is now FACT, SOR/2001-207 s.2). Also (round 2) the CPKC 2024–25 order's rounding basis and the amount actually due (published C$133,012 and C$2,793,262 against the formula's C$133,012.50 and C$2,793,262.50) | Rule Book | Check comparable CTA determinations and evaluate attainable scenarios under the verified payout rule. Read the R-2025-214 order | Use the regulation for payout; mark any clustering hypothesis as unqualified; keep the published, computed and due amounts as separate fields |
| OPEN-REG-3 (was B5 OPEN-11) | Whether interswitching redetermination can change 2026 rates retroactively, and the final 2026 determination after 2025 FCA 184 | Rule Book | Read CTA determination R-2025-197 and the final 2026 determination when issued | Prospective only; historical and redetermined amounts kept distinct |
| OPEN-REG-4 (was B5 OPEN-2) | Part 1333 applicability fixtures and carrier-specific demurrage calendars, notice, credits and dispute terms (Part 1333 itself is now read and seeded, §22.8, §26.3) | Rule Book and Tariff | Register the dated eCFR text and the effective governing instrument and run PO-ECON-11; carrier terms from admissible carrier tariffs and authorized partner records (OD-11; E093 excludes portal scraping) | Part 1333 rows seeded; synthetic closed loop and scoped public workpapers; unresolved payer or charge premises remain visible. M1 runs PO-ECON-11 on the synthetic calendar default of §22.8.1's instrument book, so only real carriers' terms wait for M2 (r5; fresh-eyes §1.2 item 9) |
| OPEN-REG-5 (new; narrowed r5) | EP 661 original decision text, including whether it addresses contract traffic explicitly. (The movement-basis condition is now FACT from the Sub-No. 2 notice, 84 FR 46602, §26.5) | Rule Book | Read the original decision itself | Rules as summarized in EV-022, 72 FR 45384 and 84 FR 46602; G-ECON-5 enforces the three §26.5 predicates |
| OPEN-REG-6 (was B5 OPEN-5; narrowed r5, review D item 8) | Concession duty's title, effective fiscal version (any reform after DOF 07-11-2025), exact revenue perimeter and any period adjustments under the §26.6 art. 232-B baseline. PTU, operative tariffs and catalogs, and the final findings and implementation orders by route and product remain open. Round 1's question of which body acts as "the authority empowered in matters of economic competition" is closed in round 2: the CNA (§26.4) | Rule Book with Roadbed and Tariff | Verify the applicable title, fiscal text, calendar and covered revenues. Register the CNA succession and IEBC-003-2023 from the DOF and verify finality, scope and effectivity in each actual instrument. Test a title right, a product outside its scope, a competition finding awaiting an order, and an effective tariff supersession | Dated public instrument evidence and bounded decision economics. Use the registered duty schedule on supported scope, with unresolved title or revenue premises visible. MXN certification follows GATE-FA-3 |
| OPEN-REG-7 (was B5 OPEN-7) | Branch-exit docket, title, exemption and completion fixtures (was "railbanking and OFA mechanics as action semantics"; 49 CFR 1152.27 and 1152.29 are now read, §26.7) | Rule Book + AFE | Register the primary instruments under §26.6–26.7, reading 16 U.S.C. 1247(d) and 49 U.S.C. 10903–10904 themselves. Rehearse the dated transitions on public dockets and synthetic cases | Show the supported next step and its date. Leave any transition with unresolved premises unranked (round 0: actions disabled) |
| OPEN-REG-8 (new; due M3 with WP-50 from r5, was M2) | Canadian duty and rest rule fixtures (the primary instrument is now read: Transport Canada, Duty and Rest Period Rules for Railway Operating Employees, freight effectivity by part, §26.9); CTA level-of-service and final-offer arbitration | Rule Book + Extra Board | Register the provisions by effectivity and role for §20 (r5: the base clauses ss.3.1–10.1 and ss.5, 7.2–7.3 and 7.6–7.11 are now read and registered as clause rows with known answers, plus the business-calendar and 08:00 reading rows, §26.9); read the CTA level-of-service and final-offer instruments. **Milestone (r5, CO5-I3-4 (b); D5 §20.4).** M1 runs no Canadian law: BD-0115's and PO-DET-2's cross-border cases run on `RegimeScope::Synthetic { shaped_on: Some(Ca) }` with no legal claim, and the admitted Canadian rows run under GATE-CREW-4 at M3 after BD-0233, so the M1 exit never waits on WP-50 (App. D row: I6) | Canadian duty and rest registered, fixtures with §20; level of service and FOA not modeled |
| OPEN-REG-9 (new, C-B5-04) | Adjudicatory applicability and fixtures for §11102(c)'s competitive-service branch (the statutory text is now read, §26.4) | Rule Book | A supported proceeding-scoped finding | Unresolved until a finding is supported |
| OPEN-REG-10 (new) | Semantics of any synthetic hazmat routing rule in Test Track | Rule Book + owner | Owner confirms OD-06 scope; no real SSI | No routing rule |
| OPEN-REG-11 (new; amended r7, DR P-01) | Mexican operating rules and duty and rest provisions. The rail chapter (arts. 246–255), art. 181 and the general provisions of arts. 58–69 are read, and so are the 2026-05-01 transitories (§26.3). The open parts are: the units and phasing questions of the transitories (art. 68's extension; daily distribution of the phased overtime); SCJN thesis 242875 and any other interpretation of traincrew effective time; collective-agreement terms; and any instrument-specific operating rule. (Was "sets no numeric duty or rest limit (round 3, §26.3), so the open part is any instrument-specific rule") | Rule Book (§20.4 consumes) | Reviewed primary text of each interpretation and agreement (IW I-14) | ID-10 (amended r7): the scenario rule as data, labelled synthetic. A `LegalScope` profile is the composed `MxCrewRuleProfile` over the read rows. One relying on an unread row is `Unresolved` and refused with RC-415, and an assignment with no rule loaded is refused with RC-406. No universal numeric cap |
| OPEN-REG-12 (new, C-B4-03) | Evidence binding an applicable §236.0(d)(2) continuation approval to the cited territory and operating conditions (the exception's wording is now read, §26.9) | Rule Book + Fieldbook | Register the dated eCFR predicate, the approval and its operating scope, and run PO-REG-7 | Scoped synthetic approval fixtures; missing documentary premises remain unresolved |

<!-- DRAFTER NOTES (D7)

CONFLICTS BETWEEN SOURCES (for D10)
1. Codenames. B5 named its own subsystems (Manifest, Ladder, Interlocking, Tariff Bureau, Scoreboard, Clearing, Mirror). The spine wins; crosswalk in §22. B5's "Interlocking" (value and capital) is unrelated to §29 Interlocking (authority).
2. Effect-class numbering. Spine §6 reads "EC-0 read … EC-5; movement is absent". B3:835–846 makes EC-5 the absent movement class and names corporate acts Ec6CorporateStrategic. D7 uses B3's variant names (§24.7) and leaves the numbering to §29.
3. execution_authorized. B3:799 computes it in Interlocking from a verified release; B5 §9.7 and mining hard-wire it false. D7 puts no authorization field on the card at all. Resolved by ID-20 (round 1, D10b H.2.3 row 37): the computed flag lives on the Cab envelope (§31), set only by `frr-authz` (§29) from a verified release (§24.1, §24.3, PO-DEC-7). §29 must confirm.
4. Accounting truth (CF-06). B2:653–655 (one summary per period), B6:702–706 (maintainer in the key) and B3:963 (internal double-entry truth ledger; B3 KILL-FA-GYM) are superseded by the CF-06 design in §23.4: truth cash stream plus a pure projection, with one Paymaster contract. D8 (§27–§28) must not bring back a double-entry ledger in training.
5. Upstream ask priorities. R3 §3.6 ranks statistical units and Custom dimensions P0; B5 §9.11 ranks them P1 and P2 for rail. D7 follows B5 (FD-FA-RAIL-4, -13). Resolved by ID-22 (B5 wins); MF-7's asks (MXN at P0; carrier party kind, car-hire and interline document kinds, and cross-book translation at P1 by §23's judgment) are in §23.11.
6. Test IDs. B5 T-001 (corridor counterexample) is not spine T-001 (Train Sheet throughput spike). Resolved in round 1 under ID-23 and App. B.5 (D10a §40.6 row 29): D7 now writes T-ECON-n with "(was B5 T-0nn)" provenance at each use (n kept; T-012a → T-ECON-12a); the spine's T-001 is T-KERN-1. App. B.5 lists only T-ECON-2, -5, -9, -11; D7 also uses T-ECON-1, -4, -6, -7, -8, -10, -12a, -12b, -13 and -14, which App. B.5's owner should add.
7. B5 A-002 prints 0.2–57 core-years; it recomputes to 0.57–57 (GB-FA-1).
8. EVPI. B5's and B7's $1.75M is correct with the unrounded pair value ($26.38M); B7's 0.1405 threshold uses the rounded $26.4M (0.1413 unrounded). The conclusions do not change (GB-DEC-1). Round 1 (review D item 5): GB-DEC-1 now uses $26.38M throughout (threshold 3.50/24.77 ≈ 0.1413, first positive EVSI above a ≈ 0.8587, break-even ≈ 0.8910); the round-0 table mixed 3.48 with 24.77.
9. Branch prospect option. B5's "≈ $12.0M under Retain or Sell" holds for the network total only. The Class I's share under Sell is $7.7M. Sell still wins, 27.4 to 23.0 (GB-CAP-3).
10. FA revision. R3 and B5 checked FA at 86f817fa; D7 rechecked at b91345bc. RegulatoryForm is now at regulatory.rs:32–39 (R3 said :31; B5 said :29–37). Round 1 re-read the §23 FA facts at 47a8b993; unchanged.
11. Mining G-BULL-2 accepts a non-self-sourced document OR a review. G-FA-3 requires both for real books (deliberate; Why in §23.5.2).
12. PO-ECON-10 (was B5 PO-GYM-1, no cross-firm leakage) duplicates §27's leakage PO; dedupe. Resolved by ID-25 (D10a §40.6 row 20): PO-ECON-10 is tombstoned → PO-GYM-15, and Tariff's T-ECON-12a perturbation is one of its verifications.
13. Mirror. B5's KILL-MIRROR-1 belongs to §14 Test Track (re-key there). §26.8 owns the disclosure rules only.
14. The `prospect` module in `frr-demand` has no crate of its own in spine §8 (IW I-13 calls it frail-prospect).
15. ID prefixes. Guards (G-<AREA>-n) and assumptions (A-<AREA>-n) are not in the spine §6 scheme; D7 uses them (mining pattern). Add them to the scheme or re-key.
16. GATE-DEC-2 (was mining GATE-HELM-01, an M1 gate there) is M2, because spine §9 puts Tariff and AFE cards in M2.
17. IW cut I-17 (demurrage audit), but B8 §4.3 makes billing audit a synthetic closed-loop task. D7 follows B8.
18. Split B5 IDs. GATE-T13: US part GATE-ECON-4, Canadian part GATE-REG-2. GATE-FA-1 (US) and GATE-FA-2 (CA) (was GATE-FA-01). KILL-FA-1: KILL-FA-1 (throughput, per jurisdiction) and KILL-FA-2 (MXN), per C-B5-03.
19. B5 §9.9 listed Part 1144 as `Proposed{EP 788 repeal}`. It is operative with a ProposedRepeal docket action (C-B5-04; §26.3).
20. FA caps a CloseRun at 16 tasks (verbs.toml:179); R3 §3.4 lists about 20 railroad close tasks (OPEN-FA-5).
21. Spelling. The spine itself writes "colours" and "Licence lanes"; D7 uses American spelling (color, license, program) per spine §4.

ITEMS NOT ANCHORED (labeled HYPOTHESIS, OPEN, DESIGN or TARGET in the text)
- Rule 11 applicability, segment validity and dispute semantics (the billing-segment pattern itself is FACT from CN and Railinc public pages since round 1); car-hire rate granularity; haulage and trackage-rights fee bases (§22.9).
- KPI gaming actions (HYPOTHESIS until the foil suite runs). Public analogs for employee counts and fuel gallons; train length is not in the EP 724 list (§23.9).
- In-transit revenue method; depreciation-study cadence; KCSM functional currency; IFRIC 12; USOA and R-1 schedule numbers (OPEN-FA-6, -7).
- Read and anchored in round 1 (no longer unanchored): the §11102(c) text (OPEN-REG-9 now covers adjudicatory applicability only), the §236.0(d)(2) exception wording (OPEN-REG-12 now covers approval evidence), Transport Canada's duty and rest effectivity (OPEN-REG-8 now covers fixtures), the MRE penalty (SOR/2001-207; OPEN-REG-2 now covers clustering), Part 1333 (OPEN-REG-4 now covers carrier terms), and LRSF arts. 35–36 Ter, 40, 46–47.
- Still unanchored: CTA level-of-service and final-offer arbitration (OPEN-REG-8); Mexican interpretations, collective-agreement terms and instrument-specific operating rules, plus the transitories' unit and phasing questions (OPEN-REG-11; r7: LFT art. 181, arts. 58–69 and the 2026-05-01 transitories are now read); SCJN thesis 242875 (bot challenge, r7); concession duty, PTU and operative Mexican tariffs (OPEN-REG-6); hazmat synthetic-rule semantics (OPEN-REG-10); EP 661 full decision text (OPEN-REG-5); rate methodologies and revenue adequacy (OPEN-REG-1); the statutory text of 16 U.S.C. 1247(d) and 49 U.S.C. 10903–10904 (OPEN-REG-7); the R-2025-214 date (17 or 19 Dec 2025) and the final 2026 interswitching determination (OPEN-REG-3); the R-2025-214 order's rounding basis and the amount due (OPEN-REG-2). Round 3: the official uscode.house.gov text of 49 U.S.C. §§10709 and 11101(e) (read on the LII mirror only; I5's fetch returned 404); dof.gob.mx itself for the ATTRAPI decree date (I5's fetch failed TLS; the date rests on SIDOF); Part 228 beyond §228.19; any dispositive CNA instrument in IEBC-003-2023 (none located). The IEBC-003-2023 extract's DOF date is now anchored (below).
- Read and anchored in round 4 (R4_integration_I4, 2026-11-28): Transport Canada "Extended interswitching" page; Budget Implementation Act, 2023, No. 1, ss.436–451 (Justice Laws); Bill C-39 first-reading text cl. 208–214 and LEGISinfo; 49 U.S.C. §10904 (USCODE-2023 PDF); 49 CFR 1152.27(i)–(j) (CFR 2025); RMF 2026 rules 2.7.7.1.1, .1.2, .1.5 and RGCE 2026 rule 1.9.11 (SAT PDFs); 49 CFR §215.9 (GovInfo CFR 2025); Transport Canada Freight Car Safety Rules Part I §4; NOM-006-ARTF-2023 §§2.9.6–2.9.7.4 (SIDOF). Refused or failed, not worked around: otc-cta.gc.ca (ECONNRESET, TLS), a mcmillan.ca PDF (403).
- Read and anchored in round 3 (R3_integration_I4, 2026-11-28): SOR/88-41 ss.2–7 (Justice Laws); CTA ss.141–146.1 and Schedule I; CTA s.126 (Justice Laws, Act current to 2026-11-12); 49 CFR 1152.27 and 1152.29, 213.240 (CO-9 closed) and Part 1333 §§1333.1–1333.5 (GovInfo CFR 2025 annual edition); 49 CFR 228.19 (GovInfo 2025); FRA's 2026-10-14 PRA notice (OMB 2130-0010); 49 U.S.C. §10709(c)(1), (c)(2) and (f) and §11101(e) (LII mirror); LRSF arts. 11, 21, 36 Ter, 46 and 47 and the DOF 2025-07-16 decree's transitorios Primero and Segundo (diputados.gob.mx); the ATTRAPI creation decree, dated 2025-12-31 and published 2026-01-13, with transitorios Primero, Tercero, Cuarto, Quinto, Sexto, Octavo and Décimo Segundo (SIDOF 5778237); DOF No. 029/2026 of 2026-02-05 (the IEBC-003-2023 extract, 1,768 of 1,772 markets); the CNA investigation index and the CNA list notices published 2026-11-18; LFT arts. 246–255 (texto vigente, last reform DOF 2026-05-14).
- Read and anchored in round 2 (R2_integration_I4): CTA ss.141–146, 147, 149 and 150(3)–(6); the CTA 2025–26 annual report's C$2,793,262 total; 49 CFR 1152.27 and 1152.29 (LII); LRSF arts. 14, 18, 20, 21 and the art. 36 length rule (initial-title kilometres count; r6: in the ceiling, per the CNA's Cuadro 139, §26.4); the CNA succession (DOF 2025-10-27) and the IEBC-003-2023 preliminary opinion of 2026-02-03 (DOF extract), which closes round 1's "current competition authority" question; FA `rust-toolchain.toml` (`nightly-2026-08-31`) and `settlement_group.rs:39–58` at `47a8b993`.
- The train-order historical analogy (§24.1, HYPOTHESIS as history).
- Grant terms (CRISI/RAISE [U]); UP–NS branch names (DESIGN); 49 CFR 1152.50 class exemptions (R5 §9, search mechanics [U]).
- New TARGET thresholds proposed here: exact-case regret ≤ 2%; Kendall τ ≥ 0.9 for terminal-proxy admission (with the same top choice and a decision-preserving error bound, §28.4's single rule); forced-bundle size ≤ 5; ≥ 10 exact cases per decision class; 1-in-10 stale-row kill; the 200-binary MIP target counting portfolio, linking and recourse binaries together (round 1).
- Compute figures are HYPOTHESIS under MF-4 and ID-44: A-CAP-1's 585 core-s per portfolio, the §25.6 budget table, C3's illustrative affordability arithmetic (§22.4.2) and FA throughput (KILL-FA-1, FA-RAIL-ACC-16).

IDS TO REGISTER (gate register and Appendix B crosswalk)
§22 Tariff: G-ECON-1..9 (1–6 were B5 G-MONEY-1..6). PO-ECON-1..13 (1–4 were PO-MONEY-1..4; 5 was PO-MONEY-7; 6 was PO-VAL-1; 10 was PO-GYM-1). GATE-ECON-1..9 (1 was GATE-COST-01; 2 was GATE-CRN-01; 3 was GATE-DEMAND-01; 4 was GATE-T13, US part). KILL-ECON-1 (was KILL-COST-1), KILL-ECON-2 (was KILL-CRN-1), KILL-ECON-3. A-ECON-1..7 (1 was A-001; 2 was A-004; 3 was A-005; 4 was A-007; 5 was A-008). GB-ECON-1 (was GB-2), GB-ECON-2 (was GB-1), GB-ECON-3 (was GB-4), GB-ECON-4, GB-ECON-5. OPEN-ECON-1..8 (1 was OPEN-1; 5 was OPEN-10; 6 was AN-005; 8 was B5 §10).
§23 Paymaster: G-FA-1..9 (1 was G-RAIL-FA-1). PO-FA-1..10 (1 = B5 PO-FA-1; 7 was PO-VAL-3). GATE-FA-1 and -2 (were GATE-FA-01, US and CA), GATE-FA-3, GATE-FA-4 (was GATE-KPI-01), GATE-FA-5..7. KILL-FA-1 (was KILL-FA-1, throughput half), KILL-FA-2 (MXN half), KILL-FA-3. A-FA-1 (was A-002), A-FA-2..4. GB-FA-1..3. OPEN-FA-1 (was OPEN-8), OPEN-FA-2..7. FD-FA-RAIL-1..16. Acceptance tests FA-RAIL-ACC-01..17. Monitor: the Goodhart monitor (was B5 M-KPI-1) needs an ID in the monitor scheme.
§24 Train Order: G-DEC-1..7 (were mining G-HELM-1..7, lifted by B5), G-DEC-8..10. PO-DEC-1..3 (were mining PO-HELM-1..3), PO-DEC-4 (was PO-PUSH-11), PO-DEC-5 (was B5 PO-VAL-2), PO-DEC-6..8. GATE-DEC-1 (was mining GATE-HELM-02), GATE-DEC-2 (was GATE-HELM-01, at M2), GATE-DEC-3. KILL-DEC-1. A-DEC-1..3. GB-DEC-1. OPEN-DEC-1..3.
§25 AFE: G-CAP-1..7. PO-CAP-1..8 (PO-CAP-1 is the permanent serial-chain fixture). GATE-CAP-1 (was GATE-CAP-01, amended), GATE-CAP-2 (was GATE-CAP-02, amended), GATE-CAP-3. KILL-CAP-1 (was KILL-CAP-1, amended), KILL-CAP-2. A-CAP-1 (was A-003), A-CAP-2 (was A-006), A-CAP-3, A-CAP-4. GB-CAP-1 (was GB-3), GB-CAP-2, GB-CAP-3 (B5 §9.7 branch example). OPEN-CAP-1 (was OPEN-9), OPEN-CAP-2 (was OPEN-6), OPEN-CAP-3, OPEN-CAP-4.
§26 Rule Book: G-REG-1 (was G-MONEY-7), G-REG-2..6. PO-REG-1 (B5 PO-REG-1), PO-REG-2, -3, PO-REG-4 (was PO-MONEY-5), PO-REG-5 (was PO-MONEY-6), PO-REG-6..8. GATE-REG-1 (was GATE-REG-01), GATE-REG-2 (GATE-T13, Canadian part), GATE-REG-3. KILL-REG-1. A-REG-1..3. GB-REG-1, GB-REG-2. OPEN-REG-1 (was OPEN-3), -2 (was OPEN-4), -3 (was OPEN-11), -4 (was OPEN-2), -5, -6 (was OPEN-5), -7 (was OPEN-7), -8..12.
Round 1 additions (R1_integration_I4): G-ECON-10 (charge without a resolved authority receipt); GATE-ECON-10 (MF-10 label audit, minted in D10a App. B; row added to §22.15); PO-ECON-10 tombstoned → PO-GYM-15 (ID-25); FA-RAIL-ACC-18 (ambiguous and multipart outcomes); G-DEC-11 (anticipative recourse); G-CAP-8 (real-corridor ranking without GATE-CAP-4); G-CAP-9 (scenario-indexed stage-gate recourse); GATE-CAP-4 (proposed, R006 via ID-48; §40 must register it and link WP-57); T-ECON-1, -2, -4, -5, -6, -7, -8, -9, -10, -11, -12a, -12b, -13, -14 (ID-23 re-key of B5 T-0nn).
Round 2 additions (R2_integration_I4): no new or retired IDs. The changes are new types and expanded rows under existing IDs:
- §23.4.1: the UsageEvent → priced TypedEvent → cash contract; TypedEvent closed at 13 variants; Fuel priced per locomotive-keyed usage event and summarized by `train` attribution (FuelAttribution, FuelCostCentreRule, CostCentreRef; I3 hand-off 1); CashTransferRef, CashApplied, SettlementAllocation and ResolutionReason; PaymentTerms.
- §23.4.2: PolicySet, StatementLine, OpenItemRollForward and UnsupportedTreatment.
- §23.4.3: AccountFamily registry row and the posting-family map.
- §23.5.1: the "Why a subprocess" paragraph.
- §23.9: `frr-ledger::metric` and the bridge factor structure.
- §24.3: AdmissibilityReceipt and AlternativeValuation.
- §24.5: Weighting.
- §25.10: TerminalReferenceBasis.
- §26.3: LawStatus::Stayed.
- §26.3 and §26.4 (I2 hand-offs): ClauseEntry, CodeList, CodeEntry, TrackClassCode and ScopedRuleReceipt, plus MeasuredDistance and RirZone (`AccessRemedy::Interswitching` splits `km` into radial and track distances).
- §26.3, §26.9, §26.11 and GATE-REG-3 (I3 hand-off 2): the §213.237 row carries paragraph-level attributions aligned with D6 §18.5 (the two-year response is (d)(1); (e) is marking), and a new §213.240 continuous-testing row and seeded register row. No new IDs; the fixtures sit under the existing compliance-fixture row and GATE-REG-3.
Round 3 additions (R3_integration_I4): no new or retired IDs. The changes are new types and expanded rows under existing IDs:
- §22.3: the commercial-identity table (PartyId, ShipperSiteId, RailroadId with CarrierBinding, QuoteRef/RfqId, ShipmentId, ChargeId, InterchangeId, HandoffLineageId, HandoffAttemptId, InterchangeAgreementId, SettlementId); `CarrierId` retired; `BoundKind` → `LocalBoundKind`.
- §22.8.1 (new subsection): ShipperMessage, CarrierReply, Rfq, QuoteOffer, CarRequest, ShippingInstructions, ShipDestination (`frr-demand::message`); Quote, ShipmentId, ShipmentRecord (`frr-econ`); the M1 pricing components and the crate edges.
- §22.9: CustodyTriggerRef, CommercialTrigger, BillableOccurrence, SettlementTerms, ClearingRef, SettlementStatement, SettlementLine, SettlementDigest; `CommitmentState` retired in favour of §16.9's machine.
- §23.4.1: PricingInput, SupplyReceipt, FuelFlow, `Recognized.opens`, `price_episode`, `price_call_exposure` (the §29.7 crew-call ℓ), `StatutoryFlow::BranchDiscontinuanceCompensation`. §23.4.2: `PolicyKind::FuelInventory`; `PartyRef` → `FaPartyRef`. §23.6: `PendingPair.digest: SettlementDigest`. §23.9: the symmetric arithmetic OR bridge. §23.16: PO-FA-1's fuel fixture, PO-FA-7's threshold, PO-FA-9's zero-expense fixture, GATE-FA-6's citations.
- §24.13: GATE-DEC-1 made executable (TARGET exact points and binomial criteria). §26.11 and §26.14: T-ECON-11 and GATE-REG-1 pass conditions.
- §24.3: StudyLawValue, StudyWitness, StudyOutcomeRef; `InformationOption` re-shaped. §24.5: StageInformationSet. §25.5/§25.7: `PortfolioValueOracle::value` takes the stage-gate recourse policy; PortfolioEval re-shaped.
- §26.3: register rows for SOR/88-41, CTA s.126, the §§10709/11101(e) LII reads, the Mexican agency transition, LFT arts. 246–255 and §228.19; the audit's denominator and status-evidence rules. §26.4: the interswitching receipt-to-settlement design (CO3-5). §26.6–§26.7: branch-exit legal clocks and cash obligations (US, CA, MX) with fixtures; Mexican registrant roles and art. 47 scope. §26.9: the §213.240(g) filing obligation.
Round 4 additions (R4_integration_I4): two new IDs, none retired. **PO-FA-11** (§23.16: CIP → in-service equals the renewal lineage) and **G-CAP-10** (§25.15: no split forced bundle or bypassed stage recourse at release or desk action). T-ECON-13 now has one owner row (§22.12) and a §26.11 pointer (ID-56). New or re-homed types:
- §22.3/§22.8.1: `QuoteId`, `QuoteRef`, `RfqId`, `ContractRef`, `TariffItemRef` placed in `frr-core::key`; `QuoteAcceptance`; `PricingInput` moved to `frr-econ::pricing`; `AfeId`, `ScheduleRef`, `LeaseRef`, `FacilityRef` as `frr-core::key` and `CustodyIntervalRef` as `frr-core::service`. §22.4.5: `WindowValuation.schedule: MowScheduleRef` (D6 §18.6).
- §22.9/§23.4.1: `ChargeComponentRef`; `Revenue`, `CarHire`, `Interline` and `SettlementLine` carry `component`. §23.4.1: `PricingGap`, `GapKind`, `WorkKey`, `WorkClass`, `classify_work`, `PropertyAccount`, `PropertyUnit`, `CapitalSource`; `CapitalFlow` cases carry keys; `Capital.afe: Option<AfeId>` and `.property_account`.
- §24.3: `DecisionCardRef`, `DecisionClass`, `SignoffRequirement`. §24.5: `ScenarioDraw` (`world_key` retired).
- §25.3: `WorkScope`, `PossessionPlan`, `StageGate`, `CostEnsemble`, `RetireRule`, `CapitalDecisionClass`, `Portfolio`, `ClusterPortfolios`, `ProgramColumn`, `ColumnCoefficients`, `CrossBundleLink`, `StageGateRecourse`, `StageAction`, `SelectedProgram`, `AfeId`, `AfeRecord`, `AfeExposure`, `RenewalEncoding`, `CapitalProjectRef`.
- §26.3–§26.9: register rows for Prairie extended interswitching, Bill C-39, freight-car serviceability and the Mexican fiscal rules; the three §213.237/§213.240 predicates; the Canadian track/turnout and car-serviceability machine rows.
Round 5 additions (R5_integration_I4): no new or retired IDs. R15 type lint for D7: 126 non-opaque → 0 (opaque 148 → 151, each owned in the index above §22.1). New or re-homed types and rows:
- §22.8.1: `EpisodePricingInput`, `EpisodePricing` and the M1 pricer signatures; the Shortline-1 instrument book; §23.4.1 `PricingContext`, `RateTablePin`, `PricingFamily`; renames for the lint (`Side` → `EntrySide`, `Ccy` → `Currency`, `Color` → `EvidenceColour`, `Instrument` → `LegalInstrumentKind` and others, listed in R5_integration_I4).
- §22.9: the border hold maps to D5 §16.9's `CustomsHold` (`HandoffRefusal::CustomsHeld { hold }`). §23: the `PropertyUnit` opening-register seed. §24.3: `DecisionCardRef` in `frr-core::key`; `effect_drafts` left the card.
- §26.3: `Jurisdiction` as the single plan-wide definition; register rows for SOR/87-150, SOR/2026-141 and -142, Canadian and US customs, brake tests and TC Subpart F. §26.4: the zone 4A control and the M0 rule-receipt stubs for PO-NET-17. §26.9: `ComplianceViolation` (was `Violation`), `CustomsStep`, `CustomsPredicate`, `CustomsAuthority`; Canadian duty and rest clause rows for ss.5, 7.2–7.3 and 7.6–7.11 with the business-calendar and 08:00 reading rows; the brake-test machine row; the Subpart F category predicate for BD-0284.
Round 6 additions (R6_integration_I4): no new or retired IDs; cross-draft rows are R6_carryover.md CO6-I4-*. New or re-shaped types: §22.9 `ThroughDivision` (on `CommercialTrigger.division` and `JointThroughRate`, consumed by `price_divisions`); §23.4.1 `Statutory.obligation` and `.terms`, `TermsRule::StatutoryDue` (replaces `OrderDate`); §24.3 `InformationOption.support_net_bounds`, `VoiStatus::SupportOnly`; §25.3 `CandidateId` on every `InterventionCandidate`, `NetworkCapitalProgram.candidates`, `PortfolioEval.catalog`, `Portfolio` without `cluster`, optional `cvar` and `selection_freq`; §26.4 `LongHaulInterswitching { order, first_30km, full_rate }`. Re-read: LRSF art. 36 and the CNA preliminary opinion's Cuadro 139 (the art. 36 ceiling reading reverses round 2), CTA ss.129, 135 and 146.1, SOR/2001-207.

Round 7 additions (R7_integration_I4; the external deep review, cited "DR <item>"): new IDs, none retired or reused. Cross-draft rows are R7_carryover.md CO7-I4-*.
- **New IDs.** G-ECON-11; PO-ECON-14, PO-ECON-15; GATE-ECON-11; KILL-ECON-4. G-FA-10, G-FA-11; PO-FA-12 to PO-FA-15; FD-FA-RAIL-18 (FD-FA-RAIL-17 is I6's EX-03 money-core ask, mirrored in §23.11). G-DEC-12, G-DEC-13; PO-DEC-9 to PO-DEC-12; GATE-DEC-4 to GATE-DEC-6; KILL-DEC-2; OPEN-DEC-4. PO-CAP-9, PO-CAP-10; GATE-CAP-5; KILL-CAP-3; OPEN-CAP-5. G-REG-7, G-REG-8; PO-REG-9, PO-REG-10. No refusal code is minted here. RC-140 was proposed in an r7 draft for the Mexican legal-premise case and never registered. It is tombstoned to RC-415 (ID-10 as amended; ID-58 (b)) and is never reused.
- **Amended.** KILL-ECON-1's trigger, matching D1 BET-4 (DR §9 item 3); GB-ECON-2 and GB-ECON-5; G-FA-3, G-DEC-8, G-CAP-6, G-CAP-10, PO-DEC-5 and OPEN-REG-11.
- **New or re-shaped types.**
  - §22: `ExposureMeter` and the receipt kinds (§22.4.6); `ReliabilityProduct`, `RiskTreatment`, `PortfolioRule`, `DeliveryEvent`, `CustodyHandoff`, `DisruptionPriority` and `CapacityReservation` (§22.8.2); `ServiceLevel.product`.
  - §23: `ValueBasis` and its parts, and `ValueBasisRef`; `ReceivableStatus` and `RecoveryState`; `AssertionSupport`; `SettlementTopology` and `SettlementStatus`.
  - §24: `FlipBoundary` (replaces `FlipCondition`); `ValueDecomp` with `AttributionBasis`; `TerminalReport.paired` and `TerminalDiagnostic` as a struct of `DiagnosticStatus`; `InformationOption.measurement` and `.dual_purpose`; `DecisionAtlas`; `CausalDecisionSpec`.
  - §25: `ValuationBundle` (was `ForcedBundle`), `EnablementGraph`, `CommitmentGroup`; `AfeRecord.valuation` and `.commitment` (were `.bundle`); `PortfolioEval.decomp` optional; `CoverageGapReason` (was §25's `UnresolvedReason`, renamed to free the frr-core name); `DesignTarget`, `DesignMove` and `DesignAlternative` (§25.4.1).
  - §26: `LawVersion.limits` and `LimitBasis`; `LegalInstrumentKind::{Transitory, CollectiveAgreement, Interpretation}`; `MxCrewRuleProfile` and `MxApplicabilityReceipt`.
- **Read in r7 (plain client, 2026-11-28).** LFT texto vigente: art. 181 and arts. 58–69. The DOF 2026-05-01 decree's transitorios. AASB 7 ¶35F(e) and ¶35L. 49 CFR 236.901 and 236.1005(a)(2) and (a)(4); 49 U.S.C. 20157(h)(1); 49 CFR 213.5(a), 213.7(a)–(b) and 213.233(a) and (d). fa-money-core at FA f32c64a6.
- **Refused, not worked around.** bts.gov FAF version pages (403; the release facts are FACT through ID-4 as amended, on I2's Internet Archive read); pcaobus.org AS 1105 (403; HYPOTHESIS); sjf2.scjn.gob.mx thesis 242875 (bot challenge; HYPOTHESIS).
- **Operator rulings applied.** ID-4 (FAF 6), ID-10 (composed Mexican profile; RC-415), ID-51 and MF-13 (kinds of limit), ID-58 (b) (RC-140 tombstoned to RC-415) and ID-58 (d) (v1 K-EV stays `ScenarioCashUtility`).
-->

<!-- CROSS-DRAFT DEPENDENCIES OPENED IN ROUND 5 (for the owners; D7 does not edit them; R5_carryover.md CO5-I4-* carries them)
- D5 §16.9, §20.3–§20.4 (I3; applied, with §17.4's brake-test cite via BD-0309, r6 CO6-I3-13): the border handler evaluates §26.9 `CustomsPredicate`; `BorderInput.issuer` resolves to a `CustomsAuthority`; `RegimeScope::Synthetic { shaped_on: Some(CA) }` is written `Some(Ca)` against §26.3's variants (optional); §20.4's ss.5, 7.2–7.3 and 7.6–7.11 clause types can cite the §26.9 rows and reading rows.
- D6 §18.5 (I3; applied, r6 CO6-I3-13): BD-0284's Canadian rows and the `ca.subpart_f.category` predicate are in §26.9.
- D8 (I5): §27.7 customs reports name `CustomsAuthority`; §29 reads the frozen card, alternative and AFE revision (§24.3, §25.3).
- D10b (I6): the bead list in CO5-I4-*.
-->

<!-- CROSS-DRAFT DEPENDENCIES OPENED IN ROUND 4 (for the owners; D7 does not edit them; also R4_carryover.md CO4-I4-*)
- §15 (I3): name the `UsageEvent` variants for §18's committed work-attempt usage, completion and retirement facts (`WorkAttemptId`, `CompletedWorkId`, `WorkScopeRef`, asset and installation, `MowCategory`, `MaintainerRef`), priced through `PricingInput::Usage`.
- §18.6 (I3): `WindowValuation` now takes `MowScheduleRef`; D6 §18.6's "duals-only refusal is implemented once, in §22's valuation request" matches §22.4.5. §18 consumes `AfeRecord` work orders (§25.11 Out row).
- D8 (I5): `capital.cycle/1` and `capital.gate/1` act on `SelectedProgram` and whole forced bundles (G-CAP-10); §29.7's EC-6 ℓ reads `AfeRecord.authorized` and `AfeExposure.cancellation`, §29.5 reads `signoffs`; verb registry rows supplied in §22.11, §23.12, §24.9, §26.10.
- D9 §35.1/§35.2 and D10 (I6): register the new `frr-core::key` placements; confirm the `capital → ledger` edge and the reverse-dependency closure check; PO-FA-11 and G-CAP-10 in the registers and beads.
- D1 (I1): none required (BET-8 already cites KILL-ECON-3).
- D3 §12.7 and App. J SRC-CA-014 (I2): point to the dated §26.4 Prairie branches; the CTA straight-line reading stays HYPOTHESIS.
-->

<!-- CROSS-DRAFT DEPENDENCIES OPENED IN ROUND 3 (for the owners; D7 does not edit them)
- §15/§16 (I3; fresh-eyes Flow A): `CustomerId` → `ShipperSiteId`; `ServicePromise.recipient: PartyRef` → `PartyId`; `InterchangeRef` → `InterchangeId`; `CarOrder` gains `shipment: ShipmentId` and `site: ShipperSiteId`; the TripPlan interface of §22.8.1 (shipment per car, the car → (trip plan, revision, shipment) join); `HandoffLineageId` and `HandoffAttemptId` on §16.9 handoff events; committed acknowledgement, refusal and expiry events; an explicit expiry and a timed border hold in §16.9; the custody trigger keyed by `InterchangeId` and rule version in `frr-plan::schema`; a quantity-only refuelling occurrence in §15.18 (with CO-8's site). **All delivered by I3 in round 3** (R3_integration_I3 §9): `TripPlan.shipment`, `TripPlanAttached`, `HandoffPoint::Interchange(InterchangeId)`, the §17.4 `Interchange*` events, `HandoffState::Expired { at }`, `HandoffRefusal::BorderHold { expected_end }`, `CustodyTrigger`, `UsageEvent::Refuel` and `UsageEvent::Fuel.site: FuelSite`. D7 §22.8.1, §22.9 and §23.4.1 now cite them.
- §17 Hump (I3; CO3-5): keep the inventory and the work of both interswitching legs, including the s.6 zero-charge empty leg. **Delivered** (D5 §17.4 "Canadian interswitching").
- §18.5 (I3; CO-9 and review D item 9): the per-owner, per-calendar-year §213.240(g) filing obligation and its three fixtures. **Delivered**: D6 §18.5 adopted the annual report and cites the same GovInfo text, so D6 and D7 agree. Residual: D6's fixture list has the missing-report case but not the omitted-segment case, the complete-timely control or the discharge-by-field-verification mutant (§26.9 lists them).
- §20 (I3): §20's `verify()` and §26.9's `ComplianceMachine::step` (fresh-eyes Flow B item 9). **Delivered** (D5 §20.5 `HosMachine`).
- §32 and §35 (D9): register the §22.3 newtypes in `frr-core::key`; grant the `interchange → ledger` edge (§22.8.1).
- §40 and §44 (D10a, D10/I6): the M1 pricing bead in WP-26 (with BD-0143's demurrage), BD-0169 → BD-0097 and WP-26 → WP-27; BD-0142–0145 on both pricing paths and BD-0211; BD-0147/0148, BD-0175 and BD-0210; WP-39, BD-0199/0201/0202 and App. E.5 (§25.7); App. E.4, BD-0150–0152 (GATE-DEC-1 and the exact break-even); WP-40's gate column (§22.10); GATE-FA-6 citing FA-RAIL-ACC-14 and -18; §40's GATE-ECON-8 row carrying the owner's full condition.
- Glossary (I1; CO3-7): align to the §22.3 identity names.
-->

<!-- CROSS-DRAFT DEPENDENCIES OPENED IN ROUND 2 (for the owners; D7 does not edit them)
- §15/§16 (I3): the locomotive key of the kernel's `UsageEvent::Fuel` is decided (I3, round 2), and §23.4.1 groups it by `train`. Still open: the site of a `train = None` event. §23.4.1 needs the yard or terminal where the unit stood at the event's tick, either as a field on the event or through a documented position lookup, to resolve the fuel cost centre. **Round 3: CO-8 resolved** with the field `site: FuelSite` (D5 §15.18), and §23.4.1 reads it.
- §18.5 (I3): §213.240(g) requires an annual continuous-testing report to FRA within 45 days after each calendar year. I4 read the requirement on LII (2026-11-27), and §26.9 now cites it. D6 says the report was not verified, so I3 should re-check it. **Round 3: CO-9 resolved.** The GovInfo CFR 2025 annual text (read by I1 and I4, 2026-11-28), the eCFR text of 2026-11-25 and FRA's 2026-10-14 PRA notice all contain (g). D6 §18.5 should adopt the separate per-owner, per-calendar-year filing obligation and the three review D item 9 fixtures (I3 is aligning D6).
- §44/WP-27 (I6): a bead that builds `frr-ledger::metric` (PO-FA-8/-9 test it); BD-0148's PO-FA-4 split (M1 pure part, M2 FA-validator part in WP-41); PO-FA-7's dependency on WP-25; GATE-REG-3's HOS part on WP-20.
- §40 and WP-40 (D10a): mirror the scoped G-ECON-9, GATE-ECON-4 and GATE-REG-2 rows (§22.10 dependency rule).
- §28.4 and §35.2: place TerminalReferenceBasis, TerminalValueBasis and the receipt in the lower pure value contract; §28.4 consumes the §25.8 branch-rights state.
- §29.7: recheck the register revision at durable send admission against the §26.3 release preflight.
- §32.3: `FxReceipt` is used by SettlementAllocation.
- App. J (Waybill): SourceEntry rows for 49 CFR 1152.27/.29, CTA ss.141–151, the DOF CNA instruments and the CTA annual report. The hours-of-service rows (SRC-US-091, -092, SRC-CA-022, SRC-MX-011) now exist and are cited in §26.3 and §26.9.
- D3 §12 (I2): `LawRef`, `TrackClassCode` and `ScopedRuleReceiptRef` now resolve to §26.3 types. Interswitching takes typed radial and track distances (§26.4).
-->

