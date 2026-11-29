# Review round 5, slice A: Title block, Part 0 (document control), Part I (thesis) and Part II (Gauge, the epistemic core)

| # | Title | Kind | Impact | Plan lines affected |
|---:|---|---|---|---|
| 1 | Require the gate-use decision for promotion | architecture | high | 1403, 1724–1730, 1869–1876 |
| 2 | Pair forecasts by roster slot, even when one arm is missing | correctness | high | 2024–2028, 2031–2051, 2091–2097 |
| 3 | Define validity at uncertain and exact boundaries | correctness | high | 1241–1245, 1400, 1826–1833 |
| 4 | Invalidate current decision use when a binding input is corrected | architecture | high | 1667–1673, 1785, 1857–1865 |
| 5 | Spend confirmation error across the alternatives that can win | test | high | 2118–2136, 2162, 2167–2170 |
| 6 | Use the correct distance and remedy for Canadian interswitching | domain | medium | 513–521, 1362–1368 |
| 7 | Preserve the quantile grid the forecaster actually issued | correctness | medium | 1601–1610, 2024, 2101–2106 |
| 8 | Give the segment traffic query a decidable fallback | ergonomics | medium | 1114–1136 |
| 9 | Align the title block with Gauge and the assembly history | consistency | low | 3–14 |

I read all of lines 1–2178, the full heading inventory and the downstream owner sections needed to check these revisions. I checked the binding rulings, round 4 dispositions and carry-over list. None of the revisions requires reversing a ruling or adding a milestone, gate or proof-obligation ID. The table uses assembled-plan coordinates. The diffs use the two owner drafts, whose corresponding text matches the assembly. The nine diffs passed a combined `git apply --check --unidiff-zero` against the current drafts. No files were changed. Fixture outcomes below are proposed acceptance checks. [PLAN_round4.md](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round4.md) · [R4 integration dispositions for this slice](/Users/jemanuel/projects/franken_railroads/planning/rounds/R4_integration_I1.md) · [R4 carry-over](/Users/jemanuel/projects/franken_railroads/planning/rounds/R4_carryover.md)

## 1. Require the gate-use decision for promotion

§8.3 tells Gauge to accept an authorized passing check for the exact subject and specification. §40.1 already recognizes a second predicate: the consumer must receive the required combination of checks, with their registered relationship verified. §21.3’s `Qualification` sketch still points to a single `GateReceipt`. A fresh implementation can therefore resolve authentic evidence and still promote prematurely. For example, a parity check can clear the NEI fuel-proxy calculation while leaving the separate scale and county-transfer evidence for county gross ton-miles unearned. In a multi-check use, two individually valid receipts can also fail the required same-run relationship.

Use §40.2’s existing `GateUseDecision` at the Gauge boundary. Its selected receipts retain their individual kinds and scopes under MF-1. This gives Cab an explainable answer when an individual check passed and the requested use remains unmet. In D4 §21.3, the gated `Qualification` should carry the decision digest alongside the check evidence its row cites. BD-0070 should exercise `PO-EPI-4` through the Gauge adapter, using the same-run and different-run cases already specified for BD-0050. The pure port can take fixed decision records. The production adapter resolves the actual §40.2 record. [Yard Check gates](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round4.md:9348) · [Gate receipt and use-decision contracts](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round4.md:16516)

```diff
diff --git a/planning/drafts/D2_partII_gauge.md b/planning/drafts/D2_partII_gauge.md
--- a/planning/drafts/D2_partII_gauge.md
+++ b/planning/drafts/D2_partII_gauge.md
@@ -529,2 +529,2 @@
-| **DESIGN** Qualification and effect reference. Require an authorized passing check of the registered gate specification for this exact evaluated subject, scope, regime and purpose, with live monitors and eligible binding inputs. An artifact digest, or a frozen refit procedure with its admitted origin-level artifacts, defines the subject, so a rolling refit need not fix one parameter set for every week. Resolve and verify both the producer (the service that measured) and the evaluation manifest (what was measured). Recheck at use and project only authorized receipt fields. `PO-EPI-4` plants authentic same-scope receipts for a different subject and for a superseded gate specification. | Emit `no-claim` or refuse the requested decision use. The check can remain visible at its original scope and standing. Release is governed separately by §29 and never follows from a successful Gauge check. |
+| **DESIGN** Qualification and effect reference. Resolve the §21 qualification and the exact registered §40.1 gate use for the requested subject, scope, regime and purpose. Each selected check still verifies its specification, producer and evaluation manifest. Promotion additionally requires the passing `GateUseDecision` for that use, including the registered receipt relationship when several checks are required, live monitors and eligible binding inputs. Recheck at use and expose only authorized receipt fields. The subject is the artifact digest or the frozen refit procedure with its admitted origin-level artifacts. `PO-EPI-4` keeps the wrong-subject and superseded-spec fixtures and adds passing receipts from unrelated runs against a registered same-run use. The joined-use fixture passes only with matching runs. | Emit `no-claim` or refuse the decision use. Each individual check remains visible at its own scope and standing. Release remains governed by §29. |
 
@@ -679,1 +679,4 @@
+    fn verify_gate_use(&self, decision: ContentHash, expected_use: ContentHash,
+                       subject: ContentHash, use_at: &ClaimUse) -> Result<Vec<CheckReceiptRef>, Refusal>;
+    // The §40.2 adapter checks the committed GateUseDecision and its selected receipts against the registered use.
     fn current_view(&self, view: CurrentUseViewRef) -> Result<CurrentUseView, Refusal>;
```

## 2. Pair forecasts by roster slot, even when one arm is missing

Round 4 gave each primary forecast one durable slot. The comparative request still requires the comparator’s completed registration, which makes the candidate’s ability to commit depend on worker order. If the candidate finishes before seasonal-naive and the baseline worker restarts, a timely candidate can miss the deadline waiting for a reference. If seasonal-naive has no corresponding period, the required reference can never exist. Treating either case as candidate abstention distorts the service-availability denominator under §10.3.

Bind the comparator **slot** before enrollment and resolve its actual registration at close. This retains the timely candidate, preserves each arm’s own durability proof and keeps missing comparators out of paired skill. Both arrival orders should yield the same scoring disposition, with their actual commit anchors retained in the receipts. BD-0022 already owns the pure slot transition, and BD-0159 already exercises the native adapter before BD-0270 authorizes enrollment. Extend those cases to include an absent comparator, a late comparator and a pre-enrolled fallback on its own track. [Forecast ledger and native verification beads](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round4.md:18139)

```diff
diff --git a/planning/drafts/D2_partII_gauge.md b/planning/drafts/D2_partII_gauge.md
--- a/planning/drafts/D2_partII_gauge.md
+++ b/planning/drafts/D2_partII_gauge.md
@@ -828,3 +828,3 @@
 
-**DESIGN** Store the as-issued predictive law, weighted finite ensemble, or point forecast with its registered compatible score when no distribution is issued, with the author, the fitted artifact digest and its §6.3 information-bearing dependency closure, the role plan, the target window, and the resolution, missingness, revision, metric and score contracts. Raw and any corrected prediction are separate candidates with distinct registrations. The canonical seasonal-naive comparator predicts the matched previous seasonal period under a correspondence table frozen for the reporter and calendar before enrollment, including missing periods, definition breaks and unmatched extra weeks. For distributional scoring it shifts the matched historical value by the empirical distribution of signed seasonal errors from earlier same-definition, as-of forecast and outcome pairs, under a frozen calibration window, minimum-history rule, weighting and support treatment (DESIGN choice; was an unspecified "seasonal-naive"). Both arms use the same frozen eligible evidence population, input origin, horizon and resolution contract, and each binds its own fit and resolved cut where method-specific roles differ (§7.2). The comparator has its own registration, which a comparative candidate names. An unavailable seasonal match or insufficient error history records the comparator's absence, and a pre-enrolled secondary fallback score or point baseline stays visible on its own track. For a period forecast the durable commit must precede the **start** of the target period, resolved to an instant under §32.4's calendar.
+**DESIGN** Store the as-issued predictive law, weighted finite ensemble, or point forecast with its registered compatible score, together with the author, fitted artifact and §6.3 dependency closure, role plan, target window and resolution, missingness, revision, metric and score contracts. Raw and corrected predictions have distinct registrations. Seasonal-naive forecasts use the prior seasonal period matched by the frozen reporter/calendar correspondence, including missing periods, definition breaks and extra weeks. For distributional scores, shift the matched value by the empirical signed seasonal errors from earlier same-definition as-of pairs, using the frozen window, minimum history, weighting and support rules. Both arms share the eligible population, origin, horizon and resolution contract and bind their own fits and resolved cuts (§7.2). The comparative track binds the comparator's roster slot before enrollment. Unmatched seasonality or insufficient history leaves that slot without an eligible comparator. Any pre-enrolled fallback or point baseline retains its own track. Each period forecast must become durable strictly before the period starts under §32.4's calendar.
 
@@ -850,4 +850,3 @@
     family: ForecastFamilyRef,
-    baseline: Option<ForecastRef>,   // The comparator's own registration; required for a comparative candidate,
-                                     // absent for a baseline registration (was ClaimId, which names a body, not a registration)
+    baseline: Option<ForecastSlotRef>, // Frozen comparator slot for this comparative arm; None for a baseline or solo arm.
     resolution: ResolutionContractRef,
@@ -895,3 +894,3 @@
 
-**DESIGN** Roster slots. A `ForecastSlotRef` is the content address of a frozen roster item keyed by campaign, target, origin and horizon, arm and issuance track (for example raw or corrected). The roster fixes, before outcomes are visible, the permitted origin, the author or artifact policy, and which tracks enter comparison. By slot, the ledger publishes the canonical request digest, its resolved immutable prediction and the registration atomically at one anchor, after validating the referenced Claim body, the fitted artifact digest and the eligible dependency closure. A byte-identical retry recovers the same anchor and any witness already attached, even after the deadline. Different bytes at the same slot are a typed conflict: they neither replace the record nor get a new witness. Other pre-enrolled tracks keep their own slots and denominators, and diagnostic registrations and unfilled slots supply no extra primary score or monitoring unit. Without the slot, two workers can submit different timely forecasts for one roster item, or a lost acknowledgement can do so on retry, and neither the timestamp nor per-`ForecastRef` close tells the scorer which one counts.
+**DESIGN** A `ForecastSlotRef` addresses a frozen roster item keyed by campaign, target, origin and horizon, arm and issuance track. The roster pins the permitted origin, author/artifact policy and comparison links before outcomes open. Admission checks the request's comparator slot against the roster and atomically binds one canonical request digest, resolved immutable prediction and registration after verifying its Claim, fit and eligible dependency closure. The two arms can commit in either order. An identical retry recovers its original anchor and any attached witness even after the deadline. A different payload conflicts without replacing the registration or earning a witness. At registered close, join the two eligible registrations by the pinned slots and verify each one's cutoff witness and matched outcome. If the comparator is unfilled or ineligible, persist that pair disposition and keep the candidate's standalone score and issued count. There is no primary paired skill or paired-monitor update for that case. Late comparator material belongs only to an eligible diagnostic track. Record the pair disposition once per roster pair and track. Diagnostic tracks and unfilled slots add no primary monitoring units. `PO-EPI-13/14` runs candidate-first, comparator-first and absent-comparator cases through BD-0159. The first two agree on the paired score. The third retains the timely candidate without a paired score.
 
```

## 3. Define validity at uncertain and exact boundaries

Gauge specifies how to construct censored validity endpoints but leaves the query result at those endpoints implicit. Roadbed has to answer an operationally different question for a traversal window than for an instant. In an illustrative handoff where the old right ends at 10:00 and its successor begins at 10:00, the successor supplies the temporal match at that instant. If the old expiry is only known to fall between 10:00 and 11:00, a 10:30 lookup is unresolved. A traversal spanning that window needs a witness covering the whole leg. Treating any intersection as coverage can admit an infeasible detour in NS-2.

Use half-open state windows and quantify over the compatible endpoint pairs at the pinned anchor. An unknown endpoint and an instrument that expressly establishes an unbounded endpoint need different representations. The rule also gives a decisive negative control for an empty compatible set. BD-0070 already proves `PO-EPI-1`. Roadbed should consume the same membership rule for the dated traversal witness it hands to Trip Plan, while Rule Book supplies the operative instrument. [Roadbed rights query and operating-leg witness](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round4.md:3285)

```diff
diff --git a/planning/drafts/D2_partII_gauge.md b/planning/drafts/D2_partII_gauge.md
--- a/planning/drafts/D2_partII_gauge.md
+++ b/planning/drafts/D2_partII_gauge.md
@@ -49,1 +49,3 @@
+
+**DESIGN** For a state or right, use half-open validity: `start ≤ t < end`. Affirm `ValidAt` only if there is at least one compatible window and every compatible window contains the instant. Apply the same test to coverage of an entire traversal `[a,b)`. Return inactive at an instant only when every compatible window excludes it. Return a traversal as unsupported on temporal grounds when no compatible window covers it. Mixed membership stays unresolved, and an inconsistent set yields a conflict. An unknown end supplies no perpetual authority. A witnessed unbounded end can be used only at the named knowledge anchor and in its witnessed scope. `PO-EPI-1` checks a censored expiry, an exact expiry shared with a successor's start, a traversal crossing that expiry, and an open end beside an expressly unbounded end.
 
@@ -636,3 +638,4 @@
     NotAfter(UtcMillis),
-    Open,                                                    // No admissible witness
+    Open,                                                    // Unknown endpoint; no admissible witness
+    Unbounded { witness: ClaimId },                           // Instrument proves the endpoint unbounded in scope
 }
```

## 4. Invalidate current decision use when a binding input is corrected

Round 4 fixed cache validity across elapsed time. A distinct failure remains when a material dependency changes at the **same** evaluation instant. A detour card can cite a right that was eligible at its pinned cut. Later, the applicable right is corrected or withdrawn while the permission and qualification ledgers stay unchanged. The named cut still reproduces the old answer. The current-use context lacks an explicit version view that makes a warm decision assessment differ from that historical answer.

Give current use a trusted, recipient-authorized dependency view. Check the versions selected by the immutable closure against the current applicable versions, and bind those versions to the successful cache entry and release preflight. The scope check matters: a new observation for another week has no bearing on a Claim about the original week. Actor-side evaluation uses only delivered changes, so the fix preserves CF-02. Run the mutation in BD-0023’s existing `PO-EPI-10` battery and exercise the preflight recheck through §29.7’s existing authority tests. FrankenMining’s INV-013 already uses a dependency index to mark superseded versions stale on read. Gauge additionally needs the principal-specific projection. [FrankenMining INV-013](/Users/jemanuel/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:610) · [Interlocking preflight](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round4.md:14018)

```diff
diff --git a/planning/drafts/D2_partII_gauge.md b/planning/drafts/D2_partII_gauge.md
--- a/planning/drafts/D2_partII_gauge.md
+++ b/planning/drafts/D2_partII_gauge.md
@@ -479,2 +479,4 @@
+
+**DESIGN** Current assessment also pins the authorized dependency heads for the claim's requested support. A store adapter resolves them at a trusted committed anchor, under the current principal's delivery projection. Check the immutable closure's required versions against those heads. An applicable correction, withdrawal or supersession makes the affected use stale or conflicted. A new vintage for another period or support leaves it eligible under the same guards. Include the applicable head versions in the current-use cache key, and include the resulting preflight revisions in the §29.7 send-boundary check where they bind a release. Reuse the same immutable closure summary. `PO-EPI-10` warms a current guard and then replaces a required right without changing the clock or qualification ledger. Require the old current decision use to fail, the authorized historical replay to survive, and the actor's projection to stay byte-equal for an unrelated or undelivered correction.
 
 ```rust
@@ -669,1 +671,2 @@
+    dependency_heads: AnchorRef,             // Trusted current version view for this recipient and use
     qualification_ledger: LedgerPositionRef, // §10 ledger position
```

## 5. Spend confirmation error across the alternatives that can win

§10.4 accounts for error within streams and across monitor restarts, but it never defines which streams or fixed-design tests share the budget when a winner can be selected. A raw model, a corrected model and several horizons can each preregister correctly and still overstate the evidence if the campaign promotes whichever one passes. For illustration, if 20 independent null tests each reject with probability 0.05, the probability of at least one rejection is \(1-0.95^{20}\approx0.642\). The actual carrier tests may be dependent. A fixed allocation whose sum fits the family budget handles that dependency without estimating it.

Reuse the selection principle already adopted for Arena in §28.8. Define the family from the **registered promotion decision and the alternatives that can advance it**, independent of stream names. A preselected single-arm test keeps its full registered allocation. Other alternatives can still produce descriptive scores. BD-0187 owns monitor setup, BD-0188 can check the joint allocation and renamed retry, and BD-0190 can require the allocated decision receipt for either a fixed or sequential promotion under `GATE-YC-PROSP-01`. The existing skill, coverage and dependence conditions still decide the individual comparisons. [Arena qualification campaign](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round4.md:13451) · [Yard Check scoring beads](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round4.md:18184)

```diff
diff --git a/planning/drafts/D2_partII_gauge.md b/planning/drafts/D2_partII_gauge.md
--- a/planning/drafts/D2_partII_gauge.md
+++ b/planning/drafts/D2_partII_gauge.md
@@ -924,1 +924,3 @@
+
+**DESIGN** Fixed and sequential confirmation register one error budget for the scope of a selectable claim, including any candidate, horizon, series grouping, score or monitor whose result can be chosen to advance that claim. Pin the member tests, the rule for choosing among them and their allocations in the `ScorePlanRef` or its linked monitor plan before outcomes open. The default is a fixed allocation whose sum is at most the family budget. A registered joint procedure may supply a different checked bound. Keep an append-only allocation record keyed by the confirmation family and test. A renamed stream or gate revision cannot reset a budget, and abandoned looks retain their allocations. An arm chosen after inspecting outcomes is descriptive there and needs fresh eligible blocks to confirm. `PO-EPI-14/15` checks two interchangeable arms under one shared-null fixture, a renamed retry, budget exhaustion and a preselected single-arm control.
 
```

## 6. Use the correct distance and remedy for Canadian interswitching

The thesis makes the statutory radius sound like a general test for all Canadian interswitching. Section 127 addresses ordinary regulated interswitching and provides a case-specific deeming route. Section 129 has separate long-haul eligibility. The CTA’s published explanation explicitly says that the ordinary radius is measured in a straight line. I opened the Agency’s consultation report and read its Background section. That supplies the primary-source read that round 4’s I4 disposition required before promoting the interpretation from `HYPOTHESIS`. The statute and regulations remain the operative instruments. [Canada Transportation Act s. 127](https://laws-lois.justice.gc.ca/eng/acts/C-10.4/section-127.html) · [Canada Transportation Act s. 129](https://laws-lois.justice.gc.ca/eng/acts/C-10.4/section-129.html) · [CTA consultation report](https://otc-cta.gc.ca/eng/publication/consultations-proposed-changes-to-interswitching-rate-setting-and-billing-what-we-heard)

For an agent quoting a real movement, conflating radial eligibility with track-distance pricing can remove a legitimate option or charge the wrong rate. Use §26.4’s existing 28 km radial and 43 km terminal-track control through the Gauge Claim. That case reaches zone 4B when the remaining predicates hold. It complements the already adopted Canadian empty-leg and settlement cases. The D3 §12.7 and D7 §26.4 distance notes can now cite the direct Agency read. The existing boundary-uncertainty, dated Prairie and long-haul branches still determine their own applicability. [Rule Book distance fixture](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round4.md:11956) · [Round 4 I4 disposition](/Users/jemanuel/projects/franken_railroads/planning/rounds/R4_integration_I4.md)

```diff
diff --git a/planning/drafts/D1_part0_partI.md b/planning/drafts/D1_part0_partI.md
--- a/planning/drafts/D1_part0_partI.md
+++ b/planning/drafts/D1_part0_partI.md
@@ -542,5 +542,6 @@
 independently for the carrier, activity and span (§26). **DESIGN:** one physical connection can answer different
-legal questions in each country. A US switching or access predicate belongs to its own STB proceeding. A Canadian
-interswitching transfer depends on the statutory radius around an interchange, not on the mere existence of track
-(Canada Transportation Act s. 127(3)–(4)). A Mexican connection distinguishes trackage rights (*derechos de paso*)
+legal questions in each country. A US switching or access predicate belongs to its own STB proceeding. Ordinary
+Canadian regulated interswitching uses the statutory radius for the endpoint of the continuous movement or a case-specific
+CTA deeming decision (Canada Transportation Act s. 127(2)–(4)). Long-haul interswitching has separate eligibility (§26.4).
+A Mexican connection distinguishes trackage rights (*derechos de paso*)
 from haulage rights (*derechos de arrastre*), and separate segment tariffs from an integral through tariff (LRSF
diff --git a/planning/drafts/D2_partII_gauge.md b/planning/drafts/D2_partII_gauge.md
--- a/planning/drafts/D2_partII_gauge.md
+++ b/planning/drafts/D2_partII_gauge.md
@@ -173,1 +173,3 @@
+**FACT** The CTA describes the ordinary 30 km radius as straight-line distance ([CTA consultation report, Background](https://otc-cta.gc.ca/eng/publication/consultations-proposed-changes-to-interswitching-rate-setting-and-billing-what-we-heard), read 2026-11-28). **DESIGN** `PO-EPI-3` consumes §26.4's existing 28 km radial / 43 km terminal-track control. The two distances establish different predicates, and only the applicable instrument, siding and interchange witnesses complete the Canadian branch. Long-haul eligibility remains an independent §26 determination.
+
 ### 6.5 Reality and mode envelope
```

## 7. Preserve the quantile grid the forecaster actually issued

§10.3 promises to score forecasts issued as quantile grids. §8.2 has a single interval, a distribution or an ensemble, with no shape for a grid of original quantile values. The current contract leaves an implementer choosing between rejecting an expressly supported forecast and inventing its interpolation and tails to make it fit `DistributionRef`. Different choices can produce different CRPS values for the same issued prediction.

Add one `ClaimValue` variant using Gauge’s existing checked probability level and quantity type. The score plan determines which levels it needs, with weights and normalization frozen before issuance. The simple positive control uses the plan’s own interval-score formula. At nominal 80%, interval \([2,8]\) and observation \(10\) give \(6+10(2)=26\). BD-0159 can establish admission and preserve the issued bytes. BD-0188 can check score dispatch and the crossing-quantile mutation under `PO-EPI-14`. The full-distribution CRPS requirement for `GATE-YC-PROSP-01` continues to govern that gate.

```diff
diff --git a/planning/drafts/D2_partII_gauge.md b/planning/drafts/D2_partII_gauge.md
--- a/planning/drafts/D2_partII_gauge.md
+++ b/planning/drafts/D2_partII_gauge.md
@@ -409,1 +409,2 @@
+    Quantiles(Vec<(CoverageLevel, Q)>), // Ordered as-issued probability/value grid; no implied interpolation or tails
     Distribution(DistributionRef),
@@ -909,1 +910,1 @@
-| **DESIGN** Quantiles or central intervals | Interval score \(u-l+(2/\alpha)(l-y)_++(2/\alpha)(y-u)_+\) at a registered central \(1-\alpha\) level. Use a declared weighted interval score when only a quantile grid is issued. Show interval width and lower/upper misses. |
+| **DESIGN** Quantiles or central intervals | Admit these §10.2 predictions in their issued form. Require strictly increasing quantile levels, nondecreasing values in the Claim's unit, and the pre-enrolled levels for the chosen score. Interval score is \(u-l+(2/\alpha)(l-y)_++(2/\alpha)(y-u)_+\) at the registered central \(1-\alpha\) level. A grid may use the weighted interval score with its registered levels, weights and normalization. Show width and lower/upper misses. A finite grid by itself is ineligible for a CRPS or PIT receipt. `PO-EPI-14` scores [2, 8] at the 80% level against 10 (score 26) and rejects crossing quantiles or a CRPS request on the grid alone. |
```

## 8. Give the segment traffic query a decidable fallback

NS-7 asks for trains per day on a line and promises four related outputs. A crossing-point observation, county fuel proxy and system train-miles marginal each answer a different question. The list also reads as if the density class is always available, although the round 4 BET-1 correction and §21.9 explicitly allow Yard Check to withdraw it on an affected scope. An automated acceptance check could pass a response that fills the requested segment field with an adjacent measure.

Give the requested segment-period quantity its own outcome, and keep the four existing Claims available at their warranted supports. Verify an eligible segment answer and a case with a withdrawn or unsupported segment estimate. In the latter, the case passes only if the segment field stays unavailable, the evidence gap is explicit, and any eligible scoped observations remain discoverable. This makes the acceptance narrative implement the existing Gauge contract and preserves a useful response to the agent. [Yard Check scope-specific fallback](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round4.md:9371)

```diff
diff --git a/planning/drafts/D1_part0_partI.md b/planning/drafts/D1_part0_partI.md
--- a/planning/drafts/D1_part0_partI.md
+++ b/planning/drafts/D1_part0_partI.md
@@ -1145,10 +1145,9 @@
   - Form 55 read as county train-miles, which for Class I carriers it is not (ERR-2).
-- *After.* Yard Check returns what the evidence identifies for that segment:
-  - its density class at segment resolution (OD-05 default: class only, no per-operator split);
-  - crossing-point train counts, with their count vintage;
-  - the county inventory-allocated fuel proxy (C-B4-02);
-  - the system × month train-miles marginal.
-
-  Each item carries its interval, support, vintage and evidence role. Per-operator shares on shared track are refused,
-  because the NEI inventory splits MGT evenly among the Class I operators on a link (FACT, B4 §0 item 3).
+- *After.* Yard Check answers the requested segment × period on its own estimand and support. If segment trains/day is
+  unsupported or withdrawn, return an evidence-gap card that names the missing independent count or mapping. Beside it,
+  show whichever native-scope Claims are eligible: a gated segment density class (OD-05 default: class only, no operator split), dated
+  crossing-point counts, county inventory-allocated fuel (C-B4-02) and the carrier system × month train-miles marginal.
+  Each carries its support, vintage, evidence role and applicable uncertainty. The point and aggregate Claims do not
+  populate the segment trains/day field. On shared track, per-operator shares need independent attribution (`RC-202`).
+  The NEI inventory's equal split of MGT among Class I operators on a link supplies no such evidence (FACT, B4 §0 item 3).
 - *Measurement.* Grouped holdouts against EIS anchors and other admissible observations, compared with the lowest
```

## 9. Align the title block with Gauge and the assembly history

The title says every claim about a real carrier needs measured error. Gauge already lets an admitted filing establish exactly what the publisher reported, under `About::Record`. The measured-error requirement applies to modeled operational claims at their warranted scope. The title is the first place readers and implementing agents encounter that distinction.

The version row also says the assembly incorporates rounds 1–3, although Appendix K records round 4. Put the round history in its existing authoritative location and keep the document version and drafting provenance in the title block. [Appendix K review history](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round4.md:19752)

```diff
diff --git a/planning/drafts/D1_part0_partI.md b/planning/drafts/D1_part0_partI.md
--- a/planning/drafts/D1_part0_partI.md
+++ b/planning/drafts/D1_part0_partI.md
@@ -32,4 +32,4 @@
 > traffic and money. AI agents can run whole simulated railroad companies end to end inside it, under an authority
-> model that has no movement or safety-critical effect type at all. Every number it emits says how it is known,
-> and every claim about a real carrier waits for measured error on its own functional.
+> model that has no movement or safety-critical effect type at all. Every substantive result states how it is known.
+> A filing can be reproduced at its own scope. A model claim about real carrier operations needs measured error on its own functional (§6.5).
 
@@ -38,3 +38,3 @@
 | Document | `COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md` |
-| Version | 0.1, first comprehensive plan, assembled from ten parallel drafts (D1–D10) written against one binding spine; this assembly incorporates review rounds 1–3. Appendix K records the review history. |
+| Version | 0.1, first comprehensive plan, assembled from ten parallel drafts (D1–D10) written against one binding spine. Appendix K records the review rounds incorporated in this assembly. |
 | Date | 2026-11-27 (revised 2026-11-28) |
```