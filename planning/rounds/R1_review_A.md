# Review round 1, slice A: Title block, Part 0 (document control), Part I (thesis) and Part II (Gauge, the epistemic core)

| # | Title | Kind | Impact | Round-0 lines affected |
|---:|---|---|---|---|
| 1 | Freeze principal-specific evidence availability at M0 | architecture | high | 1013–1026, 1056–1061, 1123–1129 |
| 2 | Separate immutable Claims from use-time assessments and close the dependency boundary | architecture | high | 1267, 1339–1364, 1393–1399, 1428–1434 |
| 3 | Give forecasts a stable target and exactly-once resolution | architecture | high | 1165, 1549–1579, 1637–1640 |
| 4 | Require enough independent evidence before promoting a public forecast | test | high | 1593, 1599–1611, 1631, 1641 |
| 5 | Make uncertainty change what the agent can do next | feature | high | 840–850, 1466, 1502, 1515–1517 |
| 6 | Correct BET-4’s comparator and make C3 earn its cost | correctness | high | 477–489, 688, 962–974 |
| 7 | Measure whole-company efficiency and isolate the value of LLM exceptions | test | high | 687, 815–834, 953–960 |
| 8 | Distinguish demonstrated non-identifiability from an unfinished search | correctness | high | 1196–1212, 1298–1304, 1241 |
| 9 | Test three-country rights and report definitions at their actual scope | domain | high | 432–448, 1068–1078, 1544–1547 |
| 10 | Separate synthetic realism, inference recovery, and policy qualification | test | high | 519–521, 690, 930–934 |
| 11 | Turn prospecting into a dated facility-service evidence product | feature | medium | 692, 852–865 |
| 12 | Exercise the half-committed settlement in the North Star | test | medium | 883–901 |
| 13 | Encode the binding evidence taxonomy and clean up document authority | consistency | medium | 15–19, 92–97, 150–151, 180–181, 186–204, 293, 353–354, 393–403, 776, 1401–1411, 1629 |

I reviewed lines 1–1649 in full and followed their interfaces into the source registry, calibration, kernel, costing, books, gym, Cab, and gate register. The diffs quote Round 0 and identify the owning draft by path. Hunk labels use Round-0 sections so they remain usable as the drafts move. I propose no reversal of a binding decision. The main new design choices are a persistent visibility cut, immutable Claim bodies with anchored assessments, and explicit decision witnesses. I checked their feasibility against the plan’s dependency and delivery contracts. Their implementation and performance remain to be measured.

## 1. Freeze principal-specific evidence availability at M0

A report can have an effective date, a public release date, an admission anchor, and a delivery date to a particular desk. Each answers a different question. §6 describes the distinction, but `AsOf` makes delivery optional and carries no principal. A caller can therefore construct something that looks like an actor replay with only an anchor and cutoff. That is enough to turn a late-discovered right into apparent foresight or to let one carrier’s delivered copy stand in for another’s. MF-2 requires this distinction at the M0 schema freeze. §40 already mentions it, while §11’s owning `GATE-SRC-FREEZE` row omits it.

Make the actor cut carry positive evidence of visibility. A sparse relation over deliveries and access scopes is sufficient. Common public eligibility can be represented once. For a public hindcast, distinguish an archived vintage proven available by the historical cutoff from the history of what this project actually admitted or what a desk received. The former can be reconstructed later from pinned evidence and must identify itself as such. For a date-only release, eligibility requires the witnessed release interval to end by the cutoff. A release that could have occurred on either side of the cutoff stays unresolved. Preserve authorized historical replay across subsequent corrections, and recheck current permission to retrieve the replay.

Extend PO-EPI-1 and PO-EPI-2 with same-tick ordered deliveries, an ambiguous publication date, an archive admitted after the historical cutoff, and one bilateral report delivered to operators at different times. Each is a cheap fixture with a different failure mode. §11 owns the persisted relation and §27 owns the actor delivery cursor and projection.

```diff
--- a/planning/drafts/D2_partII_gauge.md
+++ b/planning/drafts/D2_partII_gauge.md
@@ §6.3 — information cuts @@
-**DESIGN** Gauge exposes three query meanings. `AsKnown` intersects committed inputs with the principal's delivery cutoff and the applicable public release cutoff. `ValidAt` asks what held at a specified time using a named knowledge anchor and returns uncertainty if the interval is censored. `SourceRelease` reproduces immutable source content at its release digest. A simulation query also pins the world, frontier and actor delivery cursor where applicable.
+**DESIGN** Gauge exposes three query meanings. `AsKnown` selects an explicit information cut. Twin replay uses the historical admission anchor. Actor replay also requires the principal, pinned visibility relation and committed delivery cursor. A reconstructed public hindcast pins an archive anchor and proves the exact inputs were publicly available by the historical cutoff. It identifies itself as a reconstructed public cut. If the release-time interval crosses that cutoff, eligibility is unresolved. `ValidAt` asks what held at a specified time at a named knowledge anchor and preserves censored bounds. `SourceRelease` reproduces immutable source content at its release digest. A simulation query pins the world and frontier. Current access to each replay is checked independently.
+
+**DESIGN** Before M0 schema freeze, Waybill and Roundhouse pin the visibility relation required by MF-2. It binds the exact datum or immutable report version to an allowed principal or audience, the evidence and basis of visibility, and a delivery position where delivery is modelled. Public availability can be shared across principals. An absent visibility witness leaves actor eligibility unproved. Equal timestamps are ordered by the committed delivery position.
@@ §6.3 — AsOf sketch @@
 struct AsOf {
     anchor: AnchorRef,
     cutoff: UtcInstant,
-    actor_delivery: Option<DeliveryCursor>, // §27 owns this cursor
+    information: InformationCut,
     simulation: Option<SimCursor>,
 }
+
+enum InformationCut {
+    TwinRecord,
+    PublicHindcast,
+    Actor {
+        principal: PrincipalRef,
+        visibility: VisibilityRelationRef, // §11 persists the frozen relation
+        delivery: DeliveryCursor,          // §27 owns the cursor
+    },
+}
@@ §6.6 — proof obligations @@
 | `PO-EPI-1` | **DESIGN** Replay the delayed-rights fixture before and after the correction, with and without the instrument and with a checked lag bound. A mutation that substitutes the publication window for either validity bound fails. Extends B1 PO-NET-7. |
 | `PO-EPI-2` | **DESIGN** Twin A and Twin B with equal deliveries and actor-visible rules emit byte-equal canonical actor observations, timing, masks, refusals, repairs and visible metadata until authorized disclosure. Plant a truth-derived trigger, a truth-dependent code and a hidden-ref digest. Cross-reference B3 PO-GYM-02…05 and CF-02. |
+| `PO-EPI-1` / `PO-EPI-2` cut fixtures | **DESIGN** Exercise a date-only release straddling the cutoff, a historical vintage admitted after the cutoff, and a bilateral report delivered at different positions to two principals. A mutation admitting a row at publication instead of delivery, or at an equal timestamp beyond the actor cursor, must fail. Include the visibility-relation fixture in `GATE-SRC-FREEZE`. |
```

## 2. Separate immutable Claims from use-time assessments and close the dependency boundary

`ClaimId` hashes a canonical body that includes colour, availability, calibration and guard receipts. Yet freshness varies with the query, redaction varies with the principal, and a monitor can suspend qualification after issuance. If these are mutable Claim properties, a historical result changes under the same ID. If every change creates a new Claim, a monitor alarm can trigger a cascade of reissued downstream bodies and leave old IDs ambiguous at effect time.

Keep the facts and witnesses asserted at issuance immutable. Return an anchored assessment when rendering or deciding. Historical replay uses the original assessment cut. A new effect checks current eligibility, including its exact binding qualifications, in the release workflow. This also gives the performance work a clear invariant. A pure derivation may memoize closure summaries keyed by immutable inputs. A use-time answer depends additionally on delivery, permission, guard and live qualification state. A cache benchmark should compare cold and warm closure checks for a shared-input report batch and report nodes visited, time, and memory. An uncached check is the reference for correctness.

The other failure mode is a reverse Cargo dependency. §35.2 permits `frr-claim → frr-core` and `frr-authz → frr-claim`. §8’s `SubjectRef`, `SimCursor` and `DeliveryCursor` must therefore be opaque references or wire values owned in the foundation. Gauge can call its `EvidenceRead` port for resolution, with the caller supplying an adapter. A sketch that imports the owning subsystem’s concrete Rust type would invert the DAG. Apply the same reading to `EffectEnvelope` in §6.5, which belongs to Cab composition.

```diff
--- a/planning/drafts/D2_partII_gauge.md
+++ b/planning/drafts/D2_partII_gauge.md
@@ §8.2 — dependency boundary @@
 **DESIGN** Estimand identity includes the quantity definition, unit basis, target population, statistic and source definition where the target is a report. Support identifies points, spans or an aggregate membership basis, plus the target time window. Vintage pins source releases, the knowledge anchor, activity periods, carrier/projection versions and, for simulated claims, the world and model versions. The core forbids ambient time and I/O in claim construction. Other subsystem types below are references.
+
+**DESIGN** References to Waybill, Roadbed, Train Sheet and Roundhouse are opaque versioned IDs or foundation wire values. `frr-claim` checks them through caller-supplied evidence ports under §35.2. Domain crates retain the referenced objects. The combined Gauge and Interlocking envelope in §6.5 is a Cab composition; `frr-claim` owns the epistemic fields.
@@ §8.2 — immutable Claim and use-time assessment @@
 **DESIGN** Fields are private in the authority type. An authorized source constructor makes an immutable leaf. A derivation constructor computes class, evidence floor, lane, validity and guard requirements using the complete provenance closure. An evaluator can attach a receipt to a new Claim only after matching its exact scope. A refusal is a result variant without a numeric field.
+
+**DESIGN** The canonical Claim body records issuance-time assessments and witnesses. Use-time guards return a separate assessment referencing that Claim ID and the requested anchor, principal, purpose and scope. Freshness, redaction and qualification suspension are evaluated at that cut. Historical replay pins the original assessment inputs. New effect use checks the current qualifying dependencies in §29. A correction or new evidentiary assertion may create a new Claim with a supersession link.
+
+**DESIGN** Cache immutable closure summaries by the canonical input DAG and transformation revision. Use-time guard caching additionally binds the full information cut, lane, policy revision and qualification ledger position. Emit the same authorized result on a cache hit or a fresh walk. Cab exposes only the permitted projection of closure metadata.
@@ §8.5 — potency @@
-| `PO-EPI-10` | **DESIGN** The four worked Claim fixtures exercise provenance closure and scope mutation. Alter source support, vintage, lane, target convention or world ID. Require a refusal or scope-appropriate demotion. |
+| `PO-EPI-10` | **DESIGN** The four worked Claim fixtures exercise provenance closure and scope mutation. Alter source support, vintage, lane, target convention or world ID. Require a refusal or scope-appropriate demotion. Warm a successful use check, then suspend its qualification and retry the same Claim ID for a new use. The new use fails, historical replay retains its original assessment, and the cached and uncached guards agree. Check the actual Cargo and feature closure for reverse edges. |
```

## 3. Give forecasts a stable target and exactly-once resolution

`ForecastRegistration.target: ScopeKey` includes an immutable vintage and role binding. The candidate’s forecast inputs are known at issuance. The selected outcome release generally does not exist yet. An implementation that compares complete `ScopeKey`s has to guess the future vintage, mutate the registration, or weaken its equality check. Split the target from the evidence used to predict and to resolve it. Target equality still includes reporting convention, support, population and period. The resolved Claim adds its actual release digest and Monitor role witness.

The public publisher already reports restatements and partial outages. In a partial week, whether the first release is eligible must come from the frozen coverage rule, even when a later workbook looks complete. A mirror may deliver the same target twice. A corrected outcome may provide a second historical score, while it must contribute zero extra units to the original sequential stream. The ledger should key its transactions accordingly. [STB Rail Service Data](https://www.stb.gov/reports-data/rail-service-data/)

§7 allows earlier slices of a series to fit a forecast of future slices. §21.4 currently makes the entire canonical series Calibrate if a lagged feature is used. Replace that downstream rule with lineage-group disjointness over concrete outcome slices and a frozen rolling-origin procedure. The scored target stays in Monitor for the forecast that predicted it. A later forecast may use already-resolved periods according to the precommitted procedure and record its own input anchor and artifact. That preserves a practical seasonal-naive baseline and an auditable learning curve.

```diff
--- a/planning/drafts/D2_partII_gauge.md
+++ b/planning/drafts/D2_partII_gauge.md
@@ §7.2 — rolling-origin role binding @@
 **DESIGN** Waybill owns the frozen `RolePlan`. Its key is a method version and regime paired with a frozen source slice, including release, support, selection, time cutoff and upstream dependency group. `Calibrate` can influence fitting, feature selection and tuning. `Validate` is sealed and scores a frozen artifact. `Monitor` resolves prospective targets with predictions committed in advance. Canonical mirrors of the same rows count as one evidence group. A method can train on earlier slices of the same series and score future slices as Monitor. A later role plan may admit retired observations for fitting. Receipts under the original plan retain their original roles and scope (B4:923–950, C-B4-03).
+
+**DESIGN** In rolling-origin evaluation, freeze the refit procedure, slice boundary and dependency rule before the campaign. At each origin bind the actual fitted artifact and input cut and hold the scored outcome group out of every adaptive fitting step for that forecast. Prior resolved groups may enter later fits under the frozen procedure. §21 consumes these slice-level assignments, including the upstream closure of each mirror and revision.
@@ §10.2 — target identity @@
 struct ForecastRegistration {
     claim: ClaimId,
     author: ArtifactOrPrincipalRef,
     committed_at: RecordStamp,
     input_cutoff: AsOf,
-    target: ScopeKey,
+    target: ForecastTarget,
     horizon: HorizonRef,
@@ §10.2 — stable target and receipt identity @@
-enum Resolution {
+struct ForecastTarget {
+    estimand: EstimandRef,          // Includes report definition and unit basis
+    support: Support,               // Includes the target period and population
+    series_segment: SeriesSegmentRef,
+}
+
+enum Resolution {
@@ §10.2 — durable resolution @@
 **DESIGN Why.** An immutable parser snapshot secures source bytes. A forecast commit secures what was predicted using which information. The two receipts together catch a late prediction, a mirror substitution and an ex post cleanup whose final values otherwise look entirely plausible (mining §10.1, B4:496–504, 532–537).
+
+**DESIGN** At resolution, match the outcome Claim's definition, support and segment to `ForecastTarget`, then check its observed vintage, coverage and Monitor binding against the frozen resolution contract. Use the ledger-assigned commit stamp for both candidate and baseline eligibility. Persist the primary resolution and score once per forecast and score track, and the monitor update once per stream and registered unit. Commit the update with its receipt or use durable idempotent delivery. Concurrent retries return the committed receipt. Conflicting payloads for the same identity enter discrepancy review. A revision track keeps a separate receipt and leaves the primary result and original stream history intact.
@@ §10.5 — replay fixture @@
-| `PO-EPI-14` | **DESIGN** Replayed duplicate releases, dependent mirrors, overlapping windows and revisions cannot spend the same unit twice. Plant a cohort-wide shift, correlated null and out-of-domain scale change. Verify the advertised monitor actions and correct ledger denominators. |
+| `PO-EPI-14` | **DESIGN** Replayed duplicate releases, dependent mirrors, overlapping windows and revisions cannot spend the same unit twice. Resolve an eligible future vintage unknown at registration, then race mirror deliveries and interrupt before monitor acknowledgement. Require one primary score and one stream update after recovery. Plant a partial week, a revision, a cohort-wide shift, a correlated null and an out-of-domain scale change. Verify the resolution rules, monitor actions and ledger denominators. |
```

## 4. Require enough independent evidence before promoting a public forecast

The current M2 language can make 26 calendar weeks and a favourable observed coverage fraction look confirmatory. With 26 independent binary hits at true 80% coverage, the standard error of the fraction is approximately 0.078, almost the full distance from 0.80 to either acceptance endpoint. Dependence can widen it. A panel of yards is still valuable for diagnostics, but correlated rows in a release cannot supply independent replication by multiplication. Keep ≥26 calendar weeks as an enrollment target and require a prespecified information rule for each confirmatory claim. This implements MF-11 and gives M2 a legitimate outcome when data are thin: a scored, descriptive receipt with its actual denominator.

A second issue is the loss-race direction. An e-process testing *no candidate advantage* can support a gain claim when it rejects. A process used to *withdraw* an existing skill receipt needs a null that protects the minimum declared advantage and an alarm in the deterioration direction. Failure to establish skill can leave a candidate unqualified without establishing deterioration. Use the existing undercoverage process for its own conditional null. Test both decisions under a null with a common weekly shock, accepted candidates at the declared edge, and a planted deterioration.

Finally, score service availability alongside forecast quality. A model can improve paired CRPS by omitting the hardest yards or weeks. Freeze the eligible roster, retain the paired score and require a registered minimum issuance rate for any claimed deployment population. The same principle applies to BET-1’s common-case baseline rule.

```diff
--- a/planning/drafts/D2_partII_gauge.md
+++ b/planning/drafts/D2_partII_gauge.md
@@ §10.3 — denominator and abstention @@
 **DESIGN** Keep the numerator and denominator for scheduled, registered, resolved, paired, missing, excluded and revised cases. Report time blocks, carrier/yard coverage and any forecast windows that overlap. A full yard × week grid increases descriptive power. The independent or conditionally valid monitoring unit may still be the release week. Coverage on the reported population qualifies that population. Conformal intervals require registered exchangeability or an independently justified variant, with its own coverage checks.
+
+**DESIGN** Freeze the eligible target roster, candidate issuance minimum and baseline fallback before opening outcomes. Report candidate coverage of the roster, paired skill on common cases, and a full-roster comparison of the candidate-plus-fallback policy where that policy is registered. Separate prediction abstention from unavailable outcomes. Apply the same accounting to grouped public validation when a candidate may refuse difficult rows.
@@ §10.4 — direction of the skill test @@
 **DESIGN** A race against seasonal-naive can use a predictable bounded paired loss difference with a null of no conditional candidate advantage. On a registered bounded outcome domain, normalize by a fixed scale declared before scoring. For unbounded scores, use a separately declared bounded statistic with its own estimand, or keep the raw proper score and use a preplanned inference design. A cap, exclusion or changed normalization must never be chosen after seeing the loss. Overlapping horizons and correlated releases need blocked or conditionally ordered scoring. If neither is justified, report diagnostics without an anytime-valid label.
+
+**DESIGN** Record the direction and decision for each race. A gain test can reject no conditional candidate advantage. A withdrawal test instead protects the registered minimum conditional skill under its null and alarms for deterioration. Lack of evidence for a gain leaves promotion unearned. The monitor test fixtures exercise both directions with correlated releases and a decline from a previously qualifying regime.
@@ §10.5 — confirmatory admission @@
-**DESIGN** The ledger hands Yard Check immutable score and coverage receipts, validity domains, unresolved outcomes, comparator results and monitor dispositions. The M1 blind run builds the record. The named-yard M2 prospective gate carries forward B4's target of at least 26 weeks, CRPS skill at least 0.10 versus seasonal-naive and nominal 80% coverage in \([0.72,0.88]\), scoped to the eligible registered yards and periods (was B4 `GATE-B4-PROSP-01`, B4:1205). If the migration or dependence structure leaves inadequate evidence, the receipt records the shortfall. The program gate at M3 uses the scored record with the other Yard Check legs at their respective supports.
+**DESIGN** The ledger hands Yard Check immutable score and coverage receipts, validity domains, unresolved outcomes, comparator results and monitor dispositions. The M1 blind run builds the record. `GATE-YC-PROSP-01` retains the M2 **TARGET** of at least 26 calendar weeks enrolled, CRPS skill at least 0.10 versus seasonal-naive and nominal 80% coverage in \([0.72,0.88]\), scoped to the eligible registered yards and periods (was B4 `GATE-B4-PROSP-01`, B4:1205). Freeze the inference procedure and the required dependence-adjusted information or precision per score before the blind run. Report both calendar weeks and the dependence-adjusted information under that design. An unverified dependence contract or insufficient information yields descriptive scores and a pending confirmation receipt (MF-11). The program gate at M3 uses the scored record with the other Yard Check legs at their respective supports.
```

§21’s prospective gate and §40 should reference this single admission test. §40 should reserve the simulation receipt in `GATE-EPI-6` for implementation checking. Simulated false-alarm performance cannot establish the conditional null on carrier reports.

## 5. Make uncertainty change what the agent can do next

NS-2 calls its ordering “robust across admissible worlds,” but measures it over a sample. An unsampled combination of rights, usable capacity and obligations can reverse the ordering. A sample can find a counterexample. To support a robust recommendation, the evaluator needs an exhaustive fixture, a checked analytic or optimization bound, or another witness covering the declared set. An inconclusive search is a useful output if it exposes the binding input and a realistic next measurement.

Make the agent’s receipt actionable. Include the best supported options, the paired decision interval, the requirement or input that could reverse the order, and an admissible next probe with the precision and timing needed to matter. §9 currently says to rank probes by expected sample value even when its own UU contract only supports a probability-free flip margin. Use net EVSI when the population model and measurement likelihood support it. Under set-valued uncertainty, show which possible findings separate the alternatives, the remaining regret range, and the cost and delivery bounds. This still lets an agent decide whether further work is worth attempting under an explicit decision policy.

The performance reason is direct. A robust bound can stop a study early. A counterexample can target refinement at one bottleneck, data gap or regime. Extending every replication after the decision has already been bounded wastes the owner’s compute. Retain NS-2’s working-day target and size the battery in core-seconds per scenario on a scheduled allocation per ID-44.

```diff
--- a/planning/drafts/D1_part0_partI.md
+++ b/planning/drafts/D1_part0_partI.md
@@ §5 NS-2 — decision and compute receipt @@
-- *Measurement.* A per-country coverage table; ordering robustness over the sample of admissible worlds; wall-clock
-  time on the owner's host.
-- **TARGET.** v0 covers all three countries with stated coverage. Every scenario returns a robust ordering or a named
-  evidence gap, never a bare number. A ten-scenario battery completes within one working day on the 36-core host
-  (illustrative budget, set in §15).
+- *Measurement.* Report coverage by country and by binding decision input, paired option differences and sampled rank
+  reversals. A robust ordering requires a checked bound or exhaustive certificate over the declared admissible set,
+  including feasibility of the preferred option. Plant a feasible reversal outside the initial sample.
+- **TARGET.** v0 covers all three countries with stated coverage. Every scenario returns a certified ordering on its
+  declared domain, a model-conditional sampled ordering with its limits, or an evidence-gap card. The card identifies
+  a binding requirement or input, the range that could change the decision and an admissible next probe where one exists.
+  Keep one working day for the ten-scenario battery as an illustrative TARGET. Record core-seconds per scenario and
+  forecast wall time on the measured scheduled allocation from `T-KERN-1` (§15, MF-4, ID-44).
```

```diff
--- a/planning/drafts/D2_partII_gauge.md
+++ b/planning/drafts/D2_partII_gauge.md
@@ §9.2 — information choices @@
-**DESIGN** Keep an unused-evidence register as well. It is the accessible, admissible catalog intersecting the decision support and time, minus evidence already consumed. A known external file with unverified licence or a partner asset outside the principal's capability contributes no data or identifying metadata to the actor's list. Rank feasible probes by expected value of **sample** information net of search, collection and delay cost. Historical reports found through that process enter as candidate assertions until checked (mining §9.4, C-B5-02).
+**DESIGN** Keep an unused-evidence register as well. It is the accessible, admissible catalog intersecting the decision support and time, minus evidence already consumed. A known external file with unverified licence or a partner asset outside the principal's capability contributes no data or identifying metadata to the actor's list. Rank feasible probes by expected value of **sample** information net of search, collection and delay cost when the decision distribution and study likelihood are admissible. Otherwise show which findings at attainable precision would resolve the binding ambiguity, the remaining regret range, and the probe's cost and delivery bounds. Probability and expected value remain unstated on that path. Historical reports found through that process enter as candidate assertions until checked (mining §9.4, C-B5-02).
@@ §9.3 — witnesses and joint worlds @@
-**DESIGN** An ensemble's realization space ties infrastructure, traffic, pricing, maintenance and cash to coherent worlds. Join rows by the registered realization key and verify weights and membership. A paired option comparison keeps its world addresses and logs each non-shared input. Philox keys follow `(world, stream, stable_entity_key, ordinal)`. Changing arena-slot assignment or drawing in an unrelated stream must not change otherwise shared randomness. Joint comparison uses the weakest participating determinism class (CF-03, C-B2-03, PLAN_SPINE §7).
+**DESIGN** An ensemble's realization space ties infrastructure, traffic, pricing, maintenance and cash to coherent worlds. Join rows by the registered realization key and verify weights and membership. A paired option comparison keeps its world addresses and logs each non-shared input. Use the §15.10 `DrawKey` contract for Philox. Changing arena-slot assignment or drawing in an unrelated stream must not change otherwise shared randomness. Joint comparison uses the weakest participating determinism class (CF-03, C-B2-03, PLAN_SPINE §7).
+
+**DESIGN** A DecisionCard distinguishes sampled stability from a robustness witness. The witness binds the objective, requirements, action set and admissible domain. It encloses paired differences over that domain and proves the chosen action meets binding requirements there. Where the proof is incomplete, the card exposes the sampled result and unresolved comparison, plus any constructive reversal that may be shown to the principal.
```

Synchronize §24.4’s estimator, §24.6’s robustness views and BET-9’s count of resolved screens with these receipt types. Use `DrawKey` in §32.6 per ID-46.

## 6. Correct BET-4’s comparator and make C3 earn its cost

BET-4’s “C2 plus URCS” contradicts ANTI-05 and DR-5. The §22 worked example uses two separate $14,000 inputs, deliberately equal for illustration. §1.3 names only the URCS input and then uses the same number in the own-activity row. A reader could reproduce the intended numerical answer using the prohibited input and pass a numerical test by accident. Label the separate inputs and retain the existing mutation that changes only URCS.

A low flip rate alone is also a weak reason to switch estimators. An estimator can flip decisions often and be wrong, or flip very few and avert one large loss. Keep the existing threshold as a diagnostic and require the qualifying fallback to preserve the decision or meet a predeclared regret bound near the capacity knee. §22.4.2’s first-SE-crossing stopping rule needs a fixed final budget or a prespecified sequential interval for the paired decision difference. A standard error smaller than an observed margin does not by itself support the decision at the chosen confidence level.

```diff
--- a/planning/drafts/D1_part0_partI.md
+++ b/planning/drafts/D1_part0_partI.md
@@ §1.3(a) — cost inputs @@
-- Own-activity costing charges only X's own delay, 6 train-hours × $1,500 = $9,000, for a contribution of
-  +$2,000/day. Accept.
-- C3, the paired-counterfactual network marginal cost, finds 41.75 extra train-hours a day, 35.75 of them borne by
-  *other* trains: a cost of $62,625 and a contribution of −$51,625/day. Reject at this price. Alternatively, accept X
-  bundled with a siding that lifts μ to 30.
+- Own-activity costing starts with a separate C2 direct non-delay cost of $14,000/day, set equal to the illustrative
+  regulatory figure for comparison. X's own delay adds 6 train-hours × $1,500 = $9,000, yielding +$2,000/day. Accept.
+- The illustrative C3 calculation adds 41.75 extra train-hours a day, 35.75 borne by *other* trains. Incremental delay
+  costs $62,625/day, total incremental cost is $76,625/day including direct cost, and contribution is −$51,625/day.
+  Reject at this price. Evaluate X bundled with a siding that lifts μ to 30 as a separate capital alternative.
@@ §2 BET-4 — decision test @@
-| BET-4 | **C3 changes decisions** (B5 H-004, CP; DR-5). Near the capacity knee, the paired-counterfactual network marginal cost reverses a material share of the accept/reject, price and service decisions that C2 plus URCS would make, and common random numbers make C3 affordable. | The value-weighted decision-flip rate between C2+R and C3 is below 2% across the utilization range. Or the CRN correlation is below 0.3 and cluster evaluation exceeds 24 core-hours. | B5 GATE-COST-01, GATE-CRN-01, KILL-COST-1, KILL-CRN-1 [§22] | M2 | If KILL-COST-1 fires, C3 leaves pricing, which falls back to C2 + R as B5 writes it (R stays a side view, ANTI-05); C3 stays for capital only where interactions are shown. If KILL-CRN-1 fires, pricing uses C2 plus a surface fitted from unpaired runs with a widened band, and capital cards drop to screening only (B5:788–789). |
+| BET-4 | **C3 improves decisions near the capacity knee** (B5 H-004, CP; DR-5). Compare paired C3 with C2 and an admissible bounded approximation at equal study budgets. Report URCS as a separate regulatory comparator. | Freeze utilization strata, the denominator and value weights for the 2% flip-rate diagnostic, and a material regret tolerance. Test whether the decision gain justifies the cost against independent known answers and a sealed paired reference. The CRN cost kill applies if correlation is below 0.3 and evaluation exceeds 24 core-hours at the registered workload. | GATE-ECON-1/2/8 and KILL-ECON-1/2 (§22) | M2 | Where measured pricing regret is bounded and the applicable band preserves the choice, use C2 or the bounded approximation with R displayed separately. Keep paired C3 where it changes a material decision or capital interaction. If the CRN kill fires, use the widened unpaired band for screening and escalate or return indeterminate when it crosses the decision threshold. |
@@ §5 NS-10 — reference and safe stopping @@
 - *Measurement.* B5 GATE-COST-01 on `frr-gen` worlds with planted externalities. Any bounded local approximation is
   compared on decision error near the capacity knee (DR-5).
+- *Decision evidence.* Run the two cost estimators with a fixed final budget or a predeclared sequential interval on
+  paired value differences. Record interval, cap, stopping reason and regret against the held-back reference. A
+  mutated URCS row must leave C2, C3 and their decision outputs unchanged (PO-ECON-8).
```

Make the corresponding edits to §22.4.2, `KILL-ECON-1` and §40. This keeps C3 as the reference and retains the named fallback. It makes the fallback’s admission consistent with DR-5.

## 7. Measure whole-company efficiency and isolate the value of LLM exceptions

NS-1 can succeed with defaults covering desks. That serves the M1 whole-company trajectory, but aggregate EV alone cannot show how much the artifact actually managed. Capture per-desk eligible decisions, proposed and applied decisions, defaults and why they took over, overrides, and decision cost. A cross-desk episode can then distinguish an agent that selected a useful intervention from one that returned control to a strong heuristic. Pair operating cash and incremental terminal value. §28.4 already explains how a modest total terminal share can conceal a terminal-dominated *difference* between policies. BET-11’s summary should point to the incremental diagnostic.

BET-3 and NS-9 have different problems. §30’s M2 gate is 15% of the naive arm’s tokens at no worse EV. NS-9 says 10%. The plan’s own short-line arithmetic gives approximately 13% before measurement. Keep 15% as the canonical gate and 10% as the illustrative stretch target. Also compare the hybrid with the *same plan and exception triggers* using typed OR or default handling for the exceptions. Plan-only and reactive are valuable comparators, but both change multiple mechanisms. The paired ablation is the cheapest way to decide whether to spend LLM budget on a desk. Freeze the gates and bounds before the sealed campaign. For “no worse EV,” state the non-inferiority margin and sample rule rather than interpreting an inconclusive difference as equivalence.

```diff
--- a/planning/drafts/D1_part0_partI.md
+++ b/planning/drafts/D1_part0_partI.md
@@ §2 BET-3 — experiment and fallback @@
-| BET-3 | **Plan plus exceptions** (B8 §4.2). A company agent that writes a monthly operating plan, runs typed OR policies and spends budgeted LLM calls on confidence-triggered exceptions beats both a plan-only controller and a reactive baseline on a sealed disruption battery, at matched compute including tokens and dollars. | On the sealed disruption battery (task family TF-DISRUPT) the hybrid does not beat both baselines on value with requirements satisfied. Or LLM lanes fail to beat the F-02 defaults on any operational desk within budget by the second gym milestone. | B3 KILL-LLM-OPS [§30]; B3 A-002 | M2 | LLM lanes narrow to the commercial, document and plan-authoring desks. Operational desks go to OR and RL policies, and no claim is made about LLM operators (B3:959). |
+| BET-3 | **Plan plus exceptions** (B8 §4.2). At matched decision budgets, the reference beats plan-only and reactive on sealed `TASK-DISRUPT` with requirements satisfied. A paired arm retains the same plan and triggers with typed OR or default exception handling to measure the incremental value and cost of LLM calls. | At M2 the plan-plus-exceptions comparison fails the registered EV, requirements or cost rule; retest any threshold revision on fresh clusters. At M3 apply the operational-desk LLM kill against F-02, recording the paired ablation for attribution. | GATE-AGENT-1/3, KILL-AGENT-PLANEX, KILL-AGENT-LLMOPS (§30); B3 A-002 | M2 reference test; M3 operational-desk kill | If the architecture comparison fails after its allowed revision, use §30's winning reference and retain plan plus exceptions in the research lane. If the LLM-operations kill fires, typed OR and RL cover operations and LLM use remains in the commercial, document and plan-authoring desks. |
@@ §5 NS-1 — evidence of desk ownership and value @@
-  - hazard non-inferiority and terminal share;
+  - hazard non-inferiority, total terminal share and the incremental terminal diagnostic from §28.4;
   - the ARH flags;
-  - overrides and decision cost in tokens, dollars and core-seconds;
+  - by desk, eligible decisions, proposals, applications, default takeovers with reasons, overrides and decision cost
+    in tokens, dollars and core-seconds;
@@ §5 NS-9 — measured cost and ablation @@
-  task family TF-DISRUPT (washout, bridge outage, winter; B3:696) it is compared with plan-only and reactive baselines
-  and with the naive per-event agent.
+  task family `TASK-DISRUPT` (washout, bridge outage, winter; B3:696) it is compared with plan-only and reactive baselines,
+  the naive per-event agent and the same plan and triggers with typed OR or default exception handling.
@@ §5 NS-9 — one canonical gate @@
-- **TARGET.** The hybrid beats plan-only and reactive on EV with requirements satisfied. It uses ≤ 10% of the naive
-  agent's tokens (illustrative, set in §30). The naive agent stays in the report as a baseline.
+- **TARGET.** The hybrid beats plan-only and reactive on EV with requirements satisfied. `GATE-AGENT-1` uses ≤ 15%
+  of the naive arm's tokens at no worse EV under the preregistered paired decision margin. Retain ≤ 10% as a stretch
+  TARGET. Show the naive baseline and the incremental EV, requirements and compute result of the exception ablation.
```

In §30, state whether budgets are equal ceilings or equal actual costs, and report both. Retain §28.8’s later qualification campaign. M1’s paired EV interval and desk receipts establish the demonstration and its observed results at their own scope.

## 8. Distinguish demonstrated non-identifiability from an unfinished search

§7’s `Unidentified` currently covers both a constructive equal-likelihood reversal and a search without enough power. The first can tell a customer which new evidence might help. The second may only need a better solver, a wider model search, or more time. §21.4 already has `Unresolved`; carry it through Gauge and Cab so the agent can tell whether to refine a study or change its evidence plan.

The X/Y fixture also calls \(0.9704\) “the contraction statistic” after defining \(\kappa\) as a standard-deviation ratio. For the jointly Gaussian case, posterior variance of \(Y\) is approximately \(0.02960\), the variance-reduction fraction \(\delta\) is \(0.97040\), and \(\kappa\) is \(0.17206\). This is more than a notation correction. An implementation can use one field in a rule expecting the other and draw the opposite conclusion about contraction. Assert both values, the invariant likelihood, and a direct-observation positive control. A truncated nonlinear search gives a separate check for “unresolved.” Keep meaningful outer bounds in that case.

```diff
--- a/planning/drafts/D2_partII_gauge.md
+++ b/planning/drafts/D2_partII_gauge.md
@@ §7.3 — identifiability verdicts @@
-| `Unidentified` | **DESIGN** The requested functional has materially different admissible values at equal or indistinguishable likelihood, or the check lacks the power to distinguish them. Offer a supported aggregate, a bound or a refusal. |
+| `Unidentified` | **DESIGN** Checked admissible configurations at indistinguishable likelihood differ materially on the requested functional. Preserve the witness and offer an independently supported aggregate, bound or refusal. |
+| `Unresolved` | **DESIGN** The available check cannot certify identification or establish a counterexample at the requested tolerance. Return any checked outer bound and the reason, such as an exhausted search, sampling limitation or unresolved model admission. |
@@ §7.3 — prior-correlation arithmetic @@
-**DESIGN Why.** In B7's exact counterexample the only observation is \(X\), with error variance \(0.01\). Both prior variances are \(1\) and the prior correlation is \(0.99\). The contraction statistic for \(Y\) is \(0.99^2/1.01\approx0.9704\). At fixed \(X\), moving \(Y\) leaves the likelihood unchanged. A threshold on contraction and a small shift of posterior median would both miss this. Keep \(\kappa\) and B4's variance-reduction \(\delta\) as diagnostics (B4:798–807, C-B4-01).
+**DESIGN Why.** In B7's jointly Gaussian counterexample with independent Gaussian observation error, only \(X\) is observed, with error variance \(0.01\). Both prior variances are \(1\) and the prior correlation is \(0.99\). For \(Y\), the variance reduction is \(\delta=0.99^2/1.01\approx0.9704\), and the posterior-to-prior standard-deviation ratio is \(\kappa=\sqrt{1-\delta}\approx0.1721\). At fixed \(X\), moving \(Y\) leaves the likelihood unchanged. Keep both statistics as diagnostics with their own names and report the likelihood witness (B4:798–807, C-B4-01; §21.4).
@@ §7.5 — known-answer and unresolved fixtures @@
-| `PO-EPI-6` | **DESIGN** The \(X,Y\) contraction fixture keeps \(Y\) prior-assisted at best. A two-segment equal-length county preserves county sum, density histogram and train counts under a tonnage swap with varying gross tons per train. If the preferred siding investment switches, emit a decision interval or supported aggregate. |
+| `PO-EPI-6` | **DESIGN** The \(X,Y\) fixture checks both contraction diagnostics and keeps \(Y\) prior-assisted at best. A direct independent observation of \(Y\) supplies a positive control at its tested tolerance. A two-segment equal-length county preserves county sum, density histogram and train counts under a tonnage swap with varying gross tons per train. If the preferred siding investment switches, retain the witness and emit a decision interval or supported aggregate. Force a separate search to stop without a certificate or counterexample and require `Unresolved`. |
@@ §8.2 — typed verdict @@
     PriorAssisted(PriorSensitivityRef),
     Unidentified(IdentificationFailureRef),
+    Unresolved(IdentificationSearchRef),
     ScenarioAxis(ScenarioSpecRef),
```

## 9. Test three-country rights and report definitions at their actual scope

The Canadian summary leaves the reader with a single national regime. The Canadian Transportation Agency describes its economic role for federally regulated rail carriers. Transport Canada also distinguishes provincial railways and the federal railway safety obligations that can apply to a local operator on federally regulated track. A regime key based only on country or carrier will therefore misapply some rules. The subject, activity and span matter. [Canadian Transportation Agency rail overview](https://otc-cta.gc.ca/eng/rail-overview), [Transport Canada on the Railway Safety Act](https://tc.canada.ca/en/rail-transportation/rail-safety-canada/railway-safety-act)

For Mexico, the public-domain statement applies to the general railway communication routes described by the law. The same law distinguishes concession or assignment holders from contractors, passage from haulage, and separate segment rates from an integral through rate. These distinctions affect both path choice and allocation of revenue or obligations. For Canada, the statute distinguishes a qualifying interswitching transfer from the physical existence of an interchange. Keep the US switching branch in its own §26 proceeding. Test all three against a shared graph with synthetic instrument histories. The common engine should answer different questions from the same physical connection without defaulting to US semantics. [Mexico’s Ley Reglamentaria del Servicio Ferroviario, arts. 2, 7–8, 35–36 Ter](https://www.diputados.gob.mx/LeyesBiblio/pdf/LRSF.pdf), [Canada Transportation Act, s. 127](https://laws-lois.justice.gc.ca/eng/acts/C-10.4/section-127.html?wbdisable=true)

The same discipline applies to the forecast targets. STB publishes named-terminal dwell and system speed as different measures. Statistics Canada exposes tonnage and carloading statistics with different measure and population codes. “Next month’s carload counts” should not be selected merely from the table name. Pin the exact vector and unit, and preserve a Canadian series for US-received tonnage at its published aggregate support. The plan’s already-admitted Mexican monthly series remains an operator or supported O–D observation at its own units.

```diff
--- a/planning/drafts/D1_part0_partI.md
+++ b/planning/drafts/D1_part0_partI.md
@@ §1.1 — jurisdiction and party roles @@
-| Canada | CN and CPKC dominate. The Canadian Transportation Agency regulates economics and Transport Canada regulates safety | FACT[U], DR:7, DR:270 |
-| Mexico | The state owns the network. Private concessionaires and public assignees operate it under concession or assignment titles. ATTRAPI replaced ARTF as the federal rail agency | FACT[U], E071 (DR:7, DR:54) |
+| Canada | CN and CPKC dominate the national freight market. The federal economic and safety authorities have distinct roles. Resolve federal or provincial applicability for the carrier, activity and span, including a local railway operating on federal track. | Market concentration: FACT[U], DR:7, DR:270. Applicability: DESIGN, §26 admits the primary instrument. |
+| Mexico | General railway communication routes are in the federal public domain. Concessions and assignments confer title-specific rights and obligations. ATTRAPI succeeded ARTF. | E071, E090; §26 checks the operative LRSF version and title. |
@@ §1.1 — unit of regulatory classification @@
-Two design consequences follow. **DESIGN:** the US Class I/II/III labels are US regulatory revenue classes and are not
-exported to Canada or Mexico (DR:7); each country's carriers are modelled under their own regime (§26). **DESIGN:** a
+Two design consequences follow. **DESIGN:** key a carrier classification by its authority, definition and effective
+version. The US Class I/II/III revenue classes apply in their US scope. Canadian statutory categories and Mexican
+titles resolve independently (§26). **DESIGN:** a
 proposed merger is a scenario with explicit assumptions about approval, remedies and timing, never a historical
 company (DR:28; §26).
```

```diff
--- a/planning/drafts/D2_partII_gauge.md
+++ b/planning/drafts/D2_partII_gauge.md
@@ §6.4 — common graph and different legal support @@
 **DESIGN** A simulated object can refer to a base span on a real carrier topology without identifying a real train, crew, switch position or asset condition. Actor aliases are scoped to a principal and report contract. The mapping back to scenario truth stays sealed. Cross-version transfer needs a lineage witness, the target support and an explicit conservation or aggregation check. Content hashes identify versions, claims and receipts. An entity survives ordinary version changes under its minted ID.
+
+**DESIGN** Add a three-country known-answer fixture with connected track and different access instruments. In the US case, the registered switching proceeding determines its own predicate. In the Canadian case, resolve federal-track applicability and the interswitching basis separately from connection geometry. In the Mexican case, distinguish the title holder, contracted maintainers or operators, passage or haulage rights, and the applicable through or leg tariff basis. Vary the effective title or order while keeping geometry and legal entity IDs fixed. The regime, service or commercial Claim changes at the witnessed scope. Roadbed and Rule Book own operative instrument checks; Gauge verifies the resulting Claim support and provenance.
@@ §10.2 — Canadian target units @@
-| Statistics Canada carloadings `23-10-0216` (E089, B4:280, R5:228) | **DESIGN** Next month's carload counts for pinned published series and aggregation codes. | Resolve at that released support and unit. Do not splice the older frozen Canadian weekly terminal tables into this series. A province or terminal needs its own supported target. |
+| Statistics Canada carloadings `23-10-0216` (E089, B4:280, R5:228) | **DESIGN** Next month's value for a pinned released vector. Register tonnage and car counts as distinct targets wherever the source exposes each measure. Include aggregate tonnes received from US connections as its own candidate series. | Bind table, vector, measure, unit, geography and loading or received-traffic population. Keep the older Canadian weekly terminal tables on a separate series. Province, terminal and gateway targets need their own supported vectors. |
```

The primary links above substantiate the review findings. The proposed guard still requires the owning legal or source registry to admit the exact vintage before normative use. [Statistics Canada table 23-10-0216-01](https://www150.statcan.gc.ca/t1/tbl1/en/tv.action?pid=2310021601&request_locale=en), [Monthly Railway Carloadings Survey](https://www23.statcan.gc.ca/imdb/p2SV.pl?Function=getSurvey&Item_Id=134471&SDDS=2732&lang=en)

## 10. Separate synthetic realism, inference recovery, and policy qualification

BET-6 uses the same KS cutoff for a disagreement rate, a distribution shape and an ordinal histogram. The comparands and dependence units differ. §14.9 already limits the KS threshold to a comparable continuous marginal. The larger problem is that matching each marginal cannot establish the joint information structure an agent faces. A generator can preserve the dwell and missed-connection marginals while changing their association, then incorrectly reward a policy acting on dwell. Plant that change and verify that a registered joint diagnostic or decision test detects it.

CF-04 assigns recognizable real-carrier topology to inference and independently generated topology to blinded policy qualification. A cross-family rank comparison is useful sensitivity evidence. It cannot make the real-topology arm a qualifying policy test. Keep the two batteries and their distinct gates. NS-7 also attaches the 72–88% coverage band to generic grouped observations. §21 assigns that band to the Form 54 sampled support, and a separate 70–90% band to EIS count holdouts. State which measure passed on which support before presenting a joint evidence pack.

```diff
--- a/planning/drafts/D1_part0_partI.md
+++ b/planning/drafts/D1_part0_partI.md
@@ §1.4 — disclosure mirror hypothesis @@
-   start at once. They also price what a partner's data would be worth, because the gym's information structure then
-   matches reality's (B5:37–39). **DESIGN.**
+   start at once. They can estimate model-conditional value for a partner data study under the mirror's registered
+   delivery, disclosure and error rules. Whether those rules preserve the ranking of information and policy choices
+   is a **HYPOTHESIS** tested under BET-6 (B5:37–39).
@@ §2 BET-6 — distinct synthetic tests @@
-| BET-6 | **Sealed synthetic truth first** (B4 H-004 level split; B8 §5, the wedge). Test Track worlds whose rendered public observables match the real ones let the project build, attack and qualify agents and inference methods before any partner exists, and the rankings found there hold across both topology families. | After retuning, the rendered public observables (Form 71 adjacent-disagreement rate, NEI county distribution shape, Form 54 density histogram) still differ from the real ones by KS D > 0.15. Or policy rankings flip between the real-carrier-topology battery and the separately generated topology family (CF-04) for most tasks. | B4 KILL-B4-05, GATE-B4-SYN-01 [§14]; the synthetic coverage gate of ≥ 200 worlds (spine §9, M1) | M1 | Results are reported per topology family and labelled `model-conditional`. Real-network claims wait for partner holdouts (GATE-YC-PARTNER). |
+| BET-6 | **Sealed synthetic truth first** (B4 H-004; B8 §5). The disclosure mirror supports inference recovery on the real-carrier-topology battery and blinded policy qualification on independently generated topologies (CF-04). Compare rankings across families as a separate sensitivity test. | After a discovery-only revision, held-back mirror checks fail their registered statistic or a decision-relevant joint perturbation escapes detection. Use the B4 KS D > 0.15 criterion for comparable continuous marginals and separately registered tests for Form 71 disagreement and the Form 54 ordinal histogram. Freeze the task mix and material rank-reversal rule for the cross-family comparison. | KILL-GEN-1, GATE-GEN-COVERAGE (§14), GATE-YC-SYN-01 (§21), policy qualification gate (§28) | M1 known answers; qualification on the §28 schedule | Keep training and discovery available and scope results per family and mechanism. A policy rank reversal yields a model-conditional finding. Public functionals use their own held-out or prospective gates. Transfer to partner operating decisions requires its own evidence. |
@@ §5 NS-7 — support-specific coverage @@
-- **TARGET.** 80% interval coverage within [0.72, 0.88] on the grouped holdout (B4 GATE-B4-HOLD-01, amended to the
-  lowest baseline [§21]). At least 95% of seeded non-identified pairs are refused (B4 GATE-B4-SYN-01). The planted
-  stale batch is rejected.
+- **TARGET.** For nominal 80% intervals, report the Form 54 sampled-support target [0.72, 0.88] under
+  `GATE-YC-HOLD-01` and the EIS train-count target [0.70, 0.90] under `GATE-YC-HOLD-02`. Compare against the lowest
+  eligible baseline on paired cases and report coverage of the enrolled population. `GATE-YC-SYN-01` requires refusal
+  of at least 95% of seeded non-identified pairs and detection of the planted stale batch. Publish each result at
+  its own support under OD-05.
```

Coordinate the nominal interval in `GATE-GEN-COVERAGE` too. §14.6 specifies a nominal 90% interval for that campaign, while §40.3.4 specifies 80%. Keep §21’s separate nominal-80% diagnostic with its own denominator.

## 11. Turn prospecting into a dated facility-service evidence product

A facility close to a mapped track can be a good lead, a dormant connection or a viable customer only through transload. A useful result needs a dated evidence packet that an agent or a short-line salesperson can act on. Separate physical adjacency, verified connection, applicable carrier rights, service feasibility and transload as linked Claims. Preserve why a label is unknown and the cheapest admissible confirmation step. A “changed contact” outcome is a real decision event, while a lift claim requires a time-cut label audit and a suitable comparator. Without those broader labels, users can still get the evidence pack and report a decision change.

NS-3’s illustrative top-20 precision can stay. Describe the adjudicated sample and its unknowns, and tie rollout to the existing larger panel in `GATE-ECON-6` and the MF-10 audit in `GATE-ECON-10`. Pin the query and freeze the baseline contact list before showing the evidence pack. That small change helps catch confirmation bias and makes a changed decision reproducible.

```diff
--- a/planning/drafts/D1_part0_partI.md
+++ b/planning/drafts/D1_part0_partI.md
@@ §5 NS-3 — actionable facility evidence @@
 - *After.* Tariff's prospecting product returns ranked facilities within a stated distance of the line. It draws on
   dated rights (Roadbed), the NTAD transload layer (9,003 facilities, 2024) and TOFC/COFC terminals (241, 2022) (FACT,
-  E081), FAF demand and admitted establishment data. Each facility carries the strongest evidence for direct rail or
-  transload, the unresolved assertion, and the next action, for example "verify the connection with the Class I"
-  (I-13).
-- *Measurement.* A hand-adjudicated sample per line. Analyst confirmations and false matches feed back into the
-  facility record. The decision metric is I-13's: how often the evidence changed whom the line contacted or what it
-  offered.
-- **TARGET.** Precision ≥ 0.7 for "rail-feasible" among the top 20 on the adjudicated sample (illustrative threshold,
-  set in §22). At least one short line reports a changed contact or offer by the end of M3 (BET-8).
+  E081), FAF demand and admitted establishment data. The dated evidence pack gives separate Claims for adjacency,
+  connection, serving rights, service feasibility and transload. Show the unresolved assertion and the next feasible
+  confirmation step, for example "verify the connection with the Class I" (I-13).
+- *Measurement.* Freeze the prospect cohort and comparator contact list at the decision cut. Adjudicate eligible
+  service labels, including dormant, unknown and transload-only cases. Append later confirmations as dated records.
+  Report false matches, unresolved labels and the I-13 rate of changed contacts or offers on the registered panel.
+- **TARGET.** Retain top-20 precision ≥ 0.7 as the illustrative sample diagnostic, with its adjudication denominator.
+  `GATE-ECON-6` owns the prospect panel and `GATE-ECON-10` owns the time-cut label audit before any lift claim (MF-10).
+  If the audit lacks verified transitions, deliver the dated evidence pack with lift unearned. At least one short line
+  reports a changed contact or offer by the end of M3 (BET-8).
```

Read BET-8’s M3 fallback as a product decision, with evidence-pack delivery and decision usefulness reported at their distinct scopes. A tariff example reproduced to the cent is parity. A changed quote or contact has its own dated receipt.

## 12. Exercise the half-committed settlement in the North Star

NS-5 says that a second-book refusal leaves a pending pair, “never a half-posted settlement.” §23.6 permits the first book to commit, persists that state, and reserves `Settled` for both verified receipts. The feature is the ability to recover a genuine one-sided posting without claiming the pair closed. The current scenario could encourage a test double that returns a clean failure without exposing the distributed failure the pending pair was designed for.

Exercise an interruption after the first write succeeds and before its acknowledgement is recorded. Restart using the original key and read the first book’s receipt. Refuse the second leg once, then complete the review and recovery path. Check both books and the pair status. Make throughput and minor-unit denominators explicit for the US and Canadian lanes and keep Mexico’s simulation and MXN qualification visible.

```diff
--- a/planning/drafts/D1_part0_partI.md
+++ b/planning/drafts/D1_part0_partI.md
@@ §5 NS-5 — one-sided commit and restart @@
   - Settlement passes through a durable pending pair, and certification needs both verified receipts.
-  - A planted second-book refusal leaves a visible pending pair, resolved by reviewed compensation, never a
-    half-posted settlement.
+  - After the first book commits, plant a lost acknowledgement, a process restart and a second-book refusal.
+    Recover the first receipt by its original idempotency key. Show the pair as pending with one committed side.
+    A reviewer chooses the approved correction or reversal path in §23.6. Verified receipts determine whether
+    recovery ends in `Settled` or `Voided`.
@@ §5 NS-5 — acceptance checks @@
-  - Every planted refusal or interruption leaves a pending pair.
+  - Every planted refusal or interruption preserves a durable pair and the verified per-book state. Restart and
+    repeated acknowledgement leave one live original per slot. Certify only pairs with both verified receipts.
@@ §5 NS-5 — jurisdiction denominator @@
   - At least 20 certified episodes a week, with FA p99 ≤ 2 s per post at 10⁵ entries (B5 GATE-FA-01 [§23]), gated
-    separately for the US and Canada.
+    separately for the US and Canada. Report attempted and certified episodes, posts, retries, core allocation and
+    the scheduled run window per jurisdiction.
```

## 13. Encode the binding evidence taxonomy and clean up document authority

Part 0 calls B8 and the spine the binding inputs, while the operator has made `MOR_FOLD_IN.md` and `INTEGRATION_DECISIONS.md` equally binding for integration. The record still reports B8’s old critique count and lists B3 `TF-*` aliases as current task-family names. The “every plan ID” rule also conflicts with the table below it, which assigns goals, bets and other IDs to their own sections. These are small text changes with practical consequences for agents navigating the plan and building its registry lint.

Gauge’s labels need a related distinction. `EvidenceClass`, `EvidenceRole`, colour, and the *claim type of a check* describe different properties. The same R-1 cell can appear in a parity check and in a fitting slice. A partner reconciliation receipt means something else. §40 already expects a typed `ClaimType::Reconciliation`, while Gauge defines no such type or receipt reference. Add the type to the shared check receipt contract and reference it from Claims when they cite a check. Keep §39’s existing taxonomy owner and `GATE-EPI-7` as the lint. ID-42 also settles the private 7xx outcome family, which the §8 table omits.

Finally, distinguish the project’s categorical exclusion of EC-5 from the jurisdiction-specific legal basis governing railroad personnel and systems. This preserves B8’s legal floor and the four false flags. It also makes the office of OD-10 clear. An owner-default scope choice and the absence of an effect constructor are different controls.

```diff
--- a/planning/drafts/D1_part0_partI.md
+++ b/planning/drafts/D1_part0_partI.md
@@ Title block — binding inputs @@
-| Binding inputs | `planning/PLAN_SPINE.md`; `planning/brenner/B8_adjudication_and_verdict_register.md` (wins over the spine and over B1–B7) |
+| Binding inputs | `planning/PLAN_SPINE.md`; `planning/brenner/B8_adjudication_and_verdict_register.md` (wins over the spine and B1–B7); `planning/MOR_FOLD_IN.md`; `planning/INTEGRATION_DECISIONS.md` (including the latter's explicit supersessions) |
@@ §0.1 — epistemic standing @@
 5. Labels classify statements *in this plan*. The system's outputs carry their own evidence colours (Verified,
    Validated, Estimated), knowledge states and reality flags (§7 Gauge). A DESIGN statement in the plan never makes a
-   system output Verified. A composite is never stronger than its weakest input.
+   system output Verified. A composite inherits the weakest applicable evidence in its required input closure.
+   A separate qualification receipt may establish new standing for the exact functional it tested (NL-1, CF-05).
@@ §0.3 — registry ownership @@
-4. Every plan ID appears in the gate register (§40) or the crosswalk (Appendix B). A prefix that appears in neither, nor
-   in the table below, is a plan defect.
+4. Every plan ID resolves to its owning registry from the table below. §40 indexes gates, kills and proof obligations
+   as specified in §39–§40. Appendix B maps adopted or re-keyed source IDs. Validate definitions and references against
+   those owners, including declared aliases and tombstones.
@@ §0.3 — binding task IDs @@
 | `TF-<letter>` | Truth family for sealed evaluation (B6 TF-A, TF-B, TF-C) | `TF-C` | §14, §28 |
+| `TASK-…` | Gym task family, re-keyed from B3 task-family IDs under ID-8 | `TASK-DISRUPT` | §27–§28 |
@@ §0.3 — area code @@
-`PERF` performance, `SUITE` suite.
+`PERF` performance, `SUITE` suite, `HARN` Geometry Car (ID-43).
@@ §0.3 — naming collision @@
-| Fidelity tier `T1` · B-file test `T-001` · truth family `TF-A` · B3 task families (`TF-SHORTLINE-E2E`, `TF-DISRUPT`) | A test is cited with its file ("B2 T-001"). A truth family has one letter. A task family is always written "task family TF-DISRUPT". §27 owns any final re-key of task families. |
+| Fidelity tier `T1` · B-file test `T-001` · truth family `TF-A` · B3 task-family aliases (`TF-SHORTLINE-E2E`, `TF-DISRUPT`) | Cite plan test IDs where registered and qualify local test IDs by B-file. Truth families use `TF-<letter>`. Use the registered `TASK-…` family and preserve the B3 alias in its crosswalk (ID-8, ID-23). |
@@ §0.5 — Yard Check terminology @@
-| **Yard Check** | A physical walk of a yard that records every car on every track and reconciles it against the inventory system. | Comparing what the model believes with what was observed is the truth signal. | Calibration, identifiability, the truth signal. `frr-recon` (with `ident`) | §21 |
+| **Yard Check** | A physical walk of a yard that records cars by track and compares them with the inventory system. | Public parity checks, holdout validation and prospective scoring supply separate truth signals. Reconciliation with operating records belongs to the partner lane. | Calibration, identifiability, the truth signal. `frr-recon` (with `ident`) | §21 |
@@ §0.6 — adjudicated count @@
-   under-ambition corrections. B8 §7 summarizes the attack as "two critical and eleven serious"; the integrator
-   reconciles the count (drafter notes).
+   under-ambition corrections. B8 §7 records the corrected count under ID-1.
@@ §0.7 — separate evidence claims @@
-- **Seven claims are never conflated.** A result states which one it makes.
+- **A result names its check kind.** §39.2 owns the registry. The following examples cover the recurring claims.
@@ §0.7 — partner check kind @@
   | **Prospective skill** | A registered forecast scored when the source publishes | EP 724 weekly dwell at named yards (B4 GATE-B4-PROSP-01) |
+  | **Partner reconciliation** | Agreement with authorized partner operating records at their checked support | A sealed first-territory comparison under GATE-YC-PARTNER (§21) |
@@ §4.2 — project invariant and legal basis @@
-| NONGOAL-01 | Real-time control of any real train, and issuing any movement authority, route, signal indication, PTC data, speed restriction, track-inspection result or hazmat routing. | **Legal floor** (B8 §1.3). Not an OD, so no owner decision lifts it within this project. | Dispatch output is advice. EC-5 is absent from the effect type. The most the project offers toward movement safety is a safety-case evidence pack a railroad could use in its own program (B3:920; OPEN in §29). |
+| NONGOAL-01 | Real-time control of any real train, and issuing any movement authority, route, signal indication, PTC data, speed restriction, track-inspection result or hazmat routing. | **Binding project invariant** (B8 §1.3, ID-2). §26 and §29 record the jurisdiction-specific legal floor under MF-13. | Dispatch output is advice and EC-5 is absent from the effect type at every rung. The safety-case evidence-pack option remains OPEN in §29 (B3:920). |
```

```diff
--- a/planning/drafts/D2_partII_gauge.md
+++ b/planning/drafts/D2_partII_gauge.md
@@ §8.3 — check receipts and refusal families @@
 | **DESIGN** Qualification and effect reference. Require the exact scoped receipt, live monitors and eligible binding inputs. Recheck at use, with authorized receipt projection. | Emit `no-claim` or refuse the requested decision use. Release is governed separately by §29 and never follows from a successful Gauge check. |
 
+**DESIGN** When a Claim cites a check, its receipt carries the §39.2 check kind independently of evidence class, role and colour. Known answer, public parity, public holdout validation, prospective scoring, partner reconciliation and performance remain independently traceable. Partner reconciliation requires admitted partner operating records. `GATE-EPI-7` checks typed receipts and renderer wording, including a planted public-reconciliation label and an allowed bookkeeping case (MF-1, ID-40).
+
@@ §8.3 — private outcomes @@
 | `RC-6xx` | **DESIGN** Protocol, including `RC-601` for a step on an ended world (was B3 FRR-REF-601 and B2 native 110). |
+| `RC-7xx` | **DESIGN** Private actuation outcomes per ID-42 and §31.7. The authorized evaluator or trainer receives the outcome. The actor learns consequences through scheduled reports. |
 | `RC-8xx` | **DESIGN** Qualification, including a missing committed request, sealed evidence access or a claimed promotion without a receipt. |
@@ §10.5 — truth-signal terminology @@
-**DESIGN** §21 consumes five evidence legs with distinct claim types. Record parity checks reproduce filings and expose discrepancies. Sealed public holdouts test reconciliation on their support. Prospective scoring tests registered published targets. Test Track supplies known-answer coverage and refusal tests. Partner truth, if admitted under OD-11, is sealed first and independently scored at its own support (B4:937–950, 1182–1186, B8 CF-04/05).
+**DESIGN** §21 consumes five evidence legs with distinct claim types. Record parity checks reproduce filings and expose discrepancies. Sealed public holdouts validate on their sampled support. Prospective scoring tests registered published targets. Test Track supplies known-answer coverage and refusal tests. Partner operating records, if admitted under OD-11, are sealed first and independently scored at their own support as partner reconciliation (B4:937–950, 1182–1186, B8 CF-04/05; MF-1, ID-40).
```

Three smaller cross-reference fixes belong with this integration pass. §40.6 should mark the refusal-family conflict resolved by ID-42. BET-10 and BET-12 should point to `GATE-AUTH-MATRIX` and `GATE-CAB-1/2`, with their B-file names kept as provenance. NS-6’s `RC-402` example should say the refusal follows delivered timekeeping and use the existing `RC-608` and `RC-609` cases to distinguish a stale preview from an idempotent retry. Those edits leave Cab’s registry as the executable owner of the meanings.