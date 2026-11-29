# Review round 6, slice B: Part III intro and §11 Waybill, §12 Roadbed, §13 Fieldbook, §14 Test Track

| # | Title | Kind | Impact | PLAN_round5.md lines affected |
|---:|---|---|---|---|
| 1 | Break Test Track’s dependency on the runtime it initializes | architecture | high | 4305–4329, 4429–4431, 4527–4533, 4879 |
| 2 | Carry Gauge validity windows through Roadbed | correctness | high | 3074–3096, 3296, 3342–3357, 3433–3436 |
| 3 | Make Fieldbook’s predictive promotion test spend the level it claims | test | high | 4045, 4056–4062, 4136 |
| 4 | Bind rights to the specific service endpoints in the instrument | domain | high | 3163–3169, 3432–3436 |
| 5 | Hash the complete Waybill custody record | correctness | high | 2407–2417, 2677, 2885 |
| 6 | Fix the coverage denominator used for M1 exit and the segment-flow kill | test | high | 4911–4929, 4981, 4989 |
| 7 | Specify which agreement statistic decides the party gate | test | medium | 3368, 3615 |
| 8 | Distinguish OSM admission failure from the OSM kill | consistency | medium | 3620, 3626 |

The patches use the owning draft files and quote the current plan text. They preserve the binding rulings. New acceptance choices are labelled **DESIGN**.

## 1. Break Test Track’s dependency on the runtime it initializes

`TruthFamily::draw` returns a `TruthWorld` containing the kernel’s `NetState` and `CrewState` and Fieldbook’s `InfraMember`. WP-15 builds those worlds in BD-0066 and BD-0082. The kernel’s BD-0111 consumes BD-0082 to run the mini, while Fieldbook’s WP-30 depends on WP-29, which depends on WP-15. Implementing the Rust sketch literally gives both consumers a path back to themselves through Test Track. The same boundary has a second concrete failure: the render function receives a reference to the initial world, yet §14.4 requires it to distinguish two arms with identical initial state and different committed movements.

Have WP-15 seal the scenario inputs in its own schemas. The downstream engines load those exact inputs when they exist. For reports, have the trusted composition supply the authorized facts from the specified arm and committed cut. BD-0083 can use the existing hand-scored traces, and BD-0111 can prove that the kernel loads the same committed mini. [World bundle and renderer](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:4305) · [Work-package dependencies](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:18988) · [Kernel consumer](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:19459)

```diff
--- a/planning/drafts/D4_testtrack_yardcheck.md
+++ b/planning/drafts/D4_testtrack_yardcheck.md
@@ -150,25 +150,32 @@
 pub struct TruthWorld {
     world: WorldAddress,
-    topology: NetworkRealization, // §12 projection and spans
+    topology: NetworkRealization,
     rights: RightsRealization, // §12
-    operating: KernelInitialState, // §15
+    operating: OperatingSetup, // input to §15
     traffic: TrafficScenario, // §16
     shippers: ShipperPopulation, // §22
     assets: AssetAndConditionState, // §18
     crews: CrewScenario, // §20
     firms: SealedFirmTypes, // §22
     initial_cash: InitialCashState, // §23
 }
-// TruthWorld bundles (defined r5, CO4-I6-3). §14 owns only these wrappers; each field's type belongs to the section named
-// and is sketched here only as consumed. Hidden values stay in the trusted generation and evaluation domain.
+// DESIGN. WP-15 owns the versioned canonical input tables addressed below. Each table includes its schema version
+// and stable scenario keys. BD-0066 and BD-0082 write and seal those tables. The named engine owners decode the
+// same tables into their runtime types at integration, beginning with BD-0111 for the mini. Test Track generation
+// requires only foundation and admitted Roadbed inputs. Hidden values stay in the trusted domain.
 pub struct WorldAddress(ContentHash);    // evaluator-held draw address; DrawKey.world derives from it (§15.10)
 pub struct WorldCommitment(Digest);      // the seal commitment ("Seeds, sealing and rotation", step 3)
-pub struct NetworkRealization { pub projection: ProjectionReceipt /* §12.5 */, pub infra: InfraMember /* §13.8 */ }
+pub struct NetworkRealization { pub graph: Digest, pub inherited: Option<ProjectionReceipt>, pub infra: Digest }
+    // graph: delivered topology. inherited: the pinned Roadbed input for NarnInference. infra: drawn track slots,
+    // sidings, grade, speed, class and control profiles on the sealed world's span keys.
 pub struct RightsRealization { pub rights: Vec<Right>, pub interchanges: Vec<Interchange>, pub crossings: Vec<BorderCrossing> }   // §12.5
-pub struct KernelInitialState { pub net: NetState /* §15.5 */, pub crews: Vec<CrewState> /* §15.5 */, pub epoch: ScenarioEpoch }
-pub struct TrafficScenario { pub orders: Vec<CarOrder> /* §16.4 */, pub demand_draw: Digest /* §22.7 DemandModel draw */ }
-pub struct ShipperPopulation { pub sites: Vec<ShipperSite>, pub private: Vec<ShipperPrivate> }   // §22.7; private facts sealed
-pub struct AssetAndConditionState { pub assets: Vec<Asset> /* §18.3 */, pub hidden_condition: Digest /* evaluation-only defects, RNT */ }
-pub struct CrewScenario { pub boards: Vec<Board>, pub employees: Vec<Employee> }   // §20.3
+pub struct OperatingSetup { pub resources: Digest, pub consists_and_schedule: Digest, pub epoch: ScenarioEpoch }
+    // Resource rows bind scenario keys to spans, initial occupation and capacity. Consist and schedule rows bind
+    // train and vehicle keys, initial placement, planned routes and initial event times.
+pub struct TrafficScenario { pub orders: Digest, pub demand_draw: Digest } // §16 order inputs and §22 demand draw
+pub struct ShipperPopulation { pub sites: Digest, pub private: Digest }   // §22 site and private-type rows
+pub struct AssetAndConditionState { pub assets: Digest, pub hidden_condition: Digest } // §18 installation and initial condition rows
+pub struct CrewScenario { pub boards: Digest, pub employees: Digest }   // §20 board order, assignments, roles, availability and duty inputs
 pub struct SealedFirmTypes(Digest);      // §22 firm types, committed evaluation-only
 pub struct InitialCashState { pub opening_cash: Vec<(FirmId, Money)> }   // opening balances of §23.4's truth cash stream; Money: D9 §32
@@ -274 +281,7 @@
-pub struct AuthorizedTruthProjection<'a> { world: &'a TruthWorld, scope: Digest /* the operator's authorized fields */ }
+pub struct AuthorizedTruthProjection<'a> {
+    world: &'a TruthWorld,
+    scope: Digest,                // authorized fields under this operator's card
+    arm: Digest,                  // evaluated arm identity
+    committed_prefix: Digest,     // realized facts through the pinned report cut
+    facts: &'a [Vec<u8>],         // ordered, scoped fact rows in the operator card's input schema
+}
@@ -372,7 +385,9 @@
 **DESIGN** · Render at report cadence (`KILL-GEN-2`, ID-26). Maintain only the operator's required aggregates over committed
 events. Materialize policy-dependent reports at their report cuts for each arm, from that arm's committed event prefix,
-with publication and delivery applied afterwards. Register any exogenous precomputed reports against their evidence cut.
+with publication and delivery applied afterwards. Each operator card pins its input fact schema and prefix coverage rule.
+For inference, Test Track's movement generator and BD-0083's hand-scored traces supply those facts. For integrated
+episodes, the trusted composition projects committed §15 and §17 events into the same schema, binding arm and cut before rendering.
+Register any exogenous precomputed reports against their evidence cut.
 Charge incremental accumulators and report materialization to the same episode profile. Test batch versus incremental
 parity against a simple batch renderer, including late corrections, cancellation and snapshot restart. A mutation that
 renders from a future event or reuses another arm's prefix must fail. This keeps scope, revision and access semantics
 while removing duplicated per-step work, and it explains a report that differs across paired arms.
@@ -724 +739 @@
-| Train Sheet, Hump and Extra Board (§§15, 17, 20) | Initial world state, event schedules and world streams in the trusted simulation domain. | Train, terminal and crew events plus valid invariant outcomes. |
+| Train Sheet, Hump and Extra Board (§§15, 17, 20) | Sealed initial-state inputs, event schedules and world streams in the trusted simulation domain. | Authorized report facts projected from committed train, terminal and crew events, plus valid invariant outcomes. |
```

## 2. Carry Gauge validity windows through Roadbed

Round 5 specified the half-open whole-leg rule. The remaining defect is representational. Roadbed still stores calendar dates and one basis for both endpoints. BD-0041 cannot encode a right that expires at 10:00, distinguish an unknown end from a witnessed unbounded end, or retain an instrument for the start and observation evidence for the end. Its lint also rejects the date-only instrument interval that Gauge explicitly constructs. The fix uses Gauge’s window and records a basis for each endpoint. [Gauge validity and civil-time resolution](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:1264) · [Gauge `TimeBound`](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:1850) · [Roadbed fixture](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:3436)

```diff
--- a/planning/drafts/D3_waybill_roadbed_fieldbook.md
+++ b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ -881,3 +881,3 @@
 // ---------- time: four clocks (spine §7.2), amended per C-B1-01 ----------
-pub enum Bound { Exact(CivilDate), NotBefore(CivilDate), NotAfter(CivilDate), Between(CivilDate, CivilDate), Open }
+// ValidWindow and its endpoint TimeBound are Gauge's shared types (§6.3, §8.6).
 pub enum ValidBasis {                             // §6.3 owns the constructors (C-B1-01); these are the network cases
@@ -895 +895 @@
-pub struct ValidSpan { from: Bound, to: Bound, basis: ValidBasis }
+pub struct ValidSpan { window: ValidWindow, start_basis: ValidBasis, end_basis: ValidBasis }
@@ -1103 +1103 @@
-- A `Bound::Between` on `valid.from` fails the ledger lint unless its basis is `ValidBasis::LagBounded` with two dated witnesses and a `LagBound` whose assurance is `Enclosing`; a `StatisticalEstimate` lag never yields `Between`. `Bound::Exact` needs an operative applicable `Instrument`. `AssertedCurrent` gives `NotAfter` only, and `Unknown` gives `Open` (PO-NET-7).
+- Check each endpoint against its own basis (PO-NET-7). An operative applicable instrument supplies `TimeBound::Exact` for an established instant, a calendar-resolved `Between` for a date-only instrument (§6.3), or `Unbounded` with its in-scope witness. A release-diff `Between` requires two dated observations and an enclosing lag limit. A statistical lag estimate supplies no enclosing endpoint. `AssertedCurrent` gives `NotAfter` and `Unknown` gives `Open`.
@@ -1152,5 +1152,5 @@
-if an operative applicable instrument establishes d   ⇒ from = Exact(d)               basis = Instrument
+if an operative applicable instrument dates onset     ⇒ start = Gauge's resolved instrument bound; start_basis = Instrument
 elif both observations witness one persistent transition
-     and a supported enclosing lag limit L applies      ⇒ from = Between(a − L, b)      basis = LagBounded
-elif the dated new-state observation proves onset by b  ⇒ from = NotAfter(b)            basis = AssertedCurrent
-else                                                    ⇒ from = Open                   basis = Unknown
+     and a supported enclosing lag limit L applies      ⇒ start = Between(a − L, b); start_basis = LagBounded
+elif the dated new-state observation proves onset by b  ⇒ start = NotAfter(b);       start_basis = AssertedCurrent
+else                                                    ⇒ start = Open;              start_basis = Unknown
@@ -1160 +1160 @@
-- **C-B1-01 counterexample.** The true date is January 1, an extract in March still shows the old holder, and an extract in September first shows the new holder. The old rule `Between(Mar, Sep)` excludes the true date: March–September brackets the *reporting* change, not the change. A dated September witness supports `NotAfter(Sep)`, which contains it. An applicable January instrument supports `Exact(Jan 1)` once admitted. With an enclosing limit L ≥ 2 months and dated witnesses at both ends, `Between(≤ Jan 1, Sep)` also contains it. With only extract metadata, the onset stays `Open`.
+- **C-B1-01 counterexample.** The true date is January 1, an extract in March still shows the old holder, and an extract in September first shows the new holder. The old rule `Between(Mar, Sep)` excludes the true date. A dated September witness supports `NotAfter(Sep)`, which contains it. Once admitted, an applicable January instrument supplies its own precision under §6.3. With an enclosing limit L ≥ 2 months and dated witnesses at both ends, `Between(≤ Jan 1, Sep)` also contains it. With only extract metadata, the onset stays `Open`.
@@ -1163,2 +1163,2 @@
-- **Historical cut.** On the historical record cut, neither later evidence nor a corrected claim can appear early: replay before and after an instrument's admission gives the then-open bound and the later exact date respectively (PO-NET-7).
-- The same logic applies to `valid.to`.
+- **Historical cut.** Replay before and after an instrument's admission gives the then-open bound and the later instrument-supported bound respectively (PO-NET-7).
+- Resolve the end independently under the same constructor rules. In BD-0041, round-trip the §12.7 10:00 handoff through ledger storage. Add a start established by an instrument and an end bounded by a dated observation. Each endpoint keeps its own precision and witness on replay.
```

## 3. Make Fieldbook’s predictive promotion test spend the level it claims

§13.11 calls the comparison an intersection–union test and charges each look against `AlphaSchedule`. Its executable predictive rule is a 10% observed improvement. The plan’s own example gives that rule about a 9% probability of passing a no-gain model. With campaign α = 0.05, the first assigned level is 0.025. BD-0246 can therefore admit J under a receipt whose stated spending does not bound the chance of false promotion. The separate decision-regret bound applies only to decision use, so it cannot fix a predictive admission.

Keep the 10% operational hurdle and test paired superiority against every eligible baseline at the allocated level. Size the study for both conditions. Paired loss differences also handle groups with a zero loss, for which the present log ratio is undefined. The 120-segment example remains a planning floor at the existing ten groups and three segments per group. [Fieldbook design and gate](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:4045) · [Existing fixed-sample test and spending contract](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:14608)

```diff
--- a/planning/drafts/D3_waybill_roadbed_fieldbook.md
+++ b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ -1852 +1852 @@
-- **Size and power (DESIGN; r5).** Per claimed regime, enrol n_g ≥ max(10, ⌈(1.2816 · σ̂_d / ln(1/0.9))²⌉) groups, where σ̂_d is the between-group SD of the paired log loss ratio log(loss_J / loss_best), estimated on the M2 rehearsal and frozen before unsealing (planning value 0.25, giving 9.2, so 10). With 10 groups and σ_d = 0.25, the ≥ 10% point rule passes a no-gain J (true ratio 1.0) with probability Φ(−1.33) ≈ 0.09 ≤ 0.10, and passes a true ratio of 0.8 with probability Φ(1.49) ≈ 0.93. Default 3 segments per group, so the four US regimes need 120 Val-H2H segments. An enrolled regime below n_g is unpowered and unresolved.
+- **Size and power (DESIGN).** Enrol at least 10 independent groups per claimed regime, with 3 segments per group by default (120 segments at the floor across the four US regimes). Size each estimand and regime before unsealing for both the observed 10% hurdle and the registered paired test below, at its allocated level. Use the M2 rehearsal for planning assumptions and file the joint power calculation. The r5 log-ratio illustration (σ_d = 0.25, 10 groups) gives about 9% false passes under no gain and 93% passes under a true ratio of 0.8 for the point hurdle alone. A scope below its registered group requirement is unpowered and unresolved.
@@ -1863 +1863 @@
-- **Aggregation (r5).** None across estimands: each estimand passes or fails per claimed regime on its own primary loss. Beating the lowest eligible baseline is an intersection-union test against each baseline (Berger 1982), so it needs no multiplicity correction; adaptive looks spend α_i = α / [i (i + 1)] (`AlphaSchedule`). The shuffled-label control permutes county labels within each regime by seed.
+- **Aggregation (DESIGN).** Each estimand and regime uses its own primary loss. Before each look, allocate its level from α_i = α / [i (i + 1)] under `AlphaSchedule`, with allocation across scopes among which promotion can select. For every eligible baseline b, test H₀: E[loss(b) − loss(J)] ≤ 0 using the paired group-level differences under the registered weights. The fixed-sample reference is §28.8's one-sided bounded test with margin zero, a preregistered range covering the loss and missing-output rule, and equal-weight independent groups. Another method requires a registered conditional level argument. Within a scope every comparator must pass, so each can use that scope's assigned level. The shuffled-label control permutes county labels within each regime by seed.
@@ -1866 +1866 @@
-  - J beats the **lowest** eligible baseline loss on the same enrolled cases by ≥ 10% in every claimed regime (PO-INF-11): loss(J) ≤ 0.90 × loss(best), with a strictly positive gain required. If the lowest loss is zero, there is no scored improvement and the baseline keeps that scope. GB-INF-3 is the comparator known answer (it shows why the maximum is the wrong comparison);
+  - J passes every registered paired superiority test and beats the **lowest** eligible baseline's observed loss on the same enrolled cases by ≥ 10% (PO-INF-11): loss(J) ≤ 0.90 × loss(best), with a strictly positive observed gain. A zero-loss best baseline keeps the scope. GB-INF-3 is the comparator known answer. BD-0245 also plants a result that clears the 10% hurdle but whose allocated-level lower bound includes zero. BD-0246 withholds predictive promotion for that scope;
```

## 4. Bind rights to the specific service endpoints in the instrument

`Right.scope` identifies track spans. `Restriction::LocalServiceOnly` has no industry payload, though its comment requires named industries. The restriction enum also cannot encode the endpoint relation already required by §26.4’s Mexican one-commodity, one-relation fixture. A planner can keep the same carrier, product, path and time, substitute an unlisted destination on the same track, and obtain the same answer. Mexico’s LRSF art. 36 expressly requires track, products, length and points of origin and destination for rights granted under that article. The instrument determines whether endpoints refer to the operating leg or the shipment. [Roadbed restriction definition](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:3158) · [Rule Book fixture](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:12958) · [LRSF art. 36, Cámara de Diputados](
https://www.diputados.gob.mx/LeyesBiblio/pdf/LRSF.pdf)

```diff
--- a/planning/drafts/D3_waybill_roadbed_fieldbook.md
+++ b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ -974,3 +974,5 @@
-    LocalServiceOnly,                              // serve named industries; no overhead movement
+    LocalServiceOnly { industries: BTreeSet<FacilityId> }, // named industry service only
+    EndpointRelation { basis: EndpointBasis, origin: PointRef, destination: PointRef },
     InterchangeOnly { at: Vec<InterchangeId> },
 }
+pub enum EndpointBasis { OperatingLeg, Shipment } // selected by the applicable instrument or order
@@ -1239 +1241,2 @@
 **Rights query result (DESIGN; fixture PO-NET-17; amended r2).** For a carrier, endpoints, traffic, requested action and effective time or modeled traversal window, `RightsView` returns physical candidates, applicable handoffs, an evidenced permission state, and the missing or conflicting predicates with their evidence references. A public topology endpoint supplies no entitlement.
+- Resolve the named facility or endpoint relation from the applicable instrument at admission. Bind the requested service's endpoints and each leg's entry and exit independently, and check the endpoint subject named by the restriction. For a §26.4 art. 36 right, carry the checked instrument's route, products, length and endpoint relation in the permission witness. An unsupported endpoint mapping is `Unresolved`; a known disallowed endpoint is outside scope. In BD-0041's rule-receipt fixture and its M1 rerun, substitute only the destination with another industry on the same admitted span. Keep carrier, commodity, direction and time fixed. The named destination passes and the substituted one is outside scope.
```

## 5. Hash the complete Waybill custody record

§11.4 lists the fields hashed into `SnapshotId`. It includes `retrieval`, but the `Retrieval` type has no acquisition timestamp. The list also omits `published` and `lane`, both stored on `Snapshot`. A fetcher using the listed fields can reuse the same manifest ID for two observations of identical bytes at different times. The visibility resolver can then inherit the wrong retrieval witness, or the second write can collide with an immutable record. Keep deduplication at the blob level and bind every field of the acquisition record. [Snapshot fields](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:2407) · [Retrieval type](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:2595) · [Manifest hash rule](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:2677)

```diff
--- a/planning/drafts/D3_waybill_roadbed_fieldbook.md
+++ b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ -484 +484 @@
-3. **Snapshot (stage).** The acquisition is staged under `store/staging/` in the authorized custody scope. Its canonical manifest (source, entry version, schema, retrieval, upstream metadata, data period, blob hashes, licence evidence, acquisition disposition) is serialized canonically and hashed with sha256, and the snapshot is appended to the hash-chained custody log. Raw bytes go to the store of the lane the licence implies. Failed and partial acquisitions are recorded with explicit dispositions. A retry reuses a verified pinned chunk, or starts a fresh acquisition when the remote cut cannot be established.
+3. **Snapshot (stage).** Stage the acquisition under `store/staging/` in the authorized custody scope. `SnapshotId` is sha256 of the canonical versioned acquisition manifest containing every `Snapshot` field except `id`, including `retrieved_at`, `retrieval`, `published` and `lane`. Append the snapshot to the hash-chained custody log. Raw bytes keep their own hash and go to the store of the lane the licence implies. Failed and partial acquisitions keep their dispositions. An exact retry reuses the committed manifest or a verified pinned chunk. Start a fresh acquisition if the remote cut cannot be established. PO-SRC-4 acquires identical bytes at two distinct retrieval times, requires one blob hash and two snapshot identities, and verifies that each retained manifest resolves only its own custody facts.
```

## 6. Fix the coverage denominator used for M1 exit and the segment-flow kill

§14.6 reports both hits per issued interval and hits per eligible case. It leaves the 80–97% acceptance band unbound to either denominator. With 200 eligible worlds, 170 intervals and 153 hits, conditional coverage is 90% and eligible-case coverage is 76.5%. If the preregistered issuance minimum is 85% and the intervals meet the usefulness criterion, the same result passes or fails depending on the reader’s choice. BD-0160 files the gate, and §21.9 uses the same band to decide the kill after a fix cycle. Apply the band to eligible cases so withholding an interval cannot improve this endpoint. Keep the existing conditional diagnostic and the separate treatment of intentionally ambiguous worlds. [Coverage experiment](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:4911) · [Kill owner row](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:10139) · [Filing bead](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:19509)

```diff
--- a/planning/drafts/D4_testtrack_yardcheck.md
+++ b/planning/drafts/D4_testtrack_yardcheck.md
@@ -764,3 +764,5 @@
 **TARGET** · `GATE-GEN-COVERAGE` enrolls at least 200 distinct worlds and requires empirical interval coverage in
-the inclusive band **80–97%**. Use nominal 90% intervals for this campaign, a design choice to freeze before scoring.
+the inclusive band **80–97%**. For this gate and the §21.9 `KILL-YC-2` retry, coverage is the number of eligible primary
+targets with an issued interval containing truth divided by all eligible primary targets in the identifiable stratum.
+A refusal or missing interval for an eligible target contributes zero hits. Use nominal 90% intervals, frozen before scoring.
 Pre-register required regimes and their minimum independent cluster counts or power plans. Preselect one primary target
```

## 7. Specify which agreement statistic decides the party gate

The gate asks BD-0079 to apply 95% “consistency” while requiring separate mark agreement, group agreement, legal-party accuracy and role accuracy. For example, 96% scoped mark agreement and 90% legal-party accuracy can produce either gate result. B1 T-008 and the S3 row tie the target to Form 71 crossing-code agreement with the snapped NARN holder set. The held-out mergers are a separate potency check. Using that original estimand preserves ID-38 and avoids treating a good match between filings as proof of legal identity or operating permission. [B1 EV-009](/Users/jemanuel/projects/franken_railroads/planning/brenner/B1_network_twin_representation.md:297) · [B1 T-008](/Users/jemanuel/projects/franken_railroads/planning/brenner/B1_network_twin_representation.md:468) · [Current gate](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:3615)

```diff
--- a/planning/drafts/D3_waybill_roadbed_fieldbook.md
+++ b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ -1422 +1422 @@
-| GATE-NET-PARTY (was B1 GATE-NET-PARTY, S3) | M1 | Keep the ≥ 95% consistency TARGET in IA, NC, WA and IL with zero affiliate merges. Report mark agreement, group-rollup agreement and independently labelled legal-party and role accuracy as separate denominators. EV-009's 59.6% → 89.5% measures alias-based agreement. The gate is expected to fail until the alias work lands (ID-38) | Rights by mark rendered `Conflicted`; widen the alias evidence |
+| GATE-NET-PARTY (was B1 G-NET-PARTY, S3) | M1 | Per state in IA, NC, WA and IL, require ≥ 95% crossing-to-span mark agreement (B1 T-008 and EV-009) and zero affiliate merges. Freeze the eligible linked Form 71 report and NARN span pairs before applying the dated source-namespace crosswalk. The numerator counts pairs for which the normalized reporter mark resolves to one of the normalized span holders. Enrolled unresolved pairs count as nonmatches. File the numerator, denominator and exclusions, the raw mark and group-rollup diagnostics, and the independently labelled legal-party, role and held-out merger checks separately. A mark-agreement pass grants no scoped right. EV-009's Iowa proxy was 59.6% raw and 89.5% after normalization, below the retained TARGET (ID-38) | Rights by mark rendered `Conflicted`; widen the alias evidence |
```

## 8. Distinguish OSM admission failure from the OSM kill

The owner gate calls `KILL-NET-3` on every failure. The kill has lower thresholds. A country with 92% switch precision and 90% main coverage fails both admission requirements and meets neither kill trigger. BD-0238 has no consistent disposition to file for that case. Keep the established synthetic fallback for operational use and record the kill separately. A measured miss between the thresholds leaves the ShareAlike candidate available for further audit. [Owner gate and kill](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:3620) · [Pass-or-fallback semantics](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round5.md:17785)

```diff
--- a/planning/drafts/D3_waybill_roadbed_fieldbook.md
+++ b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ -1427 +1427 @@
-| GATE-NET-OSM (was B1 GATE-NET-OSM, S7) | M3 (BD-0238) | Per country: ≥ 95% of `usage=main` within 20 m; switch precision ≥ 95% on n = 200. Measured by the OSM audit in the ShareAlike lane (OD-09). A pass admits the micro projection from OSM in that country, and feeds OD-04 | KILL-NET-3 for that country |
+| GATE-NET-OSM (was B1 GATE-NET-OSM, S7) | M3 (BD-0238) | Per country: ≥ 95% of `usage=main` within 20 m; switch precision ≥ 95% on n = 200. Measured by the OSM audit in the ShareAlike lane (OD-09). A pass admits the micro projection from OSM in that country, and feeds OD-04 | On measured failure, withhold OSM micro admission and exercise the labelled synthetic Open micro projection as the M3 fallback (§12.6 A8, §40.1). File KILL-NET-3 separately against its own thresholds. At 92% switch precision and 90% main coverage the gate fails, the synthetic fallback applies, and the kill does not fire. |
@@ -1433 +1433 @@
-- **KILL-NET-3 (OSM micro).** In any country, micro precision < 90% or `usage=main` coverage < 80%. Action: the micro projection there is synthetic (Open).
+- **KILL-NET-3 (OSM micro).** On the eligible per-country GATE-NET-OSM audit, switch precision < 90% or `usage=main` coverage within 20 m < 80% fires the kill. Action: use the synthetic Open micro projection and retire the failed OSM candidate from operational consideration at that audited scope.
```