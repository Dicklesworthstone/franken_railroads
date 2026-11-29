# Review round 2, slice B: Part III intro and §11 Waybill, §12 Roadbed, §13 Fieldbook, §14 Test Track

| # | Title | Kind | Impact | `PLAN_round1.md` lines affected |
|---:|---|---|---|---|
| 1 | Carry Gauge’s evidence cut through Roadbed queries and caches | architecture | high | 2600–2612, 2630–2635, 2811–2814 |
| 2 | Keep the complete carrier while projecting dated, traversable track | architecture | high | 2381, 2639–2657, 2692–2693, 2900 |
| 3 | Admit coherent multi-source releases with one durable commit | architecture | high | 1925–1927, 2039–2045, 2107, 2150–2151, 2337 |
| 4 | Search for usable freight services with explicit operating legs | feature | high | 2751, 2814, 2904 |
| 5 | Model Form 71 signal responses separately from rule applicability | domain | high | 2972, 3016, 3059, 3165, 3242–3247, 3284, 3301 |
| 6 | Preserve native speed thresholds and conditional track-class permissions | domain | high | 3031, 3050–3056, 3101–3104, 3268 |
| 7 | Test whether the disclosure mirror preserves joint information | test | high | 3585–3595, 3805 |
| 8 | Make Fieldbook’s promotion score executable for every estimand | test | high | 3078, 3207–3217, 3288 |
| 9 | Use different distances for Canadian interswitching eligibility and rates | domain | high | 2747, 2751, 2904 |
| 10 | Turn the verified R-1 reporting classes into known-answer fixtures | domain | medium | 2753–2758, 2903 |
| 11 | Make link minting and closed-component normalization unambiguous | correctness | high | 2646–2654, 2899 |
| 12 | Make the physics gate count two independently reviewed mechanisms | consistency | high | 3604, 3610–3620, 3793, 3801 |
| 13 | Bind synthetic origin outside the payload and enforce it at admission | correctness | high | 2035–2038, 3574–3583, 3791 |

I read lines 1830–3818 in full and used the round-one dispositions to distinguish adopted changes from remaining defects. The line references above are to the assembled plan. The diffs use the owning draft paths and quote the round-one text. They propose plan changes and fixture requirements. I checked the cited source passages and the illustrative arithmetic. No implementation or acceptance tests were run.

## 1. Carry Gauge’s evidence cut through Roadbed queries and caches

Round one fixed evidence availability at the Waybill boundary. Roadbed still defines its own `AsOf` with a timestamp and civil date. That type cannot express the distinction §6.3 makes between a twin-record replay, a reconstructed public hindcast and an actor replay. At the same timestamp, two desks may have different deliveries. Even if Waybill opens the right tables initially, a warm Roadbed cache or a client resolving previously returned IDs can defeat the cut if it keys or authorizes reads by timestamp and lane alone.

Use Gauge’s `AsOf` for knowledge and a separate valid-time predicate for the subject of the query. Carry the resolved input binding, with exact admission and interpretation identity, into projection and rights receipts. The storage layer may deduplicate identical content after authorization. Every retrieval still resolves its own permission. §37.3’s phrase “actual read set” also needs to point to LIC-3’s *could-read* rule so an authorized query slice never becomes a basis for reducing taint. Align §31’s refusal mapping with the authority/wall family under ID-42.

```diff
--- a/planning/drafts/D3_waybill_roadbed_fieldbook.md
+++ b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ -791,6 +791,9 @@
-pub enum AsOf { Known(Timestamp), Valid { t: Date, known: Timestamp }, Release(ReleaseId) }
-pub struct ProjectionRequest { level: Level, mode: ViewMode, as_of: AsOf, region: Region, attrs: AttrSet,
-                               lane_ceiling: LicenceLane, det: DetClass }
+// AsOf is imported from Gauge (§6.3). It binds knowledge and delivery, independently of valid time.
+pub enum NetSelection { AsKnown, ValidAt { t: CivilInstant }, SourceRelease(ReleaseId) }
+pub struct ProjectionRequest { level: Level, mode: ViewMode, as_of: AsOf, selection: NetSelection,
+                               region: Region, attrs: AttrSet, lane_ceiling: LicenceLane, det: DetClass }
 pub struct ProjectionReceipt {
     request: Sha256, twin_version: TwinVersion, snapshots: Vec<SnapshotId>, recipes: Vec<RecipeRef>,
+    evidence_cut: EvidenceCutId, admitted_inputs: InputManifestRef,  // exact AdmissionId and InterpretationId pairs
     attestations: Vec<AttestationRef>, merkle_root: Sha256, taint: Taint, color_floor: Color,
@@ -820,2 +823,5 @@
-- A `ProjectionRequest` whose computed taint exceeds `lane_ceiling` is refused (RC-1xx `LaneCeiling`). It is never silently widened.
+- A `ProjectionRequest` whose computed taint exceeds `lane_ceiling` is refused through §31's authority/wall family (ID-42). It is never silently widened.
+- Claims, projections, lineage and rights queries resolve the same §6.3/§11 evidence cut before reading inputs or a cached result. `SourceRelease` selects content and still requires authorization for that release and its scope. The authenticated principal must be authorized for the requested cut and every returned reference.
+- Cache lookup uses the authorized, resolved input binding, including delivery and admission identity. Recheck current access on every retrieval, including warm hits, pinned replays and continuation pages. Apply LIC-3 to the producer's full capability read-set.
+- Extend PO-SRC-10 through Roadbed and Cab: two desks in the same lane and at the same timestamp have different delivery cursors for a rights correction. Warm the cache with the later view first, then request the earlier view, its receipt and pagination. Repeat after a scoped grant is withdrawn. The earlier replay retains its content when retrieved by an authorized principal.
 - `Realized<T>` values (§13) have no `From` into `NetClaim`. They are filtered out of `ViewMode::Record` (PO-NET-5).
```

## 2. Keep the complete carrier while projecting dated, traversable track

C-B1-02 correctly requires every in-scope source interval to be represented. A1 loads all NET classes, including observations of out-of-service, removed and trail segments. The plan then calls the meso carrier a routing input without specifying when physical incidence becomes traversability. The B1 replay makes this consequential. More than a thousand formerly M/I arcs keep their IDs after moving to other NET classes. If traversal inherits the carrier’s adjacency, all coverage and lineage tests can pass while the simulator still uses a removed shortcut. Conversely, dropping such spans from the carrier would erase evidence needed for historical replay and reactivation studies.

Build the traversal view from versioned physical state and evidenced connections between incident track ends. Keep physical uncertainty available to labelled scenario branches. Apply commercial and operating rights over that view in §12.7. This gives §15 and §16 a small, reusable routing contract and avoids asking every consumer to distinguish landmarks, historical geometry and usable track on its own.

```diff
--- a/planning/drafts/D3_waybill_roadbed_fieldbook.md
+++ b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ -570,1 +570,1 @@
-- **DESIGN. Every source byte lands on some link.** Carrier coverage is gated on the projected carrier, independently of raw-row parity, and anchorless closed components get canonical closed links (C-B1-02).
+- **DESIGN. Every in-scope source-arc interval is represented in the carrier.** Carrier coverage is gated independently of raw-row parity and dated traversability. Anchorless closed components get canonical closed links (C-B1-02).
@@ -829,1 +829,2 @@
 1. Load all NET classes of one NARN release from its snapshot and build the node–arc graph on FRA node IDs.
+   This is the coverage graph. A routing projection is derived after resolving dated physical state and connections between incident track ends. Preserve the coverage graph, source statuses and evidence even when an interval is unavailable to routing.
@@ -882,1 +883,4 @@
 - **Lifecycle** (B1 §9.5). Proposed, Authorized, UnderConstruction, InService, OutOfService (X), AbandonmentAuthorized, Abandoned (A), Railbanked, Removed (R) and Trail (T) are evidenced states on two separate axes: physical use and legal lifecycle. Restoration and unresolved branches are permitted, and authorization, exercise, discontinuance and abandonment keep their own claims, because future rights and investment studies need those distinctions. NARN supplies undated status observations; a docket supplies dates only for the acts it actually establishes. The two are combined, never overwritten.
+- **Dated traversal (DESIGN).** On the requested cut, partition span and connection support into traversable, unavailable and unresolved. A shared node preserves incidence only. A diamond may carry straight-through continuations on each track without a connecting turn. A civil date inside an uncertain lifecycle transition yields unresolved traversal where the alternatives disagree. An undated source assertion can support its observed snapshot view while leaving historical validity open.
+- Preserve present but unavailable track and historical alignments for inspection. Admit unresolved edges or turns only under named, labelled scenario assumptions. Macro contraction, rerouting, and capacity-resource compilation consume the same dated traversal view and preserve its receipt. Rights evaluation in §12.7 follows the physical checks.
+- Extend PO-NET-13: a removed shortcut and an unsupported turn across a diamond remain represented in coverage but fail routing at the affected cut. A prior in-service cut retains the shortcut where evidenced. A railbanked alignment can enter an explicit restoration scenario without becoming traversable in the record view.
```

## 3. Admit coherent multi-source releases with one durable commit

Round one’s atomic admission fixes torn ingestion for an individual source. Roadbed uses NARN lines and nodes together. Two individually complete reads can still be from different releases, with every foreign key resolving and a node’s meaning changed. The current schema also conflates “ever admitted” with “current,” which would force an implementation to special-case historical releases to meet §6.3.

Use the existing Ballast authority-cell contract for a small, immutable release-set manifest. Its members have explicit required roles, and it records whether the publisher actually establishes coherence. Verify what can be verified locally, including foreign keys, without upgrading structural agreement into a shared publisher vintage. Advance the production head with a predecessor check and retain both historical admissions and failed candidates under their existing policies. This extends R001 and C076 without expanding Week 0 acquisition work.

```diff
--- a/planning/drafts/D3_waybill_roadbed_fieldbook.md
+++ b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ -116,1 +116,1 @@
-store/admissions.jsonl                   append-only, hash-chained interpretation and admission log; holds each source's current admitted receipt
+store/admissions.jsonl                   append-only, hash-chained custody-linked audit of interpretations, admissions and release-set head changes
@@ -234,1 +234,5 @@
-// The source's current admitted receipt advances atomically only after every check passes (§11.4 step 5).
+// An admission is immutable. The default release-set head is a separate committed pointer (§11.4 step 5).
+pub struct ReleaseSetManifest {
+    contract: ReleaseSetContractRef, members: BTreeMap<MemberRole, AdmissionId>,
+    coherence: CoherenceReceiptRef, expected_predecessor: Option<ReleaseSetId>,
+}
@@ -296,1 +300,1 @@
-- A `Snapshot` is never edited. A changed upstream file is a new snapshot. A re-canonicalization after a schema minor bump writes a new `Interpretation` with a new `TableDigest` and leaves the raw bytes and their sha256 unchanged. No consumer reads a snapshot that has no current `AdmissionReceipt`.
+- A `Snapshot` is never edited. A changed upstream file is a new snapshot. A re-canonicalization after a schema minor bump writes a new `Interpretation` and computes its `TableDigest` from its canonical output. The raw bytes and their sha256 stay unchanged. A read must resolve an admission for the requested use and cut. The default head is for unpinned requests. Historical requests may resolve superseded admissions, subject to current read permission.
@@ -340,1 +344,4 @@
 6. **Serve (evidence cut, MF-2).** Before handing out canonical data, the read capability resolves §6.3's evidence cut. The cut pins the record anchor, the exact source and interpretation versions, the RolePlan, and the principal's delivery cursor or dated visibility relation. Actor, firm or desk scope is recorded where it applies. A consumed dependency must be admitted at the anchor and visible to that principal by the requested cut. The claim's first-known stamp comes from its own durable admission in Gauge (§6.3), not from `retrieved_at`. Licence taint still joins the broader capability read-set under LIC-3, so a source the producer *could* read taints the output even when it did not delay the claim.
+   - **Release sets (DESIGN; part of PO-SRC-11 and GATE-SRC-FREEZE).** Step 5 promotes a release-set manifest for a consumer that requires coordinated members. Start with the NARN lines and nodes roles for Roadbed S1. Check the registered keys, referential integrity, required members and publisher evidence for a joint cut. A set passing structural checks alone may serve an explicitly mixed or unverified discovery view. The last coherent default remains visible for coherent-release use, with its staleness.
+   - Use the §33.4 durable writer to commit the set disposition and advance its head together after the blobs and receipts are durable. Compare the expected predecessor at commit. A losing writer rechecks against the new head before any new promotion. An authorized exact retry returns the committed result. Resolve an unpinned release-set head once per request and pin the selected members throughout consumption.
+   - Extend PO-SRC-11 with two individually valid, equal-cardinality NARN members from different cuts, including a fixture whose keys all resolve. Race two prepared successors and interrupt publication after member admission. Verify that every reader sees one whole authorized release set, and that a superseded set remains reproducible under its historical cut.
```

## 4. Search for usable freight services with explicit operating legs

Round one separated physical adjacency, rights and handoffs. The present algorithm still finds a physical path first and asks §26 whether that one path is usable. That can produce a false negative when the shortest physical path is overhead-only but a longer path permits local service. It can also yield a false positive when carrier permissions on adjacent spans belong to different carriers with no eligible handoff. The problem matters directly for industrial prospecting, car supply and quoting.

Return a chain of evidence-backed operating legs. A commercial carrier can remain responsible to the customer while another carrier physically performs a haulage leg. Keep the operating carrier and the roles that Trip Plan, Extra Board and Tariff need to consume. Use an indexed transition search with an explicit budget. One workable route is enough to offer a candidate service. A negative result needs an adequate search and evidence scope. This improves the agent’s next action without inventing a right or estimating a price.

```diff
--- a/planning/drafts/D3_waybill_roadbed_fieldbook.md
+++ b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ -940,1 +940,5 @@
-**Rights query result (DESIGN; fixture PO-NET-17).** For a carrier, endpoints, traffic and requested action, `RightsView` returns the physical path, the candidate handoffs, an evidenced permission state, and the missing or conflicting predicate with its evidence references. The path finder identifies a candidate; the §26 rights evaluator determines its evidenced scope. The fixture uses one physically identical route that must be feasible for overhead movement, ineligible for local service, and eligible for a specified handoff only under a different instrument. A Mexican variant swaps a *derecho de paso* for a *derecho de arrastre* on the same path and must change the crew and haulage-cost owner. A public topology endpoint supplies no entitlement.
+**Rights query result (DESIGN; fixture PO-NET-17).** For a carrier, endpoints, traffic, requested action and effective time or modeled traversal window, `RightsView` returns physical candidates, applicable handoffs, an evidenced permission state, and the missing or conflicting predicates with their evidence references. A public topology endpoint supplies no entitlement.
+Search the dated traversal projection over operating states. A leg binds ordered span versions and direction, the operating carrier, the commercial carrier where supported, the applicable instrument or rule receipt, and the supported time window. A change of carrier requires an admissible, evidenced handoff for the requested service. Rule Book evaluates legal predicates. Trip Plan and Hump evaluate modeled execution, and Tariff prices the service and settlement.
+Index leg candidates by carrier, span, direction and effective interval. Consider alternatives after a candidate fails a scoped predicate. Return an evidenced option when one is found. Report an unsupported, conflicting or budget-limited search edge as unresolved with a repair reference. A proven absence is scoped to the enrolled graph and searched predicates.
+Keep the existing fixture for overhead, local service and specified handoff. Add a shorter overhead-only route and a longer route eligible for local service. Remove the longer route's handoff evidence and require an unresolved result on that option. Expire a right before one modeled leg and verify the query identifies the affected leg. Under the Mexican *paso* to *arrastre* swap, the crew and haulage-cost ownership change while the physical path and shipper-facing contract can remain the same.
@@ -1003,1 +1007,1 @@
-| §16 Trip Plan, §17 Hump, §22 Tariff | Rights graph: a dated result for a carrier, endpoints, traffic and requested action. It returns the physical path, the candidate handoffs, the evidenced permission state, and the missing or conflicting predicate with its evidence references | `RightsView::as_of(AsOf)` with §26 applicability checks. Fixture (PO-NET-17): the same physical path supports overhead transit, refuses local service and admits only the evidenced handoff |
+| §16 Trip Plan, §17 Hump, §22 Tariff | Dated service options with operating legs, handoff witnesses, evidenced permission and scoped repair references | `RightsView` consumes Gauge's cut and §26's applicability checks. PO-NET-17 tests alternative paths, carrier-specific handoffs, expiry and the Mexican paso/arrastre swap |
```

## 5. Model Form 71 signal responses separately from rule applicability

FRA’s instructions for Item II.6 ask broadly about equipment that governs train operations, including block signal, cab signal or train control systems. Item II.5 concerns equipment used to activate the *crossing warning system*. A PTC checkbox there does not establish approval or operation for the conditions in §236.0. A cab-signal continuation approval under §236.0(d)(2) can also coexist with a truthful “Yes” on Item II.6, and the approval does not independently dispose of §236.0(c)(2). The current mixture treats PTC-only territory and the continuation exception as explanations that deterministically produce “No.” The two primary sources give no basis for that assumption. [FRA Crossing Inventory Guide, Part II items 5–6](https://railroads.dot.gov/sites/fra.dot.gov/files/2019-09/Crossing_Inventory_Guide_01916.pdf), [49 CFR §236.0, 2025 annual edition](https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol4/pdf/CFR-2025-title49-vol4-sec236-0.pdf)

The counts themselves show why the denominator should travel with the statistic. `8,496 / 56,148` is about 15.13% among non-null rows. Adding the 647 nulls to the denominator gives about 14.96%. `85 / 1,017` is about 8.36% among the stated high-speed non-null cases. Preserve all counts as reporting diagnostics. Keep a lawful configuration checker, then model the responses conditional on configuration, vintage and crossing support. A small synthetic pair can show that the same marginal “No” rate is compatible with different component error rates. That is stronger than fitting a four-way decomposition the observations cannot verify.

```diff
--- a/planning/drafts/D3_waybill_roadbed_fieldbook.md
+++ b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ -1161,1 +1161,1 @@
-- **DESIGN. Every source has an error model.** Form 71 contradicts the signal rule on 15% of fast crossings, and its counts are older than its revision dates (B4 EV-007, EV-008). These are modeled, not filtered away.
+- **DESIGN. Every source has an error model.** B4 P13 finds frequent Form 71 speed/signal response mismatches, and B4 EV-007/EV-008 find counts older than administrative revisions. Preserve the rows and distinguish observation error, support mismatch and legal applicability.
@@ -1205,1 +1205,1 @@
-| **Form 71 `tracksignaled`** | On open main-track crossings with timetable speed ≥ 50 mph: "Yes" 47,652, **"No" 8,496 (15.0%)**, null 647. At ≥ 80 mph: "Yes" 932, "No" 85 (8.3%). Class I crossings with no passenger trains, speed ≥ 60 and "No": 4,494. At ≤ 25 mph, "Yes" appears on 10,561, which is legal (B4 P13). B7 notes the 15% is a crossing-field mismatch rate among non-null rows, with permitted-speed semantics and the PTC exception unresolved (C-B4-03) | A four-way mixture for "No" at speed: (a) PTC-only territory, legal under §236.0(c)(2); (b) speed semantics: the field is passenger or stale, not the freight authorized speed (A-INF-3); (c) an authorized exception (§236.0(d)(2) at ≥ 80 mph); (d) field error ε_sig | (a) by public PTC lists, stale vintage; (b) by `typeoftrainservice` and passenger counts (OPEN-INF-2); (c) by instruments; (d) is the residual, *bounded, not point-identified* (GB-INF-2) |
+| **Form 71 `tracksignaled`** | At reported maximum ≥ 50 mph: Yes 47,652, No 8,496, null 647 (15.13% No among 56,148 non-null rows). At ≥ 80 mph: Yes 932, No 85 (8.36% among those non-null rows). Keep the Class I ≥ 60 mph with no passenger trains and No count of 4,494 and the ≤ 25 mph Yes count of 10,561 (B4 P13). FRA Guide Part II.6 covers equipment governing train operations. Item II.5 describes activation of highway crossing warnings | Model Yes, No and missing conditional on the crossing's eligible tracks, dated train category and speed, installed equipment, and reporting convention or error. Include PTC-only, speed/vintage ambiguity, continuation approval and field error as potentially overlapping explanations. The report model assigns their response probabilities. The rule evaluator separately applies HC-2 and HC-3 | Public PTC lists date presence. Service fields inform the speed interpretation (OPEN-INF-2). Operative approvals and compatible equipment support legal exceptions (OPEN-INF-3). Keep unidentified response rates as sensitivity ranges (GB-INF-2) |
@@ -1248,1 +1248,1 @@
-**Why one-sided with channels (DESIGN).** Treating the rules as readings (H-006) predicted about 0% contradictions; 15.0% were observed (T-YC-10, was B4 T-010, done). Dropping the rules throws away the only Verified · Rule evidence that public data offers (B4 §9.7). With channels, the rules stay hard while the data's errors get rates. A member that uses a channel records which one, so the rate of each channel is visible and auditable.
+**Why one-sided with channels (DESIGN).** T-YC-10 (was B4 T-010, done) found a substantial crossing-field mismatch rate. Every member records the rule predicates it satisfies and separately records the observation channels it uses. Test a continuation approval with a truthful Yes response, a crossing warning activation field that supplies no HC-2 qualification evidence, and a valid HC-3 continuation that still fails HC-2 because its independent predicates are unsatisfied.
@@ -1354,1 +1354,1 @@
-2. **Error models.** Fit the §13.4 rates on Calibrate slices: the four-way `tracksignaled` mixture with ε_sig bounded, block-copy probability, vintage batches, p_det (OSM, ShareAlike stack variant only) and Form 54 selection.
+2. **Error models.** Fit the §13.4 response likelihood and identified rates on Calibrate slices. Profile or sweep its unidentified components. Also fit block-copy probability, vintage batches, p_det (OSM, ShareAlike stack variant only) and Form 54 selection.
@@ -1431,6 +1431,6 @@
-**GB-INF-2 · A contradiction rate bounds error; it does not estimate it (new).**
-- **Equation.** r = π_P + π_S + π_E + (1 − π_P − π_S − π_E) ε_sig, where r is the observed "No at ≥ 50 mph" rate and π_P, π_S, π_E are the shares of PTC-only territory, speed-semantics cases and §236.0(d)(2) exceptions.
-- **Substituted.** r = 0.150 (B4 P13). Without current PTC lists, π_P ∈ [0, 0.150], so ε_sig ∈ [0, 0.150]: an interval, not a number.
-- **Intuition.** The rule identifies the *sum* of legal and erroneous "No" answers. Splitting the sum needs PTC lists, train-type semantics or exceptions. The plan deliberately does not reconstruct hazmat routes to get them (§13.10).
-- **Assumptions.** Constant shares within a regime.
-- **What would flip it.** Only partly: a public PTC line list of current vintage (OPEN-INF-5) would make PTC *presence* observed and narrow π_P, but ε_sig would still keep a bounded residual, because presence alone does not establish approved applicability for the subject speed and operating conditions (§236.0(c)(2)), train-category semantics or the field error rate. Point identification would also need applicability evidence and train-type semantics (OPEN-INF-2, OPEN-INF-3).
+**GB-INF-2 · A filing mismatch identifies a marginal response rate.**
+- **Equation.** Within a declared non-null reporting stratum, r = Σ_z P(z) P(No | z). The joint strata z include support, vintage, equipment and regulatory applicability. Preserve the old always-No mixture as a labelled sensitivity when its assumptions are explicitly imposed.
+- **Substituted.** B4 P13 gives r = 8,496 / 56,148. In a stylized example with r = 0.15, a 10% expected-Yes subgroup could have a 100% false-No rate and contribute only 0.10 to r. Thus ε_sig ≤ r needs additional assumptions.
+- **Intuition.** Equipment, filing responses and lawful operation can vary independently. The data and the applicable instrument can support a result without assigning every mismatch a unique cause.
+- **Assumptions.** Bound component rates only under registered restrictions on stratum prevalence or response semantics. Keep missing responses in the reporting denominator ledger.
+- **What would narrow it.** A current public PTC inventory improves presence evidence. Separate applicable approvals, train-type and speed support, and independent Item II.6 reference labels identify different parts of the likelihood. §13.10's source and output exclusions apply.
@@ -1473,1 +1473,1 @@
-| GATE-INF-RULES (new) | M1 | The baseline stack ships ensembles for US Class I main track in regime R-SC; PO-INF-1, -2, -4, -7, -10 green; the T-YC-10 (was B4 T-010) contradiction decomposed into a bounded four-way mixture | No Fieldbook input to Train Sheet record runs; synthetic infrastructure only |
+| GATE-INF-RULES (new) | M1 | The baseline stack ships ensembles for US Class I main track in regime R-SC; PO-INF-1, -2, -4, -7, -10 green. Reproduce the T-YC-10 filing denominators. A known-answer pair with identical marginal responses and different component rates stays unidentified, and independently evidenced subgroups narrow the compatible rates | No Fieldbook input to Train Sheet record runs; synthetic infrastructure only |
@@ -1490,1 +1490,1 @@
-| OPEN-INF-3 (new) | Evidence of applicable §236.0(d)(2) continuation approvals on candidate supports (the clause text itself is now read: §13.5 FACT) | Rule Book lead (§26) | Search FRA PTC docket pages for approvals, with the approved system type and scope; pin the eCFR snapshot | Channel present with prior mass bounded by the "No at ≥ 80 mph" rate (85 of 1,017, P13); a record-use continuation branch needs an admitted approval |
+| OPEN-INF-3 (new) | Evidence of applicable §236.0(d)(2) continuation approvals on candidate supports (clause text in §13.5) | Rule Book lead (§26) | Search FRA PTC docket pages for approvals, with the approved system type and scope; pin the effective rule version | A record-use continuation branch needs an admitted approval and compatible equipment evidence. The P13 high-speed response rate is a diagnostic; scenario prior bounds require their own basis |
```

The §14 Form 71 renderer should exercise the Item II.5/II.6 distinction and the overlapping causes. §40’s GATE-INF-RULES row should point to the revised §13 criterion.

## 6. Preserve native speed thresholds and conditional track-class permissions

`AuthSpeed` stores integer mph. The original Mexican NOM-003-ARTF-2023 table specifies freight class limits of 15, 40, 65, 95 and 125 km/h. Integer-mph storage cannot represent those thresholds exactly. Rounding before the legal comparison can alter the inferred class. The class type also stops at C5 even though the cited Mexican standard includes a Class 6 rule in its own scope. §26 should pin the effective edition for the case, and Fieldbook should preserve its thresholds and classes. [DOF, NOM-003-ARTF-2023 §§3.1 and 5.1](https://dof.gob.mx/normasOficiales/9435/sict/sict.html)

The plan mentions §213.9(b)’s below-Class-1 continuation but HC-1 cannot represent it. A qualifying, time-bounded permission has conditions, including a designated person’s determination. The Mexican standard has a separately specified below-Class-1 rule. These permissions concern modeled operation under applicable conditions. Neither turns a speed observation into evidence of the track’s measured condition or authorizes a real-world action. [49 CFR §213.9(b), 2025 annual edition](https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol4/pdf/CFR-2025-title49-vol4-sec213-9.pdf), [DOF, NOM-003-ARTF-2023 §3.1.2](https://dof.gob.mx/normasOficiales/9435/sict/sict.html)

```diff
--- a/planning/drafts/D3_waybill_roadbed_fieldbook.md
+++ b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ -1220,1 +1220,1 @@
-| HC-1 (was B4 HC-1) | On covered US track and train categories, q_s ≥ q_min(v_freight) and q_s ≥ q_min(v_passenger), from the §213.9(a) table: Excepted 10/–, Class 1 10/15, Class 2 25/30, Class 3 40/60, Class 4 60/80, Class 5 80/90 mph (B4 EV-013). The excepted-track case (§213.4) is distinct and the ordinal class floor handles it explicitly. Out-of-table speeds go to the applicable rule pack or an explicit unsupported state | Speed observation errors are likelihood terms; field error on the speed observation | Gives a Verified · Rule *lower* bound on class, carrying the support and evidence of the authorized-speed premise. The upper side stays Estimated |
+| HC-1 (was B4 HC-1) | Apply the dated jurisdiction's class and train-category table in its native units. Covered US ordinary-operation values under §213.9(a): Class 1 10/15, Class 2 25/30, Class 3 40/60, Class 4 60/80, Class 5 80/90 mph (B4 EV-013). Handle §213.4 excepted track (10 mph freight, no occupied passenger trains) and §213.9(b) temporary continuation as distinct predicates. The original Mexican NOM-003-ARTF-2023 has its own km/h table, higher-class rules and below-Class-1 continuation conditions (§§3.1, 3.1.2, 5.1) | A continuation branch requires the applicable authority, dated window and conditions on the same span and operation. A missing pack or applicable predicate yields unsupported scope. Speed and field errors remain likelihood terms | Ordinary-rule class floor is conditional Rule evidence. Keep class designation, evidence of condition and any temporary permission distinct |
@@ -1239,1 +1239,2 @@
 pub enum ExceptionChannel {
+    TemporaryClassContinuation { permission: ScopedRuleReceiptRef },  // dated §26 predicate, checked independently
@@ -1292,2 +1293,3 @@
-pub enum TrackClass { Excepted, C1, C2, C3, C4, C5 }            // B4 §9.5: {X, 1..5}
-pub struct AuthSpeed { freight_mph: u8, passenger_mph: Option<u8> }  // integer mph by regulation; §15 converts to mm/ms
+// §26 owns the versioned class codes, including distinct excepted and higher-class cases.
+pub struct TrackClass { rule: LawRef, code: TrackClassCode }
+pub struct AuthSpeed { freight: ExactSpeed, passenger: Option<ExactSpeed> }  // §32 typed speed; retain native unit/value
@@ -1457,1 +1459,2 @@
 | PO-INF-2 Rule applicability and §236.0(d)(2) (C-B4-03) | v ≥ 80 with no PTC and an admitted, in-scope continuation approval with compatible cab-signal/ATS/ATC evidence is feasible; without the approval, or with an approval outside the case's scope, it is infeasible; v_freight ≥ 50 unsignalled with a qualifying installed FRA-approved PTC system is feasible; ≤ 25 mph signalled is feasible. Boundary speeds (49/50, 59/60, 79/80 mph), historical rule versions and out-of-scope track (excepted, installation track) are tested; installed, operational and approved PTC are distinguished; a Canadian or Mexican case cannot inherit a US obligation from an equal speed | Fixture battery against dated §26 rule snapshots; a planted missing approval and an out-of-scope approval must be rejected |
+| PO-INF-2 fixture extension | Compare exact rational speeds in the applicable rule before quantizing to §15's runtime unit. Preserve the original reported value and unit. | Check 65 km/h and a value immediately above it on the pinned Mexican freight table. For US below-Class-1 continuation, exercise valid, expired and missing determinations. Check Mexican continuation against its own pinned conditions. Compare modeled permissions and track class separately. |
```

The final added row is a fixture extension of PO-INF-2. Register it under the existing obligation in §39. The §26 and §32 owners should resolve the shared rule receipt, versioned class codes and exact speed quantity used here.

## 7. Test whether the disclosure mirror preserves joint information

Round one added the joint-information falsifier to BET-6 in §2. The canonical kill in §14 still examines observable distributions one at a time. A mirror can pass every one of those checks while sending the wrong signal to a policy. If a high dwell observation identifies a missed connection in one world and identifies normal operation in another, the marginal distributions of dwell and missed connections can be identical while the decision based on the report reverses.

Add one paired joint check per decision-facing mirror product. A cheap known-answer fixture permutes one column while keeping its values, missingness and release timing fixed. The joint test identifies the change. A matched-observation policy test measures whether that change affects the decision. Where public files expose only marginals, retain the joint test as synthetic evidence and preserve the uncertainty about real transfer. This implements the adopted BET-6 requirement at its owning kill and does not require a new data source.

```diff
--- a/planning/drafts/D4_testtrack_yardcheck.md
+++ b/planning/drafts/D4_testtrack_yardcheck.md
@@ -287,3 +287,8 @@
 **DESIGN** · Why. Clean, immediate aggregates would teach the wrong inference and policy problems. The mirror makes information
 loss, timing and publication scope testable. A same-code inversion of a clean forward model remains a useful control.
 Recovering truth under that control alone earns a known-answer result for the control family.
+
+**DESIGN** · For each decision-facing mirror product, register a joint check over the report and the outcome or next report that
+the decision uses. Pin the join keys, support, clocks, missingness, cluster and statistic. Start with a known-answer terminal
+fixture in which a high-dwell report predicts a missed connection. Permute the outcome across enrolled cases to reverse the
+association while preserving both marginals, eligibility and release timing. The joint diagnostic must flag the mutation.
+Run the registered recovery choice on both versions. If no independent real joint reference exists, report this as model-conditional evidence and keep the transfer claim unresolved.
@@ -499,1 +504,1 @@
-| KILL-GEN-1 (was B4 KILL-B4-05) | **TARGET** · On registered comparable supports, a rendered observable distribution fails its realism diagnostic, including B4's KS \(D>0.15\) for a comparable continuous marginal. For discrete or clustered comparisons, pre-register the statistic and uncertainty. | Retune on discovery data. Hold back the affected synthetic qualification result until the diagnostic passes on fresh support. |
+| KILL-GEN-1 (was B4 KILL-B4-05) | **TARGET** · On registered comparable supports, a rendered distribution fails its realism diagnostic, including B4's KS \(D>0.15\) for a comparable continuous marginal. Apply the registered discrete and clustered tests. A planted decision-relevant joint shift that escapes the registered diagnostics and decision test also triggers the BET-6 kill. | Retune on discovery data. Require mutation potency and fresh comparable evidence before reopening the affected qualification scope. Keep unmatched real joint support explicit. |
```

## 8. Make Fieldbook’s promotion score executable for every estimand

§13.11 names an interval score for usable length, a log score for control method and decision regret for downstream use. The gate then requires an interval-score improvement for every scope. There is no executable instruction for the categorical case, for an exact zero-loss baseline, or for a geometry-only scope that has no eligible decision reference. An implementer can choose a favorable score or silently make a synthetic regret comparison stand in for real decision evidence. B8 requires the lowest-error baseline and independent regimes. Neither needs to change.

Freeze a primary loss and its scoring denominator per estimand, plus a zero-baseline convention and a separate decision-use predicate. Define proper scoring for the emitted predictive object. Keep negative controls, coverage and issuance subject to the frozen manifest. Also correct the direct call in §13.7. The Part III intro and §13.10 already put identification orchestration above the pure crates, while “Fieldbook calls it directly” invites a dependency back to Yard Check.

```diff
--- a/planning/drafts/D3_waybill_roadbed_fieldbook.md
+++ b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ -1267,1 +1267,1 @@
-`frr-recon::ident` (§21, Yard Check) owns the δ procedure: data share, robustness and the Identified, Partial, Unidentified and Unresolved verdicts (was B4 §9.4; crosswalk to Gauge's knowledge states in §7.3). Fieldbook calls it directly, using §21.4's identification semantics, and adds the C-B4-01 amendment for configurations. Feasibility, certification of the functional and adequacy of the sample need separate receipts: a local search that fails to find a perturbation can still miss a disconnected feasible configuration.
+`frr-recon::ident` (§21, Yard Check) owns the δ procedure: data share, robustness and the Identified, Partial, Unidentified and Unresolved verdicts (was B4 §9.4; crosswalk to §7.3). The trusted study runner invokes it on Fieldbook's frozen inputs and returns its certificate references for the same scope (§13.10, §35.2). Fieldbook applies the C-B4-01 configuration rule. Feasibility, functional certification and sample adequacy need separate receipts. A local search can miss a disconnected feasible configuration.
@@ -1403,2 +1403,5 @@
-  - it beats the **lowest** baseline error on common cases by ≥ 10% in interval score, in every regime it claims (PO-INF-11). The illustration in GB-INF-3 shows why the maximum is the wrong comparison;
-  - its decision regret is lower than the best eligible baseline's, with a one-sided 90% bound excluding zero (TARGET). Paired group-level contrasts are used, accounting for baseline selection and repeated adaptive looks; the decision reference and the resulting claim type are stated;
+  - freeze one primary loss per estimand before unsealing. Use interval score for a scored interval, categorical log loss for a control-method probability vector, and preregistered ordinal interval score for a class interval. The plan pins the nominal level or scoring support, group weighting, count/length units, and handling of zero probability, refusals and missing outputs. Keep coverage and issuance on their registered denominators;
+  - J beats the **lowest** eligible baseline loss on the same enrolled cases by ≥ 10% in every claimed regime (PO-INF-11). Compute that margin as loss(J) ≤ 0.90 × loss(best), with a strictly positive gain required. If the lowest loss is zero, there is no scored improvement and the baseline retains that scope. Use GB-INF-3 as the comparator known answer;
+  - a decision-use admission additionally requires lower regret than the best eligible baseline, a same-scope decision reference and a one-sided 90% bound excluding zero (TARGET), using paired group contrasts and the registered adjustment for baseline selection and adaptive looks. Where the reference is synthetic, its decision-use admission is model-conditional. A visible-geometry admission can pass its predictive scope with decision use unresolved;
+  - PO-INF-11 runs one interval estimand, one categorical estimand and an exact baseline through the same harness. A score substitution, a candidate-only case drop or a geometry receipt submitted as decision evidence fails;
@@ -1477,1 +1480,1 @@
-| **GATE-INF-H2H (new; DR-4)** | M4 (rehearsal on Test Track at M2, ID-34) | §13.11 rule, as a scoped admission per estimand, regime, lane and use: eligibility and common cases frozen before unsealing; beats the lowest baseline by ≥ 10% in interval score in each claimed regime; decision regret lower than the best eligible baseline with a one-sided 90% bound excluding zero on paired group-level contrasts; both negative controls pass; refusals and missing outputs penalized as predeclared | KILL-INF-1 for the affected scope |
+| **GATE-INF-H2H (new; DR-4)** | M4 (rehearsal on Test Track at M2, ID-34) | Apply §13.11 per estimand, regime, lane and use. Freeze cases and the primary loss, beat the lowest eligible baseline by ≥ 10%, meet coverage and issuance conditions, and pass both negative controls. Decision-use admission additionally needs its own eligible reference and regret bound. Record the score, effective denominators and claim type | KILL-INF-1 for the affected scope |
```

The advertised 90% bound remains a **TARGET**. The campaign must also satisfy its allocated confirmatory error budget if that budget is stricter. The §40 register can reference the canonical loss contract instead of repeating the old interval-score wording.

## 9. Use different distances for Canadian interswitching eligibility and rates

This revisits a specific round-one omission with new primary evidence. I2 preserved the Act’s word “radius” because its attempt to load CTA guidance failed. The CTA explicitly describes straight-line measurement. The Railway Interswitching Regulations separately measure specified zone distances along the terminal carrier’s track, and distinguish zones 4A and 4B using radial eligibility and the 40 km track-distance boundary. A single `km` slot such as §26.4’s current sketch is insufficient. [CTA interpretation of the 30 km radius](https://otc-cta.gc.ca/eng/publication/consultations-proposed-changes-interswitching-rate-setting-and-billing-what-we-heard), [Railway Interswitching Regulations §7](https://laws-lois.justice.gc.ca/eng/regulations/SOR-88-41/section-7.html), [Canada Transportation Act §127](https://laws-lois.justice.gc.ca/eng/acts/C-10.4/section-127.html)

Also preserve the statutory route to eligibility under the ordinary rule separately from the available Agency instruments. A deeming order can establish case-specific eligibility outside the ordinary radius. Its presence and scope are evidence. Where mapped endpoints straddle a decision boundary within their positional uncertainty, give the agent the unresolved predicate and the measurement needed to close it.

```diff
--- a/planning/drafts/D3_waybill_roadbed_fieldbook.md
+++ b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ -936,1 +936,1 @@
-| Canada interswitching | CTA legislation, rules and orders as versioned in §26 (R-2025-197; 2025 FCA 184; R5 §10, [V-S]). **FACT (CTA s.127, read 2026-11-27).** Regulated interswitching applies where origin or destination is "within a radius of 30 km of an interchange", and s.127(4) lets the Agency deem a reasonably close point to be within it. Long-haul interswitching (s.129) is a separate remedy with separate eligibility. The 160 km prairie extension (s.127(2.1)) ran 2023-09-20 to 2025-03-20 and is repealed | `Interswitching` as a `Right` with instrument. Evaluate regulated interswitching and long-haul eligibility separately for the stated traffic, endpoints and interchange, and preserve the eligible handoff and party roles in the result | II |
+| Canada interswitching | CTA s.127, the Agency's straight-line interpretation of the 30 km radius, and Railway Interswitching Regulations s.7. The historical 160 km prairie extension is date-scoped. S.127(4) provides case-specific deeming. Long-haul interswitching (s.129) has separate eligibility | Send §26 typed radial and terminal-carrier track distances with their endpoint and uncertainty evidence. Preserve siding extent where the zone rule uses it. Separate the ordinary statutory predicate, any applicable Agency instrument, the rate-zone result and the evidenced handoff and party roles | II |
@@ -1093,1 +1093,2 @@
 | **PO-NET-17 Rights query (new, review round 1)** | `RightsView` separates physical connectivity, candidate handoff and evidenced permission, and names the missing or conflicting predicate | The same physical path supports overhead transit, refuses local service and admits only the evidenced handoff; a diamond yields no handoff; the Mexican paso/arrastre swap changes the crew and haulage-cost owner |
+| PO-NET-17 Canadian fixture extension | The rights receipt binds statutory radial eligibility, applicable §127(4) order and rate-zone inputs independently | On synthetic geography, a point 28 km radially from an eligible interchange and a siding wholly 43 km away by terminal-carrier track can reach zone 4B when the other predicates hold. Swapping the distances must change or refuse the result. Test a radial interval straddling 30 km and a case-specific deeming order for a different shipper. |
```

Mirror the type distinction in §26.4 and attach the verified CTA source to the Appendix J Canadian interswitching entry. The fixture extends PO-NET-17.

## 10. Turn the verified R-1 reporting classes into known-answer fixtures

Round one left the Schedule 700 class split as a hypothesis. BNSF’s filed 2025 report gives a decisive example. Schedule 700’s instructions distinguish respondent-owned line, proprietary companies, lease, contract and trackage rights. The instructions specify full length for the Schedule 700 jointly held entries. Schedule 702 allocates operated joint mileage according to its own instructions and reports owned-but-unoperated road separately. Those are different projections of the same network. An algorithm that merely deduplicates route lengths within classes can still produce the wrong filed quantities. [BNSF Railway 2025 R-1, printed pp. 62–64](https://www.bnsf.com/about-bnsf/financial-information/pdf/25R1.pdf)

The printed numbers give implementation agents a starting fixture. The operated road classes sum to `22,925 + 4 + 40 + 31 + 9,858 = 32,858` miles. The 116 Canadian road miles shown in Schedule 700 are included. Schedule 702’s British Columbia row covers 47 operated road miles and separately lists 16 owned and not operated. A parser and projection that preserve table membership, category and rounding can reproduce those facts without treating an ambiguous RROWNER field as proof of ownership. Keep the existing 5.1% NARN comparison as a diagnostic.

```diff
--- a/planning/drafts/D3_waybill_roadbed_fieldbook.md
+++ b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ -947,1 +947,3 @@
-- **HYPOTHESIS.** Schedule 700 splits miles operated by ownership class (owned, leased, contract, trackage rights). If it does, the parity check runs per class; checked at GATE-NET-RIGHTS.
+- **FACT (BNSF Railway 2025 R-1, printed pp. 62–64).** Schedule 700 instructions distinguish respondent-owned, proprietary-company, leased, contract and trackage-rights classes and specify full length on jointly held entries. Schedule 702 uses its own joint-mileage allocation and reports owned-but-unoperated road separately. Use the dated instructions with each filing. The BNSF Schedule 700 road totals give 22,925 + 4 + 40 + 31 + 9,858 = 32,858 mi. The 116 Canadian road mi are included in the grand total. Schedule 702's British Columbia row contains 47 operated road mi and 16 owned-but-unoperated road mi.
+- **DESIGN.** Decode the row and column labels, subtable, class, quantities and whole-mile rounding into a schedule-specific mapping. Preserve a reported proportion and the full span length independently. Apply each schedule's allocation before comparing its cells. BNSF's 2025 filing is a known-answer fixture. Plant double-counted Canadian mileage, fractionally allocated Schedule 700 joint length, and owned-but-unoperated road in Schedule 702's operated column. All fail PO-NET-16.
+- Report independent parity for the filed identities, the supported twin cells and the unsupported expected cells. Keep HC-5's separate requirements for turning a filing quantity into a hard enclosure. Preserve the EV-018 proxy comparison and its unqualified residual.
```

Pin the publisher copy and any applicable STB revision independently. The quoted values here are from the checked BNSF copy.

## 11. Make link minting and closed-component normalization unambiguous

The proposed mint hashes the minimum `SourceKey` and a release. Two links born in the same release can have that same minimum when one source arc is cut at an internal anchor and both links carry different intervals of that arc. The collision is in the key specification, before hashing. There is a second ambiguity. Two parallel arcs with the same two endpoints form an apparent all-degree-two component. The closed-cycle rule can contract them into one link before the explicit parallel-arc rule gets a chance to preserve both. A single source self-loop has only one `SourceKey`, so selecting the smaller incident key cannot choose its orientation.

Define the order of normalization, canonicalize oriented half-edges and use a deterministic birth key that includes source intervals and endpoint distinctions. Persist the association so a later geometry improvement cannot recompute the stable ID. Add the smallest possible fixtures for each case. This preserves C-B1-02, CF-01 and DR-1.

```diff
--- a/planning/drafts/D3_waybill_roadbed_fieldbook.md
+++ b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ -835,1 +835,2 @@
-3. Walk maximal anchor-to-anchor chains. `LinkId = blake3("frr.link.v1" ‖ lane ‖ min SourceKey ‖ mint ReleaseId)[..16]` (B1 §9.4). An ID is minted once and never recomputed.
+3. Normalize the undirected multigraph before contraction. Promote the endpoints of parallel source arcs to anchors for the chain walk and emit a source self-loop as its own closed link. Then walk maximal chains and apply step 4 to remaining anchorless components.
+   Allocate in canonical birth-key order. The birth key includes lane and private scope where applicable, mint release, canonical endpoints and the ordered list of source keys with canonical source-measure intervals. Store it beside the minted ID. Distinct keys must resolve to distinct IDs. A digest collision is a typed integrity failure unless a deterministic, recorded disambiguation succeeds. Later projections and geometry changes reuse the recorded ID. Keep B1's minimum-source-key hash as the provenance of the original mint proposal.
@@ -838,1 +839,1 @@
-   - **Orientation:** `s` increases toward the incident arc with the smaller `SourceKey`.
+   - **Orientation:** Compare the two canonical oriented walks starting at the representative. Use lexicographic source half-edge order and, for a self-loop whose half-edges share a source key, the lexicographically smaller quantized coordinate sequence. Geometric payload and oriented measures use the same chosen direction.
@@ -1088,1 +1089,1 @@
-| **PO-NET-12 Canonical closed links (C-B1-02)** | Every anchorless component, self-loop and parallel arc yields exactly one link per arc chain; the carrier Merkle root is invariant under reversing any source arc and permuting ingest order | F-LIN-6; randomized metamorphic test |
+| **PO-NET-12 Canonical closed links (C-B1-02)** | Normalize each anchorless component and self-loop canonically and preserve parallel arcs individually. The carrier Merkle root is invariant under reversing any source arc and permuting ingest order. Distinct birth keys produce distinct internal IDs | F-LIN-6; add a self-loop, two parallel arcs with degree-two endpoints, and two links cut from one source arc in the same release. Reverse and permute each input. Check distinct IDs, preserved topology and replay-stable measures |
```

## 12. Make the physics gate count two independently reviewed mechanisms

§14’s family table describes TF-D as a single independent reference, and GATE-GEN-INDEPENDENT requires one sealed independent family. The same section’s KILL-PHYS-GYM pointer and BET-7 require a gain in at least two families that share neither equations nor fitted parameters with the candidate. An implementer could pass the current §14 gate without having a campaign capable of adjudicating the falsifier. Conversely, two seeds, two parameter sets or two labels for the same independent mechanism could be counted twice.

Treat TF-D as the admission class for individually enumerated independent mechanisms. A/B/C can still serve their original jobs and may count toward the physics claim if a particular family independently meets the same criterion. Commit the candidate-to-reference dependency comparison, then verify the intervention response with a known-answer branch. This is a correction to §14’s implementation of the assembled BET-7 criterion. It does not add an upstream physics dependency or change the milestone.

```diff
--- a/planning/drafts/D4_testtrack_yardcheck.md
+++ b/planning/drafts/D4_testtrack_yardcheck.md
@@ -298,1 +298,1 @@
-| TF-D | **DESIGN** · Independent reference. An evaluator-side implementation uses no equations, code for the scored mechanism, or fitted parameters shared with the candidate. Include alternate traffic/observation and degradation mechanisms where the claim depends on them. | A claimed physics benefit needs a pass here and evidence of robustness across at least two families. Publish regime-wise regret and rank reversals. |
+| TF-D | **DESIGN** · Class of independently reviewed reference mechanisms. Each enrolled family has its own manifest and evaluator-side implementation with independent equations, scored-mechanism code and fitted parameters relative to the candidate. Include alternate traffic/observation and degradation mechanisms where the claim depends on them. | Enroll at least two distinct eligible reference mechanisms for BET-7. An A/B/C family can count if it satisfies the same independence test. Publish results, regret and rank reversals by family and regime. |
@@ -311,4 +311,6 @@
 **DESIGN** · Compare the physics policy to an empirical policy at matched observation, fitting and decision-compute budgets.
 Allow the exact oracle to use truth only in its own scorer lane. Report costs and requirements for each family, plus regret
-on plausible alternate mechanisms. The independent family must be present in the improvement evidence required by
-`KILL-PHYS-GYM` (§18 Section Gang). Any advantage that depends on a family choice is model-conditional.
+on plausible alternate mechanisms. Before scoring, commit the candidate-to-reference dependency review for each counted family, including
+equations, transition implementation, parameter data lineage and an intervention-response fixture. Collapse aliases, parameter variants
+and reseeded copies of one mechanism to one family for BET-7. Enroll the signed wear/crack interaction contrast where relevant.
+Apply the §18.11 cost criterion across the admitted families. Any advantage that depends on a family choice is model-conditional.
@@ -487,1 +489,1 @@
-| PO-GEN-5 | **DESIGN** · Independent truth and conflict witnesses are evaluator-owned. | Substitute a candidate equation or fitted parameter set into TF-D. Independence review or manifest verification blocks scoring. |
+| PO-GEN-5 | **DESIGN** · Independent truth and conflict witnesses are evaluator-owned. Count eligible mechanism families before scoring. | Substitute a candidate equation or fitted parameter set, enroll a reseeded or renamed family, and omit the intervention sign contrast where required. Manifest verification refuses the affected claim and reports the eligible family count. |
@@ -495,1 +497,1 @@
-| GATE-GEN-INDEPENDENT | **TARGET** · A sealed independent family exists for each physics-benefit claim. An out-of-regime paired comparison includes that family and the wear/crack interaction sign change where relevant. | Before the §18 benefit claim |
+| GATE-GEN-INDEPENDENT | **TARGET** · Each proposed BET-7 physics-benefit claim has at least two eligible, separately committed reference mechanisms and a sealed out-of-regime paired comparison against each. Include the wear/crack interaction sign change where relevant. File the mechanism roster and receipts for §18.11 to adjudicate the cost claim. | Before the §18 benefit claim |
```

Update §40’s singular-family summary and WP-53’s evidence description. The on-fail disposition belongs to §18.11.

## 13. Bind synthetic origin outside the payload and enforce it at admission

Test Track already says synthetic provenance travels outside a payload that uses the real source schema. Waybill’s shown `Interpretation` records the source snapshot, parser and table digest, but defines no origin binding for parsed emissions. Two byte-identical payloads can legitimately share a table digest. One can be a verified public capture and the other a replay fixture. If a cache or loader treats their digest as their evidence identity, a synthetic filing can become a public forecast outcome or enter a real calibration cut. Gauge’s NL-9 supplies the semantic rule. Waybill needs the enforceable boundary.

Use one parser and the same content representation for both. The importer, through its scoped capability, supplies origin to the admission envelope. Carry it through receipts, derived data and eligibility checks. This also lets a schema fixture use real-format identifiers and units without weakening record admission.

```diff
--- a/planning/drafts/D3_waybill_roadbed_fieldbook.md
+++ b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ -224,4 +224,7 @@
 pub struct Interpretation {             // one parser reading of one snapshot; a new parser or schema is a new record
     snapshot: SnapshotId, parser: ParserVersion, schema: SchemaVersion,
     canonical: TableDigest,             // Merkle root over sorted (key, row_hash): row order never changes it (B4:1062–1063)
 }
+// Admission binds origin using authenticated custody, independently of parser output and TableDigest.
+// SyntheticOrigin names a world, renderer version and sealed-run namespace. It is absorbing under Gauge NL-9.
+// Canonical byte deduplication carries no admission or origin authority.
```

```diff
--- a/planning/drafts/D4_testtrack_yardcheck.md
+++ b/planning/drafts/D4_testtrack_yardcheck.md
@@ -269,3 +269,6 @@
 The real pipeline consumes only admitted public files. Masked revenue remains masked even if a simulated shipment later
 becomes available through a private actor report. Where the mirror emits a synthetic source with a real schema, it carries
-synthetic provenance outside the payload so the ordinary parser can run unchanged and admission still rejects a real-data claim.
+synthetic provenance outside the payload in the authenticated Waybill admission envelope. Bind the isolated world, renderer
+version and run namespace to the interpretation. Resolve origin and eligibility before serving cached data to any evidence cut.
+The ordinary parser remains unchanged. The real-default source head, real Calibrate and Validate cuts, and real Monitor outcome
+resolution reject synthetic-origin admissions, including a fixture whose canonical table digest matches a real capture.
@@ -485,1 +488,1 @@
-| PO-GEN-3 | **DESIGN** · Movement truth and disclosures preserve the registered scope, units, timing and rounding. | Hand-score a span split and a toy filing. Plant a per-track/route substitution, Class I Form 55 county allocation, and a private price field. |
+| PO-GEN-3 | **DESIGN** · Movement truth and disclosures preserve scope, units, timing, rounding and synthetic origin through ordinary ingestion. | Hand-score a span split and a toy filing. Plant a per-track/route substitution, Class I Form 55 county allocation, and a private price field. Parse byte-identical real and synthetic payloads and verify distinct admission eligibility on cold and warm paths. Rewrapping a sealed fixture as a real Monitor outcome must fail. |
```

Use the existing §6/§8 origin and reality envelope at the boundary. The added metadata names the custody witness for that origin.