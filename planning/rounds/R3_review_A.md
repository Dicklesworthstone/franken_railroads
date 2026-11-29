# Review round 3, slice A: Title block, Part 0 (document control), Part I (thesis) and Part II (Gauge, the epistemic core)

| # | Title | Kind | Impact | Plan lines affected |
|---:|---|---|---|---|
| 1 | Carry the resolved evidence cut through every Gauge consumer | architecture | high | 1279–1290, 1348–1358, 1587–1592, 1647–1654, 1962–1969 |
| 2 | Prove that forecasts were durable before the target period began | correctness | high | 1955, 1960–1983, 2075, with §32.4 hand-off |
| 3 | Resolve outcomes by publisher lineage and verify the ledger before the blind run | architecture | high | 1957, 1992–2003, 2008, 2076–2078, with §45 hand-off |
| 4 | Bind qualification to the evaluated artifact and gate specification | correctness | high | 1338–1340, 1627, 1687, 1705–1710 |
| 5 | Require a confirmatory forecast receipt for entry to partner shadow | consistency | high | 2067–2069, with §29.8 hand-off |
| 6 | Make the publisher’s reporting interval part of the forecast key | domain | high | 1942, 1947–1951, 2075 |
| 7 | Carry Canadian interswitching eligibility into service and settlement | domain | medium | 1334, with §22 and §26 hand-offs |
| 8 | Reproduce Mexico’s published distance statistic at its own support | domain | medium | 1944, 1953 |
| 9 | Make a flip margin reproducible and actionable | ergonomics | medium | 1866–1867, 1876–1881, 1913 |
| 10 | Make the micro and capital bets use their owning decision gates | consistency | high | 780, 783 |
| 11 | Bring the overview and implementation checker into agreement | consistency | medium | 13, 43–45, 120–121, 331, with §39.4 hand-off |

The diffs quote `PLAN_round2.md`. Apply the slice hunks to `D1_part0_partI.md` or `D2_partII_gauge.md` as indicated. Companion hunks are marked for their owning integrators. These revisions preserve the binding rulings and their numerical thresholds. The source checks establish the published rules and definitions cited below. In particular, I verified the Mexican annual table and could read the current ATTRAPI monthly methodology in the publisher’s indexed text, while the direct monthly page returned HTTP 403 and the CSV and dictionary remain unverified.

## 1. Carry the resolved evidence cut through every Gauge consumer

**Analysis and rationale.** Round 2 gave Roadbed and several other consumers `EvidenceCutId`, but Gauge’s own `ClaimUse` still takes an anchor plus `InformationCut`, and forecast registration still takes `AsOf`. Those are query inputs. They omit the resolved role, lane and could-read closure that §6.3 says must be pinned before work begins. Two requests with the same anchor and cutoff can have different eligible evidence. Reconstructing the missing fields from defaults on a warm cache or in a retry would change the meaning of a stored result.

Use the existing `EvidenceCutId` at those boundaries. Keep the producer’s could-read scope for LIC-3 and the inputs actually used for reproducibility and cutoff checks. An unused eligible input can affect the confidentiality assessment without becoming a purported dependency of the fitted artifact. The distinction also gives an agent a smaller, more relevant explanation of how a result was produced.

Cab needs the recipient projection of that proof. §27.6 already scopes its actor anchors and handles, but §6.5 calls a struct with a raw `AnchorRef`, `ClaimId`s and a certificate reference the outward envelope. Serialize from the recipient view, including nested references and pagination, so that a private-only commit cannot change an actor-visible digest or advance its cursor. Check the actual result bodies in the twin fixture alongside the cut and cache assertions.

**D2 diff**

```diff
@@ -1284,8 +1284,11 @@
 pub struct EvidenceCutId(ContentHash);  // Content address of a canonical ResolvedCut; frr-core wire value (§35.2)
 
 struct ResolvedCut {
     as_of: AsOf,                        // Anchor, cutoff, InformationCut and simulation cursor
     lane_ceiling: Lane,                 // Highest licence lane the reader may read (§11)
     roles: Option<RolePlanRef>,         // Evidence roles, where the consumer restricts them (§7.2, §11)
     could_read: ReadSetRef,             // Every admitted input this cut lets the reader see (§11)
 }
+// Claim use and forecast admission consume EvidenceCutId. Resolve through EvidenceRead from the
+// pinned register, check the resolved cut against the use context, and reject a missing or mismatched
+// cut. Only the resolver consumes an unresolved AsOf.
@@ -1348,11 +1351,11 @@
-// The epistemic half of the outward envelope. frr-claim owns these fields only.
+// The internal epistemic half of the envelope. frr-claim owns these fields only.
 struct GaugeEnvelope {
     mode: Mode,                       // §29: sim | replay | shadow | recommend | delegated
     anchor: AnchorRef,
     simulation: Option<SimCursor>,    // World-qualified where applicable and visible
     claims: Vec<ClaimId>,              // Authorized projection only
     reality: Reality,                 // Computed from guarded claims
     certificate: Option<CertificateRef>,
 }
-// Round 0 carried `effect: EffectEnvelope` here. §35.2 allows frr-authz → frr-claim, not the reverse, so the effect
-// half (owned by §29) is joined to GaugeEnvelope in Cab composition (§31.5), never inside frr-claim.
+// Cab joins the §29 effect half after projecting the epistemic fields for the recipient (§27.6, §31.5).
+// Actor-visible references, including certificates and provenance links, resolve through that recipient's projection.
@@ -1587,7 +1590,8 @@
 struct Provenance {
     parents: Vec<ClaimId>,
     sources: Vec<SourceArtifactRef>, // Waybill §11: snapshot, field/row, upstream lineage
     transformation: Option<RecipeRef>,
-    read_set: ReadSetRef,
+    cut: EvidenceCutId,              // Authorized cut and full could-read scope for LIC-3
+    used_inputs: ReadSetRef,         // Exact information-bearing inputs used, including transform dependencies
     witnesses: Vec<WitnessRef>,
 }
@@ -1647,7 +1651,6 @@
 struct ClaimUse {
-    anchor: AnchorRef,
-    cut: InformationCut,             // The evidence cut of §6.3
+    cut: EvidenceCutId,              // Resolves to the anchor, visibility, lane and role plan of §6.3
     principal: PrincipalRef,         // For current use, the authenticated principal from UseContext::Current
     purpose: UsePurpose,             // Render, Export, DecisionInput, EffectReference
     expected_scope: ScopeKey,
     requested_lane: Lane,
@@ -1810,6 +1813,7 @@
 trait EvidenceRead {
     fn claim(&self, id: ClaimId) -> Result<CanonicalClaim, Refusal>;
+    fn resolved_cut(&self, id: EvidenceCutId) -> Result<ResolvedCut, Refusal>;
     fn resolve_check(&self, check: &CheckReceiptRef) -> Result<ResolvedCheck, Refusal>;
     fn current_view(&self, view: CurrentUseViewRef) -> Result<CurrentUseView, Refusal>;
     fn assessment(&self, assessment: AssessmentRef) -> Result<UseAssessment, Refusal>;
 }
@@ -1964,6 +1968,6 @@
     author: ArtifactOrPrincipalRef,
     artifact: ContentHash,               // The fitted artifact as issued
     dependencies: DependencyClosureRef,  // §6.3 information-bearing closure, eligible at input_cutoff
     role_plan: RolePlanRef,              // §7.2
-    input_cutoff: AsOf,
+    input_cutoff: EvidenceCutId,         // Resolved cut. The supplied role plan must match it.
     target: ForecastTarget,          // Round 0 used ScopeKey, which would force a guess at the future vintage
```

Extend `PO-EPI-2` with a hidden-only commit that changes the internal ledger head. Actor bytes and continuation handles remain equal until authorized delivery. Extend `PO-EPI-10` with two same-anchor requests that differ only in role or lane and produce different admissibility results on both cold and warm paths. A claimed used input outside the resolved cut fails construction. In all three fixtures the full producer could-read scope continues to drive taint.

## 2. Prove that forecasts were durable before the target period began

**Analysis and rationale.** The adopted round-2 design correctly moved stamps out of caller requests, but left the persistence order ambiguous. `ForecastRegistration` contains a clock reading that §32.4 says attests to that same registration’s durable commit. A clock read before a buffered write proves when the service read the clock. The write can become durable after the target period opens. The baseline also travels as a `ClaimId`, which identifies a prediction body but does not select its particular witnessed registration.

Commit the immutable request first. Bind an append-only witness to that durable anchor, using a checked upper bound obtained after durability is established. A conservatively late witness can leave a genuinely early forecast unresolved, which is preferable to silently admitting a late forecast. Keep a matched baseline registration under the same target and input cut. A controlled crash between durability and the witness gives BD-0022 an objective fixture, with no dependency on a real clock or a publisher.

**D2 diff**

```diff
@@ -1955,3 +1955,3 @@
-**DESIGN** Store the as-issued predictive distribution or finite ensemble, the raw and any corrected prediction as separate candidates, a seasonal-naive benchmark trained at the same cutoff, a missingness/revision rule, target window, author, artifact digest, role plan and metric version. Pin each fitted artifact and its §6.3 information-bearing dependency closure. Register a point forecast with a compatible declared score when the distribution is unavailable. For a period forecast the durable commit must precede the **start** of the target period, resolved to an instant under §32.4's calendar. The ledger, not the caller, assigns the durable commit position and the `RecordStamp`, and witnesses the commit time with a registered clock witness that declares its precision and uncertainty bound (§32 registers the witness). The candidate's and the baseline's commitments must both be witnessed before that start, and their information cuts must be eligible at their declared origin. If the witness's uncertainty straddles the start, prospective eligibility stays unresolved. A forecast after that boundary can have a separately registered nowcast scope and is ineligible for the prospective family. The commitment receipt pins the then-current anchor: the anchor orders the commit within the ledger, and the clock witness establishes precedence over the external, civil period boundary. The input cutoff (§6.3) and this commitment deadline are separate checks.
+**DESIGN** Store the issued distribution, ensemble or compatible point forecast, author, fitted artifact and §6.3 dependency closure, role plan, target window, resolution and score contracts. Raw and corrected candidates keep distinct registrations. A seasonal-naive comparator has its own registration at the same target and cut. The ledger assigns the `RecordStamp` and commits the immutable request, then appends a §32.4 clock witness bound to that exact durable commit. Real-mode witnesses include a checked UTC upper bound obtained after durable acknowledgement for that anchor. Clock precision and uncertainty apply to that bound. A pre-write sample alone is insufficient. Sealed fixtures may witness the exact ordered commit on their registered simulated clock. Both candidate and comparator need witnesses proving durability strictly before the §32.4 start of the target period. An absent or straddling witness leaves prospective eligibility unresolved. Keep separately registered nowcasts at nowcast support. The pinned input cut and the commit witness establish different predicates.
 
 **DESIGN** On resolution check target support, basis and vintage again. Use a preregistered first eligible release or a specific mature-vintage rule. Retain release latency, missing/retired status and schema failures as outcomes of the resolution process. A revised value appends a revision receipt. A registered rescore policy may report an additional score track, with the original as-issued track retained. The same realized outcome cannot add another update to the same sequential process. A carrier or yard definition change starts a new segment unless the predeclared crosswalk passes on the actual artifacts.
@@ -1970,14 +1970,19 @@
     horizon: HorizonRef,
     family: ForecastFamilyRef,
-    baseline: ClaimId,
+    baseline: Option<ForecastRef>,     // Required for a comparative candidate, absent for a baseline registration
     resolution: ResolutionContractRef,
     score: ScorePlanRef,
     monitoring: MonitorPlanRef,
 }
 
-// What the ledger commits.
+// Immutable registration. Its anchor is available after the durable write.
 struct ForecastRegistration {
     request: ForecastRequest,
-    committed_at: RecordStamp,       // Assigned by the ledger from its commit and clock witness
-    clock: ClockWitnessRef,          // The registered clock witness with its uncertainty bound (§32)
+    committed_at: RecordStamp,          // Assigned by the ledger
+}
+
+// A separate immutable append. Scoring resolves the reading for this registration's exact anchor.
+struct ForecastCommitWitness {
+    forecast: ForecastRef,
+    clock: ClockWitnessRef,             // §32.4 ClockReading and registered witness revision
 }
```

The §32.4 owner should change “stored with the commit” in `ClockReading` to “appended for the named durable commit” and keep the reading’s `commit` field as the equality check. Add to `PO-EPI-13` a write started before the cutoff and acknowledged after it, a crash after registration but before witnessing, and two registrations of identical forecast bytes with different commit anchors. None may borrow the early reading. An idempotent retry can recover an already appended witness for the same anchor.

## 3. Resolve outcomes by publisher lineage and verify the ledger before the blind run

**Analysis and rationale.** `resolve(forecast, outcome: ClaimId)` and “persist once” can be implemented as first eligible caller wins. In a partial week, a later revision or mirror can arrive before the official release reaches the resolver. The wrong result then becomes immutable. The ledger also has `Missing` and `Ineligible` variants without a defined operation that closes a window when no scoreable Claim arrives.

Make the close operation choose from the pinned acquisition view under the registered source order and cutoff. A release whose publisher-first position cannot be established can still support a separately named descriptive track. A partial or absent outcome has a persistent disposition and its own denominator.

The graph has an independent ordering gap. BD-0159 tests admission after BD-0156 runs the live cohort. Rewire BD-0159 to a fixture-only test, then make BD-0156 depend on it. BD-0160 still files the live-cohort accounting receipt. Replace the existing WP-29 producer-to-consumer dependency on BD-0022 with the direct BD-0023 test dependency on BD-0159 wherever §45 records the mapping, retaining the WP-07 crosswalk dependency. This preserves the archive and schedule. [Round-2 delivery graph and checker](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round2.md:15499)

**D2 diff**

```diff
@@ -1957 +1957,4 @@
-**DESIGN** On resolution check target support, basis and vintage again. Use a preregistered first eligible release or a specific mature-vintage rule. Retain release latency, missing/retired status and schema failures as outcomes of the resolution process. A revised value appends a revision receipt. A registered rescore policy may report an additional score track, with the original as-issued track retained. The same realized outcome cannot add another update to the same sequential process. A carrier or yard definition change starts a new segment unless the predeclared crosswalk passes on the actual artifacts.
+**DESIGN** Close each primary track once at its registered deadline against a pinned Waybill acquisition anchor.
+The resolver selects the first eligible publisher release in evidenced publisher order, or the mature vintage named by the contract. A mirror can witness a release only through its admitted equivalence and lineage. An unproved first vintage yields a recorded non-resolution on that track. A ranking based on first observed arrival belongs to a separately named diagnostic track.
+The close persists `Scored`, `Missing` or `Ineligible` with its acquisition cut, candidate-release disposition and reason, retaining release latency, retirement and schema failure. Revisions append a separate receipt or rescore track and contribute zero extra units to the primary monitor.
+A carrier or yard definition change starts a new segment unless the predeclared crosswalk passes on the actual artifacts.
@@ -1999,5 +2002,5 @@
 trait ForecastLedger {
     fn admit(&mut self, request: ForecastRequest) -> Result<ForecastRef, Refusal>; // The ledger builds the registration
-    fn resolve(&mut self, forecast: ForecastRef, outcome: ClaimId)
-        -> Result<ScoreReceiptRef, Refusal>;
+    fn close(&mut self, forecast: ForecastRef, acquisition: AnchorRef)
+        -> Result<Resolution, Refusal>; // Registered service only. Retries return the committed disposition.
 }
```

In §10.2’s explanatory paragraph at line 2008, “returns the committed receipt” should refer to the full committed disposition, including missing and ineligible cases. Extend `PO-EPI-14` to replay the same pinned publisher vintages in opposite arrival orders. Require the same primary value, score and monitor unit. Include a late authoritative original whose order is unknown at close. That track records non-resolution and remains closed when the original arrives.

**Delivery companion diff for the §45 owner**

```diff
@@ -15774,6 +15774,6 @@
-| BD-0156 | First EP 724 blind run: named-yard dwell forecasts registered before resolution | WP-29 | task | P0 | 0022, 0035 | Forecasts in the ledger under §10's prospective registration, with the forecast start date, the original-versus-restated target rule and the dependence method frozen; the dependence-adjusted count is planned (MF-11) |
+| BD-0156 | First EP 724 blind run: named-yard dwell forecasts registered before each target period | WP-29 | task | P0 | 0035, 0159 | Open the live roster after the fixture receipt. Freeze the forecast start, vintage rule and dependence method. Record each pre-period commitment or non-issuance. Plan the dependence-adjusted count (MF-11). |
 | BD-0157 | test: X/Y contraction and swapped-segment fixtures | WP-29 | test | P0 | 0153 | Proves PO-EPI-6, PO-YC-3, PO-YC-8 |
 | BD-0158 | test: coverage on ≥ 200 worlds; flows vs the proportional baseline; HQ-county and length-allocated emissions | WP-29 | test | P0 | 0154 | Proves PO-YC-6, PO-YC-7 |
-| BD-0159 | test: late, wrong-scope and duplicate resolutions fail admission | WP-29 | test | P0 | 0156 | Proves PO-YC-2, PO-EPI-14 |
-| BD-0160 | gate: GATE-YC-PARITY-01, GATE-EPI-5, GATE-GEN-COVERAGE | WP-29 | gate | P0 | 0155, 0157, 0158, 0159 | KILL-YC-1 and KILL-YC-2 evaluated and recorded |
+| BD-0159 | test: prospective admission, publisher-order close and duplicate-resolution fixtures | WP-29 | test | P0 | 0023, 0035 | Proves PO-YC-2 and the ledger part of PO-EPI-14 on synthetic releases before the live roster opens. BD-0188 supplies the monitor part. |
+| BD-0160 | gate: GATE-YC-PARITY-01, GATE-EPI-5, GATE-GEN-COVERAGE | WP-29 | gate | P0 | 0155, 0156, 0157, 0158, 0159 | File the pre-run fixture receipt and the live roster's status accounting for GATE-EPI-5. Evaluate and record KILL-YC-1 and KILL-YC-2. |
```

## 4. Bind qualification to the evaluated artifact and gate specification

**Analysis and rationale.** Round 2 made the receipt authoritative for its check kind and scope. Those fields still allow substitution. Model A can pass a prospective check for the same named yards, vintages and role expected of model B. A descriptive check can also use the same statistical target and kind as a confirmatory gate. §40.2 supplies gate, spec and check identifiers and an execution record. Gauge’s `ResolvedCheck` drops gate/spec/check and leaves the evaluated subject implicit in `producer`. The service that measured a result and the method being measured are different things.

Pin the expected gate specification and evaluated subject. For a rolling refit the subject is the frozen procedure and its admitted origin-level artifacts, so this does not require one set of fitted parameters for every week. Report all successful checks at their actual standing, but make only an authorized, passing check of the correct specification eligible for promotion. Extend the existing scope-mutation fixture with an authentic same-scope receipt from a different artifact, an authentic receipt from an older gate specification, and an eligible matched control.

**D2 diff**

```diff
@@ -1687 +1687 @@
-| **DESIGN** Qualification and effect reference. Require the exact scoped receipt, live monitors and eligible binding inputs. Recheck at use, with authorized receipt projection. | Emit `no-claim` or refuse the requested decision use. Release is governed separately by §29 and never follows from a successful Gauge check. |
+| **DESIGN** Qualification and effect reference. Require an authorized passing check of the registered gate specification for this exact evaluated subject, scope, regime and purpose, with live monitors and eligible binding inputs. An artifact digest or a frozen refit procedure with its admitted origin artifacts defines the subject. Resolve and verify both the producer and the evaluation manifest. Recheck at use and project only authorized receipt fields. `PO-EPI-4` plants authentic same-scope receipts for a different subject and for a superseded gate specification. | Emit `no-claim` or refuse the requested decision use. The check can remain visible at its original scope and standing. Release is governed separately by §29. |
@@ -1705,7 +1705,9 @@
 struct ResolvedCheck {
     receipt: ContentHash,
     kind: Option<ClaimType>,        // None for Integrity and DecisionEvidence receipts
+    specification: ContentHash,     // §40.2 registered gate/spec/check tuple or registered non-gate check
     producer: ProducerRef,          // The receipt's measured_by and execution receipt (§40.2)
+    evaluated_subject: ContentHash, // Subject from the verified evaluation manifest linked by the execution receipt
     scope: EvaluationScopeRef,      // §40.2 EvaluationScope: estimand, support, vintage, role and lane
     result: VerdictRef,             // §40.2 Verdict
 }
```

The §39–§40 adapter should populate these fields from the original receipt and execution manifest. It can reuse §40.2’s evidence links and preserve one underlying `ClaimType` definition. An old or descriptive check can still be rendered as such when the recipient is authorized.

## 5. Require a confirmatory forecast receipt for entry to partner shadow

**Analysis and rationale.** §10 makes two distinctions that §29.8 currently loses. A forecast can be filed after its target starts and still be “registered before resolution.” Also, 30 resolved yard rows may come from one weekly release. §29.8’s literal wording would admit the first case and can make the second look like 30 replications. Keep the ladder’s existing 30-forecast floor, 70–90% band and e-process. Make them consume Gauge’s confirmation, with the candidate, comparator, scope, missingness contract and dependence unit fixed. Keep this authority predicate distinct from the named-yard program gate, whose 72–88% band and 0.10 minimum skill apply to a different claim. [Current promotion ladder](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round2.md:12154)

**D2 diff**

```diff
@@ -2069 +2069,2 @@
 **DESIGN** An EP 724 pass can qualify a named-yard weekly dwell forecast against the published series. A Form 55 pass can qualify the stated monthly system forecast. A car-level estimated time of arrival, an unreported yard and an operating-plan or capital decision require their own binding input and outcome evidence. Shadow or override evidence can support agreement, error and model-conditional estimates. Causal improvement requires its own identifying design (C-B3-02). Promotion eligibility never sets an authority flag.
+**DESIGN** The §29.8 R1 → R2 consumer requests its own scoped confirmatory forecast receipt. Apply §10.2 pre-period commitment, §10.3 population accounting and §10.4 conditional-null checks against the ladder's registered thresholds. Show resolved forecast count and effective monitoring units separately. An unresolved, descriptive or suspended receipt leaves the promotion unopened.
```

**Interlocking companion diff**

```diff
@@ -12161 +12161 @@
-| R1 → R2 | At least 30 resolved forecasts registered before resolution in the §10 forecast ledger, on the desk's public metrics; 80% intervals covering 70–90%; beating the naive baseline by e-process; a data agreement with a partner (M-P, OD-11); no E093 data | Forecast skill on public functionals | Owner and partner officer |
+| R1 → R2 | A live §10 confirmatory receipt for this artifact, desk and public-metric scope. At least 30 eligible resolved forecasts committed before their target periods. Under the registered observation and dependence rules, the uncertainty assessment supports 70–90% coverage for nominal 80% intervals and the gain e-process beats the registered naive baseline. Report resolved rows and monitoring units separately. A partner data agreement (M-P, OD-11) and the E093 exclusions also apply. | Forecast skill on public functionals | Owner and partner officer |
```

A fixture with 30 cross-yard rows from one unresolved dependence block should preserve the 30 resolved rows in the report and leave the promotion unearned. A separately registered qualified campaign at the required scope can serve as the positive control.

## 6. Make the publisher’s reporting interval part of the forecast key

**Analysis and rationale.** “Reporting week” in the series table is underdefined for three jobs that use it: matching source releases, deciding whether a forecast was early enough and assigning modeled events to a reported period. The regulation gives dwell and train speed a Saturday-through-Friday period and gives some other EP 724 items a Sunday-through-Saturday period. It separately specifies Wednesday submission. The STB records CPKC’s 2025 transition from separate legacy filings to integrated reporting and a restatement to a Saturday-through-Friday week. Its portal exposes explicit period start and end fields. Hump already records the CPKC history. The new work is to make it executable in Gauge and in the crosswalk Gate. [49 CFR §1250.1, GovInfo](
https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol9/pdf/CFR-2025-title49-vol9-part1248.pdf), [STB rail service data and change log](https://www.stb.gov/reports-data/rail-service-data/), [STB EP 724 data fields](https://opendata.stb.gov/explore/assets/ep724-public-data/explore/), [Hump’s reporting history](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round2.md:6165)

**D2 diff**

```diff
@@ -1942 +1942 @@
-| STB EP 724 weekly (E086, B4:277, 496–504) | **DESIGN** Next reporting week's terminal dwell at named yards and carrier-system speed by train type, as distinct families. | Key by reporting carrier, yard where applicable, metric, unit and week. Archive workbooks, AgTransport mirrors and portal snapshots by `GATE-SRC-EP724-ARCHIVE` before 2026-12-31. Crosswalk each metric on common keys and keep unmatched keys and definition changes visible. |
+| STB EP 724 weekly (E086, B4:277, 496–504) | **DESIGN** Next reporting period's terminal dwell at named yards and carrier-system speed by train type, as distinct families. | Key by reporting perimeter, yard where applicable, metric, unit and canonical `PeriodRef`. Archive workbooks, AgTransport mirrors and portal snapshots by `GATE-SRC-EP724-ARCHIVE` before 2026-12-31. Crosswalk only witnessed equal periods and definition segments. Preserve unmatched and revised records with their original source keys. |
@@ -1947 +1947,5 @@
-**DESIGN** Each registered series segment binds a **reporting-population recipe**: the reporter perimeter, the eligible movements or equipment, the start and end events where applicable, the exclusions, and the numerator and denominator behind any rate or mean. Waybill (§11) pins the definition, and Yard Check (§21.4) and Test Track (§14.4) consume the same version as the forecast registry, so a simulator's observation operator reports what the publisher counts. Shape and unit parity alone cannot admit a crosswalk. Each recipe has a hand-computed known-answer fixture, so agreement between the two consumers cannot hide a shared mistake. An evidence-gap card can then name the missing compatible denominator or population while still showing each series at its supported scope.
+**DESIGN** Each series segment binds the reporter perimeter, eligible movements or equipment, start and end events, exclusions, numerator and denominator, and reporting calendar. `PeriodRef` pins the actual target boundaries, source time basis, boundary precision and calendar revision alongside the original label. The submission date, publication time and ingestion anchor remain separate.
+**FACT** EP 724 dwell and speed use the Saturday-to-Friday window in 49 CFR §1250.1(a)(1). Section 1250.1(b) specifies a separate submission deadline. The STB announced the combined CPKC reporting perimeter on 2025-05-15 and a reporting-week restatement on 2025-05-29 (§17.9). [49 CFR §1250.1](https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol9/pdf/CFR-2025-title49-vol9-part1248.pdf), [STB change log](https://www.stb.gov/reports-data/rail-service-data/) (checked 2026-11-28).
+**DESIGN** Waybill pins the recipe and Yard Check, Test Track and the forecast registry consume that version. A hand-computed fixture checks each recipe independently. Use the CPKC transition to plant two rows with the same apparent year/week key and different actual periods or perimeters. The crosswalk must preserve the mismatch, and the ledger must refuse a forecast committed after the actual period began even if it preceded the filing deadline (`PO-EPI-13`). An unexplained source time basis leaves the deadline unresolved. An evidence-gap card names the missing population, denominator or calendar witness and keeps the supported source values visible.
```

Hand off the period-key fixture to BD-0033 and the admission mutation to BD-0159. This does not require splicing or retiring any existing CPKC series.

## 7. Carry Canadian interswitching eligibility into service and settlement

**Analysis and rationale.** Round 2 separated radial eligibility from rate-zone track distance. Keep that test. The next cross-part gap is that success can stop at `Zone4B` without proving that Tariff invoices the correct event or that Hump and Paymaster retain the corresponding activity. The Canadian regulations distinguish qualifying sidings from specified carrier-operated facilities, require equal service levels for regulated interswitched and terminal-carrier line-haul traffic, and prohibit charging for the specified empty legs. A rate-only fixture can pass while one empty leg is billed or its inventory, work and cost disappear. This is especially relevant to a short-line agent trying to rank shipper offers from real contribution. [Railway Interswitching Regulations, ss. 2–7](https://laws-lois.justice.gc.ca/eng/regulations/sor-88-41/FullText.html), [Canada Transportation Act, s. 127](https://laws-lois.justice.gc.ca/eng/acts/C-10.4/section-127.html)

**D2 diff**

```diff
@@ -1334,3 +1334,6 @@
 **DESIGN** One physical connection can carry different legal support in each country, so a three-country known-answer fixture uses connected track with different access instruments. In the US case the registered STB switching or access proceeding determines its own predicate (§26). In the Canadian case, federal or provincial applicability for the carrier, activity and span, and the interswitching basis (the statutory radius around an interchange or a CTA deeming decision), resolve separately from connection geometry. In the Mexican case the fixture distinguishes the concession or assignment holder, contracted maintainers or operators, *derechos de paso* from *derechos de arrastre*, and separate segment tariffs from an integral through tariff (LRSF arts. 2 II–III, 7, 35–36 Ter; Appendix A). Varying the effective title or order while keeping geometry and legal entity IDs fixed must change the regime, service or commercial Claim at the witnessed scope, and never default to US semantics. Roadbed (§12) and Rule Book (§26) own the operative instrument checks; Gauge verifies the resulting Claim's support and provenance. The fixture extends `PO-EPI-3`.
 
+**FACT** The Canadian Railway Interswitching Regulations define qualifying sidings and exclusions in s. 2 and application in s. 3. Section 4 sets a service obligation. Sections 5–6 cover delivery of empty cars for loading and prohibit a terminal-carrier charge for that empty delivery or for return to interchange after unloading. [Regulations, ss. 2–6](https://laws-lois.justice.gc.ca/eng/regulations/sor-88-41/FullText.html) (checked 2026-11-28).
+**DESIGN** Extend the Canadian `PO-EPI-3` arm from §26 eligibility through §17 service and §§22–23 settlement. At fixed geometry, vary the dedicated customer siding versus the terminal carrier's own excluded reload facility. The latter cannot inherit the regulated rate from proximity. At the eligible siding, replay the regulated loaded movement and the qualifying empty delivery for loading. The empty event keeps its car movement, crew and track use and modeled cost, with a zero terminal-carrier interswitching charge justified by s. 6. Plant a second loaded-rate invoice on that event and a mutation dropping its resource use. Both fail. Keep any independently applicable car-hire or other accounting obligation separately scoped.
+
 ### 6.5 Reality and mode envelope
```

Rule Book should supply the applicability receipt and its effective version. Tariff should select the charge per movement. The settlement verifier should check the reason for the zero charge and preserve the cost-bearing activity. The existing US and Mexican access arms remain controls against applying the Canadian rule outside its scope.

## 8. Reproduce Mexico’s published distance statistic at its own support

**Analysis and rationale.** Round 2 stopped short of verifying either monthly input perimeter. The new evidence establishes a more useful distinction. SICT’s annual statistical report prints tonnes, tonne-kilometres and a *distancia media* for the national freight series. The displayed 2025 values reproduce 729.9 km to the reported precision. Its tonne-kilometre footnote names multiple traffic classes. The indexed ATTRAPI methodology also states that the monthly system net-tonnes rollup selects local and *remitido* movements, while the tonne-kilometre rollup includes all movement types. The latter observation is a lead for parser admission because the actual monthly files remain unseen. [SICT Anuario Estadístico 2025, tables 2.2.10–2.2.11](https://micrs.sct.gob.mx/images/DireccionesGrales/DGP/PDF/DEC-PDF/Anuario_SICT_2025.pdf#page=84), [ATTRAPI monthly data and methodology](https://www.gob.mx/attrapi/acciones-y-programas/datos-abiertos-441357)

There are two useful products here. Gauge can reproduce the reported aggregate index immediately from the annual table at its own support. A physical mean haul or a route claim needs an independently compatible population and counting rule. Keep both query paths so an analyst can reproduce a regulator’s figure and still get a precise explanation of which finer claim is unsupported.

**D2 diff**

```diff
@@ -1953 +1953 @@
-| Mexico — ATTRAPI freight | **HYPOTHESIS** The publisher's dataset description gives concessionaire net tonnes for local and *remitido* traffic only, while tonne-km may cover all traffic types. The net-tonnes perimeter appears in the indexed text of the datos.gob.mx freight register (search index, 2026-11-27). The page itself returned HTTP 403, and the tonne-km perimeter was not seen, so neither is FACT here. **DESIGN** Verify the perimeter against each pinned release and its data dictionary before using either target. Plant an additional traffic type in tonne-km only, and refuse a mean-haul ratio without a like-population denominator. An absent main O-D pair stays outside observed coverage unless the release supplies a stronger basis ([datos.gob.mx freight register](https://www.datos.gob.mx/dataset/registro_carga_sistema_ferroviario_mexicano); [ATTRAPI open-data page](https://www.gob.mx/attrapi/articulos/datos-de-acceso-abierto-para-consulta-y-analisis)). |
+| Mexico — ATTRAPI freight | **FACT** SICT prints the 2025 national *distancia media* as 729.9 km. Its displayed national inputs, 94,111.6 million tonne-km and 128,936.2 thousand net tonnes, reproduce that number to the printed precision. The annual tonne-km footnote names multiple traffic classes ([SICT Anuario 2025, tables 2.2.10–2.2.11](https://micrs.sct.gob.mx/images/DireccionesGrales/DGP/PDF/DEC-PDF/Anuario_SICT_2025.pdf#page=84), checked 2026-11-28). **HYPOTHESIS** The monthly system rollups select local and *remitido* for net tonnes and all movement types for tonne-km, as stated in the indexed [ATTRAPI monthly methodology](https://www.gob.mx/attrapi/acciones-y-programas/datos-abiertos-441357). Confirm on the pinned monthly CSV and dictionary before admitting each parser recipe. **DESIGN** Reproduce the annual statistic as `About::Record` under its published basis. Plant an extra traffic type in tonne-km only. Keep the valid record calculation and refuse a physical mean-haul or O-D inference without a compatible population and counting convention. An absent main O-D pair stays outside observed coverage unless the release supplies a stronger basis. |
```

The annual fixture gives Test Track and Yard Check a shared expected output without implying continuity between the annual table and any monthly release. Waybill owns the monthly admission and release lineage.

## 9. Make a flip margin reproducible and actionable

**Analysis and rationale.** §9.3 defines the “smallest adverse perturbation” without specifying an order on mixed changes. Delay, volume, eligibility, reporting coverage and crew availability have different units. A solver may minimize a unit-dependent norm, or an agent may interpret the first counterexample as the nearest one. Those errors matter because §9.2 uses the margin to direct evidence acquisition and Dispatcher uses it to prioritize exceptions.

Default to a single named native-unit axis or a registered joint stress path. Return a checked bracket when the solver has both a lower bound and a constructive reversal. Report a found reversal at its actual standing when the lower side remains unresolved. Retain hard-feasibility flips independently of value ties. An optional registered distance can support a genuinely multidimensional minimum when its weights and domain have a decision rationale.

**D2 diff**

```diff
@@ -1866,2 +1866,2 @@
-| Flip margin | **DESIGN** Report the smallest adverse perturbation, interval of perturbations, or unbounded finding that would reverse the preferred action. Probability is explicitly unstated. For a proposed siding investment, express the delay or volume change at which the ranking reverses, over admissible joint worlds. |
+| Flip margin | **DESIGN** Pin the reference case, affected option pair or requirement, admissible joint domain and named stress axis or path. Report the checked no-flip bound and the nearest witnessed feasible reversal along that path, in its native units. A found reversal without a lower certificate is an upper bound on the first flip. A multidimensional minimum needs a registered distance and an optimality witness. Distinguish loss of feasibility, a value reversal and an unresolved search. Probability remains unstated. |
 | Irrelevance finding | **DESIGN** Use a documented stability witness when a decision is invariant over all admitted perturbations in the tested domain. The witness names the exact decision and domain, including any residual inputs it leaves open. |
@@ -1879 +1879 @@
-    FlipMargin { witness: FlipWitnessRef }, // Probability deliberately absent
+    FlipMargin { witness: FlipWitnessRef }, // Resolves axis/path, pair or requirement, no-flip bound and witnessed reversal
```

Extend `PO-EPI-11` with a siding comparison whose test domain admits a nearer feasibility flip and a farther value reversal. Stop search after finding the farther reversal and require an upper bound with unresolved lower side. A change from hours to minutes must preserve the physical threshold. This reuses the existing certificate machinery for the option menu and gives `next_actions` a precise experimental target.

## 10. Make the micro and capital bets use their owning decision gates

**Analysis and rationale.** BET-2 cites the arrival-parity gate for downstream decision agreement, and sends a class directly to live micro–meso coupling. §15 gives these different judgments to `GATE-MICRO-1`, `GATE-MICRO-2` and `GATE-MICRO-3`. It exhausts key refinement and T2a-live before `KILL-MICRO-LIVE` permits full coupling. Separately, ID-33’s M1 floor and M2 target are different outcomes. A miss on the 40-minute target changes campaign budgeting when the floor still passes.

BET-5 gives low median and p95 interaction alone the power to discard coupled valuation. §25.7 and `KILL-CAP-1` require small interactions **and** low exact-case selected-portfolio regret **and** no forced bundles at the class in question. The permanent serial-chain case shows why changing “and” to “or” would be expensive. These are corrections to the summary consumers, applying DR-2, ID-33 and C-B5-01 as adjudicated. [Micro gates](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round2.md:5394), [Capital gates and kills](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round2.md:10115)

**D1 diff**

```diff
@@ -780 +780 @@
-| BET-2 | **One meso kernel, compiled micro** (B2 H-003, confirmed-provisional, amended). A pure integer mesoscopic kernel fed by tick-quantized running-time and headway tables reaches the same downstream decisions as micro, from a short line to the continent, at a fraction of the cost. | On small synthetic networks, policy choice or regret differs between meso-with-tables and micro on demand for a decision class (DR-2). Or the kernel misses its throughput gate after one redesign (≤ 1 µs per event on a subdivision world, ≤ 2 µs continental), measured on a scheduled core allocation (MF-4, ID-33). Or meso cannot stay D0. | `GATE-KERN-1` (T-KERN-1), `GATE-MICRO-1`, `KILL-KERN-D0`, `KILL-MICRO-LIVE` (§15; was B2 GATE-KERN-01, GATE-TIER-01, KILL-INT-D0; KILL-MICRO-LIVE keeps its B2 name, B2:1064) | M1–M2 | Live micro–meso coupling for the failing train classes only. Or meso at D2 per ISA, stated everywhere, with cross-ISA paired comparisons refused (RC-607; B2:1067). |
+| BET-2 | **One meso kernel, compiled micro** (B2 H-003, confirmed-provisional, amended). A pure integer mesoscopic kernel fed by tick-quantized tables preserves the downstream decisions tested against micro on demand at lower cost. | Per class, TA-1D fails its registered choice or regret tolerance. Separately, after queue and layout redesign the scheduled T-KERN-1 run misses the M1 floor (≤ 1 µs per event subdivision and ≤ 2 µs continental), or the kernel fails D0. The separate M2 continental target is ≤ 1.1 µs/event (MF-4, ID-33). | `GATE-KERN-1/8`, `GATE-MICRO-1` (arrival), `GATE-MICRO-2` (decision and regret), `GATE-MICRO-3` (variant cost), `KILL-KERN-D0`, `KILL-MICRO-LIVE` (§15 and App. B.5) | M1–M2 | Refine table keys and retest the failing class. Use T2a-live where it passes its own tests. Full live coupling is built only for classes that fire `KILL-MICRO-LIVE` after both steps. A missed M2 target with a passing floor budgets 72 min/sim-year/core. A D0 failure follows `KILL-KERN-D0`: D2 per ISA, with cross-ISA paired comparisons refused (RC-607). |
@@ -783 +783 @@
-| BET-5 | **Capital is a set function** (B5, confirmed-provisional as amended by C-B5-01). Rail projects interact strongly enough that a portfolio chosen with forced joint evaluations and cluster oracles beats an additive program on selected-portfolio regret. | On synthetic corridors the median normalized interaction is below 5% and the p95 below 15%. Or additive valuation shows bounded regret for most decision classes. | `GATE-CAP-1/2`, `KILL-CAP-1` (§25; was B5 GATE-CAP-01/02, KILL-CAP-1); the three-link serial-chain fixture (permanent) | M2–M3 | Additive valuation per decision class wherever its regret is bounded (B8 §1.5). Interactions are kept only where measured. |
+| BET-5 | **Capital is a set function** (B5, confirmed-provisional as amended by C-B5-01). Rail projects interact strongly enough that a portfolio chosen with forced joint evaluations and cluster oracles beats an additive program on selected-portfolio regret. | Decide per registered class by §25.7. The coupled treatment is unnecessary only where median interaction is < 5%, p95 < 15%, additive selection regret is ≤ 2% of the exact-case value range, and no forced bundle is present. Fewer than 10 exact cases for the class leaves the verdict `Unresolved` (all thresholds TARGETs owned by §25). | `GATE-CAP-1/2/3`, `KILL-CAP-1` (§25 and App. B.5); the three-link serial-chain fixture (permanent) | M2–M3 | Use additive valuation only on the scope that earns `Additive`. Keep coupled evaluation where needed, and issue a screening card with the evidence gap where coverage is unresolved (B8 §1.5). |
```

## 11. Bring the overview and implementation checker into agreement

**Analysis and rationale.** Round 2 corrected §0.2’s determinism condition but the handed-off change never reached §39.4, which still requires a replay digest for every class. This is an executable contradiction. It would fail a correct D3 producer without a bitwise digest and gives a D4 producer with a D2 replay path the wrong proof requirement. Condition 6 also needs the same interpretation as §8.1’s typed artifacts and §7.2’s explicit role disposition for outputs outside fitting or scoring.

The title and reading guide can identify the assembled revision and direct implementers to Appendix L. The Trip Plan codename row needs both packages from ID-57. These edits remove contradictory directions at the first point where a fresh implementer looks for them. [Round-2 hand-off to the checker owner](/Users/jemanuel/projects/franken_railroads/planning/rounds/R2_integration_I1.md:152), [Current mechanical checker](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round2.md:14148)

**D1 diff**

```diff
@@ -13 +13 @@
-| Version | 0.1, first comprehensive pass, assembled from ten parallel drafts (D1–D10) written against one binding spine. Review rounds follow (Appendix K). |
+| Version | 0.1, round-2 assembly of the first comprehensive plan. Ten parallel drafts (D1–D10) share one binding spine. Appendix K records the review history. |
@@ -43,3 +43,3 @@
-Appendices A–K hold the glossary, the verdict register and ID crosswalk, and the process record. §0.4 tells each kind
-of reader where to start. Every substantive statement carries one label (§0.1). Railroad terms are defined in
-Appendix A.
+Appendices A–L include the glossary, verdict register, ID crosswalk, process record and generated binding rulings.
+§0.4 tells each reader where to start. §0.1 defines the evidence labels, and Appendix A defines railroad terms.
@@ -121 +120 @@
-| 6 | Its claims carry Gauge labels with evidence roles. | Outputs typed as `Claim` (§8), each with its evidence role (Calibrate, Validate or Monitor). | The no-laundering checks (§7) |
+| 6 | Its substantive outputs carry Gauge labels and an explicit evidence-role disposition. | A `Claim` or typed artifact with resolvable Claim references (§8.1). Each Claim carries §7.2's `RoleBinding`, including the explicit disposition for outputs outside fit or score. | The no-laundering checks (§7) |
@@ -331 +330 @@
-| **Trip Plan** | A car's planned itinerary: which blocks and trains it should make, with planned times. | It holds the operating plan that every car's itinerary comes from. | Blocking, train plan, car trip plans, empty distribution, power. `frr-plan` | §16 |
+| **Trip Plan** | A car's planned itinerary: which blocks and trains it should make, with planned times. | It holds the operating plan that every car's itinerary comes from. | Blocking, train plan, car trip plans, empty distribution, power. `frr-plan` owns schema and checks. `frr-plan-solve` owns the engines (ID-57). | §16 |
```

**Geometry Car companion diff**

```diff
@@ -14160,2 +14160,2 @@
-| 5 Determinism class | Declared class plus a replay-digest test at that class (GATE-DET-REPLAY, GATE-DET-TABLE) | Undeclared class, or no digest test |
-| 6 Gauge labels | Outputs are typed `Claim` with an evidence role; NL checks (PO-EPI-5) and the claim lint (GATE-EPI-7) pass | A raw number on a substantive output, or "reconciled" on public support |
+| 5 Determinism class | Select the required receipts from §0.2 condition 5 and §36 by declared class. Check a separate fixed-input replay declaration separately. | Missing class or class-specific receipt. A D3 tolerance pass with a binding decision flip fails. A D2 replay proves only the declared replay path for a D4 production run. |
+| 6 Gauge labels | Resolve the §8.1 Claim or typed-artifact Claim references and check §7.2 role dispositions, PO-EPI-5 and GATE-EPI-7. | Substantive output without its Claim contract, an absent role disposition, or "reconciled" on public support. |
```