# Review round 2, slice A: Title block, Part 0 (document control), Part I (thesis) and Part II (Gauge, the epistemic core)

| # | Title | Kind | Impact | Plan lines affected |
|---:|---|---|---|---|
| 1 | Bind current Claim use to current permissions, freshness and qualification | architecture | high | 1505–1507, 1519–1536 |
| 2 | Prove the whole information cutoff for forecasts and hindcasts | correctness | high | 1124–1126, 1716–1733, 1749–1752 |
| 3 | Make outcome selection part of the forecast gate and monitor | test | high | 1769–1777, 1809–1813 |
| 4 | Resolve one authoritative check record through a foundation type | architecture | high | 1555–1563, 1593–1596 |
| 5 | Encode the reporting populations behind US, Canadian and Mexican metrics | domain | high | 1711–1714 |
| 6 | Require robustness certificates to account for every plausible alternative | architecture | high | 1667–1671, 1682–1684 |
| 7 | Separate Shortline-1 delivery, observed improvement and qualification | consistency | high | 866–885 |
| 8 | Give each Dispatcher result its own disposition and fallback | consistency | high | 730, 1045–1053 |
| 9 | Make implementation proofs match the declared determinism class | test | medium | 114, 125–126 |
| 10 | Pin binding rulings and carry their operative defaults into the overview | correctness | medium | 18, 89–90, 390, 699–700 |

I read all 1,829 assigned lines, the heading index, the binding inputs and the relevant round-one decisions. The diffs quote `PLAN_round1.md` and name the destination draft. The hunk labels use sections or nearby symbols so the integrator can locate them after line offsets change. No revision reverses a binding ruling. The new admission rules and fixtures below are proposed designs. I checked the cited source definitions and counterexample arithmetic, and the read-only review leaves implementation and performance unmeasured.

## 1. Bind current Claim use to current permissions, freshness and qualification

Round 1 correctly made Claims immutable and separated them from `UseAssessment`. The remaining gap is in the meaning of a current use. The public `ClaimUse` sketch accepts an arbitrary anchor and cut, and the prose evaluates freshness and suspension “at that cut.” The cache requirements enumerate several revisions without requiring an assessment instant or an expiry boundary. A report can age past its freshness limit while all those revisions remain constant. The same thing can happen when a grant expires at a stated instant. A cache can therefore return the old successful answer even if the caller specifies the same principal and purpose. The planned suspension fixture only exercises a ledger change.

Give the service an authenticated current-use context and retain the historical cut as evidence context. Pin the original assessment for replay, then check current authorization before returning it. For current use, evaluate freshness against an explicit service-supplied instant and resolve permission and qualification against current committed revisions. Inside the pure crate these remain explicit inputs. Cache the immutable closure as before. For the expensive current checks, reuse a result only when the full resolved context matches and the earliest applicable expiry is still in the future. This is a bounded check on a cache hit and avoids turning every view into a full graph walk. Interlocking should consume the use-time revisions in its existing send preflight. [§29.7 release procedure](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:10780) · [§37.3 partner custody and term changes](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:12433)

```diff
--- a/planning/drafts/D2_partII_gauge.md
+++ b/planning/drafts/D2_partII_gauge.md
@@ §8.2 — issuance history and current use @@
-**DESIGN** The canonical Claim body records only issuance-time assessments and witnesses, so a historical result never changes under the same `ClaimId`. Freshness varies with the query, redaction with the principal, and a monitor can suspend a qualification after issuance. Use-time guards therefore return a separate `UseAssessment` that references the Claim ID and the requested anchor, evidence cut, principal, purpose and scope; freshness, redaction and qualification suspension are evaluated at that cut. Historical replay pins the original assessment inputs. A new effect use rechecks the current qualifying dependencies, including its exact binding qualifications, in the §29 release workflow. A correction or a new evidentiary assertion creates a new Claim with a `supersedes` link; a monitor alarm creates a new assessment, not a cascade of reissued Claims.
+**DESIGN** The canonical Claim body records issuance-time assessments and witnesses. A correction or new evidentiary assertion creates a new Claim with a `supersedes` link. A monitor alarm creates a new assessment while existing Claim IDs retain their historical meaning.
+
+**DESIGN** The service resolves a Claim use into one of two contexts. Historical replay reproduces the recorded assessment at its original evidence cut, subject to a separate current authorization check on retrieval and disclosure. Its assessment is ineligible as a current decision or effect preflight. Current use carries the evidence cut and a trusted context containing the authenticated principal, authorized purpose, applicable delivery and permission revisions, evaluation instant and qualification-ledger position. The service resolves this context from the committed views for the request. Gauge takes the context as explicit input and evaluates freshness at the evaluation instant. A caller's supplied anchor or principal reference cannot select an older permission or qualification state for current use. §29.7 rechecks the current binding qualifications and the preflight's revisions at its send boundary.
@@ §8.2 — memoization @@
-**DESIGN** Immutable closure summaries may be cached by the canonical input DAG and transformation revision. A use-time guard cache additionally binds the full evidence cut, lane, policy revision and qualification-ledger position. A cache hit and a fresh walk emit the same authorized result, and the uncached walk is the correctness reference. Cab exposes only the permitted projection of closure metadata. A benchmark compares cold and warm closure checks on a shared-input report batch and reports nodes visited, time and memory (HYPOTHESIS until measured).
+**DESIGN** Cache immutable closure summaries by canonical input DAG and transformation revision. A current-use cache key binds the Claim, evidence cut, authenticated principal and capability scope, purpose, expected scope, lane, and permission, guard and qualification revisions. Reuse a result only before its earliest freshness, grant or receipt expiry. If a guard cannot establish that reuse horizon, evaluate it at the current instant. An uncached walk is the correctness reference. Cab exposes only the permitted projection of closure metadata. Benchmark cold and warm checks on a shared-input batch and report nodes visited, time and memory (HYPOTHESIS until measured).
@@ ClaimUse @@
     expected_scope: ScopeKey,
     requested_lane: Lane,
+    context: UseContext,               // Resolved by the trusted service; never deserialized from a caller's request
 }
+
+enum UseContext {
+    Historical { assessment: AssessmentRef },
+    Current { view: CurrentUseViewRef, evaluated_at: UtcInstant },
+}
@@ UseAssessment @@
-    freshness: Availability,              // Evaluated at the cut
+    freshness: Availability,              // Original assessment for replay; evaluated_at for current use
@@ §8.5 — exercise elapsed time without a new commit @@
 | `GATE-EPI-3` | **TARGET** Before Cab's M1 proof, every registered substantive output in the vertical slice passes claim and refusal parity. Four worked examples pass on labelled fixtures, including both an eligible narrower result and a refused stronger request. |
+
+**DESIGN** Extend `PO-EPI-10` with a warm view immediately before report or grant expiry. Advance the supplied instant to the boundary with no new ledger commit. Cached and uncached current reads must agree on the expired disposition. Repeat with a historical cut, a different purpose and a second principal on the same public evidence. An authorized auditor can still replay the original receipt. A principal that lost retrieval rights receives only the permitted refusal.
```

## 2. Prove the whole information cutoff for forecasts and hindcasts

An exact archive vintage proves which source bytes were available. It does not prove that the predictor used only information available at the origin. For example, a historical yard report can be authentic while a modern crosswalk silently resolves a terminal rename using later data. A partly fitted feature normalizer or manually curated training label can carry the same hindsight. The `PublicHindcast` witness currently reads as a proof about source inputs, and §24.8 makes the vintage check central. Require the cutoff over the full **information-bearing dependency closure**. A modern reader may decode historical bytes under a fixed recipe. When the method itself was selected with later evidence, the product can still measure a frozen method on an honest rolling-origin study and label that result separately from reconstruction of an original decision.

There is a second mismatch in §10.2. It requires a durable commit before the civil target period starts, calls the commitment “clock-independent,” and accepts a `ForecastRegistration` already carrying a `RecordStamp`. A ledger sequence establishes order within the ledger. It needs a trusted time comparison to establish that a receipt preceded an external reporting-period boundary. Have the ledger issue the stamp and preserve the role plan, origin and predictor pin for both arms. The input cutoff and commitment deadline are different checks. This extends round one’s stable target and idempotent resolution without reopening either. [§21.4 as-of fitting](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:7071) · [§24.8 retrospective cards](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:8678) · [§32.4 calendar resolution](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:11765)

```diff
--- a/planning/drafts/D2_partII_gauge.md
+++ b/planning/drafts/D2_partII_gauge.md
@@ §6.3 — after the principal visibility contract @@
+**DESIGN** A cutoff applies transitively to all information-bearing dependencies, including learned features, fitted parameters, curation and identity crosswalks, human corrections and effective regime inputs. Each dependency carries an eligible version or a recipe that can rebuild it solely from eligible evidence. A deterministic re-reader of archived bytes may run today under a pinned recipe. When the method was selected after the origin, label the result a reconstructed hindcast and record the method-selection cut. Evidence from the tested period used to choose the method makes that period discovery evidence. A historical replay of an original prediction or decision requires its original artifact and committed inputs.
@@ §10.2 — prospective commitment @@
-**DESIGN** Store as-issued predictive distribution or finite ensemble, the raw and any corrected prediction as separate candidates, a seasonal-naive benchmark trained at the same cutoff, a missingness/revision rule, target window, author, artifact digest, role plan and metric version. Register a point forecast with a compatible declared score when the distribution is unavailable. For a period forecast the durable commit must precede the **start** of the target period. A forecast after that boundary can have a separately registered nowcast scope and is ineligible for the prospective family. A clock-independent commitment receipt pins the then-current anchor.
+**DESIGN** Store the as-issued prediction, the raw and any corrected prediction as separate candidates, and a seasonal-naive benchmark trained at the same cutoff. Pin each fitted artifact, its §6.3 dependency closure, the role plan, target window, metric and missingness/revision rule. A point forecast uses a compatible registered score. The ledger assigns the durable commit position and witnesses its time with the registered trusted clock. Resolve the target-period start to an instant under §32.4. Both commitments must be witnessed before that start, and their information cuts must be eligible at their declared origin. If clock precision or uncertainty straddles the start, prospective eligibility stays unresolved. A forecast issued after the start can register a separate nowcast scope.
@@ ForecastRegistration @@
     author: ArtifactOrPrincipalRef,
-    committed_at: RecordStamp,
+    committed_at: RecordStamp,       // Assigned by the ledger from its commit and clock witness
@@ ForecastLedger @@
-    fn admit(&mut self, forecast: ForecastRegistration) -> Result<ForecastRef, Refusal>;
+    fn admit(&mut self, request: ForecastRequest) -> Result<ForecastRef, Refusal>;
@@ §10.5 — extend the existing admission fixture @@
+**DESIGN** `ForecastRequest` carries the registration inputs without the ledger-assigned stamp. Extend `PO-EPI-13` with pre-cut source bytes and a post-cut yard alias or fitted feature. The historical claim fails until that dependency is replaced with an eligible version or demonstrably rebuilt from eligible inputs. Also plant a backdated request and a commit-time witness spanning the target boundary. Neither earns a prospective receipt.
```

## 3. Make outcome selection part of the forecast gate and monitor

Round 1 froze the candidate’s issuance roster, separated abstention from missing outcomes and required dependence-adjusted information. A different selection mechanism survives those changes. The publisher may release a partial week or make a release ineligible in a way associated with the result. A monitor can then use a predictable stake on a systematically selected set of outcomes. Prespecifying the exclusion rule makes the computation reproducible. The conditional expectation used in the monitor’s proof still has to hold for the selected units.

An illustrative null makes the problem concrete. Suppose actual coverage is 80%. The reporting mechanism publishes all misses and one quarter of hits. Forty percent of the weeks resolve and only half of those are hits. Even unlimited independent weeks converge to 50% resolved-only coverage. Reversing the selection mechanism can hide deterioration. The STB documents real partial weeks and restatements, which makes this a relevant fixture. The example makes no claim about the actual cause of any STB gap. [STB Rail Service Data](https://www.stb.gov/reports-data/rail-service-data/)

Bind a confirmatory receipt to a reporting population and its conditional observation rule. For claims over the scheduled population, a cheap distribution-free check on coverage uses the observed hits as the lower count and treats every missing outcome as a potential hit for the upper count. Skill with unbounded losses needs a justified analysis of missing outcomes or a receipt confined to the resolved population. Register fixed-design tests against the actual skill and coverage thresholds, and require the chosen uncertainty rule to support both. An optional operational alarm remains useful while confirmation is pending. [§21.9 prospective gate](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:7498)

```diff
--- a/planning/drafts/D2_partII_gauge.md
+++ b/planning/drafts/D2_partII_gauge.md
@@ §10.3 — outcome availability @@
 **DESIGN** Keep the numerator and denominator for scheduled, registered, resolved, paired, missing, excluded and revised cases. Report time blocks, carrier/yard coverage and any forecast windows that overlap. A full yard × week grid increases descriptive power. The independent or conditionally valid monitoring unit may still be the release week. Coverage on the reported population qualifies that population. Conformal intervals require registered exchangeability or an independently justified variant, with its own coverage checks.
+
+**DESIGN** Freeze the enrollment population, resolution deadline and population to which promotion would apply. Distinguish late or partial source releases from candidate abstention. For scheduled-population coverage, report the missing-outcome bounds `[hits / scheduled, (hits + unresolved) / scheduled]` before sampling uncertainty, using the registered eligible denominator and weighting rule. Permit a narrower inference only with a registered, justified observation model. Score losses for the resolved population at that scope. A scheduled-population skill claim needs a justified treatment of unresolved losses, or a bound sufficient for the registered decision.
@@ §10.4 — condition on the actual observation process @@
+**DESIGN** The conditional-null guarantee must cover the stream actually scored, including the timing and selection of partially observed blocks and any changing yard weights. Freeze the unit-opening order, resolution deadline and stake inputs before observing that unit's outcome. Process each unit at its registered closure in the declared order. Log late releases on their registered diagnostic or revision track. If eligibility is revealed only with the outcome, demonstrate the null under that observation process before using a confirmatory update. Otherwise keep descriptive scores or a separately justified fixed-design result. A preregistered exclusion or a large effective sample size alone supplies no conditional guarantee.
@@ §10.5 — promotion and potency @@
 **DESIGN** An EP 724 pass can qualify a named-yard weekly dwell forecast against the published series. A Form 55 pass can qualify the stated monthly system forecast. A car-level estimated time of arrival, an unreported yard and an operating-plan or capital decision require their own binding input and outcome evidence. Shadow or override evidence can support agreement, error and model-conditional estimates. Causal improvement requires its own identifying design (C-B3-02). Promotion eligibility never sets an authority flag.
+
+**DESIGN** For `GATE-YC-PROSP-01`, freeze how the registered uncertainty calculation establishes the 0.10 minimum skill and the 0.72–0.88 coverage band at the claimed population. Favorable point estimates with sufficient enrollment give descriptive evidence when the bounds still cross a relevant threshold. A confirmatory receipt declares its fixed or sequential method, error allocation and observation contract. §21 and §40 reference that contract for the pass disposition.
+
+**DESIGN** Extend `PO-EPI-14` and `GATE-EPI-6` with illustrative informative missingness. At a true hit rate of 0.80, publish every miss and one quarter of hits. The resolved-only coverage is 0.50. The fixture must reject promotion or withdrawal for the scheduled population based on that selected fraction. A second fixture with an admissible observation process must retain the declared monitoring behavior under delayed delivery.
```

## 4. Resolve one authoritative check record through a foundation type

§8 gives `CheckReceiptRef` a `ClaimType` owned by §39. The only concrete enum sketch is inside Geometry Car’s obligation-registry sketch, while §35.2 permits `frr-claim → frr-core` and puts `frr-harness` above the pure crates. A literal implementation must choose between a reverse dependency and a duplicated enum. §40 also defines `CheckKind` independently, with two additional integrity and decision-evidence tags. These taxonomies have legitimate uses. They need one mapping when the same check is represented in a receipt, obligation, Claim and rendering.

There is a separate integrity issue with a free `kind` field next to a receipt digest. The typed reference can carry a correct digest and an incorrect relabeling of its contents. Make the receipt authoritative. Keep §39.2 as the semantics and wording owner, put the shared wire discriminant in the foundation, and resolve an opaque reference through the existing evidence port. The authoritative receipt carries its kind and scope. This makes checks cheap to reuse over a batch and gives `GATE-EPI-7` an enforceable negative fixture beyond matching words in Markdown. [§35.2 dependency rules](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:12215) · [§39.2–39.3 check taxonomy and Rust sketch](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:12613) · [§40.2 receipt schema](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:12878)

```diff
--- a/planning/drafts/D2_partII_gauge.md
+++ b/planning/drafts/D2_partII_gauge.md
@@ §8.3 — check identity and ownership @@
-```rust
-// §39.2 owns ClaimType { KnownAnswer, Parity, ValidatedScoped(PublicLeg), Reconciliation { partner }, Performance }.
-struct CheckReceiptRef {
-    receipt: ContentHash,           // The GateReceipt or check receipt (§40.2)
-    kind: ClaimType,                // Referenced, never redefined, by Gauge
-}
-```
+**DESIGN** §39.2 owns the semantics and wording of `ClaimType`. Its shared wire type and the opaque `CheckReceiptRef` live in `frr-core`. The §39 and §40 registries use the same declared mapping: holdout and prospective map to their respective `ValidatedScoped` legs, and engineering integrity and decision evidence have no MF-1 claim type. Gauge resolves a reference through `EvidenceRead` to the immutable receipt identified by its digest. The receipt supplies the actual kind, producer, scope and result. Receipt promotion checks all of these plus the applicable role and lane. A renderer derives its claim type from that verified resolution. Any carried display copy must match it.
@@ §8.5 — extend the reverse-edge and receipt tests @@
+**DESIGN** Extend `PO-EPI-10` and `GATE-EPI-7` with a real parity receipt presented as prospective evidence, a valid receipt for a different reporting population, and a public receipt labelled partner reconciliation. All three fail the corresponding promotion or rendering check. The dependency fixture checks that Gauge, Geometry Car and the receipt renderer share one wire definition without Gauge importing the proof crate. The ID-40 bookkeeping control still passes.
```

## 5. Encode the reporting populations behind US, Canadian and Mexican metrics

The plan carries units, dates and geography well. The reporting **inclusion rule** is the remaining weak spot. The following cases can all pass a unit-and-key check while counting the wrong freight:

- **United States.** UP’s filed EP 724 methodology excludes run-through, stored, bad-order and maintenance-of-way cars from terminal dwell and defines which events start and end the clock. UP also changed the arrival and departure definitions effective December 2, 2019. Reproducing a workbook cell can establish parity while a simulator that averages all cars in the yard still implements the wrong observation operator. [UP methodology filed with the STB](https://www.stb.gov/wp-content/uploads/UP_Methodology.pdf)
- **Canada.** Statistics Canada’s survey identifies intermodal receipts reported separately by equipment type as included in receipts from US connections. Its published national tonnage presentation uses non-intermodal loadings, intermodal loadings and receipts from US connections as the three components. A continental balance can double-count a receipt by adding a subcomponent again, or mislabel the Canadian received-from-US vector as unique shipments or the flow through a particular gateway. [Monthly Railway Carloadings Survey, Parts II and IV](https://www.statcan.gc.ca/en/statistical-programs/instrument/2732_Q1_V5) · [Statistics Canada published components](https://www150.statcan.gc.ca/n1/daily-quotidien/250226/cg-d002-png-eng.htm)
- **Mexico.** ATTRAPI’s public technical description for the inspected release says concessionaire net tonnes cover *local* and *remitido* traffic, while tonne-kilometers cover all traffic types. Dividing those series can yield a precise ratio with no supported mean-haul interpretation. The published main O-D series also needs release-specific inclusion and coverage checks before it can support a closure equation. I could verify the official technical description through its indexed text. Direct access to the page returned 403 and I did not inspect the pinned CSV dictionaries or their row counts. The proposed fixtures make that release-level verification an admission condition. [ATTRAPI technical descriptions](https://www.gob.mx/attrapi/articulos/datos-de-acceso-abierto-para-consulta-y-analisis) · [datos.gob.mx freight register](https://www.datos.gob.mx/dataset/registro_carga_sistema_ferroviario_mexicano)

Use the existing Gauge estimand and support contract to pin the inclusion rules. Give Test Track and Yard Check the same registered projection contract, with hand-computed fixtures so their agreement cannot mask a shared mistake. This makes the continental screen and its evidence-gap cards more useful. A card can identify the missing compatible denominator or population and still show the two series at their supported scopes.

```diff
--- a/planning/drafts/D2_partII_gauge.md
+++ b/planning/drafts/D2_partII_gauge.md
@@ §10.2 — after the source-target table @@
+**DESIGN** Each registered series segment binds a reporting-population recipe: reporter perimeter, eligible movements or equipment, start and end events where applicable, exclusions, and the numerator and denominator behind any rate or mean. Waybill pins the definition and Yard Check and Test Track consume the same version as the forecast registry. Shape and unit parity alone cannot admit a crosswalk.
+
+| Known-answer fixture | Expected scope |
+|---|---|
+| US — UP EP 724 terminal dwell | **FACT** UP's filed methodology excludes run-through, stored, bad-order and maintenance-of-way cars. Arrival/departure definitions changed effective 2019-12-02. **DESIGN** Trace one eligible car through the declared start and end events and plant a run-through car. The latter changes yard inventory while leaving the UP dwell denominator unchanged. Pin the definition version across the change. [UP EP 724 methodology](https://www.stb.gov/wp-content/uploads/UP_Methodology.pdf) |
+| Canada — StatCan carloadings | **FACT** The survey marks Part IV intermodal receipts as included in traffic received from US connections. **DESIGN** Emit the applicable published vectors separately. Plant a receipt already included in the US-connections total and catch a second count in a national total. A named-gateway or unique-shipment claim requires an independently supported mapping. [Statistics Canada survey](https://www.statcan.gc.ca/en/statistical-programs/instrument/2732_Q1_V5) |
+| Mexico — ATTRAPI freight | **FACT** The inspected publisher description gives local and remitido traffic for concessionaire net tonnes and all traffic types for tonne-km. **DESIGN** Verify the perimeter against each pinned release and dictionary before using either target. Plant an additional traffic type in tonne-km only and refuse a mean-haul ratio without a like-population denominator. An absent main O-D pair stays outside observed coverage unless the release supplies a stronger basis. [ATTRAPI technical descriptions](https://www.gob.mx/attrapi/articulos/datos-de-acceso-abierto-para-consulta-y-analisis) |
```

The §14.4 and §21.4 consumers should reference these recipes. The tests compare the independently expected reported values and denominators with both consumers’ results.

## 6. Require robustness certificates to account for every plausible alternative

Round 1 put a real proof requirement behind “robust.” §9.3 says the witness binds the action set, encloses paired differences and proves the preferred action feasible. It leaves open how an implementer handles a competitor whose feasibility is unresolved. That gap matters in NS-2. An option generator may omit a detour because a dated right is unresolved, then certify the best of the remaining options. Even an exact solver would give a misleading headline if the registered menu silently lost that plausible alternative. The plan should distinguish a certificate over a supplied menu from a certificate of optimality over all feasible actions in the model.

Use a per-alternative disposition already compatible with the paired-bound machinery. For each alternative and relevant part of the domain, show a checked infeasibility witness or a checked bound on its possible advantage over the candidate where it could be feasible. If an option’s feasibility or value could still change the result, keep it in the explanation and rank the next admissible probe against that gap. This lets a large screen spend detailed simulation where it could change the decision. A cheap route or rights exclusion can close part of the search, and an unresolved alternative with a checked negligible upside need not consume more compute. [NS-2 decision contract](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:892) · [§24.6 DecisionCard views](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:8652)

```diff
--- a/planning/drafts/D2_partII_gauge.md
+++ b/planning/drafts/D2_partII_gauge.md
@@ §9.3 — proof over the whole decision menu @@
-**DESIGN** A DecisionCard distinguishes sampled stability from a robustness witness. A sample can find a counterexample but cannot certify an ordering, because an unsampled combination of rights, usable capacity and obligations can reverse it. The witness binds the objective, requirements, action set and admissible domain, encloses the paired differences over that domain (an exhaustive fixture, a checked analytic or optimization bound, or another witness covering the declared set), and proves that the chosen action meets the binding requirements there. Only such a witness supports `DecisionIrrelevant` or a "robust" ordering. Where the proof is incomplete, the card exposes the sampled result and the unresolved comparison, plus any constructive reversal that may be shown to the principal. An inconclusive search is still useful when it names the binding input and an admissible next probe. A bound that settles the decision lets a study stop early; a counterexample targets refinement at one bottleneck, data gap or regime (§24.4, §24.6; NS-2, BET-9).
+**DESIGN** A DecisionCard declares its objective, hard requirements, admissible joint domain, materiality tolerance and versioned option menu. It says whether the menu is supplied, generated with unresolved coverage, or certified exhaustive for the claim. A robust choice inside the menu needs a nonempty admissible domain and a checked witness that the chosen action is feasible throughout it. For each competitor, prove infeasibility on the excluded subdomain and bound its possible advantage on the remainder, including cases where its feasibility is unresolved. A zero-tolerance ranking needs a corresponding checked bound. An allowed positive regret tolerance is stated with the resulting claim.
+
+**DESIGN** A sample can supply a constructive reversal when it establishes the world and the relevant feasibility and value predicates. An unresolved competitor stays on the card with its checked bound, the binding evidence gap and any authorized next probe. `DecisionIrrelevant` applies only to the witnessed decision and domain. An exhaustive fixture or checked analytic or optimization bound can stop a study early. A sampled result retains its sample support. A wider optimality claim needs a completeness witness for the action generation as well as the comparison (§24.4, §24.6; NS-2, BET-9).
@@ §9.4 — extend the proof fixture without adding a new gate @@
+**DESIGN** Extend `PO-EPI-11` with an illustrative three-option screen: a feasible incumbent, a proven dominated detour and a third option whose unresolved right could make it feasible and better. A certificate over the first two options passes only for that named pair. The full-menu certificate fails until a checked infeasibility or advantage bound closes the third option. Repeat with an empty admissible domain to catch vacuous success.
```

## 7. Separate Shortline-1 delivery, observed improvement and qualification

NS-1 currently labels the verdict `frr.verdict/1`, while §28.5 shows `/2`. More consequentially, its M1 target mixes a whole-company integration proof with a positive comparative value result and a foil campaign. §27.10 already specifies the stronger delivery test: a single trace from quote to management close, with a cross-desk disruption and planted breaks. It explicitly assigns qualification to a later campaign. Requiring the M1 agent to show a favorable interval can turn no evidence of improvement into an integration failure, or encourage tuning Shortline-1 until the chosen example is favorable.

Keep the ten-year comparison, illustrative hazard and value targets, and all foil tests. Label their uses. The M1 status should establish whole-company operation and report honest benchmark results. A later promotion uses §28’s registered decision program, sample rule and failure dispositions. An 80% display interval remains valuable to the reader. Its exclusion of zero cannot stand in for the campaign’s allocated error threshold. Also retain every assigned episode in the disposition counts. A world proved infeasible for the class has a distinct meaning from a failure caused by the candidate. This aligns NS-1 with ID-13, §27’s adopted round-one fixture and the owner’s demand for early full-company operation. [§27.10 M1 integration gate](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:9849) · [§28.5 verdict schema](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:10153) · [§28.8 qualification lane](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:10321)

```diff
--- a/planning/drafts/D1_part0_partI.md
+++ b/planning/drafts/D1_part0_partI.md
@@ NS-1 — verdict schema @@
-- *What the verdict record shows* (`frr.verdict/1`, B3:602–613):
+- *What the verdict record shows* (the registered §28.5 schema, `frr.verdict/2` in this plan; originated in B3:602–613):
@@ NS-1 — delivery and comparison @@
-- *Measurement.* Sealed Shortline clusters, the matched-budget default F-02, and gap closure against the exact oracle
-  F-03 on fixture variants. The foil audit (F-01, F-04, F-05, F-07–F-10) runs before any campaign (B3:675).
-- **TARGET.**
-  - Requirements are satisfied in every episode not classed `infeasible-for-class`.
+- *Measurement.* Run the §27.10 sentinel shipment from quote through cash reporting, with replay and the disconnected
+  handoff, duplicate settlement and forced-default controls. Report the ten-year trajectory against matched-budget
+  F-02 and gap closure against exact F-03 on its own fixture horizon. Use `GATE-ARENA-2` and the F-01 vacuity
+  fixture at M1. Run the full §27–§28 foil audit before the qualification campaign.
+- **TARGET.** `GATE-GYM-SHORTLINE` owns M1 delivery. The comparative targets below are reported separately under §28.
+  The M1 demonstration carries `reality: no-claim` and its observed comparison. Qualification requires its own campaign.
+  - Report the requirement disposition of every assigned episode. Apply §28's registered treatment of invalid,
+    refused, candidate-infeasible and class-infeasible runs and retain the denominator for each.
@@ NS-1 — keep the illustrative value target in scope @@
-  - Ten-year EV beats F-02, with a paired 80% interval that excludes zero. §28 owns the definition of this value
-    target: a matched-budget comparison with the default under requirement gates (ID-13). The paired sample follows
-    the MF-18 rule, n ≈ (1.96·s_Δ/h)², and rare-outcome claims are reported separately.
+  - Ten-year EV beats F-02, with a paired 80% display interval above zero (illustrative TARGET, ID-13). The
+    comparison uses matched budgets under §28's requirement gates. A promotion instead uses §28.8's registered
+    rule and allocated error level. Use the MF-18 precision rule for sample planning and report rare-outcome
+    claims separately.
```

## 8. Give each Dispatcher result its own disposition and fallback

BET-3 still treats the M2 gate as one pass or fail. §30.17 already defines three results: architecture value versus plan-only and reactive, the model’s incremental value versus the same plan with OR exceptions, and the cost comparison with the naïve arm. Its `KILL-AGENT-PLANEX` triggers on demonstrated architectural defeat after a discovery-only revision and fresh holdout. A cost miss, an unavailable provider or an inconclusive comparison has a different disposition.

Consider a plan-plus-exceptions controller that beats both structural baselines and is more expensive than the 15% token target. That result constrains the model lane and leaves evidence in favor of the architecture. If the matched OR exception arm performs just as well within a stated margin, that is useful product evidence for the operating desks. If the study is underpowered, neither claim follows. Put §30’s distinction in the bet and make §40 and §43 consume the individual receipts. This is a round-one integration defect with direct consequences for the M3 funding decision. [§30.17 canonical gate and kill](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:11292) · [§40 aggregate gate wording](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:13068) · [§43.7 fallback](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:13761)

```diff
--- a/planning/drafts/D1_part0_partI.md
+++ b/planning/drafts/D1_part0_partI.md
@@ §2 — how to interpret BET-3 @@
+**DESIGN** Resolve BET-3 through the three `GATE-AGENT-1` dispositions in §30.17: architecture value, incremental value
+of the model at the same exception triggers, and cost versus the naive arm under the registered EV margin. The
+falsifier cell names tests of different claims. Each disposition records whether the comparison supports the claim,
+demonstrates a miss, is inconclusive, or lacks an admitted arm. `KILL-AGENT-PLANEX` uses only the architecture
+disposition and requires an evidenced qualifying baseline that dominates after the allowed discovery-only revision
+and a fresh holdout. Its fallback uses the winning baseline with the registered coordinator. An LLM coordinator
+needs scoped evidence and provider admission. Model or cost results narrow the claims and tested lanes they address.
+`KILL-AGENT-LLMOPS` retains its M3 operational-desk test.
@@ NS-9 — report all three outcomes @@
-- **TARGET.** The hybrid beats plan-only and reactive on EV with requirements satisfied. `GATE-AGENT-1` (§30), the
-  canonical M2 gate, requires ≤ 15% of the naive arm's tokens at no worse EV. ≤ 10% stays as an illustrative stretch
-  TARGET; the plan's own short-line arithmetic gives about 13% before measurement. The naive agent stays in the report
-  as a baseline, and the report shows the exception ablation's incremental EV, requirements and compute result.
+- **TARGET.** Report the three `GATE-AGENT-1` dispositions (§30.17). The architecture target is higher EV than
+  plan-only and reactive with requirements satisfied. The model-increment result is the paired comparison with
+  Plan + OR exceptions, including EV, requirements and compute. The cost target is ≤ 15% of the naive arm's
+  tokens with EV inside the registered non-inferiority margin. ≤ 10% remains an illustrative stretch TARGET;
+  the illustrative arithmetic is about 13%. Retain the naive baseline in the design and record the disposition of
+  its comparison, including an unadmitted or unmeasurable arm.
```

During integration, place the first hunk directly below the bets table. §40 and §43 should reference §30.17 for the trigger and coordinator rather than retaining their current single failure rule.

## 9. Make implementation proofs match the declared determinism class

The seventh-condition framework is useful, but condition 5 mechanically asks for a replay-digest test “at that class” for D0 through D4. §36 gives D3 a tolerance and decision agreement contract. D4 describes an external or unspecified producer, and §28.8 qualifies external-agent behavior separately while replaying recorded actions at D2. The literal implementation checker in §39.4 can therefore reject a correct D3 tool or pressure an implementer to show a D4 provider digest that only demonstrates replay of captured bytes.

Give the checker a specific evidence contract per class. Keep the integrated certificate at the weakest participating class and test fixed-input replay separately. Fixture a bounded D3 difference that changes a choice, and a D4 producer whose captured actions replay exactly. The first catches decision-sensitive numerical error. The second catches false promotion of the integrated result. This preserves the spine’s seven conditions with an executable definition of condition 5. [§36.1 class definitions](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:12293) · [§36.4 determinism and tolerance gates](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:12375) · [§39.4 implementation checker](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:12663)

```diff
--- a/planning/drafts/D1_part0_partI.md
+++ b/planning/drafts/D1_part0_partI.md
@@ §0.2 — condition 5 @@
-| 5 | Its determinism class (D0–D4) is declared and checked. | The declared class, plus a replay-digest test at that class. | §36 |
+| 5 | Its determinism class (D0–D4) is declared and checked. | D0: exact contract and reference replay. D1/D2: digest parity over the declared backend set or within each pinned backend. D3: registered tolerance and decision-agreement evidence. D4: producer classification, exact capture at the replay boundary, and verification of any separately declared fixed-input replay class. | §36; the §39.4 checker selects the required receipt by class |
@@ §0.2 — applying condition 5 @@
 - **Pure model crates.** These meet condition 5 at their declared class. The meso kernel's class is D0 (B2 §0). An
   integrated run is certified at the weakest participating class (CF-03).
+- **Captured external actions.** A D4 producer and a D2 replay from its action log carry separate receipts under
+  §36.2. Exercise the §39.4 checker with a D3 case that meets the numerical tolerance but flips a binding decision,
+  and with a D4 run whose D2 replay succeeds. The former fails the decision check. The latter retains D4 on the
+  integrated run and D2 on the declared replay.
```

## 10. Pin binding rulings and carry their operative defaults into the overview

The title and process record stop at ID-49. The assigned source of truth includes ID-56. Two newer rulings already matter to a reader starting here. ID-50 requires a decided provider position for the requested use before exposure and requires a second check at every outbound transfer. §1.9 currently mentions a check only at session start. ID-51 resolves the conflict the R1 integrator raised about OD-10. NONGOAL-01 correctly reflects it, but §0.1’s ERR-5 summary still says an owner can override the no-real-time-control exclusion except where law bars it.

Keep a reviewed ruling cutoff and bind it to the input revision used at assembly. That makes the range reproducible while letting a later assembly incorporate new decisions. Bring the two summaries into agreement with the operative register, including ordinary internal-use admission under ID-50. These are applications of the rulings, with no new owner decision. [ID-50–ID-56](/Users/jemanuel/projects/franken_railroads/planning/INTEGRATION_DECISIONS.md:54) · [Round-one integrator’s question about OD-10](/Users/jemanuel/projects/franken_railroads/planning/rounds/R1_integration_I1.md:58)

```diff
--- a/planning/drafts/D1_part0_partI.md
+++ b/planning/drafts/D1_part0_partI.md
@@ Title block — binding input cutoff @@
-| Binding inputs | `planning/PLAN_SPINE.md`; `planning/brenner/B8_adjudication_and_verdict_register.md` (wins over the spine and over B1–B7); `planning/MOR_FOLD_IN.md` (MF-1…MF-18, same standing as B8); `planning/INTEGRATION_DECISIONS.md` (ID-1…ID-49, same standing, including its explicit supersessions such as ID-42 over ID-16) |
+| Binding inputs | `planning/PLAN_SPINE.md`; `planning/brenner/B8_adjudication_and_verdict_register.md` (wins over the spine and over B1–B7); `planning/MOR_FOLD_IN.md` (MF-1…MF-18, same standing as B8); `planning/INTEGRATION_DECISIONS.md` (reviewed through ID-56 for this assembly, same standing, including explicit supersessions such as ID-42 over ID-16). Appendix K records the assembled input revision or digests and the ruling cutoff. |
@@ §0.1 — operative scope @@
-   - ERR-5: the loss-function ranking, "no real-time control of any real train" and "free data only unless a partner
-     appears" are defaults that the owner may override, except where the law independently bars the action.
+   - ERR-5: the loss-function ranking and the free-data default carry their OD-10 basis. The real-time control
+     exclusion originated as a case-author default. The operative NONGOAL-01 follows B8 §1.3 and ID-51. Any
+     change to that row requires a B8 amendment and legal-floor review.
@@ §0.6 — retain one ruling cutoff @@
-   Operator rulings on cross-draft conflicts bind through `planning/INTEGRATION_DECISIONS.md` (ID-1…ID-49).
+   Operator rulings on cross-draft conflicts bind through `planning/INTEGRATION_DECISIONS.md` at the assembly
+   cutoff in the title block, with the input revision recorded in Appendix K.
@@ §1.9 — provider admission @@
-- **Provider lanes.** Provider identity is a manifest field. Results are segregated by provider lane, and the licence
-  positions registry is checked at session start, pending the owner's decision on the licence rider (OD-01, E047).
+- **Provider lanes.** Provider identity is a manifest field and results are segregated by lane. The licence positions
+  registry checks the requested use at session admission and again at every outbound transfer. A blocked, missing
+  or undecided position is refused with RC-306 before exposure. A recorded absence of a Restricted-Party relationship
+  supports a decided permitted ordinary internal-use position under ID-50. OD-01 remains open (E047).
```