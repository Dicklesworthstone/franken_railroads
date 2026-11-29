# Review round 4, slice B: Part III intro and §11 Waybill, §12 Roadbed, §13 Fieldbook, §14 Test Track

| # | Title | Kind | Impact | Plan lines affected |
|---:|---|---|---|---|
| 1 | Give the coupled Fieldbook sampler one probability target | architecture | high | 3615–3633, 3713–3715, 3808 |
| 2 | Make Shortline-1-mini’s ceiling exact under the full scorer | test | high | 4321–4346 |
| 3 | Render Schedule 720 as a longitudinal filing | domain | high | 3201–3208, 4122, 4484; companion at 8461 |
| 4 | Commit reader enrollment and source promotion on the same fence | architecture | high | 2506–2518, 2711 |
| 5 | Resolve lineage over competing old and new intervals before transferring claims | correctness | high | 3090–3096, 3252, 3342 |
| 6 | Compile separate track-class exception predicates for all three countries | domain | high | 3484, 3512–3513, 3809–3810; companion at 7086 and §26 |
| 7 | Define what consumes a sealed holdout use | correctness | high | 2437–2438, 2460, 2707 |
| 8 | Verify the Form 71 filing rules and bind combined counts to their component revisions | domain | medium | 2503, 3469, 3687, 4126, 4484 |
| 9 | Bind Test Track to the Roadbed projection it actually inherited | consistency | medium | 2171–2173, 3952–3965, 4087–4090, 4483 |

The diffs target the owning draft files and quote the round-3 plan text. The revisions keep the binding decisions, including the Fieldbook baseline, the M2 rehearsal and M4 promotion sequence, and the two Test Track topology families. The proposed algorithms and fixtures are design choices. I checked the primary sources and fixture arithmetic cited below. The review did not execute an implementation.

## 1. Give the coupled Fieldbook sampler one probability target

**Analysis and rationale.** Round 3 supplied the missing interface, loop owner, and baseline proposal weights. The remaining problem is in the new joint model. Siding intensity and the control prior depend on traffic \(N\). That dependence has to appear in the traffic update as well as the infrastructure update. The current text says HC-4 is the only link and hands `frr-flow` a `CapacityView` that cannot score the full grammar. Two stable-looking rounds can therefore converge toward the wrong distribution. Higher ESS and more iterations cannot repair this.

A four-state example isolates the omission. Give low and high traffic equal base mass and let the grammar assign a long siding probability of 0.10 at low traffic and 0.90 at high traffic. Make HC-4 constant. The correct traffic update at a fixed long siding gives high traffic probability 0.90. An HC-4-only update gives 0.50. This exposes the bug without needing real data or retuning the priors.

For the M2 rehearsal, I would start with a finite, weighted `frr-flow` ensemble and score the joint target in `frr-infer`. Both blocks can reuse existing sampling work, and the traffic block needs only a weighted draw over the frozen support. The approximation is explicit. It cannot support claims about traffic modes the base ensemble never drew. The baseline, the challenger, and the higher-budget comparison all remain in place.

```diff
diff --git a/planning/drafts/D3_waybill_roadbed_fieldbook.md b/planning/drafts/D3_waybill_roadbed_fieldbook.md
--- a/planning/drafts/D3_waybill_roadbed_fieldbook.md
+++ b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ -1510,8 +1510,9 @@
-// frr-infer::joint owns the blocked-Gibbs loop. Traffic enters through a trait that frr-infer defines and the trusted
+// frr-infer::joint owns the joint target and both block updates. Traffic enters through a trait that frr-infer defines and the trusted
 // composition implements over frr-flow (the ReplayOracle pattern, §44.5), because §35.2 grants no infer → flow edge.
 pub trait TrafficFieldSampler {
     fn contract(&self) -> TrafficSamplerContract;  // frr-flow version, flow-problem schema, evidence cut
-    fn sample(&self, z: &CapacityView, draw: DrawKey, budget: &mut SamplerBudget)   // DrawKey: frr-core::rng (ID-46)
-        -> Result<TrafficFieldSample, SamplerRefusal>;
+    fn base_support(&self, draw: DrawKey, budget: &mut SamplerBudget)
+        -> Result<Vec<(TrafficFieldSample, u64)>, SamplerRefusal>;
+    // Sorted feasible whole fields with positive masses on a common scale. The receipt binds the mass law and input cut.
 }
-pub struct CapacityView { world: Sha256, spans: Vec<CapacityInputs> }   // derived from one InfraWorld; nothing else crosses
+pub struct CapacityView { world: Sha256, spans: Vec<CapacityInputs> }   // frr-infer's local projection for HC-4
@@ -1601,3 +1602,4 @@
-- **Each observation enters once.** Form 71 train counts, EP 724, R-1 densities and every other traffic observation enter only the traffic conditional (`frr-flow`). Siding, control, speed and class observations enter only the Z conditional. HC-4 is the only factor that links the two.
-- **The loop and its owner.** `frr-infer::joint` owns the blocked-Gibbs loop. Round 0 takes Z from the baseline ensemble. In round r, the traffic sample comes from `TrafficFieldSampler` given the `CapacityView` of Z^(r−1), member by member under that member's CRN key. Then Z^(r) comes from the step-4 sampler, with ℓ_HC4 at that traffic sample in the target, and is weighted and resampled to K. Traffic enters only through the trait (§13.8). The trusted composition implements the trait over `frr-flow`: `frr-harness` for Test Track and the sealed comparisons (M2 rehearsal, GATE-INF-SYN, GATE-INF-H2H), and the approved model composition in `frr-daemon` (§35.2 Shell row) for any record run after a scoped admission. Neither crate gains a Cargo edge to the other (§35.2). (Was: "Blocked Gibbs alternates between Z | traffic and traffic | Z", with no interface, no traffic type and no owner.)
-- **Coupling budget and diagnostics.** HC-4 couples Z to the traffic field estimated by `frr-flow`, the §21 Yard Check crate (ID-36; no asupersync, ~12k LOC cap; `frr-recon` consumes it). Two rounds are the M2 rehearsal budget (TARGET). Report the round-to-round change in each requested functional and the ESS of each round. Record-use posterior claims are contingent on approximation diagnostics against an enumerated small case and a higher-budget reference. Check decision sensitivity, and return `Unresolved` where the declared budget cannot support the requested accuracy.
+- **Joint target and observation ownership (DESIGN).** Register one target proportional to `p_F(N) × g(Z | N) × L_infra(Z,N) × 1_HC(Z,N) × ℓ_HC4(N | Z)`. `p_F` is the frozen `frr-flow` base measure carrying traffic observations, including Form 71 counts, EP 724 and R-1 densities. `g` is the registered grammar mass or density on a declared support, including any normalizer that depends on N. `L_infra` carries siding, control, speed and class observations. Allocate dependent fields from one source through a registered conditional likelihood or use one supported observation. Evaluate each factor once. Register a positive traffic and speed scale floor for the grammar log covariates and test zero observations. For the HC-4 factor use its limiting value of 1 at zero traffic, and 0 at positive traffic on a modeled zero-capacity span.
+- **The loop and its owner (DESIGN).** The M2 reference uses the finite `p_F` supplied by `TrafficFieldSampler`, coalescing duplicate whole fields by summing their masses. Initialize with baseline Z and use two blocked sweeps under stable CRN addresses. Given Z, draw N on that frozen support with weights `p_F × g × L_infra × 1_HC × ℓ_HC4`, cancelling only factors that are constant in N. Given N, apply B step 4 with the complete joint target at that N. Keep whole (N, Z) pairs together through resampling. The receipts bind the grammar density, base traffic support, factor versions and draw addresses. The trusted composition supplies traffic through `frr-harness` for the sealed comparisons and `frr-daemon` for a later admitted record scope. ID-36 and the §35.2 dependency boundary apply.
+- **Coupling budget and diagnostics (DESIGN).** Two rounds are the M2 rehearsal TARGET. Report per-round pre-resampling ESS, distinct whole pairs, round-to-round functional change, and sensitivity to independently enlarged traffic support and sampling budget. Compare with an enumerated small case. Record use requires the registered functional and decision accuracy against the higher-budget reference. An undefined density, a missing part of the declared support, or an exhausted accuracy budget yields `Unresolved`.
+- **Known answer (PO-INF-1; BD-0220).** Use equal low/high traffic masses, short/long sidings, constant HC-4 and infrastructure likelihood, and `g(long | low)=0.10`, `g(long | high)=0.90`. Enumerated joint masses in (low short, low long, high short, high long) order are (0.45, 0.05, 0.05, 0.45). Check both block conditionals against this target before sampling. Omitting `g` from the traffic update yields `P(high | long)=0.50` instead of 0.90 and fails. A second mutant shuffles the accepted traffic fields across infrastructure members and fails the pair check.
```

Use the existing BD-0220 proof and BD-0221 gate filing. `frr-flow` still owns its base traffic model. This revision changes the interface of the challenger inside the trusted composition and adds no Cargo edge.

## 2. Make Shortline-1-mini’s ceiling exact under the full scorer

**Analysis and rationale.** A kernel-state digest can establish that the same physical continuation is available. It cannot establish that two prefixes are equivalent under §28. Two histories can arrive at identical inventory, crew and queue state after different realized costs or service failures. A memo table that stores the best *complete* value by kernel digest can discard the optimal prefix or resurrect a disqualified one. The proposed car symmetry has a second problem. Cars that share type, location and condition can have different assignments, custody, charges or future draw identities. Those differences can change the available branches and their scores.

There is also a practical upper bound of 268,435,456 terminal sequences across the minimum 32 addresses before pruning, excluding intermediate event replay and continuation work. The plan’s 8,388,608 bound is per address and is an upper bound on sequences, not a count of legal trajectories or a wall-time estimate. Start with an independent, unmerged micro-oracle. Then admit each cache or symmetry optimization by comparing its optimum and accepted-leaf verdicts with that reference. Cache suffix values where possible and preserve the already accumulated score and requirements at the join.

The two-arm replay check should include the candidate as well as F-02. A crew choice outside the frozen action set is evidence of a scope mismatch. Widening the set after seeing it would change the comparison. Round 3 already wired BD-0273 before BD-0170. This patch specifies what those beads must freeze and prove.

```diff
diff --git a/planning/drafts/D4_testtrack_yardcheck.md b/planning/drafts/D4_testtrack_yardcheck.md
--- a/planning/drafts/D4_testtrack_yardcheck.md
+++ b/planning/drafts/D4_testtrack_yardcheck.md
@@ -478,15 +478,20 @@
-- **Enumeration budget.** The a-priori product bound is 4² (RFQs) · 4⁶ (car orders) · 2⁷ (crew calls) = 8,388,608 legal
-  action sequences per address, within §27.10's TARGET of ≤ 10⁷ even before symmetry reduction. The enumerator memoizes on
-  the canonical kernel-state digest (interchangeable cars of one type, location and condition merge), and the continuation
-  runs once per distinct end state. A registered wall-clock cap per address applies. An address that exceeds it reports
-  `Unresolved` and counts in the denominator, with the unresolved count reported. If a later card change breaks the bound,
-  shorten the horizon first, then drop a customer.
-- **Optimum semantics.** Exogenous draws are fixed by the world address (`DrawKey`, §15.10), so the enumerated optimum is
-  the perfect-information value on that address. That is an upper bound on every non-anticipative policy, which matches
-  F-03's role as an evaluation-only ceiling (§28.6). It is not the optimal policy under uncertainty, and gap closure is
-  read against that ceiling (A-GYM-8).
-- **Same-action-space check.** On every address, the enumerator asserts that each arm's realized action at every DP lies in
-  the frozen set above. It also asserts that F-02's realized trajectory digest equals the enumerated leaf for F-02's
-  action sequence, a cross-check between kernel replay and enumeration. A failed assertion makes gap closure inconclusive
-  on that address (§28.4). If the candidate's crew tie-break selects outside the first two qualified employees, widen the
-  crew set to 3 and shorten the horizon until the product bound holds again.
+- **Enumeration budget (DESIGN).** The product 4² (RFQs) · 4⁶ (car orders) · 2⁷ (crew calls) = 8,388,608 bounds terminal
+  action sequences per address before pruning, within §27.10's TARGET of ≤ 10⁷. BD-0273 freezes the wall-clock cap per address
+  and the counting rule before candidate intake. BD-0170 reports attempted branches, distinct replay states and continuation
+  evaluations beside elapsed time. An address stopped at the cap is `Unresolved`, stays enrolled and has no exact gap closure.
+- **Memoization (DESIGN).** Use unmerged enumeration on the hand-scored micro fixture. In the optimized oracle, a suffix-cache
+  key binds the address, complete replay state and next frontier, delivered decision state and default-policy memory, pending
+  commitments and draw identities, and the scorer state needed to decide remaining requirements. Combine a cached suffix with
+  its caller's own accumulated discounted value and requirement history. A continuation cache binds the same relevant terminal
+  state and the frozen handover policy, scorer and exogenous continuation. Car symmetry requires a bijection preserving action
+  eligibility, commitments, custody, charges, random addresses and resulting scores. Otherwise enumerate the cars separately.
+- **Optimum semantics.** Enumerate each permitted branch on the fixed world address (`DrawKey`, §15.10), using the same delivered
+  decision interface, masks and defaults as the comparators. The evaluator may choose a branch with hindsight. The result is
+  F-03's evaluation-only perfect-information ceiling over this frozen action space and scorer (§28.6, A-GYM-8).
+- **Same-action-space check.** On every address, identify each arm's actions at the enumerated decision points and check its
+  complete replay and score against the corresponding leaf, including the F-02 check. A mismatch leaves gap closure inconclusive
+  on that address (§28.4). A wider crew set, shorter horizon, or smaller customer set is a separately versioned card frozen
+  before intake, with fresh addresses. Retain the original disposition.
+- **Cache potency (BD-0170).** In the micro fixture, reach one continuation with different accrued cash and with an already
+  failed service atom. Give two otherwise identical cars different active commitments in a second case. Check optimized versus
+  unmerged enumeration for the optimum and acceptance. State-only score reuse and physical-car-only merging must fail.
```

## 3. Render Schedule 720 as a longitudinal filing

**Analysis and rationale.** The BNSF 2025 Schedule 720 instructions distinguish the maintained subset of Schedule 700 operating classes 1–4 from class 5, distinguish passenger-only track, exclude passenger density when determining the density class, and prescribe reclassification after two consecutive qualifying years. The plan currently tells both the forward renderer and the inverse implementation to bin current density. Those implementations could agree with each other and still disagree with the filing. The problem matters because §21 uses the bins to constrain a hidden traffic field. A one-year threshold crossing cannot supply the same evidence as a filed category change. [BNSF Railway 2025 R-1, printed p. 73](https://bnsf-com-media-ocp-prod-use2.s3.us-east-2.amazonaws.com/documents/25R1.pdf#page=79)

Give the filing its own carried category state and preserve the applicable previous-year evidence. Keep the published mean and the category membership separate. The reported category may lag the measured density, and backfilled history still has to obey the evidence cut. This also makes the existing BNSF 720×mileage versus 755 arithmetic useful in its proper role. It checks the published cells while leaving population equivalence and model fit to their own tests.

```diff
diff --git a/planning/drafts/D4_testtrack_yardcheck.md b/planning/drafts/D4_testtrack_yardcheck.md
--- a/planning/drafts/D4_testtrack_yardcheck.md
+++ b/planning/drafts/D4_testtrack_yardcheck.md
@@ -274,1 +274,4 @@
-| R-1 720/755 | Compute 720 track-mile bins and reported means with the track-mile basis. Compute 755 operating totals with its own respondent scope, reporting units and by-type fields. Round by schedule after exact internal accumulation. | Histogram equality leaves density placement unknown. Filing scope can differ across otherwise comparable series. | B4:278, 308–312, 660, 767–769; E087 |
+| R-1 720/755 | Render 720 using the dated respondent's reporting population, carried category and prior-year density witness, on a track-mile basis. Compute 755 operating totals with its own respondent scope, reporting units and by-type fields. Round by schedule after exact internal accumulation. | Histogram equality leaves density placement unknown. Filing populations, category history and rounding can differ. | B4:278, 308–312, 660, 767–769; E087; BNSF 2025 R-1, printed p. 73 |
+
+**FACT (BNSF 2025 R-1, Schedule 720 instructions, printed p. 73).** The population is respondent-maintained Schedule 700 classes 1–4. Passenger-only track has its own category, and passenger-service density does not determine a freight-density category. A segment that qualifies for another category for two consecutive years changes category at the beginning of the second year.
+**DESIGN.** Pin the instructions per respondent-year. Carry segment category, qualifying density history, maintenance scope and missing-history disposition through the filing projection and the §21 likelihood. Unknown category history is a profiled alternative or an unsupported field, with its disposition in the receipt. Under PO-GEN-3, compare a segment with one year above a bin boundary to a segment at the same current freight density with two consecutive qualifying years. Only the latter changes bins in the test. A passenger-density addition and an otherwise identical track outside the respondent's maintenance scope do not change the freight-density category totals.
@@ -977,1 +980,1 @@
-| R-1 720 | Sum applicable track-miles by density bin and report weighted bin means. A smooth indicator can help fit; identification and parity use the actual bin and rounding semantics. |
+| R-1 720 | Use §14.4's pinned reporting population, carried category and applicable history. Sum track-miles and compute reported means on their registered support. A smooth approximation can help fit. Identification uses the actual category-history and rounding semantics, with unresolved history profiled or reported as unsupported. Parity can independently recompute the arithmetic on printed cells. |
```

BD-0083 can run the stateful renderer fixture through PO-GEN-3. The §21 companion is a single consumer-row update. BD-0154 should use an independently computed fixture result for the likelihood, via the existing frozen inputs. The M0 filed-cell arithmetic remains available without a multi-year trajectory.

## 4. Commit reader enrollment and source promotion on the same fence

**Analysis and rationale.** A head-only compare-and-set leaves a race even if every reader works correctly. A publisher prepares cut B using reader roster R while the head is A. A new reader passes on A and enrolls. If only the head is compared, the publisher can install B without the new reader ever seeing it. The opposite interleaving can enroll the reader on the strength of an old head. Round 3 solved the M0 dependency cycle. This patch keeps its reference reader and native-driver milestones and closes the race inside the existing §33.4 writer contract.

The published expectation for racing promotion is also contradictory. One eligible successor may commit once. A loser must leave the winning head alone, and an acknowledgement-lost retry must return the original result even after another promotion. “Every case leaves the head unchanged” would reject the successful outcome the writer is supposed to provide.

```diff
diff --git a/planning/drafts/D3_waybill_roadbed_fieldbook.md b/planning/drafts/D3_waybill_roadbed_fieldbook.md
--- a/planning/drafts/D3_waybill_roadbed_fieldbook.md
+++ b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ -397,1 +397,1 @@
-   - **Promotion.** A default promotion needs passing receipts (`ReaderRunRef`: reader version, applicability, fixture, candidate cut, support, units, refusals) from every reader enrolled for the scope at promotion time. If an enrolled reader is unavailable, its scope stays pinned or unavailable until it is verified. Commit the verdict and the eligible head together with a predecessor check (step 6). Admissions are immutable.
+   - **Promotion and enrollment.** Each source or release-set default scope has one committed head and a versioned enrolled-reader roster in the same writer cell. Prepare promotion against both coordinates and bind the passing `ReaderRunRef`s to that candidate and roster. The writer checks both coordinates at commit. Reader enrollment or version replacement likewise checks the head that the reader tested before recording the new roster. On either lost comparison, refresh the changed input and verify again before committing. If an enrolled reader is unavailable, the affected default stays pinned or unavailable. Commit the verdict and eligible head together under §33.4. Admissions remain immutable.
@@ -400,1 +400,1 @@
-   - Crash/retry, duplicate-page, same-cardinality mixed-release and racing-promotion fixtures must leave the current **head** unchanged and every committed `AdmissionReceipt` byte-identical (PO-SRC-11). (Was "the current receipt unchanged". Receipts are immutable; the head is the object that can move.)
+   - **Commit outcomes (PO-SRC-11).** Duplicate pages, an ineligible mixed cut, and interruption before the metadata commit preserve the prior head. Of two eligible successors against the same predecessor and roster, exactly one commits and the loser preserves the winning head. An exact retry after a committed but unacknowledged promotion returns its original result under current access, even after another head advance. Prior admissions remain byte-identical in every case. Race reader enrollment against prepared promotion in both commit orders. The loser re-verifies the new head or roster before any new commit.
@@ -599,1 +599,1 @@
-| PO-SRC-11 Atomic admission (new; R001, C076; release sets r2) | A source's default head, or a release set's head, advances only after complete schema, drift, completeness and frozen-reader checks pass, through a writer meeting §33.4's durable-publication contract with a predecessor check (§11.4 step 5); admissions are immutable; consumers never read staged material; readers keep the last good cut on failure; every reader sees one whole release set | **M0, contract scope (BD-0029; input to GATE-SRC-FREEZE).** On the WP-05 reference store, with Waybill's reference reader: crash/retry at each PO-RT-2 injection point, a duplicate page, a same-cardinality mixed release (two equal-cardinality NARN members from different cuts, all keys resolving), two racing prepared successors and a publication interrupted after member admission. Each leaves the current head unchanged and every committed receipt byte-identical. An unchanged-reader run precedes every default promotion. **M1 (BD-0073).** The same suite through the shipped acquisition and publication path on the native driver, and each downstream reader's enrollment run (§11.4 step 5) |
+| PO-SRC-11 Atomic admission (new; R001, C076; release sets r2) | A default advances only after complete schema, drift, completeness and frozen-reader checks, with the current predecessor and roster jointly verified under §33.4. Admissions are immutable. Readers see whole committed cuts and preserve the last good cut on failure. | **M0, contract scope (BD-0029; GATE-SRC-FREEZE).** Run §11.4 step 5's outcome matrix on the WP-05 reference store with Waybill's unchanged reference reader. Inject crashes at every PO-RT-2 point, duplicate pages, equal-cardinality mixed releases with resolving keys, competing successors, interruption after member admission, and concurrent reader enrollment or replacement. Check the exact retry after a later head advance. **M1 (BD-0073).** Rerun through the shipped path on the native driver and retain each downstream reader's enrollment run. |
```

BD-0025 owns the extra comparison coordinate. BD-0029 and BD-0073 already own the two execution profiles. The BD-0029 index should reference the owner’s outcome matrix in place of its current “each leaves the current head unchanged” summary.

## 5. Resolve lineage over competing old and new intervals before transferring claims

**Analysis and rationale.** A2 currently applies one-sided `Rekey` before looking for splits or merges. Consider two adjacent 1 km old arcs that become one 2 km new arc. Each old arc is fully covered by exactly one new arc, so both meet the current rekey rule. Processing in stable order makes the mistake repeatable. It does not make either rekey correct. A source key and end-node pair can also persist while the intermediate alignment changes materially. Immediate `Persist` leaves that geometry-version change implicit.

Build the overlap components first, using a spatial index and explicitly oriented source intervals. Accept a one-to-one rekey only on reciprocal support. Check partitions when one side has multiple edges. Preserve the distinction between reproducible ordering and a demonstrated match. This protects the downstream behaviors for which stable IDs matter most, including carrying a dated right or inspection claim to the correct span and retaining CRN pairing on unaffected intervals.

```diff
diff --git a/planning/drafts/D3_waybill_roadbed_fieldbook.md b/planning/drafts/D3_waybill_roadbed_fieldbook.md
--- a/planning/drafts/D3_waybill_roadbed_fieldbook.md
+++ b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ -978,6 +978,6 @@
 **A2. Lineage per release (stage S2).** Releases are detected by weekly polling of `editingInfo.dataLastEditDate` (B1 §9.5); §11 fetches them. The pipeline runs in order:
-1. **Footprint persistence.** The same FRAARCID with the same node pair → `Persist`; if the NET class changed → `Reclassify`.
-2. **Rekey (renumbering).** A vanished ID whose geometry is ≥ 90% covered within 20 m by exactly one new ID → `Rekey`.
-3. **Geometric matching.** 20 m coverage plus Hausdorff distance → `Split`, `Merge` or `Realign`. Candidates are ordered by (distance_mm, LinkId), so ties never depend on hash order.
-4. **Retire** when coverage is < 30% and no candidate is found.
-5. **Human queue** for the rest → `Attested` lineage. Attestation sessions run in an Open-only viewer (LIC-5).
+1. **Candidate components (DESIGN).** Index new-release geometry. Collect old-to-new and new-to-old candidates with oriented interval overlaps, endpoints and incident connectivity. FRAARCID and node-pair agreement is evidence on an edge of this correspondence graph. Resolve each connected component once, before transferring claims.
+2. **One-to-one.** Preserve identity when the uniquely compatible footprint persists. A changed geometry payload on the same evidenced entity mints a `GeometryVersionId` and records `Realign`; a NET change records `Reclassify` independently. Auto-`Rekey` a vanished key only when both sides have ≥ 90% coverage within the existing 20 m tolerance, join at compatible endpoints, and have no competing compatible interval assignment.
+3. **Partition.** Accept `Split` or `Merge` only where oriented assignments uniquely partition the claimed support with no conflicting interval consumption. Report uncovered intervals and resurvey residuals explicitly. Order candidate diagnostics by (distance_mm, LinkId). Competing compatible assignments stay unresolved for review.
+4. **Retire** when coverage is < 30% and no candidate is found. Retirement of a footprint is a lineage disposition. Dated traversal still reads A3's physical and legal evidence.
+5. **Human queue** for the remaining components → `Attested` lineage where warranted. Keep old span support and alternatives until resolved. Attestation sessions use the Open-only viewer (LIC-5).
@@ -1140,1 +1140,1 @@
-| F-LIN-3 | Labelled parallel-track and shared-terminal sample with deliberately plausible wrong candidates 5–15 m away (the existing 100–500 m displacement fixture cannot test this) | Measured, not assumed | Track precision ≥ 95% and role precision ≥ 95% (TARGET) per territory |
+| F-LIN-3 | Labelled parallel-track and shared-terminal sample with plausible wrong candidates 5–15 m away. Permanent controls also include two adjacent 1 km old arcs and one 2 km successor and a persistent source key with a changed alignment. Permute old and new input order. | Report measured precision. The first control forms one `Merge`; the second requires an evidenced `Realign` with new geometry version or an unresolved disposition. | Track and role precision each ≥ 95% (TARGET) per territory. Two one-sided rekeys, reused offsets on changed geometry and order-dependent acceptance fail. |
@@ -1230,1 +1230,1 @@
-| PO-NET-3 No orphans | After each release, every claim on a prior link resolves to a current span or an explicit `Retire` | **M0 (BD-0041; input to GATE-NET-REPLAY).** S2 ledger check on the 2021→2026 replay, then on each release |
+| PO-NET-3 No orphans | After each admitted lineage replay, every claim on a prior link resolves to a checked current span or an explicit `Retire`. Pending components keep their old support and block the affected lineage promotion until resolved. | **M0 (BD-0041; input to GATE-NET-REPLAY).** Run the S2 ledger check and the F-LIN-3 component controls, then repeat on each release. |
```

The existing M0 replay work can run the two hand-built components. The separately sampled F-LIN-3 territorial precision work remains in place. The 90% and 20 m values are the plan’s existing matching targets. Reciprocity is an added acceptance condition.

## 6. Compile separate track-class exception predicates for all three countries

**Analysis and rationale.** HC-1 should distinguish a published class ceiling, an actual reported class, and evidence of a permission to continue. The Canadian federal rules limit their scope to federally regulated standard-gauge track. They require an approved plan for speeds above Class 5, and their Class 1 continuation under a track supervisor expressly excludes defective rails. The similarly timed US §213.9(b) and Mexican §3.1.2 provisions have different premises. Matching the country, date and speed alone can produce a false permission or make a permitted scenario falsely infeasible. [Transport Canada Rules Respecting Track Safety, Part I §§3–6](https://tc.canada.ca/en/rail-transportation/rules/2022-2023/rules-respecting-track-safety/part-i-general) · [49 CFR §213.9, 2025 annual edition](https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol4/pdf/CFR-2025-title49-vol4-sec213-9.pdf)

The Mexican final text resolves the plan’s unverified Class 6 values. Table 13 lists 125 km/h for freight and 177 km/h for passenger trains. Since the chapter introduction discusses higher classes for speeds above 125 km/h freight, a textual shortcut from that introduction would disagree with the explicit Class 6 cell. The conservative product behavior is to keep above-table speeds unresolved pending an applicable instrument or a recorded Rule Book interpretation. Table 13 also means that Mexico’s Class 5 and Class 6 share the freight ceiling, so an observed 125 km/h freight permission cannot distinguish the classes. [NOM-003-ARTF-2023 §§3.1, 5.1 and Table 13](https://dof.gob.mx/normasOficiales/9435/sict/sict.html)

```diff
diff --git a/planning/drafts/D3_waybill_roadbed_fieldbook.md b/planning/drafts/D3_waybill_roadbed_fieldbook.md
--- a/planning/drafts/D3_waybill_roadbed_fieldbook.md
+++ b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ -1372,1 +1372,9 @@
-| HC-1 (was B4 HC-1; amended r2) | q_s ≥ q_min(v_freight) and q_s ≥ q_min(v_passenger) under the dated jurisdiction's class and train-category table, **in its native units**, compared exactly before any quantization. Covered US ordinary-operation values under §213.9(a): Class 1 10/15, Class 2 25/30, Class 3 40/60, Class 4 60/80, Class 5 80/90 mph (B4 EV-013). §213.4 excepted track (10 mph freight, no occupied passenger train) and §213.9(b) temporary continuation below Class 1 (Class 1 speeds for up to 30 days, under a designated person's determination and any conditions that person sets) are distinct predicates. **FACT (NOM-003-ARTF-2023 §3.1 Tabla 1, DOF text read 2026-11-27, r2).** Mexico's maximum operating speeds by class are freight 15/40/65/95/125 km/h and passenger 25/45/95/125/145 km/h for Classes 1–5; *vía de excepción* is limited to 15 km/h (10 mph) (§3.1.1); higher classes for passenger trains above 145 km/h are in chapter 5 (Class 6 and above; chapter body not loaded, so its values are unverified); §3.1.2 lets a segment below Class 1 run at Class 1 speeds for no more than 30 days while meeting the §4 Tabla 9 inspection frequency, or else the concessionaire corrects it, stops operations or operates under the authority of railway service personnel. The rounded km/h values do not convert to integer mph (65 km/h ≈ 40.4 mph). Out-of-table speeds go to the applicable rule pack or an explicit unsupported state | A continuation branch requires the applicable authority, dated window and conditions on the same span and operation (`TemporaryClassContinuation`). A missing pack or applicable predicate yields unsupported scope. Speed observation errors and field error on the speed observation stay likelihood terms | The ordinary-rule class floor is conditional Rule evidence: a Verified · Rule *lower* bound on class, carrying the support and evidence of the authorized-speed premise. The upper side stays Estimated. Class designation, evidence of track condition and any temporary permission stay distinct; a permission never becomes evidence of measured condition or authorizes a real-world action |
+| HC-1 (was B4 HC-1; amended r2) | On ordinary operation, evaluate each applicable freight and passenger permitted speed against the same dated track's class table in native units, before runtime quantization. The cases below define the governing rule and its support. | Rule Book returns an applicable scoped predicate receipt for designated excepted track or temporary continuation, with the relevant authority or conditions, span, operation and period. A missing pack or predicate yields unsupported scope. Source and train-category errors stay in the likelihood. | The ordinary-rule class floor is conditional Rule evidence with the support and evidence of its premise. Keep the upper side Estimated and keep class designation, condition evidence and permission distinct. |
+
+**HC-1 jurisdiction cases (FACT for the named clauses, DESIGN for the evaluation).**
+
+| Rule pack | Ordinary speeds and exception predicates |
+|---|---|
+| US | 49 CFR §213.9(a), Classes 1–5 freight/passenger: 10/15, 25/30, 40/60, 60/80, 80/90 mph. Route the specific exceptions listed in §213.9(a) to their own clauses. §213.4 excepted designation and §213.9(b) below-Class-1 continuation are separate cases. The latter requires the §213.7(a) designated person's determination and applicable conditions for at most 30 days at Class 1 speeds. |
+| Canada | Transport Canada TSR Part I §§3–4 and Part II §A apply the table in §13.5 on federally regulated standard-gauge track. Speeds above Class 5 require the applicable Minister-approved plan under §4.3. Part I §5 is a separate excepted-track designation with its own predicates. Part I §6.3 covers noncompliant Class 1 track under track-supervisor authority for at most 30 days, excluding defective rails, which go to Part II Subpart D §III. Other Canadian track needs its own admitted rule and applicability evidence. |
+| Mexico | NOM-003-ARTF-2023 §3.1 Table 1, Classes 1–5 freight/passenger: 15/25, 40/45, 65/95, 95/125, 125/145 km/h. §5.1 Table 13 lists Class 6 at 125/177 km/h. Apply the original unit and exact value. Return unsupported for an above-table case unless a separately applicable rule or authoritative interpretation is admitted. Keep *vía de excepción* (§3.1.1, 15 km/h cap) separate from §3.1.2, whose below-Class-1 continuation has a 30-day ceiling and the Table 9 condition. Route correction, suspension and the distinct service-personnel authority branch through Rule Book. |
@@ -1698,1 +1706,1 @@
-| PO-INF-2 fixture extension (r2) | Compare exact rational speeds in the applicable rule before quantizing to §15's runtime unit; preserve the original reported value and unit | Check 65 km/h and a value immediately above it on the pinned Mexican freight table (NOM-003 Tabla 1: Class 3 freight limit 65 km/h). For US below-Class-1 continuation (§213.9(b)), exercise valid, expired and missing determinations. Check the Mexican continuation (§3.1.2) against its own pinned conditions. Compare modeled permissions and track class separately |
+| PO-INF-2 fixture extension (r2) | Compare exact rational speeds in the applicable rule before quantizing to §15's runtime unit. Preserve the original value and unit. Prove that the jurisdiction, exception, condition and permission predicates stay separate. | Check 65 km/h and the next representable exact value above it in the Mexican fixture, Class 6 at 125/177 km/h, and freight above 125 km/h with no admitted basis. Check Mexican continuation with and without Table 9 evidence. In Canada, check an applicable Class 1 supervisor receipt, then change only the defect to a defective rail or the scope to unproved federal jurisdiction. Neither may pass via §6.3. Check US below-Class-1 continuation with a valid, expired and missing determination. Compare modeled permissions and track class separately. |
```

WP-17 should supply the dated clause cards to BD-0162. The Canadian and Mexican cases are rule-pack fixtures at that point. They do not qualify Canadian or Mexican Fieldbook outputs at M1. The §18 owner should replace the interpretation at line 7086 with a pointer to the Table 13 predicate §26 pins.

## 7. Define what consumes a sealed holdout use

**Analysis and rationale.** The registry places a generic five-use counter on a type that contains sealed validation, prospective monitoring and negative controls. An implementation could count parser reads, retries, each of a month’s prospective outcomes, or a whole scored request as one use. Those interpretations disagree in normal operation. A second problem is that a cap keyed to `HoldoutId` can reset when a manifest is regenerated around the same outcomes. A hash binds a manifest body. It does not establish a fresh population.

Define a sealed use at the authorized evaluation request. Charge it before the first protected read and use the campaign’s existing spending index. Keep the physical outcome groups and their revisions and mirrors attached to the same exposure history. Distinguish live monitoring resolution from an authorized confirmatory look. This makes the five-use limit effective without preventing the 26-week prospective cohort from collecting its outcomes.

```diff
diff --git a/planning/drafts/D3_waybill_roadbed_fieldbook.md b/planning/drafts/D3_waybill_roadbed_fieldbook.md
--- a/planning/drafts/D3_waybill_roadbed_fieldbook.md
+++ b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ -325,2 +325,2 @@
-    max_uses: u8,                         // 5 (TARGET, B4 §9.6), then retired and replaced from rotation
-    alpha: AlphaSchedule,                 // alpha_i = alpha / [i (i + 1)]
+    max_uses: Option<u8>,                 // SealedValidate only: 5 (TARGET, B4 §9.6), then retire that sealed support
+    alpha: AlphaSchedule,                 // binds the owning campaign's schedule, alpha_i = alpha / [i (i + 1)]
@@ -348,1 +348,2 @@
 - `RolePlan.assignments` may not give one (source, slice, regime) two roles. Before any fitting or validation read, freeze the role assignments over resolved observation keys, revisions, declared upstream lineage and group/buffer closure. Mirrors, copies, corrections and material report derivatives stay in the same partition for the tested estimand, because duplicate upstream records can cross source IDs and keyed slice disjointness alone is insufficient. The evaluator logs access per role. A RolePlan is immutable once a Validate-role slice has been read under it. A changed plan is a new method version, under the same claim campaign and spending index where the tested claim persists.
+- **Sealed use (DESIGN).** Before any protected read for a new scoring request, the campaign writer commits its request index, spend and reservation against the enrolled groups' exposure history. The use is charged even if that committed request later fails or is inconclusive. Internal reads, bundled controls and exact resumes of that immutable request do not create extra looks. A new request must independently satisfy the campaign's freshness and conditional-test rules. A new parser, revision, mirror or HoldoutId never refreshes the same group's exposure history. A rotation supplies eligible untouched groups under the same campaign index. Prospective outcome resolution follows §10's target and revision rule; only a registered confirmatory look spends its assigned budget. An independently scored sealed negative control uses its enclosing validation reservation.
@@ -595,1 +596,1 @@
-| PO-SRC-7 Holdout commit | Holdout manifests v1 are hashed and committed at M0; a changed manifest gets a new ID; use counts persist and are enforced against `max_uses` | Commit audit; counter test |
+| PO-SRC-7 Holdout commit | Holdout manifests v1 are hashed and committed at M0. A changed manifest gets a new ID and retains the exposure history of shared outcome groups. Sealed-use accounting follows the committed request index and `max_uses`. | BD-0029 contract fixture: race two requests for a last available use, resume after a committed inconclusive request, and repeat via a mirror and a revised manifest. One racing request reserves the last use, and the aliases cannot reopen it. Resolve successive registered Monitor periods without spending at ingest. The §10 look consumes its registered spend once. |
```

This is a contract fixture for BD-0029. The live §10 and §28 ledgers still own their actual clocks, requests and statistical verdicts. A budget reservation by itself confers no evidence eligibility.

## 8. Verify the Form 71 filing rules and bind combined counts to their component revisions

**Analysis and rationale.** The official FRA Guide is readable from its current FRA-hosted copy. Appendix C confirms the shared crossing number, the combined record and the separate reports. Item II.1.E confirms the weekly and seasonal support. Items II.5 and II.6 distinguish crossing-warning activation from equipment that governs train operation. The regulation also has a private-company, port and dock branch missing from the existing summary. These are new sources or checks relative to the round-3 integration disposition. They establish the instructions, while each export vintage still needs admission evidence for its actual rows. [FRA Crossing Inventory Guide, Part II and Appendix C](https://railroads.dot.gov/sites/fra.dot.gov/files/2025-01/Crossing_Inventory_Guide_01916.pdf) · [49 CFR §§234.401 and 234.405, 2025 annual edition](https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol4/xhtml/CFR-2025-title49-vol4-part234.html)

The new implementation issue is that §13.9 permits an exact sum without binding the revisions that produced it. Suppose two reports list 7 and 11 trains, and the publisher combines them as 18. Later one component is corrected to 9, and the combined record has yet to change. Reading the latest available row of each kind yields 9, 11 and 18. Treating those rows as an exact identity can mark the compatible set empty or infer a spurious change in real operations. Keep one upstream group across revisions, but allow deterministic summation only for a witnessed component set at matching field support.

```diff
diff --git a/planning/drafts/D3_waybill_roadbed_fieldbook.md b/planning/drafts/D3_waybill_roadbed_fieldbook.md
--- a/planning/drafts/D3_waybill_roadbed_fieldbook.md
+++ b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ -391,1 +391,3 @@
-   - **Form 71 report scope below the crossing ID.** **FACT (49 CFR §234.401 and §234.405(b), 2025 annual edition, read 2026-11-28).** The primary operating railroad is the one that owns or maintains the track through the crossing, or, where several do or none does, the one operating the most trains through it. Where operating railroads run trains on separate tracks through a crossing, each operating railroad other than the primary submits its own crossing data. **HYPOTHESIS (FRA Crossing Inventory Guide Part I items 1 and 7–8, Part II item 1.E and Appendix C, as cited by review r3; the PDF returned HTTP 403 to our fetch on 2026-11-28).** Separate-track filings can share one crossing number; FRA can publish a combined record that pools their train counts while other fields carry the primary reporter's data; one shared-track reporter can cover several operators; and Item II.1.E is a weekly count that may cover only a normal operating season. **DESIGN (holds whichever way the hypothesis resolves).** `CrossingId` identifies the facility. Each observation key also binds its report kind (`Combined`, `Reporter`, `Unknown`; `SchemaContract.row_kinds`), the submitting railroad where one applies, and the source record and revision. Register each export vintage's row kinds and field support before analysis. A combined record and its component reports share one upstream evidence group, so they are never counted as independent observations and deduplication on crossing number never drops an independent filing. An `Unknown` scope supports facility discovery and the raw filing audit; track or carrier inference needs admitted field-level support. Weekly counts (Item II.1.E), including any seasonal support, stay distinct from daily counts and from explicit zeros, and an empty daily field is never read as zero traffic. Historical P13 response-rate tabulations keep their original row denominator. Fixture: PO-GEN-3 (two separate-track reports of 7 and 11 and a combined 18) and the BD-0032 parser fixture.
+   - **Form 71 report scope below the crossing ID.** **FACT (49 CFR §§234.401 and 234.405, 2025 annual edition; FRA Crossing Inventory Guide, Part II and Appendix C, verified r4).** Apply the ownership or maintenance and traffic-priority criteria for the primary operating railroad at ordinary crossings, and §234.401's separate rule for qualifying railroads that own track leading to a private company, port or dock area. Separate-track operators file under the same crossing number. FRA's Guide describes a combined record pooling the train counts, with other national-record fields reflecting the primary reporter. A primary report can cover multiple operators sharing track. Item II.1.E reports movements per week and can refer to the normal operating season. Item II.5 concerns crossing-warning train detection, while II.6 concerns equipment governing train operations. Each export vintage still needs a verified field map.
+   - **DESIGN.** `CrossingId` identifies the facility. An observation key also binds report kind (`Combined`, `Reporter`, `Unknown`), submitting railroad where applicable, source record and revision. Record field support and component lineage under `SchemaContract`. An exact combined-count relation requires an admitted witness of the contributing report revisions, compatible windows and like count fields. If that witness is missing, keep the records in one dependence group and either select the appropriate scoped observation or use a joint error model for uncertain composition. `Unknown` scope supports facility discovery and raw audit. A reported weekly count, an explicit zero and a blank daily field are different observations. Preserve P13's original row denominator.
+   - **Fixtures (BD-0032 and PO-GEN-3).** Parse separate reports of 7 and 11, and a combined 18. Then change the 7 to 9 without refreshing the combined row. The old cut retains the proven sum, the later cut refuses to equate 18 to the latest components, and neither cut assigns the combined count to the primary reporter's track or carrier. Keep the shared-track and seasonal-weekly cases.
@@ -1575,1 +1577,1 @@
-   - Form 71 points with count and speed vintage from history, joined by report kind, reporter and field support (§11.4 step 4). Use a combined count at its enrolled track or report support, use independently supported component counts, or fit a joint likelihood in which the combined value is a deterministic sum of its components; never count both as independent. A carrier code on a combined record supplies no operator allocation. Historical P13 tabulations keep their original row denominator (r3);
+   - Form 71 points with count and speed vintage from history, joined by report kind, reporter and field support (§11.4 step 4). Use the combined count at its admitted support, evaluate supported components jointly, or include the deterministic combined-count factor only for its witnessed component revisions and matching windows. With unknown composition, retain the common evidence group and use the registered joint error model or the supported observation. A carrier code alone supplies no operator allocation. Historical P13 tabulations keep their original row denominator;
```

The §13.4 row should cite the verified Item II.5–6 semantics in §11.4 in place of its 403-based hypothesis. In §14.4 and PO-GEN-3, extend the already adopted 7+11 fixture with the staggered component correction. This does not require another renderer or a second import path.

## 9. Bind Test Track to the Roadbed projection it actually inherited

**Analysis and rationale.** `TopologySpec::NarnInference` currently names raw snapshots, segmentation and a footprint. The same raw inputs can yield different carrier projections after a parser fix, a new junction attestation, or a change in the dated traversal predicate. A sealed roster can therefore identify the source bytes without identifying the graph used to generate truth. The Roadbed receipt already binds the exact admissions, evidence cut, derivations and graph Merkle root. Reuse it.

This also clarifies the Part III handoff. Fieldbook’s admitted real-mode output can feed Train Sheet directly. Test Track can use a Fieldbook grammar as a matched-mechanism control. Those are distinct flows with different purposes. On the inference side, bind both the inherited graph and the intentionally modified delivered view. On the qualification side, verify the actual generated topology lineage rather than trusting the `Generated` enum tag. A hidden-junction test then has a reproducible truth base, and a relabeled real graph cannot qualify merely because it arrived through a different wrapper.

```diff
diff --git a/planning/drafts/D3_waybill_roadbed_fieldbook.md b/planning/drafts/D3_waybill_roadbed_fieldbook.md
--- a/planning/drafts/D3_waybill_roadbed_fieldbook.md
+++ b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ -61,1 +61,1 @@
-3. **DESIGN.** §11–§13 describe the *real* network as far as free public data can support it. §14 builds *sealed synthetic* railroads. The gym runs on §14 from M1 (spine §7.18). Claims about real carriers wait for measured error on their own functional (§21).
+3. **DESIGN.** The real-evidence path is Waybill → Roadbed → Fieldbook and Yard Check → scope-admitted Train Sheet and decision studies. Test Track consumes a pinned Roadbed projection for real-adjacency inference cases, and it may consume a Fieldbook grammar as a matched-mechanism control. Its synthetic reports enter through Waybill's synthetic-origin admission path, and its answer key stays with the scorer. The gym runs on §14 from M1 (spine §7.18). Blinded policy qualification requires separately generated topology under CF-04. Claims about real carriers wait for measured error on their own functional (§21).
diff --git a/planning/drafts/D4_testtrack_yardcheck.md b/planning/drafts/D4_testtrack_yardcheck.md
--- a/planning/drafts/D4_testtrack_yardcheck.md
+++ b/planning/drafts/D4_testtrack_yardcheck.md
@@ -104,6 +104,6 @@
 pub enum TopologySpec {
     NarnInference {
-        snapshots: Vec<SnapshotId>, // §11
+        projection: ProjectionReceipt, // §12; immutable receipt. The frozen graph must verify against its merkle_root.
         segmentation: SegmentationId, // §12
         footprint: FootprintId,
     },
@@ -239,4 +239,6 @@
-1. **DESIGN** · For inference, freeze a NARN evidence cut and Roadbed segmentation. Sample dated footprints by regime,
-   including shared routes, single-carrier crossing-rich main lines, short lines and sparse observations.
-   Preserve the real connectivity and the choice of what the simulated observer sees. Model a missed junction as a
-   divergence between true and delivered topology. Store both versions and the alignment in the evaluator's answer key.
+1. **DESIGN** · For inference, freeze the Roadbed receipt and the graph bytes verified by it, the segmentation and footprint
+   derivation, and the authorized knowledge and valid-time cuts. Resolve every consumed admission through that receipt.
+   Sample dated footprints by regime, including shared routes, single-carrier crossing-rich main lines, short lines and sparse
+   observations. Commit the inherited footprint root, the delivered topology root and their alignment separately in the
+   evaluator's world manifest. A missed junction changes the delivered root and alignment while preserving the inherited
+   footprint. Later reinterpretations or attestations require a new world input commitment. The candidate gets its permitted view.
@@ -635,1 +637,1 @@
-| PO-GEN-2 | **DESIGN** · Blinded policy worlds have generated topology and fresh lineage. | Submit a renamed real graph, a retired family and a training-derived cluster. Admission rejects each. |
+| PO-GEN-2 | **DESIGN** · Blinded policy worlds have generated topology and fresh lineage. Admission verifies the graph against the committed topology lineage. An inference world binds its inherited and delivered topology separately. | Submit a renamed real graph, a retired family and a training-derived cluster. Admission rejects each. On the same Waybill snapshots, change only a Roadbed junction attestation so the graph root differs. Substituting the new graph under the old receipt fails. A correctly sealed missed-junction case preserves the inherited root, alters the delivered root and gives the scorer the pinned alignment. |
```

BD-0066 and BD-0067 own the lineage binding and mutation. BD-0084 files the existing seal from those proofs. The candidate still receives the ordinary observations and authorized references, so the extra replay information costs no additional disclosure.