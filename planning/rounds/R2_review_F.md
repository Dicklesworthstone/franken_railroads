# Review round 2, slice F: Part V (substrate), Part VI (verification, gate register, risks, open questions), Part VII (milestones, work packages, seed beads) and Appendices A–K

| # | Title | Kind | Impact | Plan lines affected |
|---:|---|---|---|---|
| 1 | Enforce the 31 work-package dependencies left open by ID-55 | Architecture | High | 13982–13993, 14016–14023, 14357–14364 |
| 2 | Schedule the M1 gates after their evidence exists | Correctness | High | 12954–12960, 13710–13717, 13882–13905, 14143–14147, 14183, 14231–14239 |
| 3 | Close the gaps between §40 and the owning gates | Consistency | High | 13047–13050, 13135–13143, 13205–13219, 13930, 14321 |
| 4 | Recover Canadian weekly service evidence | Domain | High | 13428, 15471, 15602–15603, 15684, 15719 |
| 5 | Certify periodic timetables with the correct cycle denominator | Correctness | High | 14250–14252, 15070–15077, 15180 |
| 6 | Simulate customs disposition independently of rail interchange | Feature | High | 12558–12560, 13751–13752, 14260 |
| 7 | Protect in-flight objects and retained receipts during reclamation | Architecture | High | 11974–11975, 12034–12035 |
| 8 | Check the compilation units that actually enter each binary | Architecture | High | 12233–12250, 12927, 14060 |
| 9 | Prove exact replay with bounded diagnostic storage | Test | High | 12026–12030, 12803–12812, 14235 |
| 10 | Bring the mathematics appendix into line with the executable contracts | Consistency | Medium | 14965–14980, 15017–15020, 15105–15111 |
| 11 | Make the crew calendar test cross-border and correct the limbo glossary | Domain | Medium | 11885, 14432, 14462, 15126–15130 |

Line numbers refer to the frozen 15,786-line `PLAN_round1.md`. The diffs quote that assembly. Apply each hunk to the named owning draft and regenerate the assembly. The recommendations preserve the binding milestone scope, numerical targets, authority envelope and licence walls. Revision 5 corrects the timetable model within B8’s integer max-plus decision. Revision 4 adds newly verified publisher evidence and preserves ID-3’s finding about the old Statistics Canada tables.

## 1. Enforce the 31 work-package dependencies left open by ID-55

**Owners.** D10b, §44.4 and §45.1. Regenerate §45.7 from the expanded bead edges.

**Analysis.** I parsed the frozen tables and reproduced 65 WPs, 194 WP edges, 266 beads and 456 bead edges. Thirty-one declared WP edges have no direct bead edge. An ancestor relation makes a bead dependency *legal*. It does not identify a producer artifact or ensure a consumer waits for it. For example, WP-24 lists Interlocking as a prerequisite, yet BD-0126 can assemble the desk boundary without waiting for the matrix generator. WP-59 can prepare a private deployment without an explicit edge to the native store driver or the grant registries it uses.

Bind 30 missing edges to the specific existing producer beads. The remaining link, WP-37 to WP-36, is an advisory input deliberately consumed only when an eligible calibration artifact exists. Making the corridor-calibration gate a blocker would turn a failure of public evidence into a failure to deliver the independently required M2 continental screen. WP-37 still depends on WP-08’s scoped border and network disposition, including its declared fallback. I checked the proposed map in memory. It accounts for all 31 edges, gives 486 blocking bead edges before revision 2, preserves the single bead root and four terminal leaves, and leaves all seven exit reviews independent of the optional branches. A dropped blocking edge and an advisory edge accidentally exported to `br` should each fail the graph fixture. [ID-55](/Users/jemanuel/projects/franken_railroads/planning/INTEGRATION_DECISIONS.md:62) · [Round-one graph audit](/Users/jemanuel/projects/franken_railroads/planning/rounds/R1_integration_I6.md:99)

```diff
--- a/planning/rounds/PLAN_round1.md
+++ b/planning/rounds/PLAN_round1.md
@@ -13987,1 +13987,3 @@
 - an edge to a multi-milestone WP resolves to a named bead or artifact available by the consumer's checkpoint;
+- each direct WP edge has a direct producer-to-consumer bead edge or a named advisory disposition. Check the expanded bead graph from §45.1 and the exported `br` edges. Transitive reachability alone does not satisfy ID-55;
+- plant a missing mapped edge and an advisory input exported as a blocker. Both must fail the check;
@@ -14021,1 +14023,24 @@
   - every number in "Depends on" becomes a blocking edge ("0001" means BD-0001).
+
+**DESIGN (ID-55).** Add these direct edges to the same `Depends on` set when seeding `br`. Each left-hand bead consumes the named artifact from each right-hand bead. Keep these edges when splitting an outline.
+
+| Consumer bead(s) | Producer bead(s) and consumed artifact |
+|---|---|
+| 0043, 0100, 0092 | 0013: core time and duration contract |
+| 0095 | 0012: checked quantities and typed IDs |
+| 0111 | 0071: admitted Gauge temporal, identity and information-boundary contract |
+| 0122 | 0014: registered refusal family and encodings |
+| 0126 | 0122: generated policy-matrix contract |
+| 0153 | 0040: dated network and rights parity views for the estimator |
+| 0068 | 0011: Week-0 archive disposition, including losses |
+| 0182 | 0085: admitted versioned periodic running-time table input |
+| 0191 | 0079: border and network coverage dispositions, including scoped fallbacks |
+| 0194 | 0097, 0137: runnable planning engines and provider-admission contract |
+| 0213, 0216, 0219 | Respectively 0052 (wire schema), 0097 (Trip Plan engines), 0084 (seal readiness) |
+| 0224, 0225 | Respectively 0176 (M1 exit), 0139 (provider and foil dispositions) |
+| 0228 | 0134, 0143: qualified gym interface and scripted handoff contract |
+| 0230 | 0091, 0104, 0111: rule predicates, asset state and kernel replay interface |
+| 0234 | 0043, 0122: runtime ownership and effect-matrix contracts |
+| 0240, 0247 | Respectively 0067 (sealed custody fixture), 0242 (M3 program decision) |
+| 0250 | 0025, 0044, 0064: source/custody schema, native store, grant registries |
+
+**Advisory WP edge (ID-55).** WP-37 reads scoped WP-36 calibration artifacts when eligible. BD-0191 records `Unavailable` with affected scope when no eligible artifact exists and exercises the labelled scenario axis or refusal. The coarse three-country scenario and border witness run without a WP-36 pass. The importer emits no `br` blocker for this edge.
```

## 2. Schedule the M1 gates after their evidence exists

**Owners.** D10a, §40.3.4. D10b, §§43–45.

**Analysis.** BD-0084 requires both the seal and the Shortline outcome before any sealed run. The outcome at line 12960 already requires the run, its matched default and its exact mini oracle. This is an evidence cycle even though the bead graph is acyclic. A similar schedule defect puts GATE-RT-1 on BD-0081, which can close before the daemon or its interactive surface exists. The register explicitly requires the admitted daemon profile. Bench capacity alone cannot show that an interactive request advances through the socket, session actor and publication path while a sweep drains.

Keep the pre-run seal check in Test Track, close the world-side outcome with the integrated episode and let the domain owner issue its scoped receipt from that evidence. Move the final runtime receipts to the daemon path while keeping early restart and queue tests in Ballast. Also fix the delivered bead’s divergence from §27.10. Exact enumeration establishes the mini oracle, and the scored witness follows one shipment through all the desks. Otherwise eight populated counters or a shared solver result could satisfy the thinner delivery text. With revision 1 and the bead edits below, the graph has 490 blocking bead edges. I checked the combined dependency changes for cycles, ownership ancestry, roots, leaves and optional-branch reachability. [Shortline acceptance contract](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:9886) · [Runtime gate](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:12038)

```diff
--- a/planning/rounds/PLAN_round1.md
+++ b/planning/rounds/PLAN_round1.md
@@ -12960,1 +12960,1 @@
-| GATE-GEN-SHORTLINE | §14 (D4:461) | M1 | A whole Shortline-1 trajectory runs through the ordinary desk registry with complete matched-budget score evidence against the default and the exact small-fixture oracle | World-side precondition of GATE-GYM-SHORTLINE [KA] | Feeds GATE-GYM-SHORTLINE | No M1 exit |
+| GATE-GEN-SHORTLINE | §14 (D4:461) | M1, after the sealed trajectory | A whole Shortline-1 trajectory runs through the ordinary desk registry with complete matched-budget score evidence against the default and the exact small-fixture oracle | Test Track signs its world-side result from the same integrated run consumed by GATE-GYM-SHORTLINE [KA]. GATE-GEN-SEAL is the pre-run check | Feeds GATE-GYM-SHORTLINE | No M1 exit |
@@ -13712,1 +13712,1 @@
-  - Train Sheet and determinism: GATE-KERN-1 (M1 measurement), GATE-KERN-2, GATE-KERN-4, GATE-KERN-5 (co-owned with §33), GATE-DET-INPUTS, GATE-DET-REPLAY (§36), GATE-RT-1 (§33).
+  - Train Sheet and determinism: GATE-KERN-1 (M1 measurement), GATE-KERN-2, GATE-KERN-4, GATE-DET-INPUTS and GATE-DET-REPLAY (§36). The daemon checkpoint files GATE-KERN-5 and GATE-RT-1 from one T-KERN-17 run, and files the GATE-RT-2 protocol and restart evidence (§33).
@@ -13882,1 +13882,1 @@
-| WP-09 | Ballast runtime and bench | asupersync 0.7.0 shell, bounded admission, native store driver, benchmark harness with allocation capture | `frr-runtime`, `frr-bench` | M0–M1 | WP-03, WP-05 | GATE-RT-1, GATE-RT-2; GATE-SUITE-3 (native half) | L |
+| WP-09 | Ballast runtime and bench | asupersync 0.7.0 shell, bounded admission, native store driver, benchmark harness with allocation capture | `frr-runtime`, `frr-bench` | M0–M1 | WP-03, WP-05 | GATE-SUITE-3 (native half); fixture and runner evidence for WP-31's runtime gates | L |
@@ -13888,1 +13888,1 @@
-| WP-15 | Test Track | Sealed truth store, two topology families, disclosure mirror, Shortline worlds | `frr-gen` | M0–M1 | WP-03, WP-04, WP-08 | GATE-GEN-SEAL, GATE-GEN-SHORTLINE | XL |
+| WP-15 | Test Track | Sealed truth store, two topology families, disclosure mirror, Shortline worlds | `frr-gen`; world cards `gen:shortline/v1`, `gen:shortline-mini/v1` | M0–M1 | WP-03, WP-04, WP-08 | GATE-GEN-SEAL; signs the GATE-GEN-SHORTLINE world-side receipt at WP-32 | XL |
@@ -13904,2 +13904,2 @@
-| WP-31 | Ballast daemon | `frrd` sessions and gym serving, sweeps behind admission, envelope computed by `frr-authz` | `frr-daemon` (bin `frrd`) | M1 | WP-09, WP-11, WP-23, WP-24 | GATE-CAB-1, GATE-CAB-3 | M |
-| WP-32 | Shortline-1 integration | Eight desks in one trajectory, F-02 and the exact oracle, five measures, NS-1 and NS-6 e2e scripts | World cards `gen:shortline-1/v1`, `gen:shortline-mini/v1`; TASK-SHORTLINE-E2E | M1 | WP-10, WP-21, WP-25, WP-26, WP-27, WP-28, WP-31 | GATE-GYM-SHORTLINE, GATE-PLAN-4, GATE-YARD-1 | L |
+| WP-31 | Ballast daemon | `frrd` sessions and gym serving, sweeps behind admission, envelope computed by `frr-authz` | `frr-daemon` (bin `frrd`) | M1 | WP-09, WP-11, WP-23, WP-24 | GATE-CAB-1, GATE-CAB-3, GATE-KERN-5, GATE-RT-1/2 | M |
+| WP-32 | Shortline-1 integration | Eight stages in one trajectory, F-02 and the exact mini oracle, five measures, NS-1 and NS-6 e2e scripts | TASK-SHORTLINE-E2E; consumes WP-15's world cards | M1 | WP-10, WP-21, WP-25, WP-26, WP-27, WP-28, WP-31 | GATE-GEN-SHORTLINE with Test Track, GATE-GYM-SHORTLINE, GATE-PLAN-4, GATE-YARD-1, GATE-FA-7 | L |
@@ -14144,2 +14144,2 @@
-| BD-0081 | gate: GATE-RT-1 and GATE-RT-2 | WP-09 | gate | P0 | 0046, 0080 | Schedule suite and restart battery recorded with seeds and crash cuts |
-| BD-0082 | Shortline worlds `gen:shortline-1/v1` (60 route-miles, about 12 customers, one interchange) and `gen:shortline-mini/v1` | WP-15 | task | P0 | 0066 | Both build from seeds with a world card (D8 §27.10) |
+| BD-0081 | Ballast saturation and restart battery for GATE-RT-1 and GATE-RT-2 | WP-09 | gate | P0 | 0046, 0080 | Queue, worker, store and restart evidence recorded with seeds and crash cuts. Hand the registered workload and fixtures to BD-0168 for the daemon run |
+| BD-0082 | Shortline worlds `gen:shortline/v1` (60 route-miles, about 12 customers, one interchange) and `gen:shortline-mini/v1` | WP-15 | task | P0 | 0066 | Both build from seeds with a world card. The registrar resolves the same family ID as Cab and §27.10 |
@@ -14147,1 +14147,1 @@
-| BD-0084 | gate: GATE-GEN-SEAL and GATE-GEN-SHORTLINE | WP-15 | gate | P0 | 0067, 0083 | Filed before any sealed run |
+| BD-0084 | gate: GATE-GEN-SEAL | WP-15 | gate | P0 | 0067, 0083 | Seal and custody receipt filed before any sealed run |
@@ -14183,1 +14183,1 @@
-| BD-0120 | gate: GATE-KERN-1 (M1), GATE-KERN-2, GATE-KERN-4, GATE-KERN-5, GATE-DET-INPUTS, GATE-DET-REPLAY | WP-22 | gate | P0 | 0016, 0081, 0114, 0116, 0117, 0118 | Records filed |
+| BD-0120 | gate: GATE-KERN-1 (M1), GATE-KERN-2, GATE-KERN-4, GATE-DET-INPUTS, GATE-DET-REPLAY | WP-22 | gate | P0 | 0016, 0114, 0116, 0117, 0118 | Kernel records filed. BD-0168 files GATE-KERN-5 from the actual daemon under saturation |
@@ -14189,1 +14189,1 @@
-| BD-0126 | `frr-gym` decision points at ticks; desks with single owners and DH-* defaults | WP-24 | task | P0 | 0065, 0106 | Every DP ends Accepted, Defaulted or Refused |
+| BD-0126 | `frr-gym` decision points at ticks; desks with single owners and DH-* defaults | WP-24 | task | P0 | 0065, 0084, 0106 | Every DP ends Accepted, Defaulted or Refused. Sealed execution verifies GATE-GEN-SEAL before opening the world |
@@ -14231,3 +14231,3 @@
-| BD-0168 | gate: GATE-CAB-1 (T-006 ≥ 18 of 20), GATE-CAB-3, GATE-EPI-3 | WP-31 | gate | P0 | 0018, 0056, 0167 | Records filed |
-| BD-0169 | Wire the eight Shortline-1 stages into TASK-SHORTLINE-E2E, with DH-* defaults for unowned desks | WP-32 | task | P0 | 0082, 0103, 0121, 0134, 0146, 0148, 0149 | One trajectory covers demand intake, quoting, car orders, blocking, crew and power, service recovery, maintenance and cash reporting |
-| BD-0170 | F-02 matched-budget default and the exact oracle on `gen:shortline-mini/v1` via `fsci-opt::milp` | WP-32 | task | P0 | 0097, 0169 | Oracle gap recorded; because `fsci-opt::milp` is also a production solver path, its result is a reproducibility check, and a known-answer optimality claim needs a distinct eligible reference such as exact enumeration on the mini world or a different eligible solver (§39.10) |
+| BD-0168 | gate: GATE-CAB-1 (T-GYM-6 ≥ 18 of 20), GATE-CAB-3, GATE-EPI-3, GATE-KERN-5 and GATE-RT-1/2 | WP-31 | gate | P0 | 0018, 0056, 0081, 0165, 0167 | Use the actual daemon build. File the T-KERN-17 socket-to-disposition saturation receipt, restart and protocol receipts, and Cab receipts |
+| BD-0169 | Wire the eight Shortline-1 stages into TASK-SHORTLINE-E2E, with DH-* defaults for unowned desks | WP-32 | task | P0 | 0082, 0103, 0121, 0134, 0146, 0148, 0149, 0152 | One trajectory covers demand intake, quoting, car orders, blocking, crew and power, service recovery, maintenance and cash reporting |
+| BD-0170 | F-02 matched-budget default, independent exact mini oracle and solver challenger on `gen:shortline-mini/v1` | WP-32 | task | P0 | 0097, 0169 | Enumerate legal trajectories over the frozen mini action space and horizon with hand-checked cases. Evaluate the `fsci-opt::milp` incumbent and bound as a challenger under §27.10. Report the two reference scopes separately |
@@ -14238,1 +14238,1 @@
-| BD-0175 | gate: GATE-GYM-SHORTLINE, GATE-PLAN-4, GATE-YARD-1, GATE-FA-7 | WP-32 | gate | P0 | 0172, 0174 | Records filed |
+| BD-0175 | gate: GATE-GEN-SHORTLINE, GATE-GYM-SHORTLINE, GATE-PLAN-4, GATE-YARD-1, GATE-FA-7 | WP-32 | gate | P0 | 0084, 0172, 0174 | File the world-side and company receipts from the same run. Require the §27.10 sentinel shipment lineage, disruption, duplicate-settlement and disconnected-handoff mutations, plus the forced-default explanation |
```

## 3. Close the gaps between §40 and the owning gates

**Owners.** D10a, §40. D10b, WP-57 and BD-0248. Route the §35 backlink to D9 when AFE registers the gate.

**Analysis.** §40 describes itself as the single gate register, yet GATE-CAP-4 has an owner definition and an outward guard without a register row or WP-57 receipt path. The unregistered gate is consequential. A count hindcast at one traffic level cannot qualify a real-corridor capacity ranking, even when the M4 model-conditional AFE demo is working.

Two stale rows can also change a verdict. GATE-FA-5 still requires 17 acceptance cases while Paymaster requires 18. The omitted case covers ambiguous publication, multipart retry and compensation races. KILL-ECON-1 still directs the fallback to `C2 + R`, while the owning section uses qualified C2 or a bounded substitute and keeps URCS in the side view. GATE-ECON-6 can also read as satisfied by reporting error and contact-change rates, although §22 requires predeclared beneficial-decision, false-match and coverage thresholds against a fixed-budget comparator. These are already-adopted owner contracts. The changes below wire them into the evaluator. A typographic ID scan, such as the round-one no-loss check, cannot catch stale predicates or thresholds. [Tariff gates](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:8019) · [Paymaster acceptance case](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:8235) · [AFE handoff](/Users/jemanuel/projects/franken_railroads/planning/rounds/R1_integration_I4.md:107)

```diff
--- a/planning/rounds/PLAN_round1.md
+++ b/planning/rounds/PLAN_round1.md
@@ -13047,1 +13047,1 @@
-| GATE-ECON-6 (new) | §22 (D7:471) | M2 | Contact-changed rate and false-match rate reported on ≥ 50 registered prospects with analyst confirmation; **requires GATE-ECON-10 first (MF-10)** | Prospect panel [DEC] | Prospecting is a product | KILL-ECON-3 at M3 |
+| GATE-ECON-6 (new) | §22 (D7 §22.15) | M2 | After GATE-ECON-10, compare ≥ 50 registered prospects with the fixed-budget baseline on common cases. Apply §22's preregistered beneficial-decision, false-match and coverage thresholds. Report eligible, reviewed, verified and unresolved counts | Prospect panel [DEC] | Scoped prospecting decision claim | Evidence-pack delivery continues; record the product decision evidence for KILL-ECON-3 at M3 |
@@ -13050,1 +13050,1 @@
-| KILL-ECON-1 (was B5 KILL-COST-1) | §22 (D7:478) | M2 | Value-weighted flip rate between C2+R and C3 < 2% across the ρ range | B5 T-002 (T-ECON-2) [KA] | Not fired | Drop C3 from pricing; C2 + R. C3 kept for capital only where §25 shows interactions |
+| KILL-ECON-1 (was B5 KILL-COST-1) | §22 (D7 §22.15) | M2 | T-ECON-2 supports a value-weighted flip rate < 2% between the R/C2 and C3 comparisons for a registered pricing class at adequate precision | B5 T-002 (T-ECON-2) [KA] | Not fired | Retire routine C3 calls for that class only inside qualified C2 or bounded-approximation support. Keep URCS as a side view and preserve C3 where required by §22 or §25 |
@@ -13135,1 +13135,2 @@
 | GATE-MOW-2 | §18 (D6:504) | Before promoting a congested program ranking | Paired-replay scheduling fixture and exact small-case regret check pass (PO-ECON-13) | Exact oracle [KA] | Ranking promoted | KILL-MOW-1 where the local model mis-ranks |
+| GATE-CAP-4 (R006; ID-48) | §25 (D7 §25.14) | Before asserting an external real-corridor ranking | Require matching §21 flow support, the independently scored preregistered capacity outcome within tolerance, and checked feasibility and ordering over the declared admissible worlds | `flow-support` [INT], `capacity-outcome` [HOLD] where independently validated public support is used, and `decision-order` [INT], all required | Scoped capacity-ranking claim; causal scope needs §25.4's identifying design | Retain internal screen, model-conditional public case study and evidence-gap worklist. A count-only receipt cannot substitute for the capacity outcome |
@@ -13140,1 +13141,1 @@
-| GATE-FA-5 (mining INT-FA-001 pattern; one row for D7:655 and D7:910) | §23 (D7:911) | Before any real-book posting; certification lane from M2 | FA-RAIL-ACC-01…17 pass at the pinned FA revision | Acceptance suite [INT] | Real-book posting allowed | No real-book posting |
+| GATE-FA-5 (mining INT-FA-001 pattern; one canonical row) | §23 (D7 §23.5.5) | Before any real-book posting; certification lane from M2 | FA-RAIL-ACC-01…18 pass at the admitted FA binary digest, including the intended `PostBatch` member shape and the ambiguous multipart outcomes | Acceptance suite [INT] | Posting may proceed subject to the separate authority and deployment gates | Keep posting closed; retain the scoped analytical projection |
@@ -13216,4 +13217,4 @@
-All 220 plan-scheme gate and kill IDs in the drafts have a row: 147 gate IDs (including the alias and GATE-SUITE-ONEASUP)
-and 73 kill IDs (including the alias). A mechanical check compared every `GATE-*` and `KILL-*`
-string in D1–D9 against the register: the only IDs without a row are old B-file or mining IDs, and each one is in the
-Appendix B.5 crosswalk. Every row's draft line was checked to contain its ID.
+**Historical audit (round 0).** The earlier string check recorded 147 gate IDs and 73 kill IDs from the drafts, including aliases. It checked the draft-line anchors and used Appendix B.5 for old identifiers.
+**DESIGN.** Regenerate current totals from canonical definition rows, aliases and dated evaluation notes. Distinguish owner definitions from reference mentions and historical aliases. Emit owner-to-register and consumer-to-check coverage, including registered trigger, stable check key, kind and fallback.
+Use the owner specification for executable predicates and suite membership. Prefer stable IDs and section locators for navigation, and retain line anchors only with a source revision. Missing owner definitions, unmapped consumers, duplicate canonical rows or contradictory check specifications fail registry CI.
+Geometry Car fixtures omit GATE-CAP-4, offer an EIS count receipt for its capacity-outcome check, and truncate GATE-FA-5 at case 17. Each must prevent the affected promotion.
@@ -13930,1 +13931,1 @@
-| WP-57 | Capital on the public network | Labelled AFE on public inputs; column generation at Class I scale | (extends `frr-capital`, `frr-plan-solve::decomp`) | M4 | WP-39, WP-43, WP-54, WP-55 | GATE-CAP-1…3 (labelled real network), GATE-PLAN-3 | L |
+| WP-57 | Capital on the public network | Labelled AFE on public inputs; column generation at Class I scale | (extends `frr-capital`, `frr-plan-solve::decomp`) | M4 | WP-39, WP-43, WP-54, WP-55 | GATE-CAP-1…3, GATE-PLAN-3; GATE-CAP-4 only for an external real-corridor ranking | L |
@@ -14321,1 +14322,1 @@
-| BD-0248 | gate: GATE-CAP-1…3 on the labelled network, GATE-PLAN-3 | WP-57 | gate | P1 | 0247 | KILL-PLAN-COLGEN evaluated |
+| BD-0248 | gate: GATE-CAP-1…3 on the labelled network, GATE-PLAN-3 and GATE-CAP-4 disposition | WP-57 | gate | P1 | 0247 | KILL-PLAN-COLGEN evaluated. An EIS count-only receipt cannot pass GATE-CAP-4. File the admitted claim or show the labelled model-conditional case and the evidence needed to promote it |
```

## 4. Recover Canadian weekly service evidence

**Owners.** D3, Appendix J and §11 source registration. D10a, §42. D10b, Appendix I.

**Analysis.** Transport Canada explicitly says its new weekly freight dataset replaced the older indicators from April 10, 2023. The government catalog identifies the resource and its Open Government Licence–Canada listing. The individual row endpoint returned HTTP 403 in this review. That leaves the latest observation, stable acquisition path, carrier coverage and per-field semantics unverified. Transport Canada’s annual report independently exposes a usable historical table of weekly origin dwell by Western and Eastern Canada for 2024 and 2025. That is a narrower, verified publisher table. It cannot be substituted for named-terminal dwell.

This closes the location question in OPEN-SRC-7 and leaves admission open. Register the successor and annual extract separately. For each, freeze definitions, suppressions, geographic support and revisions before assigning a role. Start with an identifiable regional comparison or a prospective baseline on an admitted successor series. A fixture should refuse a join that silently extends the old StatCan panel or treats regional origin dwell as terminal dwell. This gives the Canada lane a measurable service outcome using free sources. It requires no reversal of ID-3 or MF-17. [Transport Canada replacement notice](https://tdih-cdit.tc.canada.ca/en/news/weekly-rail-service-and-performance-information) · [Government catalog](https://open.canada.ca/data/en/dataset/69ccf9bb-31c8-4bc8-8b82-914905d72ae7) · [Transport Canada annual report](https://tc.canada.ca/en/corporate-services/transparency/corporate-management-reporting/transportation-canada-annual-reports/transportation-canada-annual-report-2025)

```diff
--- a/planning/rounds/PLAN_round1.md
+++ b/planning/rounds/PLAN_round1.md
@@ -13428,1 +13428,1 @@
-| OPEN-SRC-7 | §11 | Where TC weekly service data is published now | Waybill | One search pass | `SRC-CA-006` `Frozen` at 2023-04-01 (ID-3) | M1 | Canadian weekly series |
+| OPEN-SRC-7 | §11 | Which TDIH successor series can be acquired and admitted, and at what support? | Waybill + Yard Check | Publisher location verified for SRC-CA-020. Pin actual rows, dictionary, carrier definitions, licence and revision behaviour. Compare support with SRC-CA-006 and test that a terminal query cannot consume regional origin dwell (SRC-CA-021) | SRC-CA-006 stays `Frozen` at 2023-04-01 (ID-3); successor values stay unavailable until acquired and admitted. The annual extract has its own support and admission | M1 | Use of Canadian weekly series |
@@ -15471,1 +15471,1 @@
-| TC TDIH weekly to 2026-11-09 (DR:308, :367) | StatCan tables end 2023-04-01 | ID-3; OPEN-SRC-7; D3:1485, :1596 |
+| TC TDIH weekly to 2026-11-09 (DR:308, :367) | The legacy StatCan tables end 2023-04-01. Transport Canada identifies its distinct successor starting 2023-04-10. The latest acquired successor observation remains OPEN | ID-3; OPEN-SRC-7; App. J SRC-CA-020 and SRC-CA-021 |
@@ -15602,1 +15602,3 @@
-| SRC-CA-006 | StatCan 23-10-0274/0275/0276/0277 (TC weekly performance) | Statistics Canada / Transport Canada | WDS 23-10-0274…0277 | StatCan | **Frozen**: ends week of 2023-04-01 | CA | Weekly service | — | [V] | Last release 2023-04-14 (R5) vs 2023-05-05 (B4 P10); current location unknown (OPEN-SRC-7) |
+| SRC-CA-006 | StatCan 23-10-0274/0275/0276/0277 (TC weekly performance, legacy) | Statistics Canada / Transport Canada | WDS 23-10-0274…0277 | StatCan | **Frozen**: ends week of 2023-04-01 | CA | Weekly service | — | [V] | Last release 2023-04-14 (R5) vs 2023-05-05 (B4 P10). Register the successor under SRC-CA-020 with its own definitions and vintage |
+| SRC-CA-020 | Weekly rail system performance indicators (TDIH successor) | Transport Canada | [Publisher notice](https://tdih-cdit.tc.canada.ca/en/news/weekly-rail-service-and-performance-information); [government catalog](https://open.canada.ca/data/en/dataset/69ccf9bb-31c8-4bc8-8b82-914905d72ae7) | OGL-CA listed; capture applicable terms at admission | Reference periods start 2023-04-10; weekly; latest acquired vintage OPEN | Selected freight carriers operating in Canada | Service and performance at published geography, metric and commodity cuts | Candidate Mon after admission | Publisher notice [V]; row endpoint unverified (403 at round-2 review) | Freeze dictionary, carrier methodologies, suppression states, reference dates and corrections. No automatic splice to CA-006 |
+| SRC-CA-021 | Transportation in Canada 2025, weekly average railcar dwell at origin table | Transport Canada | [2025 annual report](https://tc.canada.ca/en/corporate-services/transparency/corporate-management-reporting/transportation-canada-annual-reports/transportation-canada-annual-report-2025) | Record applicable terms before re-use | 2024 and 2025 reference weeks in the annual publication | Western and Eastern Canada | Regional origin dwell in hours | Reference; register a modelling role before use | [V], publisher table opened in round 2 | Regional origin dwell only. Establish lineage before using it as an independent comparator to CA-020 |
@@ -15684,1 +15686,1 @@
-| Service metrics (dwell, speed, cars online) | **partial**, at carrier and metric support: US-041 legacy workbook, US-042 portal, US-043–049 equivalent mirror cells; US-054 separately scoped OETA and local service | **none** current for the CA-006 weekly panel; CA-010 grain only | partial: MX-005 annual, at published indicator support |
+| Service metrics (dwell, speed, cars online) | **partial**, at carrier and metric support: US-041 legacy workbook, US-042 portal, US-043–049 equivalent mirror cells; US-054 separately scoped OETA and local service | **partial**: CA-006 legacy, CA-020 successor pending row admission, CA-021 regional historical origin dwell and CA-010 grain only | partial: MX-005 annual, at published indicator support |
@@ -15719,1 +15721,1 @@
-| TC weekly via StatCan 0274–0277 (SRC-CA-006) | Ends 2023-04-01 (E089) | Status `Frozen`; OPEN-SRC-7 |
+| TC weekly via StatCan 0274–0277 (SRC-CA-006) | Ends 2023-04-01 (E089) | Status `Frozen`; qualify the separately listed SRC-CA-020 successor through OPEN-SRC-7 |
```

## 5. Certify periodic timetables with the correct cycle denominator

**Owners.** D10b, Appendix E.8, Appendix F and WP-35 beads. §15.14 should adopt the same compiler precondition and reference contract.

**Analysis.** The published recurrence is first-order, so ordinary max cycle mean works on its matrix if every matrix arc advances one period. An uncompiled rail timetable also has same-period precedence, such as a later activity depending on an earlier one. In that graph the denominator is the number of periods traversed, which is the sum of period shifts. App. E.8 never specifies that distinction or the compiler needed to make Karp valid. The smallest counterexample has a 20 h same-period precedence and a 6 h return dependency that advances one period. Dividing by edges gives 13 h and falsely admits a 24 h schedule. Dividing by the one period traversed gives 26 h.

The cheapest M2 certificate can check a proposed period without solving the entire exact ratio problem. Check edge inequalities on candidate offsets and emit a positive-weight cycle if there can be no such offsets. Keep exact cycle mean for the checked first-order reduction, and retain the existing fleet-sizing example. Distinguish feasibility at equality from recovery after delay. An exactly tight return dependency can preserve a delay forever. The inspected `fs-tropical` oracle accepts an `f64` matrix, so independently enumerate small original graphs with integer lags, and use `fs-tropical` as a separate cross-check on the representable compiled subset. [Goverde et al., period shifts and circuit weights](https://repository.tudelft.nl/file/File_7ab773ab-9d40-4ad6-a37e-241f5c12f948) · [frankensim `max_cycle_mean`](/Users/jemanuel/projects/frankensim/crates/fs-tropical/src/lib.rs:457)

```diff
--- a/planning/rounds/PLAN_round1.md
+++ b/planning/rounds/PLAN_round1.md
@@ -14250,3 +14250,3 @@
-| BD-0182 | `frr-maxplus` (exact `CycleMean`, Karp on CSR) and `frr-macro` T0 screens | WP-35 | task | P1 | 0111, 0176 | Stability `λ ≤ T` and slack reported exactly (Appendix E.8) |
-| BD-0183 | test: max-plus equals meso on deterministic periodic plans; GB-KERN-2 | WP-35 | test | P1 | 0182 | Proves PO-KERN-17 |
-| BD-0184 | gate: GATE-KERN-6 | WP-35 | gate | P1 | 0183 | RC-241 on a non-periodic input |
+| BD-0182 | `frr-maxplus` exact period feasibility, `CycleMean`, Karp on admitted first-order CSR and `frr-macro` T0 screens | WP-35 | task | P1 | 0111, 0176 | Period, offsets or contradicting cycle, and any exact slack carry an Appendix E.8 certificate |
+| BD-0183 | test: max-plus equals meso on deterministic periodic plans; GB-KERN-2 | WP-35 | test | P1 | 0182 | Proves PO-KERN-17. Independently enumerate original constraints for the mixed-lag, same-period contradiction and tight no-recovery fixtures. Plant division by edge count on uncompiled input |
+| BD-0184 | gate: GATE-KERN-6 | WP-35 | gate | P1 | 0183 | Publish the applicable TA-2 macro validity box. The periodic checker refuses unsupported non-periodic input with RC-241 and distinguishes infeasible constraints from an exhausted computation budget |
@@ -15072,6 +15072,9 @@
-- **Recurrence.** `x(k+1) = A ⊗ x(k)`, with `(A ⊗ x)_i = max_j (A_ij + x_j)` and ε for an absent entry.
-- **Stability.** λ is the maximum cycle mean, held exactly as `CycleMean{num: Tick, den: u32}`. A plan with period T is stable if and only if `λ ≤ T`, with slack `T − λ`.
-- **Implementation.** `i64` ticks in sparse CSR with no node cap, using Karp or policy iteration (OPEN-KERN-7). Lifted `fs-tropical` is the oracle for at most 256 nodes.
-- **GB-KERN-2.** A 52 h set circuit and an 8 h loading circuit with T = 24 h. Two sets give λ = 26 h, which is unstable. Three sets give λ = 17.3 h, with 6.7 h of slack.
-- **Validity.** Only for deterministic, periodic, fixed-order plans.
-- **Tests.** PO-KERN-17, GATE-KERN-6.
+- **Input.** Each dependency `(j, i, w, lag)` requires `x_i(k) ≥ x_j(k−lag) + w`, where `w` is an integer duration and `lag` counts timetable periods. Parallel edges with distinct lags remain distinct.
+- **Periodic feasibility.** For a candidate period `T`, exact offsets `p` satisfy `p_i − p_j ≥ w − lag·T`. A proposed timetable's supplied offsets must themselves pass. When searching for offsets, return checked potentials or a cycle with positive total adjusted weight. A positive-duration cycle with zero total lag is infeasible for every period.
+- **Cycle bound.** Over positive-lag cycles, `λ = max_C Σw/Σlag`, in ticks per period. A checked critical cycle and an upper-bound potential at that rational value certify exact slack `T − λ`. Use checked wide arithmetic and distinguish no recurring constraint, infeasibility and unresolved work or arithmetic bounds. Feasibility at equality alone gives no delay-recovery guarantee.
+- **Implementation.** Use sparse storage and bounded work. The first-order recurrence `x(k+1) = A ⊗ x(k)` and Karp on CSR apply after a checked reduction that preserves the lag interpretation. `CycleMean` has an exact numerator and a positive denominator. The lifted `fs-tropical` comparison remains eligible on representable compiled instances within its 256-node bound. Small original graphs use independent exact enumeration.
+- **GB-KERN-2.** A 52 h set circuit and an 8 h loading circuit with T = 24 h. Two sets give λ = 26 h, which is infeasible at that period. Three sets give λ = 52/3 h, with 20/3 h of slack.
+- **Witnesses.** With illustrative edges of 20 h at lag zero and 6 h at lag one, λ = 26 h and the 24 h plan fails. A self-loop of duration T at lag one passes the period check and retains an initial delay, so the recovery outcome is distinct.
+- **Validity.** Only for deterministic, periodic, fixed-order plans. `frr-macro` queueing and flow screens retain their separate validity tests.
+- **Tests.** PO-KERN-17, TA-3 and GATE-KERN-6.
@@ -15180,1 +15183,1 @@
-| **FD-FSIM-RAIL-13** (new, D10b) | Integer max-plus with exact rational cycle means, sparse CSR and no node cap (`frr-maxplus`) | B8:138 says the crate "is offered upstream later as FD-FSIM-RAIL-xx". This assigns the number. `fs-tropical` is f64 and capped at 256 dense nodes (D5:679–682) | P3, after GATE-KERN-6 | `frr-maxplus` stays in-repo; lifted `fs-tropical` stays the small-case oracle | GATE-KERN-6 |
+| **FD-FSIM-RAIL-13** (new, D10b) | Integer max-plus with exact rational cycle means, checked timetable-lag reduction and sparse CSR (`frr-maxplus`) | B8:138 offers the crate upstream. `fs-tropical` is f64 and capped at 256 dense nodes (D5:679–682) | P3, after GATE-KERN-6 | `frr-maxplus` stays in-repo. Keep exact tiny-graph enumeration and the compiled-matrix `fs-tropical` cross-check defined in Appendix E.8 | GATE-KERN-6 |
```

## 6. Simulate customs disposition independently of rail interchange

**Owners.** D9, §38.3. D10b, §43.7 and BD-0192.

**Analysis.** The M2 border witness already separates an advance notice from the observed car handoff. It still has no way to express a load with an accepted filing and an unresolved customs disposition, a released load awaiting a car handoff, or the same carrier moving across a boundary without an interchange. An agent evaluating route choice, customer promises, fleet use and cash needs the delay and obligations from those processes to remain distinct.

Use a narrow offline synthetic exercise. Give the customs event its own shipment revision, jurisdiction, issuer, disposition and delivery cursor. Let the scenario’s disposition affect shipment eligibility and waiting costs through existing interfaces. Keep custody and posting downstream of their existing evidence. The primary sources motivate the distinct event classes. The U.S. rule describes advance cargo data for covered inbound trains, CBSA distinguishes rail pre-arrival, arrival reporting and release or referral, and SAT publishes separate rail-facing Carta Porte fiscal documentation. A Mexican fiscal document therefore has its own modeled meaning and cannot serve as release evidence. Do not make production declaration formats, timing assumptions or customs connectors part of the M2 scope. [19 CFR §123.91](https://www.govinfo.gov/content/pkg/CFR-2025-title19-vol1/pdf/CFR-2025-title19-vol1-part123.pdf) · [CBSA D3-6-6](https://www.cbsa-asfc.gc.ca/publications/dm-md/d3/d3-6-6-eng.html) · [SAT Complemento Carta Porte](https://wwwmat.sat.gob.mx/consultas/68823/complemento-carta-porte-)

```diff
--- a/planning/rounds/PLAN_round1.md
+++ b/planning/rounds/PLAN_round1.md
@@ -12559,1 +12559,2 @@
 4. **DESIGN.** Actor observations deliver only authorized fields at their report time. A placement, interchange, load or settlement candidate passes its own proof and matching rules. None of these protocol messages is a Train Sheet grant, an actual ledger posting or a partner contract by its arrival alone.
+   **DESIGN.** Synthetic border adapters carry shipment revision, jurisdiction, issuer, scoped disposition and delivery anchor separately from the equipment and custody event. Model filing received, physical arrival, held or referred cargo, eligible onward movement or release, and fiscal-document evidence as distinct inputs. A superseded response never clears the current shipment revision. Rule Book supplies the scenario's applicability and release predicates. The initial deployment uses owned data-only messages and no authority-system connector.
@@ -13751,1 +13752,1 @@
-  - **Synthetic border witness.** A through order uses scripted Canada–US and US–Mexico interchanges, reusing the one-partner and typed-evidence mechanics in scripted form (WP-26). The script changes the delivery order of an interchange notice and a custody confirmation, and corrects a car identifier. It checks that the actor receipt, the state and the statement projection each reflect their own clock, country rules and currency, and that a notice alone never advances custody. Every illustrative operating parameter lives in the scenario manifest. This earns operating semantics without advancing M3's independently acting multi-firm milestone.
+  - **Synthetic border witness.** A through order uses scripted Canada–US and US–Mexico interchanges and the typed inputs of §38. Reorder an advance notice and custody confirmation, correct a car identifier, and deliver a superseded customs disposition after a shipment correction. Test an accepted filing with cargo held, a release with the receiving carrier still awaiting handoff, and a through-carrier crossing that grants no second custody transfer. Check each desk's clock, currency, waiting cost, evidence and settlement status. Freeze every illustrative delay and rule profile in the scenario manifest. M3 still owns independently acting carriers.
@@ -14260,1 +14261,1 @@
-| BD-0192 | e2e: `e2e/m2_continental_v0.sh` (NS-2 v0) | WP-37 | test | P0 | 0049, 0191 | Proves PO-NET-6: unknown, conflicted and non-identifiable attributes render as such; one structured row per scenario and country; the synthetic border custody, reordered-notice and car-identifier correction cases |
+| BD-0192 | e2e: `e2e/m2_continental_v0.sh` (NS-2 v0) | WP-37 | test | P0 | 0049, 0191 | Proves PO-NET-6 and exercises PO-SRC-22. Retain the per-country rows, reordered notice and corrected car. Plant filing-as-release, stale release and border-crossing-as-interchange mutations. Check that only the eligible disposition changes the simulated shipment path, while custody and settlement follow their own evidence |
```

## 7. Protect in-flight objects and retained receipts during reclamation

**Owner.** D9, §33.4 and PO-RT-2. BD-0046 already consumes PO-RT-2.

**Analysis.** Round one fixed the write order. A separate race remains between staging and reclamation. A collector can see an object as unreachable after it is made durable but before its root is published. Publication can then succeed with a dangling reference. Conversely, a collector that walks only current heads can remove an old root referenced by an authorized retry, in-flight snapshot, pending posting or supported historical query. An object hash authenticates bytes, and neither a hash nor the head fence establishes their lifetime.

Use the existing cell authority to serialize destructive reclamation against durable reservations and protected roots. Start with an exclusive, compartment-local maintenance operation. It is easier to verify than concurrent collection and creates no new service. Persist a staging reservation before installing its bytes. The head transaction consumes the reservation when it publishes the root, and crash recovery resolves reservations under the same fencing rules already required by §33. Replay receipts retain their closure for their registered lifetime. If a cache or retention policy cannot preserve that lifetime, it cannot stand behind a durable receipt. Test a deliberate interleaving with a publisher and a reboot, on the actual store backend. This extends the accepted root-last protocol rather than repeating it. [Accepted publication protocol](/Users/jemanuel/projects/franken_railroads/planning/rounds/R1_review_F.md:209) · [Ballast cell contract](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:11970)

```diff
--- a/planning/rounds/PLAN_round1.md
+++ b/planning/rounds/PLAN_round1.md
@@ -11974,1 +11974,3 @@
 **DESIGN (durable publication).** A read-back hash verifies bytes as the process saw them; it does not establish persistence after power loss. Verify and durably stage external objects in the authorized compartment before publishing their roots. Pin the backend's persistence semantics for both object installation and, where applicable, directory metadata. Small objects may instead be stored inline and commit in the metadata transaction. Publish the fence, predecessor, head and request disposition (§33.3 item 5) in that same transaction. A crash before publication may leave an unreachable staged object, which garbage collection may remove; it never leaves a durable head that references a non-durable object. A verified published prefix must survive reopen with all reachable objects. Where the durability guarantee of a backend is unresolved, the receipt is limited to the profile actually demonstrated (PO-RT-2).
+
+**DESIGN (object lifetime).** Use the compartment's writer and maintenance fence to serialize reclamation with publication and new reader pins. Reserve the planned object roots durably before installing external bytes. The publish transaction converts the reservation to reachable roots. Abort or fenced recovery resolves a reservation explicitly. Protect the transitive closure of promised historical anchors, active reader pins, retry and replay receipts, and pending external obligations for their registered retention period. Begin with an exclusive maintenance pass after readers and writers drain, using only the compartment's authorized retention policy. A partial root census leaves reclamation closed. Any later concurrent collector must prove the same lifetime invariant.
@@ -12035,1 +12037,1 @@
-| PO-RT-2 | A cell has one next commit per predecessor, with verified and durable root-last publication (§33.4). | Inject crashes at object staging, persistence, the transactional fence check, metadata commit and acknowledgement. Reopen with competing writer epochs (old and equal-epoch conflicting writers), an unreachable staged blob, a missing referenced blob and a stale cross-cell reference. Exercise process failure and the native storage fault model separately. |
+| PO-RT-2 | A cell has one next commit per predecessor, with verified and durable root-last publication and the lifetime guarantees in §33.4. | Inject crashes at object staging, persistence, the transactional fence check, metadata commit and acknowledgement. Reopen with competing epochs, an abandoned staged blob, a missing referenced blob and a stale cross-cell reference. Race reclamation against installation and publication, resume a retained reader and exact retry after the head advances, and verify an explicitly abandoned unreferenced blob becomes eligible. Plant a collector that walks only current heads. Exercise process failure and the native storage fault model separately. |
```

## 8. Check the compilation units that actually enter each binary

**Owners.** D9, §35.2. D10a, GATE-SUITE-ONEASUP. D10b, BD-0002.

**Analysis.** Round one correctly moved the solver into a separate package and bound the check to each supported selection. §40 still says that Cargo metadata provides the binary-closure measurement. Cargo’s own documentation says the metadata graph cannot assign features to different dependency kinds where the same package builds in different units. A feature used by a host build script does not prove that it entered the target binary. Conversely, a target-linked dependency activated by a combined build must not disappear because a single-package metadata report looked clean.

Keep metadata for declared-edge and package-source validation, then bind runtime isolation to the actual build evidence. Use root compile units with Cargo package IDs, features, target, dependency kind and resolved artifact inputs. Retain host build, proc-macro and test chains for their policies. Count the package IDs in the actual target dependency chain when making a runtime linkage claim. Capture compiler inputs and Cargo artifact messages on a fresh admitted build or use a verified receipt for the same artifacts. Cargo documents an unstable unit-graph output that can cross-check the reconstruction. The shipping build need not adopt nightly for this purpose. A receipt lacking the selected units cannot prove the binary closure. [Cargo metadata](https://doc.rust-lang.org/stable/cargo/commands/cargo-metadata.html) · [Cargo unit graph and metadata limitations](https://doc.rust-lang.org/beta/cargo/reference/unstable.html#unit-graph) · [fastmcp_rust manifest](/Users/jemanuel/projects/fastmcp_rust/Cargo.toml:44)

```diff
--- a/planning/rounds/PLAN_round1.md
+++ b/planning/rounds/PLAN_round1.md
@@ -12240,1 +12240,3 @@
     resolved_edges: Vec<DependencyEdge>,
+    root_unit: BuildUnitRef,
+    unit_evidence: BuildReceiptRef,
@@ -12249,1 +12251,2 @@
-| `xtask check-deps` | Resolve each supported package, target and feature selection from the locked release inputs, including any supported combined build: Cargo can unify features across a resolved graph, so one checkout-wide scan or individually clean manifests cannot settle a selected binary's closure. Check the full ID, source, transitive forbidden edges, asupersync count, zero-runtime contracts, optional-feature imports and incompatible linkage. Keep normal, build, test and tooling reports identifiable, and bind each closure to its binary build receipt. |
+| `xtask check-deps` | Resolve each supported locked package, bin, target and feature selection, including combined builds. Use Cargo metadata for declared edges and full package identities. For linkage and feature claims, walk the root's observed compilation-unit dependencies using captured compiler/extern inputs and Cargo artifact records, or equivalent evidence tied to the emitted binary digest. Key units by package ID, target, features and dependency kind. Track target runtime, host build and proc macro, test and tooling paths and apply the corresponding rule to each. Preserve the source, forbidden-edge, zero-runtime and incompatible-linkage checks. Incomplete unit evidence is ineligible for a binary pass. |
+| Build-unit potency | Exercise a host-only dependency that must not be counted as target linkage and a co-selected target dependency that must be counted. A test-root receipt cannot qualify the production root and the same version from a different source remains a different package identity. |
@@ -12927,1 +12930,1 @@
-| GATE-SUITE-ONEASUP (ID-17; B8 §5; no draft DEF, described at D9:442) | §34 | Every CI run, per binary closure and target | Resolved asupersync package IDs: pure closures 0; `frrd` and runtime-enabled `frr-cli`, `frr-tui`, `frr-release` exactly 1 at 0.7.0; isolated `frr-mcp` exactly 1 at 0.6.2 during the exception; no closure holds both | Cargo metadata over feature-resolved graphs (PO-SUITE-1, PO-CAB-11) [INT] | When `frr-mcp` reaches 0.7.0 it may fold into `frrd`, only if GATE-CAB-2 and PO-AUTH-10 still pass | Block that binary's release; `frr-mcp` stays a separate binary |
+| GATE-SUITE-ONEASUP (ID-17; B8 §5) | §34 | Every CI run, per binary closure and target | Target-linked asupersync package IDs: pure closures 0; `frrd` and runtime-enabled `frr-cli`, `frr-tui`, `frr-release` exactly 1 at 0.7.0; isolated `frr-mcp` exactly 1 at 0.6.2 during the exception; no closure holds both. Check host and test paths under §35.2's own rules | Resolved package IDs and feature-specific compilation-unit receipt for the actual binary (PO-SUITE-1, PO-CAB-11) [INT] | When `frr-mcp` reaches 0.7.0 it may fold into `frrd`, only if GATE-CAB-2 and PO-AUTH-10 still pass | Block that binary's release; `frr-mcp` stays a separate binary |
@@ -14060,1 +14063,1 @@
-| BD-0002 | `xtask check-deps` with the §35.2 layer table and its bans | WP-01 | task | P0 | 0001 | A planted kernel→runtime edge, a kernel→`frr-plan-solve` edge (ID-52), an inbound edge to `frr-release` and an Open→`frr-net-sa` edge each fail CI with the rule name |
+| BD-0002 | `xtask check-deps` with the §35.2 layer table, bans and build-unit receipts | WP-01 | task | P0 | 0001 | A planted kernel→runtime edge, kernel→`frr-plan-solve` edge (ID-52), inbound `frr-release` edge and Open→`frr-net-sa` edge each fail with the rule name. A host-only dependency and a co-selected target dependency produce distinct target closures on the emitted binary receipts |
```

## 9. Prove exact replay with bounded diagnostic storage

**Owners.** D9, §33.5. D10a, §39.11. D10b, BD-0172.

**Analysis.** Round one fixed the comparison between sampled and full-trace digests and preserved captured D4 inputs. The remaining mismatch is between what §15 calls exact trajectory replay and what the M1 bead actually proves. A changed state transition between selected positions can be reversed before the next sample, leaving the sampled projection and terminal state unchanged. For example, a transient custody transition can be recorded incorrectly and then corrected before the next selected event. A successful sample comparison still says nothing about the intervening committed records.

Reuse §15.11’s existing `trace_digest`. Where a receipt claims an exact trajectory, hash every record in that declared canonical trace online and retain the digest and event count. Continue to retain only bounded diagnostic bytes by default. For D2 Cab claims, use the actor-visible trace in the authorized envelope and retain the private kernel trace commitment in its own custody. Benchmark hashing separately and include it in the eligible exact-replay profile. A sampled replay remains useful for triage even when an exact comparison is unavailable. [Train Sheet snapshot and replay contracts](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:4419) · [Round-one tracing disposition](/Users/jemanuel/projects/franken_railroads/planning/rounds/R1_integration_I6.md:36)

```diff
--- a/planning/rounds/PLAN_round1.md
+++ b/planning/rounds/PLAN_round1.md
@@ -12030,1 +12030,3 @@
 A replay check runs the same versioned selector over the replayed trace and compares canonical bytes at the sampled positions at the run's declared class. A full trace and its sample normally have different digests, so sampled-projection and full-trace digests are distinct artifacts. A D4 or external producer is replayed from its captured outputs on the fixed-input path; it cannot be reconstituted from the seed alone. A full trace is generated on demand only for an authorized target, scope and byte budget. On a mismatch, retain the last verified checkpoint, the first divergent sampled key where available and the ordinary replay entry point. The co-owned rule for §39 is §39.11; the register row is GATE-RT-3.
+
+**DESIGN.** Exact-trajectory receipts also bind the versioned complete canonical trace commitment and event count. Extend §15.11's `trace_digest` over every committed record of the declared projection, online and without persisting the full trace. Compare the same projection on replay across stop, resume and batch changes. Actor-visible and evaluator-side trace commitments remain scoped to their allowed readers. Report the digest work in the named replay profile's benchmark. The sampled receipt retains its own scope.
@@ -12812,1 +12814,3 @@
   byte budget (§45.2).
+- **DESIGN.** An exact-trajectory assertion requires the full canonical commitment and count from §33.5 and §15.11. Plant a differing unsampled committed record whose state effect is later reversed. The bounded sample and endpoint can agree, while the complete trace commitment fails its comparison. Retain the failing commit range under its own custody and regenerate detail only on demand.
@@ -14235,1 +14239,1 @@
-| BD-0172 | e2e: `e2e/m1_shortline1_10yr.sh` (NS-1) | WP-32 | test | P0 | 0049, 0165, 0171 | Proves PO-GYM-7, PO-GYM-12 at company scale. Frozen artifact digest, ten simulated years, complete per-desk counts, a bounded DP-batch sample under the run's byte budget (§39.11), the verdict record, and a D2 sampled-projection replay from the run manifest |
+| BD-0172 | e2e: `e2e/m1_shortline1_10yr.sh` (NS-1) | WP-32 | test | P0 | 0049, 0165, 0171 | Proves PO-GYM-7, PO-GYM-12 at company scale. Frozen artifact digest, ten simulated years, complete per-desk counts, bounded DP-batch diagnostics, and a D2 replay from the run manifest with equal canonical actor-trace commitment and count. A differing unsampled committed record fails the exact replay claim |
```

## 10. Bring the mathematics appendix into line with the executable contracts

**Owner.** D10b, Appendix E. Apply these hunks as synchronization with the already-adopted owner text.

**Analysis.** Three appendix summaries can lead an implementer to build rules that the owning sections have already superseded.

- **Event ordering.** E.1 calls the reference key “the frontier.” A handler scheduling a same-tick child must use its executing key. When the prior event committed at an earlier tick, using the prior key gives a child a key earlier than its parent. §15.4.3 already supplies the reference rule and permanent witness.
- **Study valuation.** E.4 uses a two-SE threshold on a scalar EVSI less cost and delay, and equates a decision that did not flip with zero information value. §24.4 requires support-wide proof for a zero certificate and compares the feasible study policy at delivery against the best eligible no-study policy. A rational follow-up opportunity can expire before a perfect study arrives.
- **Terminal value.** E.12 still authorizes a hindsight maximum and capitalization of the last extension year’s cash. §28.4 records both as rejected. A one-time receipt can otherwise be counted in cash and then capitalized again. E.12’s sign test also disagrees with the owning rule. Illustratively, if \(\Delta EV=10\) and \(\Delta TV^*=-1\), the appendix could flag dominance because the signs differ, although the operating increment is \(+11\) and the terminal contribution is small.

Keep the worked calculations, the historical rejected formulas and the exact owner pointers. The compact summary should lead agents to the right executable tests. [Train Sheet ordering](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:3991) · [Train Order study policy](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:8606) · [Roundhouse terminal rule](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round1.md:10119)

```diff
--- a/planning/rounds/PLAN_round1.md
+++ b/planning/rounds/PLAN_round1.md
@@ -14965,1 +14965,1 @@
-- **Insertion against the frontier `(t, r, φ)`** (D5:182–190). A request `(t′, φ′)` is placed as follows:
+- **Insertion against the reference key `(t, r, φ, …)`** (§15.4.3). Use the executing key for handler children and the committed boundary for external insertions. The table gives the ordinary placement rule; external insertions land no earlier than the next round or a later tick. FX-KERN-6 distinguishes the two references.
@@ -15017,4 +15017,4 @@
-- **Definition.** `VOI(o) = E_y[max_a E(U | a, y)] − max_a E(U | a)`, computed by nested Monte Carlo with CRN, reported with its MC SE. A study is a likelihood: a confusion matrix by state, or an error distribution.
-- **Decision rule.** Buy when `EVSI − cost − delay cost > 0` at 2 SE. Otherwise the status is `Indeterminate`.
-- **Zero check, run first.** If no study outcome can flip the choice, EVSI = 0.
-- **EVPI.** Reported only as `evpi_bound`, and used only to discard a study: if EVPI < cost, no version of the study can pay.
+- **Definition.** Pure EVSI on an unchanged opportunity set is `E_y[max_a E(U | a, y)] − max_a E(U | a)`. Enumerate finite cases where practical or use the §24.4 estimation and independent scoring contract. The likelihood can be a confusion matrix by state or an error distribution.
+- **Decision rule.** Evaluate a frozen study policy on feasible actions at delivery, including missing, late and expired-opportunity outcomes. Buy only when its conservative net value exceeds the best eligible immediate or defer policy. Report the bounds and return `Indeterminate` if the sign is unresolved.
+- **Zero check, run first.** A common best action proved across the full eligible study-outcome support certifies zero pure EVSI. Finite sample agreement reports “no observed flip” with coverage.
+- **EVPI.** Carry only `evpi_bound` for upper-bound discard on the scope it actually bounds. A study that also changes rights or commitments is evaluated as an intervention with information under §24.4.
@@ -15106,3 +15106,4 @@
-  - `Tail = max(C_last/β_y, P_liq(s_{H+H_ext}))`.
-- **Proceeds.** An asset is sold when its proceeds exceed its marginal continuation contribution.
-- **Proxy.** Replacement cost − deferred maintenance + contract-book value. It is used in scoring only where Kendall τ ≥ 0.9 against continuation. §25.10 adds "and the same top choice"; Appendix H.2 lists this as a conflict.
+  - The historical B3 rule `Tail = max(C_last/β_y, P_liq(s_{H+H_ext}))` is rejected in §28.4. The registered successor chooses with its delivered information and carries the residual-obligation record. Capitalize only substantiated sustainable cash under a compatible discount convention. Return bounds when a point tail is unsupported.
+- **Proceeds.** The registered disposal rule compares net realizable proceeds with marginal continuation contribution. Keep residual obligations except where discharge is evidenced.
+- **Proxy.** Replacement cost − deferred maintenance + contract-book value. §28.4 requires Kendall τ ≥ 0.9 on the registered discovery comparison, the same top choice, and an independently checked error bound that preserves the shortlist and paired decision margin on the admitted support. Near a cutoff, use the continuation reference.
+- **Ranking with bounds.** Withhold the rank if an admissible tail can reverse it.
@@ -15111,1 +15112,1 @@
-  - Flag `terminal-dominated-incremental` when |ΔTV*| > 0.5·|ΔEV| or the signs differ.
+  - Flag `terminal-dominated-incremental` when |ΔTV*| > 0.5·|ΔEV| or the operating part `ΔEV − ΔTV*` and `ΔEV` differ in sign. Suppress the quotient inside paired noise and keep the signed amounts (§28.4).
```

## 11. Make the crew calendar test cross-border and correct the limbo glossary

**Owners.** D9, PO-DET-2. D1, Appendix A. D10b, Appendix E.13.

**Analysis.** Appendix A still presents the literal statutory limbo reading as operative despite ID-52 and §20.4. I reopened the previously unavailable FRA source through GovInfo. Its worked example charges 2 h 30 min of a 3 h post-assignment interval after 11 h 30 min of on-duty time. That is a specific test result, not merely a description of the threshold. Transport Canada’s rule 7.4 includes duty from either Canada or the U.S. in its maximum-duty calculation, and 7.11 fixes the time basis at the location where the employee begins the duty period. The existing generic cross-zone fixture can pass while a program resets a counter at the border or relabels repeated local times with the destination’s zone.

Add one independently adjudicated fixture to the current calendar battery. Pin the rule, the duty-start zone and the two UTC instants that share a civil label. Plant a border reset and a destination-zone substitution. Include the Mexican arm with and without an applicable scenario profile to exercise ID-10, without inventing Mexican legal limits. This is a test of the plan’s already-adopted jurisdiction projections and an application of ID-52 to the stale glossary. [FRA final interpretations, §V.D.1](https://www.govinfo.gov/content/pkg/FR-2012-02-29/html/2012-4732.htm) · [Transport Canada rules, §§7.4 and 7.11](https://tc.canada.ca/en/rail-transportation/operating-federal-railway/railway-employee-work-rest-rules-medical-rules/duty-rest-period-rules-railway-operating-employees)

```diff
--- a/planning/rounds/PLAN_round1.md
+++ b/planning/rounds/PLAN_round1.md
@@ -11885,1 +11885,1 @@
-| PO-DET-2 | Replay distinguishes physical validity, first knowledge, publication and tick. | Delay a report of a dated rights change. Add a spring gap, both fall-back occurrences and an operating-day cut in a crew window. Plant publication-as-valid and elapsed-local-time mutations. |
+| PO-DET-2 | Replay distinguishes physical validity, first knowledge, publication and tick. | Delay a report of a dated rights change. Add a spring gap, both fall-back occurrences and an operating-day cut. On a synthetic CA–US duty crossing, independently verify that the Canadian maximum-duty calculation retains duty from both countries and uses the duty-start time basis (rules 7.4 and 7.11). Plant border reset, destination-zone substitution, publication-as-valid and elapsed-local-time mutations. An MX assignment with the same measured intervals takes the applicable declared scenario profile or refuses under ID-10. |
@@ -14432,1 +14432,1 @@
-| Deadhead | Carrier-directed transport of a crew member who does not operate the movement. Its time is classified under the applicable duty rule, so one observation can move different duty counters in each country. US train employees: transport *to* an assignment is on duty, and transport *from* an assignment to the place of final release is neither on duty nor off duty (49 USC 21103(b)(4)); waiting for and riding that deadhead counts toward the 276-hour monthly limit (21103(a)(1)), and, following 12 consecutive hours on duty, toward the 30-hour monthly limbo limit (21103(c)(1)). Canada: the federal Duty and Rest Period Rules count deadheading within the duty period, with their own extension and rest provisions. Mexico: the rule is scenario data (ID-10). (FACT: [49 USC 21103](https://www.law.cornell.edu/uscode/text/49/21103), retrieved 2026-11-27; [Transport Canada Duty and Rest Period Rules](https://tc.canada.ca/en/rail-transportation/operating-federal-railway/railway-employee-work-rest-rules-medical-rules/duty-rest-period-rules-railway-operating-employees), retrieved 2026-11-27.) | §20 |
+| Deadhead | Carrier-directed transport of a crew member who does not operate the movement. US train employees count transport to an assignment as duty. Transport from the assignment to final release is limbo. Waiting and riding that deadhead count toward the 276 h calendar-month service limit, and the separate 30 h counter applies as described under Limbo time. Canadian federal rules count end-of-duty deadheading and waiting for re-crews or transportation within duty, with their own extension and rest provisions. Mexican simulation uses the applicable scenario profile or refuses under ID-10. [49 USC 21103](https://www.law.cornell.edu/uscode/text/49/21103), [Transport Canada Duty and Rest Period Rules](https://tc.canada.ca/en/rail-transportation/operating-federal-railway/railway-employee-work-rest-rules-medical-rules/duty-rest-period-rules-railway-operating-employees), checked 2026-11-27. | §20 |
@@ -14462,1 +14462,1 @@
-| Limbo time | US: time a train employee spends waiting for or in deadhead transportation from an assignment to the place of final release; it is neither on duty nor off duty. It counts toward the 276-hour monthly limit (49 USC 21103(a)(1)). Following 12 consecutive hours on duty it is capped at 30 hours a calendar month, with listed exceptions, reporting, and additional rest equal to the excess over 12 h (21103(c); ID-28; B2's model had both errors). Not a Canadian or Mexican statutory term. (FACT: [49 USC 21103](https://www.law.cornell.edu/uscode/text/49/21103), retrieved 2026-11-27.) | §20 |
+| Limbo time | US train-employee waiting or deadheading from assignment to final release. It counts toward the 276 h calendar-month service limit. Under ID-52 the separate 30 h cap uses FRA's freight interpretation: charge limbo occurring beyond 12 h from tour start, adjusted for qualifying interim release. See §20.4 for exceptions, reporting and the distinct additional-rest calculation. The glossary's HOS row quotes the statutory trigger, and the literal reading remains a labelled sensitivity. Canadian duty accounting and Mexican scenario rules use their own predicates. [49 USC 21103](https://www.law.cornell.edu/uscode/text/49/21103), [FRA final interpretations §V.D.1](https://www.govinfo.gov/content/pkg/FR-2012-02-29/html/2012-4732.htm), checked 2026-11-27. | §20 |
@@ -15128,1 +15128,1 @@
-    - **DESIGN default (ID-52, amending ID-28 item 2).** The automaton follows FRA's published freight interpretation (77 FR 12408 §V.D.1, effective 2012-05-29, as cited by ID-52): limbo time counts toward the 30 h cap once it falls more than 12 h after the start of the duty tour, net of interim release, even when on-duty time ended below 12 h. The literal statutory reading (limbo counts only after 12 h actually on duty) is kept as a labelled sensitivity and as a planted verifier defect (BD-0094). ID-28 item 1 (the 276 h cap counts limbo and other mandatory service) is unchanged.
+    - **DESIGN default (ID-52, amending ID-28 item 2).** Follow §20.4 and FRA's published freight interpretation: charge limbo beyond 12 h from tour start, net of qualifying interim release. FRA's example charges 2 h 30 min of a 3 h limbo interval after 11 h 30 min of duty. Retain the literal reading as a labelled sensitivity and planted defect (BD-0094). ID-28 item 1 still governs the 276 h cap. [FRA final interpretations §V.D.1](https://www.govinfo.gov/content/pkg/FR-2012-02-29/html/2012-4732.htm)
```

The graph checks above were read-only and used the frozen Markdown plus the proposed dependency changes. Native runtime qualification, compilation-unit capture and Canadian successor row admission remain implementation or acquisition work.