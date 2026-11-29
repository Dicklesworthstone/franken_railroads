# Review round 4, slice A: Title block, Part 0 (document control), Part I (thesis) and Part II (Gauge, the epistemic core)

| # | Title | Kind | Impact | Plan lines affected |
|---:|---|---|---|---|
| 1 | Preserve producer licence scope when a query narrows its evidence | architecture | high | 1289, 1296–1301, 1605–1612, 1648 |
| 2 | Give each primary forecast one durable, retryable roster slot | architecture | high | 1990–2008, 2037–2047 |
| 3 | Distinguish structural non-identification from limited data | correctness | high | 1463, 1485 |
| 4 | Prove the counting basis before aggregating railroad measures | domain | high | 1704, 1972, 1978–1983 |
| 5 | Specify the seasonal comparator and test the actual skill threshold | test | high | 1984, 2114 |
| 6 | Bound guard-cache reuse in both directions | architecture | medium | 1654–1656, 1689, 1795–1800 |
| 7 | Price the traffic and the siding against the right counterfactuals | correctness | medium | 559–565, 1166 |
| 8 | Make the public-data bet and its fallback agree with Yard Check | consistency | medium | 32–36, 257–260, 789 |

I read lines 1–2130 in full, checked the relevant owner sections and round 3 dispositions, and verified that all eight diffs pass `git apply --check` against the two owning drafts, individually and together. The diffs propose design changes and fixtures. Their implementation remains future work. No proposal requires reversing a binding ruling.

## 1. Preserve producer licence scope when a query narrows its evidence

Round 3’s `EvidenceCutId` fixes an important replay problem. It also exposes an ambiguity in the meaning of *could read*. In §6.3 it describes the input set after applying the requested cutoff, role and lane. In §8.2 that same set drives licence and confidentiality inheritance. Waybill’s LIC-3 applies to the capabilities of the producing job, agent session or human reviewer. Those capabilities can cover a wider set than one query.

For example, a reviewer may have access to ShareAlike layers while choosing which public-only corridor report to publish. The public query and its used inputs can be identical to those of a genuinely Open-only producer. Under LIC-3 the two production sessions still have different taint. A digest of the narrow cut alone cannot establish which session produced the result.

Keep the resolved cut for eligibility, the used set for reproducibility, and the trusted producer access set for taint. This adds one immutable reference at the Claim boundary and leaves the kernel hot path alone. Waybill can use its existing LIC-3 capability witness. BD-0023 can exercise the distinction on a pure fixture, and Waybill’s BD-0029 can exercise it at the source schema freeze with the actual read adapters.

```diff
--- a/planning/drafts/D2_partII_gauge.md
+++ b/planning/drafts/D2_partII_gauge.md
@@ -108,3 +108,3 @@
 
-**DESIGN** Other Parts cite a resolved evidence cut by one identifier, `EvidenceCutId`. It is the content address of a `ResolvedCut`: the `AsOf` above, the licence-lane ceiling of the reader, the evidence-role plan where the consumer restricts roles, and the digest of the could-read set that resolution produced. The cut is resolved before any input or cache read. A Roadbed projection receipt (§12.5), a world's conditioning cut and parameter evidence (§14.3), an identifiability report, fit cut or holdout manifest (§21.3), a Paymaster posting manifest (§23.4.3), a recourse information set (§24.5) and a regime version (§26.3) therefore each name exactly the evidence they could read. Equal identifiers mean equal cuts. Two cuts with the same anchor and cutoff but different `InformationCut` variants, principals, delivery positions, lanes or roles get different identifiers. An identifier proves which cut a result used. It does not grant current permission to read that cut, which is rechecked at each retrieval (§8.2). Within Gauge, `ClaimUse` (§8.2), `Provenance` (§8.2) and forecast admission (§10.2) also take the identifier, never a raw anchor plus `InformationCut`. Those are query inputs: two requests with the same anchor and cutoff can have different eligible evidence, and rebuilding the missing lane, role and could-read fields from defaults on a warm cache or a retry would change what a stored result means. Only the resolver consumes an unresolved `AsOf`. The identifier is a foundation wire value in `frr-core` (§35.2), so crates below Gauge can cite a cut without depending on `frr-claim`. Gauge owns its meaning and its resolution.
+**DESIGN** Other Parts cite a resolved evidence cut by one identifier, `EvidenceCutId`. It is the content address of a `ResolvedCut`: the `AsOf` above, the licence-lane ceiling of the reader, the evidence-role plan where the consumer restricts roles, and the digest of the eligible input set that resolution produced. The cut is resolved before any input or cache read. A Roadbed projection receipt (§12.5), a world's conditioning cut and parameter evidence (§14.3), an identifiability report, fit cut or holdout manifest (§21.3), a Paymaster posting manifest (§23.4.3), a recourse information set (§24.5) and a regime version (§26.3) therefore each name exactly the evidence they could read. Equal identifiers mean equal cuts. Two cuts with the same anchor and cutoff but different `InformationCut` variants, principals, delivery positions, lanes or roles get different identifiers. An identifier proves which cut a result used. It does not grant current permission to read that cut, which is rechecked at each retrieval (§8.2). Within Gauge, `ClaimUse` (§8.2), `Provenance` (§8.2) and forecast admission (§10.2) also take the identifier, never a raw anchor plus `InformationCut`. Those are query inputs: two requests with the same anchor and cutoff can have different eligible evidence, and rebuilding the missing lane, role and eligible-input fields from defaults on a warm cache or a retry would change what a stored result means. Only the resolver consumes an unresolved `AsOf`. The identifier is a foundation wire value in `frr-core` (§35.2), so crates below Gauge can cite a cut without depending on `frr-claim`. Gauge owns its meaning and its resolution. The cut limits this query. LIC-3 separately records the producing session's full accessible scope (§8.2).
 
@@ -115,7 +115,7 @@
 
 struct ResolvedCut {
     as_of: AsOf,                        // Anchor, cutoff, InformationCut and simulation cursor
-    lane_ceiling: Lane,                 // Highest licence lane the reader may read (§11)
-    roles: Option<RolePlanRef>,         // Evidence roles, where the consumer restricts them (§7.2, §11)
-    could_read: ReadSetRef,             // Every admitted input this cut lets the reader see (§11)
+    lane_ceiling: Lane,                 // Restriction for this query, never permission to open a store
+    roles: Option<RolePlanRef>,         // Evidence roles, where the consumer restricts them (§7.2, §11)
+    eligible: ReadSetRef,               // Admitted inputs this resolved query can consume (§11)
 }
@@ -424,9 +424,10 @@
 
 struct Provenance {
     parents: Vec<ClaimId>,
     sources: Vec<SourceArtifactRef>, // Waybill §11: snapshot, field/row, upstream lineage
     transformation: Option<RecipeRef>,
-    cut: EvidenceCutId,              // Authorized cut and full could-read scope for LIC-3 (was read_set: ReadSetRef)
-    used_inputs: ReadSetRef,         // Exact information-bearing inputs used, including transform dependencies
+    cut: EvidenceCutId,              // Eligibility for the actual computation (§6.3)
+    used_inputs: ReadSetRef,         // Exact information-bearing inputs used, including transform dependencies
+    producer_access: ReadSetRef,     // Trusted LIC-3 capability read set of the production session (§11)
     witnesses: Vec<WitnessRef>,
 }
@@ -467,3 +468,3 @@
 
-**DESIGN** `Provenance` keeps two read sets apart. `cut` names the producer's authorized `EvidenceCutId`, and its full could-read scope drives taint and confidentiality (LIC-3, NL-7). `used_inputs` lists the information-bearing inputs actually consumed, including transform dependencies, and serves reproducibility and the §6.3 cutoff check. Construction fails when a claimed used input lies outside the resolved cut. An input that was eligible and readable but unused still taints the output, without becoming a purported dependency of a fitted artifact, and the smaller used set gives an agent a shorter, more relevant explanation of how a result was produced.
+**DESIGN** Resolve three sets at Claim issuance. The evidence cut fixes the inputs eligible for the recipe, principal, role and cutoff. The used set names the inputs actually consumed, including inherited data and transform dependencies, and must be a subset of that cut. Waybill's production adapter binds the producer access set to the capabilities of the actual job, agent or attestation session under LIC-3 and NL-7. Join that set and inherited lineage for taint and confidentiality, even when the authorized query excluded those inputs or the producer did not use them. An unproved producer access set cannot earn an Open claim. Current retrieval checks the resulting restrictions separately. For a clean-lane alternative, recompute with a genuinely restricted producer and admissible inherited inputs (§11). Record the three digests and use the smaller used set for the authorized explanation. **PO-EPI-10 fixture (BD-0023):** identical public inputs and query cut run in an Open-only session and a session with an additional ShareAlike capability. An unused restricted input changes taint only in the broader session. A producer that consumes a restricted input excluded by the cut fails construction in either session. Insist on identical disposition on warm and cold paths and preserve recipient projection under §6.5.
 
```

## 2. Give each primary forecast one durable, retryable roster slot

The existing clock witness proves precedence for a particular committed registration. The resolver also prevents an outcome revision from adding a second update to the same monitor. Registration still lacks a key that answers a different question: which forecast counts for one arm, yard, origin and horizon? Two workers can submit different timely forecasts for the same roster item. Both can have valid commitments, and neither the timestamp nor per-`ForecastRef` close tells the scorer which one to use. A lost acknowledgement can create the same ambiguity on an ordinary retry.

Key primary issuance by the pre-enrolled roster slot. Identical bytes recover the original anchor. A conflicting payload leaves that anchor intact. Raw, corrected and secondary runs retain explicit tracks when enrolled in advance. Commit only after the prediction body and its dependencies resolve, so a pre-period pointer alone cannot secure a forecast that materializes after the period starts.

BD-0022 can implement the pure transition against a controlled port without importing `frr-store` or waiting for WP-05. For the live path, §45 should wire BD-0159 to BD-0046’s native durable-publication evidence in addition to its existing synthetic releases. BD-0270 remains the filing step before enrollment. This uses the round 3 fixture-before-live ordering and gives its new race case a real persistence boundary.

```diff
--- a/planning/drafts/D2_partII_gauge.md
+++ b/planning/drafts/D2_partII_gauge.md
@@ -809,7 +809,9 @@
 
 ```rust
-// What a caller submits. It carries no stamp; a request that tries to supply one is refused.
-// (was: these fields sat directly on ForecastRegistration)
-struct ForecastRequest {
+struct ForecastSlotRef(ContentHash); // Gauge's frozen roster item
+
+// What a caller submits. It carries a roster slot and no stamp; caller-supplied stamps are refused.
+struct ForecastRequest {
+    slot: ForecastSlotRef,
     claim: ClaimId,
     author: ArtifactOrPrincipalRef,
@@ -856,9 +858,6 @@
 
 trait ForecastLedger {
-    fn admit(&mut self, request: ForecastRequest) -> Result<ForecastRef, Refusal>; // The ledger builds the registration,
-                                        // makes it durable, then appends its ForecastCommitWitness; an idempotent retry
-                                        // recovers a witness already appended for the same anchor
-    fn close(&mut self, forecast: ForecastRef, acquisition: AnchorRef)
-        -> Result<Resolution, Refusal>; // Registered service only; retries return the committed disposition
-                                        // (was resolve(forecast, outcome: ClaimId) -> ScoreReceiptRef: first caller wins)
+    fn admit(&mut self, request: ForecastRequest) -> Result<ForecastRef, Refusal>;
+    fn close(&mut self, forecast: ForecastRef, acquisition: AnchorRef)
+        -> Result<Resolution, Refusal>; // Registered service only; retries return the committed disposition
 }
@@ -866,3 +865,5 @@
 
-**DESIGN Why.** An immutable parser snapshot secures source bytes. A forecast commit secures what was predicted using which information. The two receipts together catch a late prediction, a mirror substitution and an ex post cleanup whose final values otherwise look entirely plausible (mining §10.1, B4:496–504, 532–537).
+**DESIGN** A `ForecastSlotRef` is the content address of a frozen roster item keyed by campaign, target, origin/horizon, arm and issuance track (for example raw or corrected). The roster fixes the permitted origin, author or artifact policy, and which tracks enter comparison before outcomes are visible. By slot, publish the canonical request digest, its resolved immutable prediction and the registration atomically at one anchor. Validate the referenced Claim body and fitted artifact digest and the eligible dependency closure before publication. A byte-identical retry recovers the same anchor and any already attached witness, even after the deadline. Different bytes at the same slot are a typed conflict and neither replace the record nor get a new witness. Other pre-enrolled tracks retain their own slots and denominators. Diagnostic registrations and unfilled slots supply no extra primary score or monitoring unit.
+
+**DESIGN** `frr-claim` owns the transition and checks, with a synchronous test port for compare-and-append and the injectable clock at BD-0022. The live composition supplies durable compare-and-append through the §33 store adapter and appends clock evidence only after its durable acknowledgement. BD-0159 uses the native adapter and the existing synthetic releases to exercise the same transition before BD-0270 authorizes enrollment. Race identical submissions and then different payloads for one slot, lose the first acknowledgement, and retry after period start. Exactly one request and anchor survive, the original witness alone can qualify it, and the losing request has no primary score. Fail a pre-period commit containing a reference to prediction bytes that resolve only after the commit. The source snapshot proves the bytes published by Waybill. The anchor and its witness prove which prediction was already durable before the period (mining §10.1, B4:496–504, 532–537).
 
```

## 3. Distinguish structural non-identification from limited data

Section 7.3 permits `Unidentified` for equal likelihood, and §21 already reserves that verdict for demonstrated structural ambiguity. Equal likelihood at the observed data can arise under very different observation laws. For example, a zero observation is equally likely under two unit-variance normal models centered at −1 and +1. Another observation of the same kind could discriminate them. In the plan’s existing X,Y example, another observation of X alone still leaves the likelihood invariant to Y at fixed X. That problem calls for a different measurement.

The distinction changes the repair an agent should get. A wide sample-compatible range can justify gathering more data of the same kind. Structural ambiguity calls for measurements that distinguish the competing configurations. A solver timeout may instead justify further computation. The proposed control makes all three responses testable without another model or a larger data campaign. Section 21.4 and Appendix E.6 should use the same distinction when they describe what a near-null direction proves. [Rothenberg, *Identification in Parametric Models*, §2](https://pages.stern.nyu.edu/~dbackus/Identification/id/Rothenberg_id_Econometrica_71.pdf)

```diff
--- a/planning/drafts/D2_partII_gauge.md
+++ b/planning/drafts/D2_partII_gauge.md
@@ -282,3 +282,3 @@
 | `PriorAssisted` | **DESIGN** Report a permitted model-conditional interval or ensemble with contraction and sensitivity diagnostics. Decision use names the prior dependence and checks for a reversal. |
-| `Unidentified` | **DESIGN** Checked admissible configurations at equal or indistinguishable likelihood differ materially on the requested functional. Preserve the witness and offer an independently supported aggregate, a bound or a refusal. The witness tells the user which new evidence could separate the configurations. |
+| `Unidentified` | **DESIGN** Admissible configurations induce the same joint observation law at the registered support while differing materially on the functional. Preserve the equivalence witness and offer a supported aggregate, bound or refusal. Name the observation that could separate the configurations. |
 | `Unresolved` | **DESIGN** The available check can neither certify identification nor establish a counterexample at the requested tolerance, for example after an exhausted search budget, a sampling limitation or an unresolved model admission. Return any checked outer bound and the reason. The remedy may be a better solver, a wider model search or more time rather than new evidence (was folded into `Unidentified`). |
@@ -304,3 +304,3 @@
 
-**DESIGN** `frr-recon::ident` freezes tolerances, observation operators and admissible model forms. For linear operators, check whether feasible movement in the likelihood null space changes the functional by more than its tolerance. For nonlinear, discrete or weakly observed cases, search for likelihood-compatible perturbations over the registered set of forms, including mark swaps, changes of reporting convention and boundary cases. Record optimization bounds or a checked exhaustive witness where available. An inconclusive search leaves identification unproved and returns `Unresolved` with its checked outer bounds. Compare action rankings across the same feasible set. A reversal yields the identified aggregate or decision interval. Only an independent destination check can validate a transfer.
+**DESIGN** `frr-recon::ident` freezes tolerances, observation operators, error and selection models, and admissible model forms. Test structural equivalence against the entire observable law. In a linear model with fixed error and observation process, a feasible displacement in the exact null space of the operator can certify equivalence. In a nonlinear, discrete or censored model, verify the full equivalence witness across all admitted operators, including their masks and selection. Search mark swaps, reporting conventions and boundary cases, and retain checked optimization bounds or exhaustive witnesses. A local Jacobian or near-null search nominates candidates for that check. Separately bound the functional and paired decision differences over the likelihood-compatible set for the realized sample. A wide certified range maps to `Partial` unless there is a structural witness. An unfinished search maps to `Unresolved` with its checked outer bound. Either range can support a decision interval or a coarser Claim. Only an independent destination check can validate a transfer. **PO-EPI-6 control (BD-0157):** let the observed measure have distribution `Normal(theta, variance = 1)` and restrict `theta` to −1 or +1. At observed value zero, both values have equal likelihood and different observable laws. With a tolerance below 2 and both values admitted by the sample rule, the fixture yields `Partial`. A mutant that treats this tie as structural ambiguity fails. The X,Y case below still yields structural ambiguity.
 
```

## 4. Prove the counting basis before aggregating railroad measures

The plan has a live contradiction on speed. Test Track correctly divides eligible train-miles by eligible train-hours for EP 724. Roadbed §12.10 prescribes a time-weighted harmonic mean. For the proposed fixture the two procedures give 28.57 mph and 24.14 mph. Both could pass type and unit checks. Gauge should specify which components an intensive reducer needs, and Roadbed should defer to that contract for this measure. [49 CFR §1250.2(a)(1), GovInfo 2025 annual edition](https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol9/pdf/CFR-2025-title49-vol9-part1250.pdf)

The same defect appears in a continental rollup with quantities that look additive. US EP 724 distinguishes carloads originated and received in interchange. Canada’s survey has a US-connections line whose intermodal detail is already included. Mexico’s published methodology distinguishes the movement types included in system tonnes from those included in tonne-km. Consequently, a delivery can contribute legitimate workload on multiple legs while contributing its cargo mass once to a unique-shipment estimand. The single-shipment fixture makes a join failure visible and leaves the agent with the native published measures. I verified the US rule and the Canadian survey instrument. The Mexican monthly file and dictionary remain subject to the existing admission check. [49 CFR §1250.2(a)(11)](https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol9/pdf/CFR-2025-title49-vol9-part1250.pdf) · [Statistics Canada, Monthly Railway Carloadings Survey](https://www.statcan.gc.ca/en/statistical-programs/instrument/2732_Q1_V5) · [ATTRAPI freight data register](https://www.datos.gob.mx/dataset/registro_carga_sistema_ferroviario_mexicano)

```diff
--- a/planning/drafts/D2_partII_gauge.md
+++ b/planning/drafts/D2_partII_gauge.md
@@ -523,3 +523,3 @@
 | **DESIGN** Anchor, delivery and vintage. Resolve the full input DAG against the named anchor and actor cutoff. Check availability, staleness, effective basis and authorized projection. | Render the permitted state or refuse. Old anchors remain replayable later. Current views compute staleness from committed dependencies. |
-| **DESIGN** Support and arithmetic. Match metric definitions, units, calendar, convention and extent. Aggregate additive quantities on disjoint contributions and use registered weighting for intensive values. | Refuse mixed supports or a non-additive reducer. Exact conservation failures go to the owning subsystem and discrepancy register. |
+| **DESIGN** Support and arithmetic. Match estimand, unit, calendar, reporting perimeter and counting basis. Each extensive reducer proves its contributions disjoint at the counted object or event level. Each ratio reducer carries a compatible numerator and denominator and divides the sums once. A printed ratio can be reproduced at record support under the publisher's own formula. Pooling it as a world functional separately needs compatible components and a positive denominator. | Refuse unproved overlap, mixed basis or unsupported reduction. Keep native-scope Claims and show the missing mapping or component. Exact conservation failures go to the owning subsystem and discrepancy register. |
 | **DESIGN** Identifiability, uncertainty and applicability. Check the structural witness, regime, admissible prior use and exactly one decision-facing UU term. Evaluate the decision over the full applicable interval. | Return the supported bound, coarser function or explicit refusal. Outside the area of applicability, drop the transfer claim. |
@@ -791,3 +791,5 @@
 
 **DESIGN** Each registered series segment binds a **reporting-population recipe**: the reporter perimeter, the eligible movements or equipment, the start and end events where applicable, the exclusions, the numerator and denominator behind any rate or mean, and the reporting calendar. The segment's `PeriodRef` pins the actual target-period boundaries, the source time basis, the boundary precision and the calendar revision alongside the publisher's original period label. The submission deadline, the publication time and the ingestion anchor remain separate clocks (§6.3). Waybill (§11) pins the definition, and Yard Check (§21.4) and Test Track (§14.4) consume the same version as the forecast registry, so a simulator's observation operator reports what the publisher counts. Shape and unit parity alone cannot admit a crosswalk. Each recipe has a hand-computed known-answer fixture, so agreement between the two consumers cannot hide a shared mistake. An evidence-gap card can then name the missing compatible population, denominator or calendar witness while still showing each series at its supported scope.
+
+**DESIGN** The recipe declares the counted event or object and its deduplication key, where evidenced. For a continental rollup, report unique shipments, carrier-leg workload and publisher counts as separate estimands. A shared physical itinerary proves neither a reporting join nor a deduplication key. Public series without an eligible linkage remain native-scope observations or inputs to an explicitly model-conditional crosswalk (§21), with no promotion inherited by the rollup.
 
@@ -798,3 +800,4 @@
 | Known-answer fixture | Expected scope |
 |---|---|
+| US — EP 724 train speed | **FACT** The 2025 edition of 49 CFR §1250.2(a)(1) uses eligible line-haul train-miles divided by hours operated ([GovInfo, 49 CFR Part 1250](https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol9/pdf/CFR-2025-title49-vol9-part1250.pdf), read 2026-11-28). **DESIGN** On synthetic eligible intervals of 100 train-mi in 2 h and 100 train-mi in 5 h, the combined speed is 200/7 mph. Reject an arithmetic mean of 35 mph and a time-weighted harmonic mean of 700/29 mph. Withhold eligible hours and require an evidence gap for this rollup while preserving the source's published speed. §14.4 renders the same ratio from independently traced events. |
 | US — UP EP 724 terminal dwell | **FACT** UP's methodology filed with the STB defines terminal dwell as the average hours a car resides at the terminal, beginning with train arrival, customer release or interchange receipt and ending with train departure, customer placement (actual or constructive), interchange offering or delivery. It excludes cars moving through on run-through trains, stored cars, bad-ordered cars and maintenance-of-way cars. Effective 2019-12-02 the definition of arrival and departure was modified, reflected in the reporting files from the week of 2019-12-11 ([UP EP 724 methodology](https://www.stb.gov/wp-content/uploads/UP_Methodology.pdf), retrieved 2026-11-27). **DESIGN** Trace one eligible car through the declared start and end events. Plant a run-through car, which changes yard inventory and leaves the UP dwell denominator unchanged. Pin the definition version across the 2019 change. |
@@ -802,3 +805,5 @@
 | Mexico — ATTRAPI freight | **FACT** SICT's *Anuario Estadístico 2025* prints the 2025 national rail-freight *distancia media* as 729.9 km. Its displayed national inputs, 94,111.6 million tonne-km and 128,936.2 thousand tonnes, reproduce that figure to the printed precision (94,111.6 × 10⁶ ÷ 128,936.2 × 10³ = 729.91 km); Cuadro 2.2.11's rounded series repeats 128,936, 94,112 and 730 for 2025. In Cuadro 2.2.11 the note marked "a" on tonne-km states that the figures include interline, *remitido*, received and transit traffic; a second note, also marked "a", lists local, received, transit and *remitido* traffic, so the annual table does not unambiguously fix the net-tonnes perimeter. Both tables cite ATTRAPI as source ([SICT Anuario 2025, Cuadros 2.2.10–2.2.11, printed p. 83](https://micrs.sct.gob.mx/images/DireccionesGrales/DGP/PDF/DEC-PDF/Anuario_SICT_2025.pdf#page=84), read 2026-11-28). **FACT** ATTRAPI's open-data methodology page states that system net tonnes are obtained by summing only the movements reported as local and *remitido*, and tonne-km by summing all movement types ([ATTRAPI datos abiertos](https://www.gob.mx/attrapi/acciones-y-programas/datos-abiertos-441357), read 2026-11-28; was HYPOTHESIS from a search index after the datos.gob.mx register returned HTTP 403 on 2026-11-27). The monthly CSV and its data dictionary were not seen. **DESIGN** Confirm both perimeters on each pinned monthly release and its dictionary before admitting each parser recipe; Waybill owns monthly admission and release lineage. Reproduce the annual statistic as `About::Record` under its published basis, which gives Test Track and Yard Check a shared expected output without implying continuity between the annual table and any monthly release. Plant an additional traffic type in tonne-km only. Keep the valid record calculation, and refuse a physical mean-haul, route or O-D inference without a like-population denominator and a compatible counting convention. An absent main O-D pair stays outside observed coverage unless the release supplies a stronger basis ([datos.gob.mx freight register](https://www.datos.gob.mx/dataset/registro_carga_sistema_ferroviario_mexicano); [ATTRAPI open-data page](https://www.gob.mx/attrapi/articulos/datos-de-acceso-abierto-para-consulta-y-analisis)). |
 
+**DESIGN** Cross-border fixture (pure reducer in BD-0023 under **PO-EPI-10**, outward projection under **PO-EPI-8**): trace one illustrative 100 t shipment loaded in Canada, with eligible runs of 80 km in Canada, 120 km in the US and 50 km in Mexico. Supply each admitted synthetic reporter its eligible contributions under its own recipe. Known answer for unique cargo is 100 t on the sealed shipment manifest. Known answers for workload are 8,000, 12,000 and 5,000 t-km respectively and 25,000 t-km on the disjoint three-leg support. Withhold the shipment linkage in the actor/public projection and refuse the unique-tonnes rollup while retaining the separately scoped reported totals. Plant a receipt counted twice and an aggregation that infers unique cargo from equal units. The policy applies equally to dry-run discovery and a scored public target.
+
 **DESIGN** Store the as-issued predictive distribution or finite ensemble, or a point forecast with a compatible declared score when the distribution is unavailable, with the author, the fitted artifact digest and its §6.3 information-bearing dependency closure, the role plan, the target window, the missingness/revision rule, the metric version, and the resolution and score contracts. Raw and any corrected prediction are separate candidates with distinct registrations. The seasonal-naive comparator, trained at the same cutoff, has its own registration at the same target and evidence cut, and a comparative candidate names that registration. For a period forecast the durable commit must precede the **start** of the target period, resolved to an instant under §32.4's calendar.
```

## 5. Specify the seasonal comparator and test the actual skill threshold

“Seasonal-naive” fixes neither the seasonal match across reporting changes nor the predictive law used for CRPS. A bare lagged point and a distribution based on earlier seasonal errors can give different results for the same candidate. A missing historical match also needs a frozen disposition so the comparator cannot be swapped after seeing a difficult week. The proposed default is an empirical distribution of earlier signed seasonal errors shifted by the previous eligible value. It is a design choice. Its window, minimum history, weights and treatment of the target’s support freeze with the study.

The minimum effect-size test can also be made direct. For positive baseline mean loss, skill of at least 0.10 is equivalent to a nonnegative mean of `0.90 × baseline loss − candidate loss` on the same paired population and weights. A candidate with loss 0.95 against a baseline at 1 has a gain, and the gate still misses. The proposed contrast gives the fresh implementer the statistic to put under the registered uncertainty procedure, and the separate coverage condition remains in force.

Section 21.4 and its gate row should consume this disposition explicitly. Their current blanket GATE-EPI-6 reference reads as a requirement for all confirmation, while that gate tests sequential procedures. A fixed-design receipt still needs its prespecified observation and dependence contract under MF-11.

```diff
--- a/planning/drafts/D2_partII_gauge.md
+++ b/planning/drafts/D2_partII_gauge.md
@@ -803,3 +803,3 @@
 
-**DESIGN** Store the as-issued predictive distribution or finite ensemble, or a point forecast with a compatible declared score when the distribution is unavailable, with the author, the fitted artifact digest and its §6.3 information-bearing dependency closure, the role plan, the target window, the missingness/revision rule, the metric version, and the resolution and score contracts. Raw and any corrected prediction are separate candidates with distinct registrations. The seasonal-naive comparator, trained at the same cutoff, has its own registration at the same target and evidence cut, and a comparative candidate names that registration. For a period forecast the durable commit must precede the **start** of the target period, resolved to an instant under §32.4's calendar.
+**DESIGN** Store the as-issued predictive law, weighted finite ensemble or point with its registered compatible score, plus its author, fitted artifact digest, §6.3 dependency closure, role plan, target window and resolution, missingness, revision, metric and scoring contracts. Raw and corrected predictions are distinct registrations. The canonical seasonal-naive comparator predicts the matched previous seasonal period under a correspondence table frozen for the reporter and calendar before enrollment, including missing periods, definition breaks and unmatched extra weeks. For distributional scoring, shift the matched historical value by the empirical distribution of signed seasonal errors from earlier same-definition, as-of forecast/outcome pairs, under a frozen calibration window, minimum-history rule, weighting and support treatment. Use the same frozen eligible evidence population, input origin, horizon and resolution contract for both arms. Each arm binds its own fit and resolved cut if method-specific roles differ (§7.2). A comparative candidate names its baseline registration. An unavailable seasonal match or insufficient error history records the comparator's absence. A pre-enrolled secondary fallback score or point baseline remains visible on its own track. Each period forecast's durable commit precedes the target-period start under §32.4.
 
@@ -933,3 +933,3 @@
 
-**DESIGN** For `GATE-YC-PROSP-01`, freeze how the registered uncertainty calculation establishes the 0.10 minimum skill and the 0.72–0.88 coverage band at the claimed population, under the observation contract of §10.3–§10.4. Register fixed-design tests against the actual skill and coverage thresholds, and require the chosen uncertainty rule to support both. Favourable point estimates with sufficient enrollment are descriptive evidence while the bounds still cross a relevant threshold. A confirmatory receipt declares its fixed or sequential method, its error allocation and its observation contract. §21 and §40 reference that contract for the pass disposition.
+**DESIGN** For `GATE-YC-PROSP-01`, on the same paired population and weights as the registered CRPS skill, establish positive baseline mean loss for the claimed population and require the lower uncertainty bound at or above zero for the mean of `0.90 × baseline CRPS − candidate CRPS`. Report the ratio when defined. Require the registered coverage uncertainty interval to lie wholly inside [0.72, 0.88] at the claimed population, including §10.3's treatment of missing outcomes. Before enrollment freeze the group and weights, the uncertainty procedure and decision schedule, the minimum information or precision and the error allocation. A qualified result needs both inequalities under that procedure. A fixed-design plan uses its predeclared evaluation point and dependence justification. A sequential plan additionally needs GATE-EPI-6 and §10.4's conditional-null contract for its actual statistic. A race against zero gain, a positive point estimate with a crossing interval, or an undefined skill ratio leaves this promotion unearned. §21 and §40 consume the one scoped disposition. **PO-EPI-14 controls (BD-0188):** baseline mean loss 1 with candidate mean loss 0.95 yields a positive gain and fails the 0.10 effect requirement. A valid seasonal correspondence with known error history yields an exact baseline ensemble. An unmatched extra week and a changed definition keep their enrolled cases and return the declared missing comparator disposition.
 
```

## 6. Bound guard-cache reuse in both directions

The current upper expiry bound handles aging and grant expiration. It also permits a successful result assessed *after* a grant starts to be reused for an earlier trusted assessment instant. Parallel requests can reach the cache in either order, even when their input revisions agree. Caching the full `UseAssessment` also risks returning the old evaluation instant in a newly recorded receipt.

Cache the successful guard verdict and stable witnesses over the intersection of their time intervals. Stamp each new assessment with its own trusted instant. Refusals and checks with an unknown stability horizon evaluate fresh. This preserves the cheap path for repeated valid requests while making the cached and uncached checks comparable on the exact same input. The fixture extends PO-EPI-10’s existing expiry and suspension cases with activation and reverse evaluation order.

```diff
--- a/planning/drafts/D2_partII_gauge.md
+++ b/planning/drafts/D2_partII_gauge.md
@@ -473,5 +473,5 @@
 
-**DESIGN** Immutable closure summaries may be cached by the canonical input DAG and transformation revision. A current-use cache key additionally binds the Claim, the full evidence cut, the authenticated principal and capability scope, the purpose, the expected scope, the lane, and the permission, policy, guard and qualification-ledger revisions. A cached result is reused only before the earliest freshness, grant or receipt expiry among its witnesses (`GuardWitness::expires`, §8.6). A guard that cannot establish that reuse horizon is evaluated at the current instant. A cache hit and a fresh walk emit the same authorized result, and the uncached walk is the correctness reference. This bounds the work on a cache hit to a context comparison and an expiry check, so a current view never forces a full graph walk. Cab exposes only the permitted projection of closure metadata. A benchmark compares cold and warm closure checks on a shared-input report batch and reports nodes visited, time and memory (HYPOTHESIS until measured).
-
-**DESIGN Why.** Every revision in a revision-only key (the earlier design) can stay constant while a report ages past its freshness limit or a grant reaches its stated expiry. A key without an assessment instant or expiry boundary would then return the old successful answer to the same principal and purpose, and a suspension fixture that only exercises a ledger change would not catch it.
+**DESIGN** Cache immutable closure summaries by canonical input DAG and transformation revision. A current-use cache key additionally binds the Claim, full evidence cut, authenticated principal and capability scope, purpose, expected scope, requested lane and permission, policy, guard and qualification-ledger revisions. Each guard with a time dependency returns the stability interval containing the evaluated instant and bounded by the next change in either direction, including report freshness, grant activation or expiry, and receipt applicability. Reuse a cached successful verdict and its static witnesses only inside the intersection of those intervals with an unchanged key. Refusals and guards with an unknown horizon run fresh. Rebuild the `UseAssessment` with the actual evaluation instant on a cache hit. The uncached guard is the reference for the authorized result, and historical retrieval still replays its original assessment. Cab projects closure metadata under §6.5. Benchmark cold and warm shared-input batches by nodes visited, time and memory (HYPOTHESIS until measured).
+
+**DESIGN Why.** Revisions can remain constant while a dated grant starts or expires. In `PO-EPI-10` (BD-0023), assess immediately before activation and retry at activation, warm just before expiry and retry at expiry, and evaluate a trusted earlier instant after warming a later one. The fresh and cached dispositions and their actual assessment times must agree. Inject a point-only guard and require it to run fresh.
 
@@ -508,3 +508,3 @@
     qualification: QualificationStateRef, // Monitor and ledger position of the original assessment, or of the current view
-    witnesses: Vec<GuardWitness>,         // Each carries its expiry, which bounds cache reuse
+    witnesses: Vec<GuardWitness>,         // Static evidence reused only within the common stability interval
 }
@@ -614,8 +614,8 @@
 
 struct GuardWitness {
     guard: GuardId,                 // A registered guard: a §8.3 row or a G-<AREA>-n guard (ID-24)
     revision: GuardRevisionRef,
     outcome: ContentHash,           // Digest of the checked inputs and the result
-    expires: Option<UtcMillis>,     // Earliest freshness, grant or receipt expiry relied on; bounds cache reuse (§8.2)
+    stable_during: Option<Bounds<UtcMillis>>, // Unbounded endpoints allowed; None means assess at this instant only (§8.2)
 }
```

## 7. Price the traffic and the siding against the right counterfactuals

The published fixture shows that the siding-plus-traffic case incurs 24 train-hours of daily delay, which is 6.25 below today’s railroad. That comparison is useful for screening the bundle. It leaves the commercial question unanswered. The relevant comparison for a quote after the siding opens holds the siding fixed.

Under §22.5’s own curve, siding-only delay is 15.125 train-hours per day. New traffic adds 8.875 hours to that case, costing $13,312.50 per day in delay. Keeping the existing direct cost gives a $27,312.50 break-even quote, so the proposed $25,000 quote still loses $2,312.50 per day on the upgraded railroad. The investment decision also needs a siding-only option, the capital and lifecycle costs, and application of the same requirements to every option. The four-arm fixture catches a comparator swap that could otherwise make the commercial desk accept an unprofitable offer. §22.5 and §25 can reuse the same fixture.

```diff
--- a/planning/drafts/D1_part0_partI.md
+++ b/planning/drafts/D1_part0_partI.md
@@ -582,9 +582,17 @@
   *other* trains. Incremental delay costs $62,625/day, total incremental cost including the $14,000 direct cost is
   $76,625/day, and the contribution is −$51,625/day. Reject at this price. Evaluate X bundled with a siding that lifts
   μ to 30 as a separate capital alternative (§25).
 - On an idle branch the error reverses: URCS rejects traffic that C3 values at +$9,000/day.
 
-The magnitudes rest on an M/M/1-shaped delay curve, which is an assumption (B5:870). Only the sign argument, that the
-average is not the marginal when delay is convex, is robust. HYPOTHESIS until `T-ECON-1` (was B5 T-001; App. B.5
-home-area rule) runs in the discrete-event kernel.
+With capacity 30, run the same curve both without X (15.125 train-hours/day) and with X (24.000). X adds 8.875
+train-hours/day relative to the siding-only case, for $13,312.50/day in delay and a conditional break-even quote of
+$27,312.50/day after the same direct cost. At $25,000/day the quote still loses $2,312.50/day with the siding in place.
+The bundle saves 6.25 train-hours/day relative to today's no-X case. The bundle must carry its capital and lifecycle
+costs, and it competes with the siding alone and the no-build cases (§25). All four arms use the same non-intervention
+inputs. A fixture that swaps the quote's no-X comparator to today's railroad must fail.
+
+The magnitudes are illustrative and conditional on §22.5's M/M/1-shaped delay curve (B5:870). A convex aggregate
+delay-cost curve implies that the incremental rate can exceed the starting average. The sign of URCS's error and the
+profitability of a particular quote are **HYPOTHESIS** until tested at the relevant support by `T-ECON-1` (was B5
+T-001; App. B.5 home-area rule) in the discrete-event kernel.
 
@@ -1189,3 +1197,5 @@
     a day plus its empty (§1.3 a: total incremental cost $76,625/day);
-  - the alternative of bundling the traffic with a siding, handed to AFE.
+  - a four-arm bundle comparison (no build / build × no X / X), handed to AFE. The quote test on the upgraded
+    railroad uses the siding-only case. The investment test charges the siding's lifecycle costs and compares
+    feasible alternatives, including building without X (§1.3 a, §25).
 
```

## 8. Make the public-data bet and its fallback agree with Yard Check

BET-1 says to ship density class when `KILL-YC-4` fires. The owning row at line 8887 withdraws segment traffic outputs on the failed scope. Its follow-on paragraph also blocks turning a failed segment estimate into a seemingly qualified density class. An integrator following the thesis table could therefore publish exactly the output Yard Check withdrew. Independently supported density classes on eligible scopes remain useful, as do native public observations, supported aggregates and evidence-gap cards.

The broader thesis also needs a denominator. “Most decision-relevant coordinates” and “nearly every product” leave the reviewer free to change the counting unit after seeing the outcome. The proposed design interprets “most” as more than half of a pre-enrolled functional-by-support roster. Inconclusive cases retain their own count. Individual publication still follows the owner’s scope-specific gate. The title abstract and reading guide then explain the same rule at the level an executive or fresh implementation agent needs.

```diff
--- a/planning/drafts/D1_part0_partI.md
+++ b/planning/drafts/D1_part0_partI.md
@@ -55,7 +55,8 @@
 requirements on safety exposure, law, conservation and contracts first, and then ranks by long-run discounted truth
-cash value. The authority model (Interlocking) has no movement effect type: dispatch output is advice, and real-world
-effects are by default drafts that humans execute. Realism is earned functional by functional against public evidence
-(Yard Check). Every other real-network output says `reality: no-claim`. FA certifies sampled episodes to the cent.
-frankensim gains a rail materials and physics extension (Rail Mill), gated pack by pack and kept off the critical
-path. The plan is ambitious in scope and strict in its claims (B8 §3).
+cash value. The authority model (Interlocking) has no movement or safety-critical effect type. Its dispatch output is advisory.
+The default real-world envelope (R3) produces drafts for human execution through a named approval path. Yard Check qualifies each measured functional
+at the scope of its receipt. Integrated real-network outputs carry `reality: no-claim` until their own binding inputs
+and outcomes qualify. FA certifies eligible sampled episodes to the cent. frankensim gains a rail materials and
+physics extension (Rail Mill), gated pack by pack and kept off the critical path. The plan is ambitious in scope
+and strict in its claims (B8 §3).
 
@@ -280,6 +281,6 @@
    or realizable proceeds, ranks the accepted (C-B3-03). Operating ratio is never an objective (§28).
-5. **Functionals, not fields.** Free data identifies particular functionals, not the segment-level field. Examples are
-   county inventory-allocated fuel, density class, crossing-point counts, system × month train-miles and weekly dwell
-   at named yards. Resolution is an output of identifiability analysis, and that analysis includes a likelihood-based
-   null-space check (B4 H-003; C-B4-01; §21).
+5. **Resolution follows evidence.** Ask for the decision-relevant functional and report the support the evidence
+   warrants. Candidate products include county inventory-allocated fuel, density class, crossing-point counts,
+   system × month train-miles and weekly dwell at named yards. The likelihood-based null-space or feasible-perturbation
+   check sets the supported resolution independently of the requested grid (B4 H-003; C-B4-01; §21).
 6. **Sealed synthetic truth first.** The gym runs on Test Track worlds from M1. A disclosure mirror renders synthetic
@@ -812,3 +813,3 @@
 |---|---|---|---|---|---|
-| BET-1 | **Functionals, not fields** (B4 H-003, confirmed-provisional as amended by C-B4-01). Free data identifies decision-relevant functionals with measured error, and identifiability analysis, not a chosen grid, sets the resolution of every public-network output. | On grouped (county or corridor) public holdouts the identified functionals do not beat the *lowest* baseline error on common cases (C-B4-03), with the candidate's coverage of the frozen eligible roster reported beside the paired score so that refusing hard rows cannot buy skill (§10.3). Or the likelihood null-space check shows that most decision-relevant coordinates are prior-only, so nearly every product collapses to an aggregate or a decision interval. | `GATE-YC-HOLD-01/02`, `KILL-YC-3`, `KILL-YC-4` (§21; was B4 GATE-B4-HOLD-01/02, KILL-B4-01, KILL-B4-02); permanent fixtures: the two-coordinate counterexample and the swapped-segment county (B8 §1.4) | M2 | Ship county, corridor and system aggregates and density class only (the `KILL-YC-4` fallback). The gym keeps synthetic traffic with `reality: no-claim`. |
+| BET-1 | **Functionals, not fields** (B4 H-003, confirmed-provisional as amended by C-B4-01). Free data identifies decision-relevant functionals with measured error. Identifiability analysis sets each public output's resolution. | On grouped county or corridor holdouts, the claimed functional fails its owner gate against the lowest eligible baseline on common cases (C-B4-03), with issuance and fallback accounting on the frozen roster (§10.3). For the broader product bet, freeze the M2 decision-relevant functional × support roster before scoring. More than half of those requests resolving only to prior-assisted, aggregate or decision-interval answers falsifies the proposed decision resolution at that roster. Report unresolved cases separately and leave the broader result open if they could change the verdict. | `GATE-YC-HOLD-01/02`, `KILL-YC-3`, `KILL-YC-4` (§21; was B4 GATE-B4-HOLD-01/02, KILL-B4-01, KILL-B4-02); permanent two-coordinate and swapped-segment fixtures (B8 §1.4). | M2 | Apply each owner disposition to its tested scope. `KILL-YC-3` withdraws continuous segment MGT there. `KILL-YC-4` withdraws segment traffic output there, including density class. Offer independently supported county, corridor or system aggregates, density classes on eligible scopes under OD-05, and evidence-gap cards. Synthetic gym traffic carries `reality: no-claim`. |
 | BET-2 | **One meso kernel, compiled micro** (B2 H-003, confirmed-provisional, amended). A pure integer mesoscopic kernel fed by tick-quantized running-time and headway tables reaches the same downstream decisions as micro (tested against micro on demand), from a short line to the continent, at a fraction of the cost. | Per decision class, on small synthetic networks, TA-1D (T-KERN-16) finds that policy choice or regret differs between meso-with-tables and micro on demand beyond its registered tolerance (DR-2). Separately, after one queue-and-layout redesign the scheduled T-KERN-1 run misses the M1 floor (≤ 1 µs per event on a subdivision world, ≤ 2 µs continental, about 72 min per continental sim-year), measured on a scheduled core allocation (MF-4, ID-33). Or meso cannot stay D0 (T-KERN-4). The M2 continental target (≤ 1.1 µs/event, about 40 min per sim-year per core) is a separate outcome (ID-33): missing it with the floor passed changes campaign budgeting, not the bet. | `GATE-KERN-1` (T-KERN-1, M1 floor), `GATE-KERN-8` (M2 target), `GATE-MICRO-1` (arrival, TA-1), `GATE-MICRO-2` (decision and regret, TA-1D), `GATE-MICRO-3` (variant performance), `KILL-KERN-D0`, `KILL-MICRO-LIVE` (§15 and App. B.5; was B2 GATE-KERN-01, GATE-TIER-01, KILL-INT-D0; KILL-MICRO-LIVE keeps its B2 name, B2:1064) | M1–M2 | Refine the table keys and retest the failing class. Then use T2a-live for the class where it passes its own tests. Full live micro–meso coupling is built only for the classes that fire `KILL-MICRO-LIVE` after both steps. A missed M2 target with a passing floor budgets continental studies at 72 min per sim-year per core, and says so. A D0 failure follows `KILL-KERN-D0`: meso at D2 per ISA, stated everywhere, with cross-ISA paired comparisons refused (RC-607; B2:1067). |
```