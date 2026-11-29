# Review round 1, slice B: Part III intro and §11 Waybill, §12 Roadbed, §13 Fieldbook, §14 Test Track

| # | Title | Kind | Impact | Plan lines affected |
|---:|---|---|---|---|
| 1 | Freeze principal-specific evidence cuts with the Waybill schema | architecture | high | 1820–1828, 1936–1937, 2047, 2123 |
| 2 | Separate physical connectivity, carrier identity, and service rights | domain | high | 2179, 2303–2312, 2425–2430, 2470–2478, 2541, 2642 |
| 3 | Require evidence for both ends of valid-time intervals | correctness | high | 2258–2278, 2410–2423, 2531, 2578, 2621, 2673 |
| 4 | Choose Mexican identity from a two-way census and measure facility linkage | architecture | high | 2432–2445, 2511, 2637, 2644, 2663 |
| 5 | Stage source releases and admit them atomically through frozen readers | architecture | high | 1829–1831, 1894, 1927–1935, 2110, 2125 |
| 6 | Correct Form 71 field semantics and enforce the Form 55 support boundary | domain | high | 1720, 1933, 1945, 2090, 2435, 2725, 2742, 2987, 3016, 3274 |
| 7 | Compile Fieldbook constraints from jurisdiction-specific rule packs | domain | high | 2696–2697, 2750–2778, 2982, 3015 |
| 8 | Certify identification and sampler feasibility separately | architecture | high | 2394, 2654, 2718, 2800–2813, 2846–2868, 2882–2894 |
| 9 | Make Fieldbook promotion depend on what the holdout can observe | test | high | 1893, 2095–2099, 2892, 2918–2932, 3000–3006 |
| 10 | Version span coordinates and verify coverage per source arc | correctness | high | 2253–2256, 2390, 2398, 2519, 2627, 2646 |
| 11 | Keep licence custody, refusal basis, and publication policy distinct | correctness | high | 1766–1769, 1844–1852, 1977–1980, 1990–1995, 2016–2030 |
| 12 | Make R-1 mileage parity compare equivalent reporting scopes | domain | high | 165? — see §12 below; 2480–2485, 2557, 2624–2640, 2758 |
| 13 | Make the EP 724 archive independently auditable and usable by cell | feature | high | 1959–1971, 2121–2122 |
| 14 | Close the synthetic qualification loopholes | test | high | 3143–3148, 3345–3353, 3400–3402, 3418–3430, 3475–3480 |
| 15 | Make Part III’s dependency and topology contracts implementable | consistency | high | 1660–1666, 1690–1692, 2451, 2902–2904, 3124–3134 |
| 16 | Budget Roadbed builds and render disclosures at their report cadence | architecture | medium | 2199, 2449, 2574, 2591–2594, 2638, 3285–3289, 3484–3488 |

I read the complete assigned range, the owner mandate, the binding registers, and the related gate and interface definitions. The hunks quote `PLAN_round0.md` and name the owning draft. Cross-part changes are called out for the integrator. The proposed types, tests, and thresholds are plan changes. I checked the cited source semantics and did not execute an archive, geographic census, or qualification campaign.

## 1. Freeze principal-specific evidence cuts with the Waybill schema

**Correctness.** Waybill currently equates retrieval with first knowledge, then uses publication as a substitute for pre-project hindcasts. §6.3 defines first knowledge at durable claim admission and requires proof that the exact vintage was available. The counterexample is straightforward: the twin retrieves a filing on Monday, a shipper receives a scoped report on Wednesday, and a revised workbook arrives Friday with the same reference week. A Monday query must reproduce the version and visibility actually available at its anchor, even if all three versions now sit in the same store.

Freeze one evidence-cut contract before M0 exit. Keep the eligibility of actual dependency versions distinct from LIC-3’s broader *could-read* taint. That distinction avoids delaying a claim because an unrelated source was visible to its producer. Use the same cut at §12 projections, §13 fits, §14 renders, and §27 actor delivery. The cheapest decisive fixture is a one-row correction across two principals and three cutoffs, exercised through the real query surfaces. MF-2 and §40.3.3 already require the missing schema capability.

```diff
diff --git a/planning/drafts/D3_waybill_roadbed_fieldbook.md b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ Snapshot
-    retrieved_at: Timestamp,            // the first-known clock of everything derived from this snapshot
+    retrieved_at: Timestamp,            // custody event; Gauge owns the claim's durable record stamp
@@ §11.4 Serve
-6. **Serve.** Consumers read canonical tables by `SnapshotId` through a read capability that records the read-set (LIC-3). The first-known time of a derived claim is the maximum `retrieved_at` over its read-set, so "as known at T" replays use only snapshots retrieved by T.
-   - **Backfilled history** (archived NARN copies, OPEN-NET-1) is registered with `Retrieval::Archive{origin}`. Its first-known time is its retrieval time. Hindcasts anchored before the project start use the `published` clock instead and carry the flag `reconstructed_first_known`.
+6. **Serve.** Resolve §6.3's evidence cut before handing out canonical data. The cut pins the record anchor, exact source and interpretation versions, RolePlan, and principal delivery cursor or dated visibility relation (MF-2). Record actor, firm or desk scope where applicable. A consumed dependency must be admitted at the anchor and visible by the requested cut. The claim's first-known stamp comes from its own durable admission. Licence taint still joins the broader capability read-set under LIC-3.
+   - **Backfilled history** uses `Retrieval::Archive{origin}`. A reconstructed hindcast requires evidence that the exact vintage was available to the intended public or scoped principal by the historical cutoff. Record the reconstruction evidence and keep the later actual admission anchor. A catalog timestamp, reference period or subsequent restatement cannot establish historical availability.
@@ §11.8 Interfaces
-| §6–§10 Gauge | `SnapshotId`, `retrieved_at` (first-known clock), `published` (publication clock), `Taint` on every Claim | — |
+| §6–§10 Gauge | Snapshot and interpretation IDs, retrieval and publication metadata, licence taint, and the versioned visibility relation | Gauge owns record stamps and evidence-cut semantics; §27 owns simulated delivery cursors |
@@ §11.12 Gates
-| GATE-SRC-FREEZE (provenance and licence schema freeze) | M0 exit | `SourceEntry` v1, `Snapshot` v1, the `Taint` lattice and LIC-1…LIC-11 frozen in an ADR; every M0-set source registered with licence evidence; PO-SRC-1…4 green | M0 does not exit |
+| GATE-SRC-FREEZE (provenance and licence schema freeze) | M0 exit | Freeze `SourceEntry` v1, `Snapshot` v1, the principal visibility relation and evidence-cut contract, the `Taint` lattice and LIC-1…LIC-11 in an ADR. Every M0-set source has licence evidence and PO-SRC-1…4 pass. A late correction and a later desk delivery leave earlier pinned results unchanged, while current authorized queries see the correct revision. | M0 does not exit |
```

## 2. Separate physical connectivity, carrier identity, and service rights

**Domain and product impact.** A diamond, a working interchange, overhead running rights, and local access lead to different answers to “Can this carrier serve this shipper?” The draft lets an interchange inferred from adjacency share the same representation as an operational handoff. It also lets a corporate rollup raise agreement from 59.6% to 89.5% and then feed holder resolution. The measured improvement is useful for grouping. It proves neither succession nor the transfer of an individual right. FRA’s NARN metadata describes its party fields as covering overlapping responsibilities, including dispatching. Agreement with a system filing cannot resolve who operated a particular span. [FRA/BTS North American Rail Network metadata](https://catalog.data.gov/dataset/north-american-rail-network-lines-7762c).

Keep a dated mark-to-legal-party assertion distinct from a corporate or brand rollup. For a query, return physical connectivity, candidate handoffs, and an evidenced permission outcome with the missing predicate. The US has a statutory prescription path under §11102(c), so the “contractual or historical only” line contradicts §26.4 and ID-27. Canadian interswitching concerns eligible traffic and a transfer at an interchange. Mexican law distinguishes concession or assignment, trackage rights with defined scope, and haulage. Across the three countries, the path finder can identify a candidate and the rights evaluator determines its evidenced scope. The fixture should make a physically identical route feasible for overhead movement, ineligible for local service, and eligible for a specified handoff under a different instrument. [49 U.S.C. §11102](https://www.govinfo.gov/content/pkg/USCODE-2024-title49/html/USCODE-2024-title49-subtitleIV-partA-chap111.htm), [STB EP 788 proposal](https://www.govinfo.gov/content/pkg/FR-2026-01-09/html/2026-00241.htm), [CTA interswitching](https://otc-cta.gc.ca/eng/interswitching), [CTA long-haul eligibility](https://otc-cta.gc.ca/eng/long-haul-interswitching-lhi-checking-your-eligibility), [Mexico LRSF arts. 35–36](https://www.diputados.gob.mx/LeyesBiblio/pdf/LRSF.pdf), [Mexican rail service regulation, art. 106](https://www.ordenjuridico.gob.mx/Documentos/Federal/html/wo88705.html).

```diff
diff --git a/planning/drafts/D3_waybill_roadbed_fieldbook.md b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ §12.2
-| ERR-4 Part 1145 vacated (2025-07-08, No. 24-1811); Part 1144 repeal proposed (EP 788) | MOR Errata | **FACT** | `RightKind::ReciprocalSwitching` records contractual or historical instruments only; no prescribed US reciprocal-switching right is modeled |
+| ERR-4 Part 1145 vacated (2025-07-08, No. 24-1811); Part 1144 repeal proposed (EP 788) | MOR Errata; ID-27; §26.4 | **FACT** | Preserve contractual, historical and operative prescribed instruments with their effective scope. A pending, vacated or hypothetical regime creates no operative right. |
@@ §12.5 Rights graph
-pub struct MarkAlias { mark: ReportingMark, party: PartyId, time: NetTime, evidence: ClaimId }  // DME -> CPKC from its valid date
+pub struct MarkAlias { mark: ReportingMark, party: PartyId, time: NetTime, evidence: ClaimId }  // evidence names the legal party in the source namespace and vintage
@@
-    ReciprocalSwitching,                           // contract or historical instrument only (ERR-4)
+    ReciprocalSwitching,                           // contract or operative order; §26 owns applicability
@@ §12.6 A4
-3. `MarkAlias` claims map historic marks to current parties from their valid date (EV-009 table).
+3. Resolve the mark in its source namespace and observation vintage to an evidenced legal party. Preserve group and brand rollups separately (EV-009). A successor takes a previous holder's right only with evidence of that transfer and its effective scope.
@@ §12.7
-| Operator | NARN RROWNER; Form 71 railroad codes (after alias); Form 55 by railroad (system marginal, ERR-2) | `Role(Known{Operate})` where two sources agree under alias | I/II |
+| Operator | NARN role candidates; Form 71 crossing declarations; Form 55 at reporting-system support (ERR-2) | A located `Operate` assertion needs evidence of the named role on the span and vintage. Shared upstreams and corporate rollups provide candidate agreement. | I/II |
@@
-| Interchange points | Derived: a junction anchor where links held or operated by different parties meet; NARN nodes; EP 724 named yards for some interchange yards | `Interchange` with `basis = Derived`; promoted only with an instrument or a partner record | II |
-| Canada interswitching | CTA instruments (R-2025-197; 2025 FCA 184; R5 §10, [V-S]) | `Interswitching` zones as `Right` with instrument | II |
-| Mexico concessions and assignments | ATTRAPI concession-limit nodes (EV-021); the Ley Reglamentaria, amended 2025-07-16, provides for trackage rights including imposed rights (E071) | `Concession`, `Assignment`, `TrackageRights` with `ConcessionLimit` anchors | I (limits), II (terms) |
-| US reciprocal switching | Part 1145 vacated 2025-07-08 (No. 24-1811); Part 1144 repeal proposed in EP 788 (ERR-4) | Only contractual or historical instruments | — |
+| Interchange points | Connected junctions and separately evidenced handoff locations, including applicable filings, instruments or authorized operating records | A physical adjacency yields a candidate. A confirmed handoff identifies parties, custody change, applicable scope and date. A crossing without a connecting path supplies no handoff. | II |
+| Canada interswitching | CTA legislation, rules and orders as versioned in §26 | Evaluate regulated interswitching and long-haul eligibility for the stated traffic, endpoints and interchange. Preserve the eligible handoff and party roles in the result. | II |
+| Mexico concessions and assignments | ATTRAPI limit points (EV-021); concession or assignment titles, agreements and orders under LRSF arts. 35–36 | Represent titles, derechos de paso and derechos de arrastre distinctly. Bind the applicable route, origin, destination, products and effective terms to the instrument where required. | I (recorded limits), II (terms) |
+| US reciprocal switching | §11102(c), the operative rule version in §26.4 and any applicable order or contract (ERR-4; ID-27) | Distinguish existing instruments, potential remedies and historical instruments. Only operative evidence establishes the scoped right. | II |
@@ §12.10
-| §16 Trip Plan, §17 Hump, §22 Tariff | Rights graph (who may serve where, interchange points, trackage rights) | `RightsView::as_of(AsOf)` |
+| §16 Trip Plan, §17 Hump, §22 Tariff | Dated result for carrier, endpoints, traffic and requested action. Return physical path, candidate handoff, evidenced permission state, and the missing or conflicting predicate with its evidence references. | `RightsView::as_of(AsOf)` with §26 applicability checks. Fixture: the same physical path supports overhead transit, refuses local service and admits only the evidenced handoff. |
@@ §12.14
-| GATE-NET-PARTY (was B1 G-NET-PARTY, S3) | M1 | Party consistency ≥ 95% in IA, NC, WA and IL with no affiliate merges (baseline 59.6% → 89.5%, EV-009) | Rights by mark rendered `Conflicted`; widen the alias evidence |
+| GATE-NET-PARTY (was B1 G-NET-PARTY, S3) | M1 | Keep the ≥ 95% consistency target in IA, NC, WA and IL and zero affiliate merges. Report mark agreement, group-rollup agreement and independently labelled legal-party/role accuracy as separate denominators. EV-009's 59.6% → 89.5% measures alias-based agreement. | Rights by mark rendered `Conflicted`; widen the alias evidence |
```

## 3. Require evidence for both ends of valid-time intervals

**Correctness.** §12 substitutes an edit or retrieval timestamp for a dated observation, then promotes an empirical lag quantile into a hard interval. A snapshot downloaded today can contain a stale row, an anticipated change, or a corrected historical report. A 95th-percentile lag estimate also allows a tail beyond the fitted value. Treat it as a statistical estimate with scope and uncertainty. An effective instrument must identify the applicable event as well as the date. Authorization, exercise, discontinuance, and abandonment should retain their own claims because future rights and investment studies need those distinctions.

This implements C-B1-01 as already stated in §6.3. Test a stale prior release, a future-effective record, and an intervening reversion. The expected answers are an open bound where a witness is absent and an exact retrospective date where a valid instrument supplies it. On the historical record cut, neither later evidence nor the corrected claim can appear early.

```diff
diff --git a/planning/drafts/D3_waybill_roadbed_fieldbook.md b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ §12.5 LagBound
-    quantile_milli: u16, bound_days: u32,          // e.g. the 0.95 quantile of observed lag, TARGET n >= 30
+    bound_days: u32, assurance: LagAssurance,     // justified enclosing bound or separately labelled statistical estimate
@@ §12.6 A3
-**A3. Valid-time derivation (amended per C-B1-01).** A change is first seen in release k+1 and was absent in release k. Let a_k be the date the release asserts its content as current: the upstream data-edit date when present, else `retrieved_at`. NARN has no date field (W1), and catalog dates differ from vintages (AN-007).
+**A3. Valid-time derivation (C-B1-01; §6.3 owns the constructors).** Let a and b be the beginning and end of dated, relevant old-state and new-state observation windows. Store catalog, publication, edit and retrieval stamps as separate provenance. A source contract must establish a row's observation witness before an upstream date can enter this calculation.
@@
-if an instrument with effective date d exists         ⇒ from = Exact(d)              basis = Instrument
-elif a LagBound L exists for (source, change kind)    ⇒ from = Between(a_k − L, a_{k+1}) basis = LagBounded
-else                                                  ⇒ from = NotAfter(a_{k+1})     basis = AssertedCurrent
-first_known = { last_without: k, first_with: k+1, retrieved_at }   (always recorded)
+if an operative applicable instrument establishes d   ⇒ from = Exact(d)
+elif both observations witness one persistent transition
+     and a supported enclosing lag limit L applies      ⇒ from = Between(a − L, b)
+elif the dated new-state observation proves onset by b  ⇒ from = NotAfter(b)
+else                                                    ⇒ from = Open
+record the release bracket and retrieval metadata separately from the Gauge admission stamp
@@
-- **C-B1-01 counterexample.** The true date is January 1; release k (March) shows the old holder; release k+1 (September) shows the new one. The old rule `Between(Mar, Sep)` excludes the true date. The amended rule gives `NotAfter(Sep)`, which contains it. With a lag bound L ≥ 2 months, it gives `Between(≤ Jan 1, Sep)`, which also contains it.
-- **Why NotAfter is sound.** A release that reports the new holder asserts that the change has happened by its data date. **Why the old lower bound is not sound:** a release that still shows the old holder may simply be stale.
-- **Lag bounds are measured, not assumed.** Pair instrument-dated changes (STB FD control and trackage-rights decisions, AB consummation notices) with the first release that reports each change. Fit the quantile, and record the study as a claim. Until a study exists, every rights-change `from` bound is `NotAfter`.
+- **C-B1-01 counterexample.** The true date is January 1, an extract in March still shows the old holder and an extract in September first shows the new holder. March–September brackets the reporting change. A dated September witness can support `NotAfter(Sep)`. An applicable January instrument supports `Exact(Jan 1)` once admitted. With only extract metadata, the onset remains open.
+- **Lag study (DESIGN).** Pair applicable instrument-dated changes with first reporting releases. Include unreported or right-censored changes and preserve the observed regime. A fitted quantile carries statistical coverage and tail uncertainty. It cannot enter the enclosing-bound constructor. Repeated or reversible changes require event-specific witnesses.
@@
-- **Lifecycle** (B1 §9.5): Proposed → Authorized → UnderConstruction → InService → OutOfService (X) → AbandonmentAuthorized → Abandoned (A) → Railbanked → Removed (R) → Trail (T). NARN supplies undated states; dockets supply dates. The two are combined, never overwritten.
+- **Lifecycle** (B1 §9.5). Preserve Proposed, Authorized, UnderConstruction, InService, OutOfService, AbandonmentAuthorized, Abandoned, Railbanked, Removed and Trail as evidenced states on separate physical-use and legal-lifecycle axes. Permit restoration and unresolved branches. NARN supplies status observations and a docket supplies dates for the acts it actually establishes.
@@ §12.14
-| **PO-NET-7 Sound valid time (amended per C-B1-01)** | (a) `Exact` only with an instrument; (b) `Between` on a release-diff change only with `ValidBasis::LagBounded` citing a `LagBound` study; (c) a publication bracket appears only in `FirstKnown`; (d) on F-LIN-5 the true date lies inside `valid` | Ledger lint; F-LIN-5; hindcast fixture rerun |
+| **PO-NET-7 Sound valid time (amended per C-B1-01)** | Exact dates require applicable operative instruments. Enclosing release-derived windows require dated state witnesses, a justified enclosing lag limit and a supported transition assumption. Metadata-only observations leave validity open. | F-LIN-5 plus future-effective, repeated-transition and long-lag cases; historical cut replay before and after instrument admission |
```

In §12.12 and `OPEN-NET-15`, update the default to open validity when the dated witness is absent. Keep the proposed instrument-pair study as a way of characterizing lag.

## 4. Choose Mexican identity from a two-way census and measure facility linkage

**Architecture.** §12 starts by minting from NARN and leaves Mexico on NARN when a one-way match to ATTRAPI fails. That has already chosen a topology authority before the MF-16 test runs. A high NARN-to-ATTRAPI match can coexist with omitted ATTRAPI-only links, mismatched junction connectivity, or incompatible classifications. The catalog confirms Mexican coverage in NARN and ATTRAPI publishes its own network and annotated nodes. Neither catalog resolves feature-level agreement. Compare both directions, separate matchability from admissibility, and report actual coverage when sources disagree. Do the first census at the existing M1 gate. §43.8 can refine it at M3. [FRA/BTS NARN](https://catalog.data.gov/dataset/north-american-rail-network-lines-7762c), [ATTRAPI Red Ferroviaria Nacional](https://www.datos.gob.mx/dataset/red_ferroviaria_nacional_attrapi).

The same receipt should implement R001’s crossing and yard linkage denominators. A yard centroid can be close to several tracks and still provide no verified access. A grade-separated crossing may be near a line without intersecting it at grade. Reporting eligibility, match, ambiguity, and independent precision gives prospecting an honest “candidate connection” result while preserving documentary follow-up. The M0 carrier gate can retain the planned US-first fallback and still measure and report Canada and Mexico independently.

```diff
diff --git a/planning/drafts/D3_waybill_roadbed_fieldbook.md b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ §12.6 A5
 - Ambiguity is recorded as `Conflicted`, never broken by guesswork.
+- **DESIGN (R001; ID-48).** Publish separate crossing and yard linkage denominators by source, vintage, country and evaluated region: enumerated source objects, eligible objects, uniquely linked, ambiguous, unmatched and excluded with reason. Report precision on a separately labelled sample. Preserve crossing type and distinguish a yard's mapped footprint, candidate network connection and evidenced service access. A nearby centroid grants no access.
@@ §12.6 A7
-**A7. Border stitching (stage S6).** The 32 international `BNDRY` nodes become `Border` anchors. ATTRAPI track is matched to NARN's Mexican main (9,917 mi) with a coverage target of ≥ 95% (T-011). Cross-border grade needs a registered vertical transform (B1 §9.6).
+**A7. Border stitching (stage S6; MF-16).** Compare pinned NARN lines and nodes with the pinned ATTRAPI RFN before assigning Mexican identity authority. Report matched, ambiguous and uncovered route length in both directions by NET class or source equivalent, with node/connectivity disagreements, release support and licence evidence. Audit border candidates for actual connectivity. B1's 32 `BNDRY` nodes and 9,917 mi of Mexican main are pinned-release comparison figures. Keep the ≥ 95% NARN-to-ATTRAPI geometry target (T-011) and publish reverse coverage separately. Cross-border grade needs a registered vertical transform (B1 §9.6).
@@ §12.9
-- **DESIGN.** Internal IDs (`AnchorId`, `LinkId`, `PartyId`, `RightId`, `FacilityId`) are minted at M0 from the current NARN release and used inside the project. Every receipt and claim may cite them.
+- **DESIGN.** Mint internal IDs at M0 on admitted carrier inputs. For Mexico, retain provisional source-local internal identities and footprints until the overlap census authorizes cross-source lineage. Receipts name the source, revision and provisional identity status. The external identity contract still waits for DR-1.
@@ §12.14
-| GATE-NET-BORDER (was B1 G-NET-BORDER, S6) | M1 | 32 border anchors; NARN MX main ≥ 95% covered by ATTRAPI (T-011) | Mexico meso from NARN only, labelled |
+| GATE-NET-BORDER (was B1 G-NET-BORDER, S6) | M1 | File the two-way MF-16 census, independently review representative ambiguous and unmatched border candidates, meet the ≥ 95% forward geometry target, and document identity authority by admitted support. | Publish source-specific and aggregate coverage with explicit unresolved joins. Keep unmatched or unlicensed links out of the operational projection. |
@@ §12.15
-| OPEN-NET-3 (was B1; AN-006) | Licence provenance of NARN's Canadian and Mexican parts | Waybill lead | Read the NARN item and dictionary; ask BTS if unclear | Treated as US PD with attribution; NRWN and ATTRAPI preferred for CA/MX publication |
+| OPEN-NET-3 (was B1; AN-006) | Licence provenance of NARN's Canadian and Mexican parts | Waybill lead | Pin the terms for the actual release and support; ask BTS if unclear. Record any separate conditions on contributed data. | Where scope is unresolved, use independently cleared NRWN or ATTRAPI inputs for publication and mark coverage gaps. |
```

## 5. Stage source releases and admit them atomically through frozen readers

**Reliability.** The sketch says a `Snapshot` is immutable, includes the parser result and drift verdict, and gets written before interpretation and checks. These statements leave two bad choices: mutate the snapshot or expose bytes before qualification. A multipart fetch adds a subtler failure. Offset paging against a mutable layer can produce a plausible row count and a stable hash over a mixture of releases. Esri documents querying IDs and then fetching chunks, plus historical queries where the service supports them. ID partitioning checks completeness. It takes a source-backed revision to establish a coherent point-in-time cut. [Esri Feature Service query](https://developers.arcgis.com/rest/services-reference/enterprise/query-feature-service/).

Use immutable acquisition, interpretation, and admission records linked by digest. Advance the current pointer only after a complete candidate passes schema and reader checks. A crash can leave staged material for diagnosis, while previous readers continue on the last good cut. Apply R001/C076’s unchanged-reader run to a new source version or parser interpretation before default promotion. This also resolves §11’s timing cycle: Roadbed S1 can build from a pinned admitted release at M0 while the complete polling service is tracked afterwards under §43.5.

```diff
diff --git a/planning/drafts/D3_waybill_roadbed_fieldbook.md b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ §11.3 Snapshot
-    canonical: Option<TableDigest>,     // Merkle root over sorted (key, row_hash): row order never changes it (B4:1062–1063)
-    parser: Option<ParserVersion>, drift: DriftVerdict,
-    prev: Option<SnapshotId>,           // hash chain in store/snapshots.jsonl
 }
+pub struct Interpretation {
+    snapshot: SnapshotId, parser: ParserVersion, schema: SchemaVersion,
+    canonical: TableDigest,              // Merkle root over sorted (key, row_hash)
+}
+// The append-only custody and admission logs chain committed events.
+// An admission receipt binds the interpretation, checks, read policy and anchor.
@@ §11.4 Fetch
-   - ArcGIS pages are 2,000 records (R5 §1). Socrata uses the export endpoint for bulk pulls.
+   - For ArcGIS, read the service limits and pin a supported source revision or historic moment where available. Enumerate IDs, fetch bounded ID chunks and verify the exact returned set, duplicates, and release metadata across the acquisition. Mark unpinned multipart reads as unverified for coherent-release use. Keep Socrata bulk exports and verify their completeness against the corresponding source metadata.
@@ §11.4 Snapshot and Check
-3. **Snapshot.** The canonical manifest (source, entry version, schema, retrieval, upstream metadata, data period, blob hashes, licence evidence) is serialized canonically and hashed with sha256. The snapshot is appended to the hash-chained log. Raw bytes go to the store of the lane the licence implies.
+3. **Snapshot.** Stage and hash the immutable acquisition manifest and blobs in the authorized custody scope. Record failed and partial acquisitions with explicit dispositions. A retry reuses a verified pinned chunk or starts a fresh acquisition when the remote cut cannot be established.
@@
-5. **Check.** The drift detectors below run on every new snapshot. On quarantine, derived products stay pinned to the last good snapshot until a human reviews the change. Nothing recalibrates silently (B4 §9.8, after mining §20.5).
+5. **Check and admit.** Apply drift, completeness and frozen-reader checks to the candidate interpretation. Run the existing Roadbed and Yard Check readers unchanged on their registered fixtures and assert support, field units and refusals (R001, C076). Append its verdict and atomically advance the source's current admitted receipt only after success. On failure keep the last good cut, mark staleness and retain the candidate for review. Crash/retry, duplicate page and same-cardinality mixed-release fixtures must leave the current receipt unchanged.
@@ §11.12
-| GATE-SRC-MIRROR (was B1 GATE-NET-SRC, stage S0) | M0 + 1 month | Mirror and poller live for all Open sources; 100% manifests; unexplained row delta ≤ 5% against the previous release; ATTRAPI manual drop recorded; excluded classes unreachable | Fix before Roadbed S1 |
+| GATE-SRC-MIRROR (was B1 GATE-NET-SRC, stage S0) | M0 + 1 month | All Open sources have a monitored acquisition path appropriate to cadence and coverage, including registered manual drops. Every admitted cut has a complete manifest and successful frozen-reader receipt. Keep the unexplained row-delta threshold as an additional drift check. | Keep affected readers pinned to last good cuts and surface the stale or missing source. Roadbed S1 can use an already admitted pinned bundle at M0. |
```

## 6. Correct Form 71 field semantics and enforce the Form 55 support boundary

**Verified source correction.** FRA assigns separate items to highest timetable speed across movement types and the typical speed range. The electronic submission instructions allow 1 mph and allow 0 in the no-train-traffic case. The train-count year records when counts were collected or last verified. Last changed, last verified, and last revised can therefore all differ. A 1 mph row can deserve scrutiny without being invalid by definition. Conversely, a revision-only update supplies no new observation. Preserve original values and flags, quarantine suspect *fields* for the uses they cannot support, and retain the rest of a crossing’s admissible evidence. [FRA Crossing Inventory Guide, Part II items 2–4](https://railroads.dot.gov/sites/fra.dot.gov/files/fra_net/18855/Crossing_Inventory_Guide_01916.pdf), [FRA electronic submission instructions](https://railroads.dot.gov/sites/fra.dot.gov/files/2025-08/GCIS_Electronic_Submissions_Instructions_v3-2-0-152_Rel_06-21-2022_0.pdf).

Form 55’s support guard must survive a future export with multiple county labels. ERR-2 and CF-09 classify the admitted Class I series at reporting-system × month support. Guard the typed support rather than counting populated county labels. A useful end-to-end fixture asks for a county estimate from a system marginal and checks refusal in the normal Cab path.

```diff
diff --git a/planning/drafts/D3_waybill_roadbed_fieldbook.md b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ §11.2
-| Form 55 geography (CF-09, ERR-2) | B8 §1.4, §2 | **FACT** | Granularity contract "Class I: one county (HQ)" on `SRC-US-028` |
+| Form 55 geography (CF-09, ERR-2) | B8 §1.4, §2 | **FACT** | `SRC-US-028` admits Class I movement quantities at reporting system × month. Raw county labels remain provenance. |
@@ §11.4 Interpret
-   - Sentinel values are refused, not stored. Form 71 timetable speeds of 0 (210 rows) and 1 (132 rows) in Iowa are sentinels (B1 AN-008); they are refused with RC-213 (proposed).
+   - Preserve raw values. Classify Form 71 speed at field level using the versioned filing instructions: zero can encode no train traffic, and 1 mph is syntactically valid. Flag ambiguous extremes under AN-008 and require evidence before they constrain a speed profile. Retain the Iowa counts as a probe (0: 210 rows; 1: 132), with validation and refusal outcomes recorded separately.
@@ §11.11 GB-SRC-2
-- **Intuition.** Column descriptions are not fill patterns. A contract that states "Class I: more than one county" turns a silent error into a refusal.
+- **Intuition.** A typed Form 55 system × month measure refuses spatial use even if a new export populates more county labels. Admission of a different measurement support requires independent evidence and a versioned contract.
@@ §12.6 A5
-- Sentinels are refused (AN-008).
+- Interpret suspect source fields under §11.4 (AN-008). A flagged speed field cannot invalidate otherwise admissible crossing geometry.
@@ §13.14
-| PO-INF-7 Count vintage from history | Form 71 counts and speeds carry the date of their last content change in `vhwz-raag`, never `revisiondate`; `Restamp` revisions leave vintage unchanged | Ingest fixture with a re-stamped row |
+| PO-INF-7 Count and speed vintage | Preserve reported count collection/verification year, per-field last content change in `vhwz-raag`, and administrative revision separately. Derive freshness from the field's admitted witness. A revised form alone leaves observation freshness unchanged. | Fixtures for an unchanged verified count, a copied stale batch, a restamp, and no-traffic zero and admissible 1 mph speed reports |
@@ §13.15
-| OPEN-INF-4 (shared with OPEN-SRC-2) | Semantics of Form 71 `maximumtimetablespeed` (freight or passenger; timetable or permitted range) | Waybill lead | Field reference `6phk-249c`; FRA instructions | Treated as max(v_freight, v_passenger) with a vintage |
+| OPEN-INF-4 (shared with OPEN-SRC-2) | Which historical Form 71 vintages and records satisfy the documented speed semantics? | Waybill lead | Pin the filing instructions and field map by version. Item II.3.A reports the highest timetable speed for any movement over the crossing. Item II.3.B reports a separate typical range. Check effective vintage and actual field adherence. | Point-local maximum over applicable train types, with service type and vintage uncertainty carried into the likelihood |
```

```diff
diff --git a/planning/drafts/D4_testtrack_yardcheck.md b/planning/drafts/D4_testtrack_yardcheck.md
@@ §14.4 Forward observation operators
-| Form 71 current and history | Sample at crossings and render count, speed, track and signal fields with the reported support. Draw a fresh report, a copy block or a stale vintage batch. Emit history and revision-only updates as distinct events. | Report age, copied counts, speed semantics, missing values and field errors limit what a row says about the crossing and adjacent segments. | E082; B4:270–274, 320–338, 773 |
+| Form 71 current and history | Sample at crossings. Render the reported count year, highest timetable speed across applicable movements, separate typical speed range, track and signal fields. Exercise fresh reporting, independent verification without a changed count, copied stale batches and administrative restamps. | Preserve value-change and verification history separately. Reporting support and field errors bound what transfers to adjacent segments. | E082; FRA Form 71 instructions, Part II; B4:270–274, 320–338, 773 |
```

Apply the same interpretation to the §11.4 drift row, the §13.3 speed row, the §13.4 vintage model, and the sentinel clause of `GATE-NET-PT`.

## 7. Compile Fieldbook constraints from jurisdiction-specific rule packs

**Verified rule correction.** Under §236.0(c)(2), a qualifying block signal system or an FRA-approved, applicable PTC system satisfies the modern rule at the stated freight and passenger thresholds. A signal-type string or PTC inventory flag alone cannot establish those predicates. Under §236.0(d)(2), the exception requires approved continuation with a qualifying legacy system. The `Option<InstrumentRef>` exception is currently able to represent a purported legal branch without approval. Both clauses have historical versions. §213.9 gives a useful class implication within its scope, including an excepted-track case that an ordinal class floor must handle. [49 CFR §236.0](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-236/section-236.0), [49 CFR §213.9](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-213/subpart-A/section-213.9).

Canada has its own track safety and operating rules. Mexico’s NOM-003-ARTF-2023 provides a separate track classification standard with an explicit scope, including exclusions for certain installation and urban rapid-transit track. Use §26 applicability and the dated local rule pack before compiling a predicate. This makes three-country inference possible while leaving unverified regional controls as scenario axes. In the US, preserve B8’s required exception fixture and keep approval evidence distinct from an explanation for a Form 71 discrepancy. [Transport Canada track safety rules](https://tc.canada.ca/en/rail-transportation/rules/2022-2023/rules-respecting-track-safety), [Transport Canada operating-rule versions](https://tc.canada.ca/en/rail-transportation/publications/rules), [Mexico’s definitive NOM-003-ARTF-2023](https://dof.gob.mx/nota_detalle_popup.php?codigo=5727455).

```diff
diff --git a/planning/drafts/D3_waybill_roadbed_fieldbook.md b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ §13.1
-- **DESIGN. Rules are one-sided hard constraints, not readings.** Speed implies a minimum track class (§213.9). Speed implies signals *or* PTC (§236.0(c)(2)). Speed of 80 mph or more implies PTC, subject to the §236.0(d)(2) exception. "Slow" never implies "dark" (B4 EV-013; H-006).
+- **DESIGN.** Compile one-sided obligations for the applicable jurisdiction, date, track and operation. The obligation is Rule evidence. Its application to an actual span carries the evidence status of the premises. A speed report alone establishes no particular control method.
@@ §13.5
-The constraints bind the **latent authorized configuration**, not the source fields. A field that contradicts a constraint is explained by an exception channel or an error channel. Each channel's rate is estimated, and each member records which channel it used.
+The constraints bind the latent authorized configuration under a pinned §26 regime. Resolve applicability before evaluating a constraint. Keep source-error explanations separate from legal permissions. Canada and Mexico use their own admitted rule versions, including Canadian track safety rules and Mexico's NOM-003-ARTF-2023 on its applicable support. A missing rule or evidence of applicability leaves an explicit gap. An explicitly synthetic scenario may supply its own declared regime.
@@
-| HC-1 (was B4 HC-1) | q_s ≥ q_min(v_freight) and q_s ≥ q_min(v_passenger), from the §213.9(a) table: Class 1 10/15, Class 2 25/30, Class 3 40/60, Class 4 60/80, Class 5 80/90 mph (B4 EV-013) | Field error on the speed observation | Gives a Verified · Rule *lower* bound on class. The upper side stays Estimated |
-| HC-2 (was B4 HC-2) | v_freight ≥ 50 or v_passenger ≥ 60 ⇒ c_s ∈ {CTC, ABS, cab} ∨ PTC (§236.0(c)(2)) | PTC-only territory (inside the rule); speed semantics; field error | Converse forbidden: signals at low speed are legal |
-| **HC-3 (amended per C-B4-03)** | v ≥ 80 ⇒ PTC ∨ **Exception236d2** (§236.0(d)(2)) | The §236.0(d)(2) exception (B7 describes it as a continuation-approval exception). The fixture reads its exact text from the eCFR snapshot (OPEN-INF-3) | B4:879 omitted the exception. PO-INF-2 tests it |
+| HC-1 (was B4 HC-1) | Apply the §213.9 table to covered US track and train categories, including the distinct excepted-track case. Route out-of-table speeds to the applicable rule pack or an explicit unsupported state. | Speed observation errors are likelihood terms. | A class implication carries the support and evidence of the authorized-speed premise. |
+| HC-2 (was B4 HC-2) | On the applicable §236.0(c)(2) regime, freight ≥ 50 mph or passenger ≥ 60 mph requires a qualifying block signal system or an installed FRA-approved PTC system meeting the subject speed and operating conditions. | Model uncertainty about the premises in the observation layer. | The generic presence of signals or PTC supplies no proof of qualification. |
+| **HC-3 (amended per C-B4-03)** | On the applicable §236.0(d)(2) regime, a permitted speed ≥ 80 mph requires installed, operational Subpart I PTC or an applicable FRA continuation approval with the required compliant cab signal, automatic train stop or automatic train control system. | A record-use continuation branch requires an admitted approval and compatible system evidence. | Earlier regimes use their own rules. PO-INF-2 tests the continuation branch and scope. |
@@ §13.5 ExceptionChannel
-    Exception236d2 { instrument: Option<InstrumentRef> },
+    Exception236d2 { instrument: InstrumentRef },   // Rule Book validates applicability and compliant system evidence
@@ §13.14
-| PO-INF-2 Rule fixture with §236.0(d)(2) (C-B4-03) | v ≥ 80 with no PTC and an authorized exception is feasible; without the exception it is infeasible; v_freight ≥ 50 unsignalled with PTC is feasible; ≤ 25 mph signalled is feasible | Fixture battery against the pinned eCFR snapshot |
+| PO-INF-2 Rule applicability and §236.0(d)(2) (C-B4-03) | Test boundary speeds, historical versions and out-of-scope track. Distinguish installed from operational and approved PTC. Require matching continuation approval and system evidence. A Canadian or Mexican case cannot inherit a US obligation from an equal speed. | Fixture battery against dated §26 rule snapshots; reject a planted missing approval and an approval outside the case's scope |
```

Update `OPEN-INF-3` to ask for evidence of applicable continuation approvals on candidate supports. Keep the estimated mixture in §13.4 as an observation model. `GB-INF-2` should retain its bounded residual even with an updated public PTC list because presence alone does not establish approved applicability, train-category semantics, or the field error rate.

## 8. Certify identification and sampler feasibility separately

**Architecture.** A local search that fails to find a perturbation can still miss a disconnected feasible configuration. A fixed-order truncated sampler has a different problem: an early draw can leave no feasible completion, and sequential truncation can change the target distribution even when all survivors pass the constraints. Feasibility, certification of the functional, and adequacy of the sample need separate receipts. §21.4 already has the right identification semantics. Fieldbook should use them directly. The F-ID-3 wording also needs a true contrast: exchanging two equal, otherwise indistinguishable sidings can leave both physical positions unchanged. Give candidate worlds different physical positions with equal released observations and aggregate counts.

For the agent, the result should be actionable. Return a certified bound or a paired witness, the decision interval where it matters, and the least demanding eligible measurement that could distinguish the alternatives. §24 already owns the valuation of that measurement. Keep scenario-only axes visible for sensitivity work and carry a scoped gate admission for any record use. Kappa remains a warning about model contraction. A sampler or search budget failure yields `Unresolved`, which keeps the experiment running without granting the output evidence it has not earned.

```diff
diff --git a/planning/drafts/D3_waybill_roadbed_fieldbook.md b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ §12.14
-- **KILL-NET-4 (estimates).** An attribute family has κ > 0.8 on its holdout. Action: it is a scenario axis only (§13, PO-INF-3).
+- **KILL-NET-4 (estimates).** A claimed estimate fails its registered scope's identification or predictive-use requirement. Action: expose a supported rollup, bounded state or scenario axis (§13, PO-INF-3). κ > 0.8 is an investigation trigger with no independent authority over identification.
@@ §13.7
-1. **Likelihood-only and prior-assisted contraction are reported separately.** For each requested functional φ (the siding count on a segment, the control method on a span, siding-miles on a subdivision), compute two shares: δ_lik with a weak reference prior, and δ_total with the grammar prior. Their difference is reported as the prior-assisted share (PO-INF-5).
-2. **Feasible-perturbation (null-space) check.** Search for configurations Z′ that satisfy every hard constraint, have log-likelihood within ε_L of the best member (TARGET ε_L = 0.5 nat, recalibrated on Test Track), and change φ by more than its reporting resolution. Search over admissible model forms (grammar variants, error-model variants). If such a Z′ exists, φ is **not identified**, whatever its contraction.
+1. **DESIGN.** Report contraction under the named reference and grammar priors as sensitivity diagnostics. Identification uses §21.4's likelihood-compatible set for the delivered evidence. Freeze the tolerance, reporting resolution and admissible forms before confirmation.
+2. **DESIGN.** Within each admitted model form, profile the functional over the compatible set with its own likelihood reference and nuisance parameters. Union certified ranges across forms. A counterexample proves ambiguity. A point-like report requires a certified enclosure, valid structural certificate or exhaustive finite check at the requested resolution. A budget stop or incomplete search returns `Unresolved` with the available bounds and gap.
@@
-| F-ID-3 swapped sidings (new) | Two sidings of equal length swapped between two halves of a single-track segment, with identical point observations and the same HC-4 capacity likelihood | Siding *positions* are not identified; segment siding count and length are reported |
+| F-ID-3 shifted sidings (new) | Two feasible configurations with different siding positions, equal counts and lengths, and the same delivered observations. Verify equivalence in every admitted observation operator for this fixture. | Siding positions remain unidentified and the certified aggregate is returned. An independent located observation separates the configurations in the positive control. |
@@ §13.8
-    record_eligible: bool,                         // false for JointGrammar until GATE-INF-H2H passes
+    admission: Option<ScopedAdmissionRef>,        // evaluator receipt for method, estimand, regime, lane, evidence cut and intended use
@@
-- `record_eligible` is computed from the gate register, never set by a recipe. Train Sheet runs marked `record` refuse ensembles with `record_eligible = false`. Research runs may use them with the label `stack: joint (active)`.
+- Resolve admission against the gate register and current requested scope. The unpromoted joint stack remains available to labelled research. Fieldbook/Cab return the identification state, uncertainty or ambiguity witness, a robust rollup if available, and a typed evidence repair that Train Order can price (§24, §31).
@@ §13.9
-4. **Joint feasibility.** Draw configurations attribute by attribute in a fixed order (main tracks → speed → class → control → sidings). Truncate each draw to the set feasible under HC-1, HC-2, HC-3 and HC-5 given the earlier draws, recording the exception channels used. Resample to K members. This makes every member feasible without coupling to traffic.
+4. **Joint feasibility.** Use ordered draws as proposals with explicit proposal and target definitions. Check every complete configuration, including carrier aggregates, with an independent checker. Handle a dead end with a declared bounded retry or backtrack. Account for proposal weighting when claiming a posterior. Report feasibility failures, effective sample size before resampling and unique-member counts. On inadequate support or computation, return a typed unresolved ensemble status or labelled scenario configurations.
@@
-- **Coupling.** HC-4 couples Z to the traffic field owned by §21 (B4's `frr-flow` is not a spine crate; see the drafter notes). Blocked Gibbs alternates between Z | traffic and traffic | Z, for 2 rounds (TARGET).
+- **Coupling.** HC-4 couples Z to the §21 `frr-flow` traffic field (ID-36). Two blocked updates are an M2 rehearsal budget. Treat record-use posterior claims as contingent on approximation diagnostics against an enumerated small case and a higher-budget reference. Check decision sensitivity and return unresolved where the declared budget cannot support the requested accuracy.
```

Carry the revised certificate and diagnostic meanings into `PO-INF-4/5`, `GATE-NET-IDENT` and §21’s consumer contract. Replace the remaining `record_eligible` shorthand in §13 with a scoped admission lookup.

## 9. Make Fieldbook promotion depend on what the holdout can observe

**Experimental design.** The M4 comparison uses a NAIP audit to score usable siding length, control method, track class, and decision regret. The imagery can provide visible geometry at its acquisition vintage, subject to an audit. It does not by itself observe clearance between fouling points, an operative control regime, or the outcome of building a siding. Likewise, NAIP labels and OSM detection comparisons have distinct roles, and an OSM-conditioned evaluation inherits the ShareAlike read-set. Define the observation label and eligible cases before any candidate is scored. Use independent dated public instruments or eligible partner evidence where available. Score counterfactual regret against the sealed evaluator and label it model-conditional when no independent outcome reference exists.

Select common cases before candidate output to prevent an arm from winning by withholding difficult predictions. Keep the lowest-baseline rule and estimate paired uncertainty at the group level. A promotion can apply to a measured attribute, regime, lane and decision scope. The M2 rehearsal and M4 real-regime test stay in place under ID-34. Apply campaign spending to adaptive attempts through the same claim, even when a holdout rotates. Duplicate upstream records can cross source IDs, so keyed slice disjointness alone is insufficient.

```diff
diff --git a/planning/drafts/D3_waybill_roadbed_fieldbook.md b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ §11.3
-- `RolePlan.assignments` may not give one (source, slice, regime) two roles. A RolePlan is immutable once a Validate-role slice has been read under it. A changed plan is a new method version.
+- Before any fitting or validation read, freeze role assignments over resolved observation keys, revisions, declared upstream lineage, and group/buffer closure. Mirrors, copies, corrections and material report derivatives stay in the same partition for the tested estimand. The evaluator logs access for each role. A changed plan is a new method version under the same claim campaign where the tested claim persists.
@@ §11.11
-- **Equation.** With k uncorrected looks at one holdout, P(false pass) ≈ 1 − (1 − α)^k. With α_i = α / [i(i+1)], the total is Σ α_i ≤ α.
+- **Equation.** With k independent level-α looks, P(at least one false pass) = 1 − (1 − α)^k. For adaptive confirmation, require a valid test at each committed look given its history, with α_i = α / [i(i+1)] and Σ α_i ≤ α.
@@
-- **What would flip it.** Sources change so often that manifests must be redrawn every quarter. Each redraw starts a fresh budget and spends holdout capacity.
+- **What would flip it.** Frequent source revisions consume holdout capacity. Rotate to untouched groups under the same claim campaign and spending index. If freshness or independent support cannot be proved, use the result for discovery.
@@ §13.11
-- **Truth.** A NAIP desk audit, stratified random over subdivision-segments and **grouped by county or corridor** (C-B4-03). It is not drawn from Form 54 locations. It is sealed: Validate role, readable only by the scoring harness.
+- **References.** Seal a stratified desk audit grouped by county or corridor and drawn independently of Form 54 locations. Register each label's support, vintage, visibility and error. Use imagery for visible geometry where the audit substantiates it. Score usable extent, class or control only where an independent applicable record supports that label. Use jurisdiction-appropriate admitted references for Canadian or Mexican strata. Record counterfactual regret from Test Track and reference replay as model-conditional, separately from real holdout results.
@@
-- **Rule.** J replaces the baseline as object of record only if all of the following hold:
+- **Rule.** J earns scoped admission only when all applicable tests below pass for the registered estimand, regime, lane and use. Freeze eligibility and common cases from the sampling frame before unsealing. Record every arm's refusals and missing outputs under a predeclared penalty or minimum issuance rule. A missing reference or unpowered comparison leaves the scope unresolved.
@@
-  - its decision regret is lower than the best baseline's, with a one-sided 90% bound excluding zero (TARGET);
+  - its decision regret is lower than the best eligible baseline's, with a one-sided 90% bound excluding zero (TARGET). Use paired group-level contrasts and account for baseline selection and repeated adaptive looks. State the decision reference and the resulting claim type;
@@
-- **On fail.** KILL-INF-1.
+- **On fail.** KILL-INF-1 keeps the baseline for the affected scope. A real holdout pass for visible geometry carries only that evidence. A higher-fidelity decision claim needs its own decision-use receipt.
```

In `GATE-INF-SIDING`, compute OSM detection precision only in the ShareAlike evaluation scope. Open-lane siding coverage can use eligible independent imagery without consuming the OSM detection result. Align `GATE-INF-H2H` in §40 and `WP-56` in §44 with scoped admission.

## 10. Version span coordinates and verify coverage per source arc

**Correctness.** `SpanRef` is called versioned but carries no geometry version. Reusing a `LinkId` across a realignment can silently move a crossing, restriction, or maintenance obligation when the same offset is resolved against new geometry. Preserve stable identity and pin the geometry coordinate system on every persisted reference. Transfer through an explicit overlap map, retaining possible successors and claiming exact conservation only for quantities whose support is truly repartitioned. Use canonical-direction rules for closed links and a test where a span crosses the circular seam.

The current coverage check is a summed length equality. A duplicate footprint can offset a gap elsewhere. Measure the union and multiplicity of intervals per source key. Where two source datasets cover the same geometry, account for each parent source separately while checking unique routed geometry in the projection. DR-1 also needs an independent precision denominator appropriate to its bound. With zero failures in 200 independent cases, the exact one-sided 95% upper binomial bound is \(1-0.05^{1/200}\), about 1.49%. Zero in 299 gives just under 1%. Correlated cases or observed false joins need a different design or a larger audit. This matters because an early freeze exports the cost of false joins to every downstream user.

```diff
diff --git a/planning/drafts/D3_waybill_roadbed_fieldbook.md b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ §12.5
-pub struct Footprint { key: SourceKey, s0: LengthMm, s1: LengthMm, reversed: bool, match_q: MatchQuality }
+pub struct Footprint { key: SourceKey, source_range: SourceMeasureRange, s0: LengthMm, s1: LengthMm, reversed: bool, match_q: MatchQuality }
@@
-pub struct SpanRef  { link: LinkId, s0: Measure, s1: Measure, track: TrackSlot }  // a versioned physical span (CF-01)
-pub struct PointRef { link: LinkId, s: Measure, track: TrackSlot, side: Option<Side> }
+pub struct LinkVersionRef { link: LinkId, geometry_version: GeometryVersionId }
+pub struct SpanRef  { link: LinkVersionRef, s0: Measure, s1: Measure, track: TrackSlot }
+pub struct PointRef { link: LinkVersionRef, s: Measure, track: TrackSlot, side: Option<Side> }
@@ §12.6 A1
-7. **Coverage.** Compute coverage as Σ footprint lengths over the projected carrier against Σ source arc lengths, by country and NET class, independently of NARN parity (PO-NET-13).
+7. **Coverage.** For every in-scope source arc, check the projected carrier's source-measure interval union and duplicate multiplicity. Report gaps, ambiguous overlaps and covered source length by country and NET class. Measure routed geometry separately. An uncovered interval cannot be compensated by another arc's duplicate footprint (PO-NET-13).
@@ §12.6 A2
-6. **Span transfer.** Claims on a split parent move to its children by span remapping. Extensive quantities are conserved to 1 mm (PO-NET-4). CRN keys use `(lineage_root, measure bucket)`, not `LinkId`, so draws on unaffected spans stay paired (PO-NET-11, B1 §9.2).
+6. **Span transfer.** Keep the old claim and its versioned support. Derive successor mappings with source and target intervals, direction, residual and confidence. Preserve unresolved alternatives. Repartition extensive values only under an admitted measure or allocation rule, with quantity-specific conservation units. Treat resurvey length changes as geometry revisions. Key paired draws on a canonical predecessor coordinate or equivalent stable entity key on uniquely mapped support and report partial pairing elsewhere (PO-NET-11).
@@ §12.14
-| **PO-NET-13 Carrier coverage (C-B1-02)** | `CarrierCoverage.covered_mm = source_arc_mm` for in-scope arcs, computed on the projected carrier; checked separately from NARN-parity | Receipt check; a fixture where parity passes and coverage fails must fail the gate |
+| **PO-NET-13 Carrier coverage (C-B1-02)** | Every in-scope source interval has projected coverage with accounted multiplicity. Measure coverage independently of NARN parity. | Plant equal-length duplication and omission, an arc reversal, a seam-crossing loop span and a same-ID geometry revision. Historical offsets remain stable and the coverage mutants fail. |
@@
-| GATE-NET-IDFREEZE (new, DR-1) | After the second release-pair replay; not before M2 | Replay covers delayed changes, splits, closed components and geometry edits; false-join rate on F-LIN-3 ≤ 0.5% with one-sided 95% upper bound ≤ 1%; F-LIN-1…6 green | Keep `IdContract::InternalOnly`; replay the next pair |
+| GATE-NET-IDFREEZE (new, DR-1) | After the second release-pair replay; not before M2 | Replay covers delayed changes, splits, closed components and geometry edits; F-LIN-1…6 green. The pre-registered independent precision audit meets the ≤ 0.5% point and ≤ 1% one-sided 95% upper false-join targets at the scope of the external contract. Report grouping, unresolved matches and the eligible denominator. | Keep `IdContract::InternalOnly`; replay the next pair or extend independent labelling |
```

Update `PO-NET-4` to distinguish exact repartition from measurement changes, and bind Section Gang and Train Sheet’s existing mapping interfaces to the geometry-version reference.

## 11. Keep licence custody, refusal basis, and publication policy distinct

**Correctness.** `NoExplicitLicence` maps straight to Private, whereas LIC-1 says missing licence evidence implies quarantine. A Private directory controls custody. It supplies no permission to acquire, use, or redistribute an artifact. Likewise, “Open → Anything” can be read as bypassing §37 output decisions. Keep three independent answers: acquisition and internal-use eligibility, physical custody and allowed readers, and publication eligibility. Two separate Private scopes are separate reader populations. A join including both must have authorization for the producer and all permitted recipients under both sets of terms.

For R008/MF-15, retain `RC-210` in the single registry and attach a typed basis with an applicable clause or project policy and a decision reference. OD-06 remains a separate, configurable output-publication decision. Keep the reserved terminal LIC-9 census narrowly capability-scoped and make its exception explicit in `PO-NET-9`. A useful negative control gives a producer a restricted capability it never uses, then verifies that its output still cannot cross into Open.

```diff
diff --git a/planning/drafts/D3_waybill_roadbed_fieldbook.md b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ §11.3 Licence
-    NoExplicitLicence,                  // e.g. Quorum GMODS (R5 §5) => Private(Internal)
+    NoExplicitLicence,                  // restricted custody pending documented terms and acquisition/use decision
@@
-    admissibility: Admissibility,       // COMPUTED from licence x deny-list x LIC-9 x OD-06; never hand-set
+    admissibility: Admissibility,       // computed from acquisition and use policy, source terms, and source filters
@@ §11.6
-| **Open** | US federal public domain; OGL-Canada; StatCan Open; CC BY 4.0 (ATTRAPI, Iowa DOT, Source Cooperative HIFLD mirror) | `store/open/` | Anything, with the attribution strings carried in the product | — |
+| **Open** | Admitted public-domain, OGL-Canada, StatCan Open and CC BY 4.0 inputs with release-specific evidence | `store/open/` | Eligible outputs with applicable attribution, obligations and output-policy checks | — |
@@
-| **Private** | Partner data-use agreements; sources with no explicit licence (Quorum GMODS) or unchecked terms (Amtrak GTFS, B4:1144) | `store/private/<scope>/` | Never public | No partner data until OD-11 |
+| **Private** | Partner DUA or other documented internal-use basis. Review Quorum GMODS and Amtrak GTFS before internal admission. | `store/private/<scope>/` | Internal within the authorized recipient scope | No partner data until OD-11 |
@@
-| LIC-3 | **Taint by read-set.** An artifact's taint is the join over what the producing principal could read: a recipe's declared input manifest, an agent session's capability set, or a human attestation session's visible layers. This covers comparison and selection influence (B1 EV-013, OSMF guideline W8). | `taint_of(ReadSet)`; PO-SRC-2 |
+| LIC-3 | **Taint by read-set.** Join over what the producing principal could read. Pin recipe, agent and human-session capabilities to the actual stores and Private scopes. Include comparison and selection influence. For multiple Private scopes require an authorized producer and recipients permitted by every applicable scope. | `taint_of(ReadSet)`; PO-SRC-2; mixed-scope receipt test |
@@ §11.7
-Every exclusion is enforced at registration (RC-210) and at least one further point. Each deny class has a fixture that tries to register a matching source and must fail (PO-SRC-3).
+Enforce source exclusions at registration with RC-210 and at the named additional boundary. Attach one or more typed bases: legal, contractual, proprietary or project policy. Each basis cites the operative clause, terms or policy revision and an authorized repair where one exists. An unchecked legal basis stays explicitly unresolved. Enforce OD-06 independently on outputs, including Open-derived outputs. Test each source deny class at ingress and each publication policy at export (PO-SRC-3; MF-15; ID-48).
@@ §12.14
-| PO-NET-9 Admissibility | No Excluded or Quarantined input appears in any artifact's read-set; LIC-9 tags never reach a claim | Manifest check |
+| PO-NET-9 Admissibility | Ordinary recipe read-sets exclude quarantined inputs. Only the explicitly named LIC-9 census can read its quarantined fields and emit the authorized, terminal count report. Excluded inputs reach neither path. | Manifest check and a capability mutation that tries to feed the census or a quarantined field into an ordinary recipe |
```

§31’s registry should own the refusal field schema. §37 should own the separate publication decision. In §11.7, align the GTFS and Railinc rows with documented internal-use admission and keep the OD-06 owner choice and existing hard exclusions.

## 12. Make R-1 mileage parity compare equivalent reporting scopes

**Domain.** §12 adds `Own` or `Operate` link-miles and compares the union with R-1. Ownership, operation, multiple track, and reporting scope are different denominators. The cited 22,925 mi BNSF cell is specifically identified in B4 EV-018 as Schedule 700 line 11, “Total 1 and 1J,” miles of road. It is not the entirety of all classes or track mileage. Filed forms include road, second and other main, passing/crossover/turnout and switching columns, and can include Canadian mileage. Keep the 24,092 versus 22,925 comparison as a diagnostic. Require carrier-year filing and geography scope before interpreting the residual. The STB filing examples establish the schedule structure. B4 is the local anchor for the quoted 2025 comparison. [STB annual filings](https://www.stb.gov/reports-data/economic-data/annual-report-financial-data/), [BNSF filed R-1 Schedule 700 example](https://www.stb.gov/wp-content/uploads/2007-Annual-Report-Form-R-1s-BNSF-Railway-Company.pdf).

Reproduce each filed identity independently before comparing the twin. Carry excluded, ambiguous, and unallocated mileage as explicit residuals to make the 5% target meaningful. Two correctly offsetting state errors should still be visible. This also prevents HC-5 from applying a carrier-wide observed aggregate as a hard geometry constraint on the wrong subset or vintage. The rename to parity implements ID-40.

```diff
diff --git a/planning/drafts/D3_waybill_roadbed_fieldbook.md b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ §12.7
-**Reconciliation to R-1 702/700 (M0 wedge; spine §9).**
+**R-1 mileage parity (M0 wedge; ID-40).**
@@
-- **Method.** For each US Class I, sum Open-carrier link-miles where that party holds `Own` or `Operate` (with trackage rights counted separately), by state and in total. Compare with Schedule 702 by state and Schedule 700 for the system.
-- **FACT baseline.** NARN BNSF-owned main is 24,092 mi against R-1 700 22,925 mi (+5.1%, B4 EV-018). The residual is recorded, not forced to zero.
-- **Residual classes.** Each residual is classified as: RROWNER role ambiguity; trackage rights counted as operated; second main tracks; vintage gap; or unexplained.
-- **HYPOTHESIS.** Schedule 700 splits miles operated by ownership class (owned, leased, contract, trackage rights). If it does, the reconciliation runs per class; checked at GATE-NET-RIGHTS.
+- **Method.** Register the respondent, fiscal year-end, filing revision, schedule, row, column, operating class and geographic scope, with the schedule's instructions. First reproduce the filed arithmetic. Compare the twin at the same scope using distinct road and track-mile quantities. Keep owned, operated and trackage-rights claims in separate typed categories, deduplicating within the relevant reporting class.
+- **FACT baseline (B4 EV-018).** NARN's BNSF-owned main proxy is 24,092 mi versus 22,925 mi in Schedule 700 line 11, Total 1 and 1J, road-mile column (+5.1%). Preserve the delta and flag the support comparison for audit before qualifying the residual.
+- **Residual classes.** Carry RROWNER ambiguity, operating classes, second and other track, outside-state or foreign scope, vintage, unavailable coverage and unexplained mileage. A cause classification requires evidence and preserves the numeric residual. Report per-state residuals alongside system and absolute residuals to expose cancellation.
@@ §12.11
-- the R-1 702/700 reconciliation residuals;
+- the scope-matched R-1 702/700 parity residuals and their coverage denominators;
@@ §12.14
-| **PO-NET-16 Rights reconciliation** | Every US Class I × state cell has a Schedule 702 residual with a residual class; the system total has a Schedule 700 residual | Reconciliation report in the M0 receipt |
+| **PO-NET-16 Rights parity** | Every expected respondent × state cell has a matched Schedule 702 residual or an explicit unsupported disposition. Schedule 700 system and class cells retain their own scopes and residuals. | M0 parity receipt; plant an extra main track, foreign mileage and a wrong operating class in otherwise plausible totals |
@@ §13.5
-| HC-5 (new; was PO-NET-10 semantics) | Aggregate sums: Σ siding, crossover and turnout miles ≤ the R-1 700 total per carrier-year within tolerance; main-track miles consistent with Schedule 700 second-main totals | — | Shared with §12 |
+| HC-5 (new; was PO-NET-10 semantics) | Use the admitted §12 reporting map for carrier-year route and track totals. A hard enclosure requires compatible population, vintage, ownership/operation class and additive measure with a justified tolerance. Otherwise use the filed aggregate as a scoped observation with discrepancy. | Keep unallocated mileage and ambiguous coverage explicit. | Shared with §12 |
```

## 13. Make the EP 724 archive independently auditable and usable by cell

**Reliability and product value.** The STB notice specifies the consolidated workbook sunset. The individual-carrier and portal targets remain worth preserving because they resolve historical scope, revisions, and definitions. File hashes alone prove custody of whatever was acquired. Preserve a dated expected-file inventory and listing evidence, and verify the artifacts against it from a second retained copy. A first capture should happen before normal parser work. The project can then take a final available capture, track unavailable files, and continue to serve historical cuts even if an endpoint moves. [STB rail service data and sunset notice](https://www.stb.gov/reports-data/rail-service-data/).

Keep the 95% overlap target. Report completeness separately, including eligible primary cells, matched comparable cells, and disagreements by mirror and series. A mirror could pass with 95% agreement on a small overlap and still be unfit to substitute for complete history. A 100% matched small overlap also provides no evidence about missing primary cells. The cell receipt makes the difference explicit and lets the forecast ledger choose a successor series without bridging a reporting definition change.

```diff
diff --git a/planning/drafts/D3_waybill_roadbed_fieldbook.md b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ §11.5
-- **DESIGN.** Archive now, cross-check in the overlap window, and register retroactively. If the registry schema has not frozen yet, raw bytes are snapshotted with sha256 and a minimal manifest. When GATE-SRC-FREEZE passes, the manifests are re-canonicalized: fields are added, bytes are never altered.
+- **DESIGN.** Archive the consolidated workbook first and preserve the dated source listings, migration notice and metric definitions with the bytes. Record an expected-file manifest and a disposition for every target. Capture later available revisions through the deadline as separate acquisitions. Keep a second authorized copy and verify restore by hash against the independently retained manifest. Attach the frozen-schema interpretation afterwards without changing the acquisition record.
@@
-- **Mirror equivalence is cell-level.** A mirror counts as a substitute only for keys where it is cell-equal to the primary. Matching titles prove nothing (B4 §9.8).
+- **Mirror equivalence is cell-level.** Register reporter, metric definition and units, terminal identity, reporting week and comparable revision cut. Per mirror and series report eligible primary keys, comparable matched keys, equivalent cells, disagreements, withheld or missing values and discontinuities. Keep the ≥ 95% overlap target. Admit substitutes only for demonstrated equivalent cells at the approved cut. Preserve missingness and start a separate series when a successor definition changes.
@@ §11.12
-| GATE-SRC-EP724-ARCHIVE (was the archive half of B4 GATE-B4-EP724-XWALK) | Week 0; deadline **2026-12-31** | Every target of §11.5 snapshotted with sha256 and listed in the archive manifest | Record `Lost{…}`; every EP 724 product cites the gap |
+| GATE-SRC-EP724-ARCHIVE (was the archive half of B4 GATE-B4-EP724-XWALK) | Week 0; deadline **2026-12-31** | Every §11.5 target has an expected-file disposition. A complete pass requires every target snapshot, listing evidence and verified restore from the second copy. | Record and surface `Lost{…}` and other gaps with reason. Admitted captured history remains usable at its recorded support. |
```

## 14. Close the synthetic qualification loopholes

**Test design.** §14.6 chooses nominal 90% intervals. §40.3.4 says 80% for the same acceptance band of 80–97%; §21 has a separate nominal-80% diagnostic. Use §14’s stated nominal level for the broader ≥200-world campaign and retain §21’s distinct diagnostic. A second problem is selective issuance. In an illustrative 200-world test, a model can issue 20 intervals and cover 18, giving 90% conditional coverage and only 9% of eligible worlds with a covered interval. Freeze issuance and useful-width requirements alongside conditional coverage and score the deliberate ambiguity stratum separately. Refusals remain valuable in that stratum. For matched synthetic worlds on one source-derived geometry, cluster uncertainty at the shared geographic or lineage unit when drawing a conclusion across geometries. A new seed adds a conditional replicate on that geometry.

Sealing also needs an enforceable fit/evaluation separation. Commit the campaign’s seed or derivation policy before candidate submission, commit the roster before outputs, and verify any retired replay against the recorded commitments. Hold candidate-visible progress constant through an authorized delivery boundary. This closes paths in which diagnostics, terminal statuses or replacement draws let the evaluator or candidate select a favorable subset. The existing §28 campaign remains the source of spending semantics.

```diff
diff --git a/planning/drafts/D4_testtrack_yardcheck.md b/planning/drafts/D4_testtrack_yardcheck.md
@@ §14.4 Seeds, sealing and rotation
-3. **DESIGN** · For confirmation, the evaluator holds the family seed material. Commit the candidate, baseline, task, rule,
-   strata, cluster count and budget before deriving fresh worlds. Bind the draw to the campaign and committed request index.
-   Record opaque commitments to the manifests, namespaces, observation bytes and truth roots.
+3. **DESIGN** · The evaluator commits the campaign seed derivation policy, evaluator build and sealed seed commitment before candidate intake. Commit the candidate, baseline, task, rule, strata, cluster count and budget before deriving the roster. Commit the roster before scoring. Bind commitments to the campaign and request index, with evaluator-held secret material. A retired audit verifies the derivation and enrolled cases against the commitments.
@@
-   Pair candidate and baseline within world addresses. Treat the railroad world as the independent cluster. Replays and
-   repeated episodes test conditional variability and reproducibility. They add no independent worlds to the denominator.
+   Pair candidate and baseline within world addresses. Count independent generated railroad worlds for the generated battery. For inference claims across geographies, account for repeated worlds on the same source geography or topology lineage as grouped conditional replicates. Report the independent grouping and episode denominators separately.
@@ §14.5
-address and adds no sample. Resampling rules for invalid generation are frozen and recorded. Legitimate poor service,
-infeasibility and insolvency stay in the enrolled sample.
+address and adds no sample. An evaluator-side, frozen validity rule determines any replacement independently of candidate performance, with the original attempt and reason retained. Candidate timeout, malformed output, legitimate poor service, infeasibility and insolvency stay in the enrolled sample under their registered outcomes.
@@ §14.6
-Pre-register required regimes and their minimum independent cluster counts or power plans. Preselect one primary target
-per eligible world for each tested regime. Report hits, scored and enrolled world counts, eligibility, missingness, refusals,
-interval width and sampling uncertainty per regime, along with the overall result.
-Required regimes must clear the band on their own declared support. Unpowered support stays unqualified.
+Pre-register required regimes, independent cluster counts or power plans, one primary target per eligible world, minimum interval issuance in the identifiable stratum, and a decision-relevant width or proper-score criterion. Report conditional coverage, covered intervals divided by all eligible cases, issuance, width, score and cluster uncertainty. Score refusal and supported rollups separately on deliberately ambiguous cases.
+Required regimes must clear the band and their registered issuance and usefulness criteria on their own support. Unpowered support stays unqualified. A mutation that selectively suppresses difficult cases or returns vacuously wide intervals must fail.
@@ §14.9
-| GATE-GEN-COVERAGE | **TARGET** · Known answers on ≥200 independent worlds, coverage 80–97% at the registered scope, with regime-level denominators and refusal accounting (§14.6). | M1, before segment-flow claims |
+| GATE-GEN-COVERAGE | **TARGET** · Known answers on ≥200 distinct worlds with declared independent clustering. Nominal 90% intervals achieve 80–97% coverage, required issuance and decision usefulness at each registered identifiable scope (§14.6). Report refusal and ambiguity outcomes separately. | M1, before segment-flow claims |
```

Update §40.3.4 to nominal 90% and keep the §21 nominal-80% diagnostic. Add the selective-issuance and width fixtures to the owning `PO-GEN-6`/coverage receipt. The single fix cycle under `KILL-YC-2` should use an untouched confirmation batch and the same registered criteria.

## 15. Make Part III’s dependency and topology contracts implementable

**Architecture.** Part III calls every number crossing a section boundary a `Claim`. That would pull epistemic wrappers into integer kernel events and configuration plumbing, where §15 and §32 already own typed values. Keep claims on governed evidence, results and material assumptions. Carry their provenance through immutable manifests for working values. Similarly, the arrows show data flow, while §35 owns the Cargo DAG. Fieldbook calling Yard Check identification, Yard Check consuming Fieldbook results, and Test Track consuming the grammar can be wired with immutable inputs and evaluator orchestration. Cargo can then enforce direction without changing subsystem ownership. Mining’s Strata and Touchstone establish the useful pattern of regenerable evidence views and separately declared measurement supports. [FrankenMining §13](/Users/jemanuel/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:1645), [FrankenMining §20](/Users/jemanuel/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:3944).

**Topology.** The synthetic Open micro view derived from a real meso carrier is useful, but §12 explicitly calls it a gym benchmark input and §14 requires generated topology for blinded qualification. Record whether the topology inherits real adjacency, separately from whether its hidden state is synthetic. In the inference battery, vary the truth mechanism independently of topology, so a different generator cannot earn independence merely by using a different graph. Retain the generated transfer battery and keep the policy eligibility rules from CF-04. Put the forward renderer’s ownership in §14 and Yard Check’s inverse observation machinery in §21. §43.5 currently describes the forward observation contracts as owned by §21.

```diff
diff --git a/planning/drafts/D3_waybill_roadbed_fieldbook.md b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ Part III subsystem table
-| 15 | **Train Sheet** | Authoritative mesoscopic integer-tick DES kernel, with the T0 screens and **Timetable** (§15.x, the micro running-time and headway compiler) | `frr-kernel`, `frr-maxplus`, `frr-macro`, `frr-micro` |
+| 15 | **Train Sheet** | Authoritative mesoscopic integer-tick DES kernel, with the T0 screens and **Timetable** (§15.13, the micro running-time and headway compiler) | `frr-kernel`, `frr-maxplus`, `frr-macro`, `frr-micro` |
@@
-| 21 | **Yard Check** | Calibration, identifiability and the truth signal | `frr-recon` |
+| 21 | **Yard Check** | Calibration, identifiability, traffic-field ensembles and the truth signal | `frr-flow`, `frr-recon` |
@@ Part III cross-section rules
-1. **DESIGN.** No section redefines a type that another section owns. Where one consumes another's type, it sketches only the fields it reads and marks them "owned by §N" (spine §10).
-2. **DESIGN.** Every number that crosses a section boundary is a Claim (§8, Gauge) with an evidence class, a color scoped to estimand × support × vintage × evidence role (CF-05), and a licence taint (§11).
+1. **DESIGN.** Import or reference each type from its named owner. Diagram arrows show data flow. §35.2 owns permitted Cargo dependencies. Put two-way study orchestration above the pure contracts and check model, fit, generator and scorer edges in the workspace DAG.
+2. **DESIGN.** Represent decision-facing evidence, material assumptions and product results as Gauge Claims (§8), with CF-05 scope and §11 licence taint. Use the owning typed quantities for events, counters and algorithm inputs. Bind those working values to their evidence and versions through the enclosing manifest or receipt.
@@ §12.6 A8
-- The Open micro projection for gym benchmarks is synthetic, generated by `frr-gen` (§14) from Open meso facts and the Fieldbook grammar (§13).
+- The Open synthetic micro projection may inherit admitted real meso connectivity for discovery and inference benchmarks. Its receipt preserves that lineage. The blinded policy benchmark uses §14's separately generated topology and an Open parameter lineage qualified for its task and audience.
@@ §13.10
-| §14 Test Track | (a) The baseline and grammar parameters as **one** generator family; (b) source error-model parameters for the source simulators | Circularity guard: Fieldbook is validated on worlds from the *other* topology family and from perturbed or hand-specified grammars (CF-04 two families), with B4's mandatory misspecification variants, e.g. OSM p_det correlated with density (B4 §9.6) |
-| §21 Yard Check | `IdentReport`; error-model rates; the HC-4 coupling interface; traffic-field samples in return | `frr-recon::ident` owns the δ procedure |
+| §14 Test Track | Versioned baseline or grammar parameters for a matched-mechanism control and source-error parameters for selected renderers | Cross topology lineage with mechanism independence. Include evaluator-owned mechanisms on dated real-carrier topology and separately generated transfer worlds. Shared grammar and altered topology alone earn a matched-model known answer. |
+| §21 Yard Check | Typed likelihood/constraint inputs, `IdentReport`, error-model receipts and traffic-field samples | `frr-recon::ident` owns identification and `frr-flow` owns the traffic-field estimator. The study runner composes them with Fieldbook using frozen inputs and outputs, without mutual Cargo dependencies. |
```

```diff
diff --git a/planning/drafts/D4_testtrack_yardcheck.md b/planning/drafts/D4_testtrack_yardcheck.md
@@ §14.3 TopologySpec
 pub enum TopologySpec {
     NarnInference {
         snapshots: Vec<SnapshotId>, // §11
         segmentation: SegmentationId, // §12
         footprint: FootprintId,
     },
     Generated {
         grammar: TopologyGrammarId,
         parameters: TopologyParameterCardId,
     },
 }
+
+// Admission binds the topology family and its transitive lineage to WorldUse.
+// Synthetic hidden state does not change the lineage of a real-carrier footprint.
+// Resolve report, trait and RNG types from their owners. Train Sheet owns DrawKey (ID-46).
@@ §14.3 RNG
-pub struct DrawAddress {
-    world: WorldAddress,
-    stream: StreamId,
-    entity: StableEntityKey,
-    ordinal: u64,
-}
+// WorldAddress identifies a draw for Test Track custody. Use the shared
+// Train Sheet DrawKey contract for keyed simulation randomness (§15.10; ID-46).
```

Synchronize `BET-6` so cross-family ranking is a robustness diagnostic and CF-04 eligibility remains explicit. Register `frr-flow` in §35 under accepted ID-36, with no runtime edge. Keep renderer and inverse observation dependencies distinct in §§35 and 43.5.

## 16. Budget Roadbed builds and render disclosures at their report cadence

**Performance.** GB-NET-2’s 4.6 s comes from \(8.3\times10^5 \times 100 \times 2\) µs divided by an idealized 36-way allocation. That is 166 core-seconds for the illustrative workload. It is not a measured regeneration time for one 13 MB member. ID-44 already requires scheduled capacity and unit-work costs. Use a measured cold build as the acceptance run and measure incremental builds separately. The mining plan’s dirty-region update is a useful design precedent. On rail, declare each artifact’s dependency locality because a changed junction, reporting scope, or shared prior can invalidate more than the edited tile. Full rebuild equivalence is the decisive test. [FrankenMining §13.7](/Users/jemanuel/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:1853).

**Disclosure cost.** ID-26 and §40 assign `KILL-GEN-2` to §14, where the row is missing. Put it back with a causal execution contract. A report dependent on realized, policy-influenced car events must use the committed event prefix for that arm. Charge incremental accumulators and report materialization against the same episode profile, and compare with a simple batch renderer as a parity oracle. This reduces duplicated per-step work while preserving scope, revision, and access semantics. It also gives the debugger a clear explanation when a report differs across paired arms.

```diff
diff --git a/planning/drafts/D3_waybill_roadbed_fieldbook.md b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ §12.3
-**Why projections are regenerated and never stored as authority (DESIGN).** A stored graph that is also edited becomes a second source of truth, and its edits cannot be traced to evidence. Mining's Strata made the same choice: projections "regenerable… no [authority]" (mining plan §13, L4). The cost is small. A meso realization is 13 MB and regenerates in 4.6 s on 36 cores (B1 A-006; GB-NET-2). **Rejected:** a mutable topology database edited by conflation scripts, because every edit would need its own provenance, and the licence firewall could not be checked by deleting a store (PO-NET-1).
+**DESIGN.** The ledger remains projection authority. Cache immutable projection shards by input closure, geometry and evidence cut, recipe, lane, realization and output schema. Rebuild dirty shards and invalidate dependent neighborhoods, aggregates and global priors as registered. Reuse requires the same input closure and authorized scope. Compare incremental and warm outputs with the cold rebuild on a split, changed junction, changed rights claim and changed prior. B1's 13 MB per realization is a planning estimate.
@@ §12.13
-- **Substituted (illustrative, A-006).** N_lat = 8.3 × 10⁵, R = 100, b = 16 B → 1.3 GB. With c = 2 µs and P = 36 → 4.6 s.
+- **Substituted (illustrative, A-006).** N_lat = 8.3 × 10⁵, R = 100, b = 16 B gives about 1.3 GB. The assumed c = 2 µs gives 166 core-seconds for the full illustrative batch. Record measured build, sample and I/O costs on the scheduled allocation (MF-4; ID-44).
@@ §12.14
-| GATE-NET-BUILD (was the time clause of B1 GATE-NET-CARRIER; T-009) | M1 | Continental carrier build ≤ 10 min, ≤ 10 GB, on one 36-core host | Profile; restrict to US for M1 |
+| GATE-NET-BUILD (was the time clause of B1 GATE-NET-CARRIER; T-009) | M1 | Cold continental carrier build ≤ 10 min and ≤ 10 GB at the registered scheduled allocation. Pin input bytes and benchmark scope. File elapsed and core-seconds, memory and index/storage measurements, effective allocation and host load. Compare warm and incremental builds separately with equal receipt roots. | Profile the binding stage; retain the admitted US M1 build and record continental coverage and performance gaps |
```

```diff
diff --git a/planning/drafts/D4_testtrack_yardcheck.md b/planning/drafts/D4_testtrack_yardcheck.md
@@ §14.4 Forward observation operators
 Carry `Open`, `ShareAlike` and `Private` scopes and attribution by read-set. Apply ODbL review to the actual artifact
 and its dependencies (B8 CF-04; §11 Waybill). Waybill admits the open inference battery without OSM.
+
+**DESIGN** · Maintain only the operator's required aggregates over committed events. Materialize policy-dependent reports
+at their report cuts for each arm, with publication and delivery applied afterwards. Register any exogenous precomputed
+reports against their evidence cut. Test batch versus incremental parity, including late corrections, cancellation and
+snapshot restart. A mutation that renders from a future event or reuses another arm's prefix must fail.
@@ §14.9
 | KILL-GEN-1 (was B4 KILL-B4-05) | **TARGET** · On registered comparable supports, a rendered observable distribution fails its realism diagnostic, including B4's KS \(D>0.15\) for a comparable continuous marginal. For discrete or clustered comparisons, pre-register the statistic and uncertainty. | Retune on discovery data. Hold back the affected synthetic qualification result until the diagnostic passes on fresh support. |
+| KILL-GEN-2 (was B5 KILL-MIRROR-1; ID-26) | **TARGET** · Mirror accumulation and rendering exceed 30% of measured episode compute on the registered workload. Report core-seconds and volume by operator and episode. | Cache exogenous transforms and materialize policy-dependent operators at their actual cadence from each arm's committed prefix. Require output and delivery parity and remeasure. |
```

For the final merge, resolve the source-freeze, coverage, border, and Fieldbook gate copies in §40 against their owning sections. The highest-leverage first patches are the evidence cut, staged source admission, and the separation of mapped connectivity from evidenced rights. Each sets an M0 contract that later agents will depend on for replayable decisions.