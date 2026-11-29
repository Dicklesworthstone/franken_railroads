# Round 7 integration log: I2 (D3 §11–§13 and App. J; D4 §14 and §21)

- **Date:** 2026-11-28.
- **Input:** `FRANKEN_RAILROADS_DEEP_REVIEW_AND_PROPOSED_REVISIONS.md`, the external deep review ("DR").
- **Files edited:** `planning/drafts/D3_waybill_roadbed_fieldbook.md` and `planning/drafts/D4_testtrack_yardcheck.md`. Both were edited with the Edit tool only, and every edit is marked "r7 (DR <item>)" with a "was …" note where text was replaced.
- **Hand-offs:** rows CO7-I2-1…7 at the end of `R7_carryover.md`.

**How the work was done:**

- **Fetching.**
  - Every web fetch used the plain User-Agent `frr-source-check/0.1 (curl)`, or the WebFetch tool's own client.
  - No browser-style header was sent, and no 403 was worked around.
  - Nothing was deleted.
  - Downloads were three PDFs (2.0 MB, 339 KB and 312 KB) plus a few small HTML pages, all under `scratchpad/r7/i2/`.
- **Scripts.** All math was checked by script. The scripts are in `scratchpad/r7/i2/scripts/`: `e12_drift.py`, `e11_sbc.py`, `e11_power.py` and `r7_checks.py`.

Decision key:

| Code | Meaning |
|---|---|
| W | Wholeheartedly agree |
| S | Somewhat agree (reservation stated) |
| D | Disagree |
| N/A | No owned text to change |

## 1. Owned items

| Item | Decision | What changed (where) | Reason, with the calculation or source |
|---|---|---|---|
| **EX-01** FAF release record and version migration (primary) | W (one reservation: the label "FAF6.0" is unverified) | **D3 §11.3:** new `PublisherVersion`, `PublisherRelease`, `SourceVersionCandidate`, `VersionBridge`, `ZoneCrosswalk`, `Allocation` and `PriceBasis`.<br>**D3 §11.4:** new paragraph "Publisher versions, candidates and bridges", with RC-220, the FAF FACT block, the FAF DESIGN bullet and the PO-SRC-13 fixtures. Coverage table: FAF5.7 is the committed pin, plus a new row for the FAF5.7.1 and FAF 6 candidate vintages (M2).<br>**D3 §11.8:** the §22 constraint cell.<br>**New PO-SRC-13.**<br>**App. J:** SRC-US-066 rewritten (vintages, dates, endpoints, [V-S] → [V]) and the J.9 FAF row rewritten. | **FACT, read 2026-11-28.** bts.gov returned HTTP 403 to plain-UA fetches of `/faf`, `/faf/versions` and the notice, so I read these Internet Archive captures:<br>• `web.archive.org/web/20260812141603/https://www.bts.gov/newsroom/freight-analysis-framework-new-benchmark-release-7312026`, dated Friday 31 July 2026: "new benchmark version", estimates "for year 2022", "integrates survey data from the foundational 2022 CFS", "The FAF 6 zone system is consistent with the 2022 CFS".<br>• `web.archive.org/web/20260710113857/https://www.bts.gov/faf/versions`: "Version 5.7.1 (August 15, 2025)" and "Version 5.7 (June 25, 2025)".<br>• Live ORNL `faf.ornl.gov/faf5/`: FAF5.7.1 is current, last modified 2025-08-15.<br>• Live FHWA FAF page: "FAF 6 is now available at the BTS website".<br>• The FAF6 User Guide (ORNL, 319,526 B, sha256 `5eff1c92…591d706`): 134 domestic regions and `value` in 2022 dollars.<br>• The FAF5 guide (347,323 B, sha256 `69ddf448…fbcf71f`): 132 regions and 2017 dollars.<br>**HYPOTHESIS:** the publisher label "FAF6.0". The notice says "FAF 6", and I found no capture of the versions page after 2026-07-31. |
| **E12** Semantic drift null (primary) | W | **D3 §11.3:** `DriftVerdict.semantic_mode`, plus `SemanticMonitorMode`, `SemanticNull`, `AlarmScope` and `SemanticReview`.<br>**D3 §11.4:** the Semantic drift-table row and a "Semantic monitor" bullet (heuristic vs calibrated, the counterexample, the e-process, error scope, registered delay, δ_max) that replaces the quantile rule.<br>**PO-SRC-9:** calibration controls.<br>**GATE-SRC-DRIFT:** amended.<br>**KILL-SRC-2:** typed review; a FalseAlarm rate over 20% reverts the source to heuristic mode and notice-only. | A 95th percentile is not a mean bound. On the 96/4 stream, δ₀ = 0.01 although the mean is 0.04.<br>Simulation (aGRAPA, 500 runs): P(alarm by snapshot 104) = 0.087 and P(alarm by 520) = 0.95. With δ₀ = 0.04, P = 0.006 by 520.<br>Envelope with n = 100 at α_ref = 0.05: Clopper–Pearson 0.0892, empirical Bernstein 0.1804, Hoeffding 0.1624. With δ₀ = 0.089, 0 of 500 stable runs alarmed by 520.<br>Detection delay for a shift to 0.25: median 47 (90th percentile 88). Shift to 0.40: median 22 (90th percentile 33). Shift to 0.15: median 188.<br>Restart allocation α_k = α/(k(k+1)) gives thresholds 40, 120, 240 and 400 (Σα_k = α).<br>**Own addition:** the r3 quantile was also taken over adjacent-snapshot distances, a different functional from the monitored distance to the frozen window. |
| **E11** Data-dependent SBC (primary) | W | **D4 §14.6:** SBC paragraph covering test quantities (parameters, joint log-likelihood, decision contrasts), the three mutants, an exact oracle, the tie rule, power, and the "no detected mismatch" reading. Modrák et al. are cited from the review, not re-read.<br>**D4 §21.9:** GATE-YC-SYN-01's SBC clause amended.<br>**New PO-YC-10.** | Simulation: θ ~ N(0,1), two observations N(θ,1), S = 500 replicates, L = 99 draws, 10 bins, 40 repeats. Rejection rates at p < 0.01, θ-rank vs log-likelihood rank:<br>• exact: 0/40 vs 0/40;<br>• prior-returning: 0/40 vs 40/40;<br>• dropped factor: 0/40 vs 40/40;<br>• shuffled data: 40/40 vs 40/40.<br>Single run with S = 2000: prior-returning θ-rank χ²₉ = 5.8 (p = 0.76) vs log-likelihood χ²₉ = 1,634.9.<br>**Own finding:** a dropped-factor sampler is exactly calibrated in θ, because it is the correct posterior for less data. |
| **OP-01** Rail elevation before grade (primary) | W | **D3 §12.7:**<br>• Grade coverage row: class I only on supported at-grade intervals.<br>• New block "Rail profile: rail elevation before grade", with the USGS FACT, `RailProfile`, `ProfileSupport`, `StructureInterval`, `StructureKind`, `CorrelatedError` and `VerticalDatum`, RC-221, line vs mass-weighted grade, and the fixtures.<br>**D3 §13.3:** grade row with classes I, II and III by support.<br>**D3 §13.9:** B step 1.<br>**App. J:** the 3DEP, OGL-CA and CEM rows.<br>**New PO-INF-13 and OPEN-INF-10.**<br>**D4 §14.4:** DEM and lidar analogue renderer; the profile card is a synthetic `RailProfile` with a level bridge. | **FACT:** USGS *Lidar Base Specification* 2025 rev. A, "DEM Surface Treatments" (read 2026-11-28). It says bridges "shall be removed", the surface below "shall be a continuous, logical interpolation", culverts are kept, and an ambiguous structure "shall be regarded as a culvert".<br>Arithmetic:<br>• Level bridge over a 20 m / 200 m valley: ±10% terrain grade. For 10,000 t that is 9.80665 MN at small angle (9.758 MN with the exact sine).<br>• A 2 m mismatch over 100 m is a spurious 2% grade, above Shortline-1's 1.2% ruling grade.<br>• Straddling 0% and 1.2% half-and-half gives a mass-weighted grade of 0.6%. |
| **OP-02** Factored control state (primary) | W | **D3 §13.3:** control row.<br>**D3 §13.5:** HC-2 over dimensions, with Unknown left unresolved.<br>**D3 §13.8:** `ControlState { authority, protection, signals, interlocking, enforcement }` with `Dim<T>`, `Known<T>`, `OperatingStatus` and the dimension enums. `ControlMethod` is now a projection only, and a compatibility-table comment was added.<br>**D3 §13.9 J:** factored conditional-logit prior plus the CROR FACT.<br>**D3 §13.10:** Train Sheet row.<br>**New PO-INF-14.** | **FACT:** TC CROR, November 17, 2026 version (2,101,427 B, sha256 `93227a62…c167f85357`, read 2026-11-28).<br>• Rule 303(b) "WITHIN ABS TERRITORY": two or more trains in the same direction within the same limits, with the protection of two block signals.<br>• Rule 505: block signals "do not authorize main track occupancy".<br>• Rule 303(a): OCS allows at most two trains within the same limits.<br>• Rule 507: withdrawn ABS.<br>So OCS authority with ABS protection is one regime, which a single exclusive label cannot represent. |
| **OP-16** Capacity conditioning (primary) | W | **D3 §13.3:** the 120-mile sentence is now conditional ("was" kept).<br>**D3 §13.5:** HC-4 row ("soft is not harmless").<br>**D3 §13.8:** `CouplingSpec.patterns`, `CouplingPriors` (h_c keyed by authority and protection, plus h_f), `CapacityInputs.following` and `.pattern`, `FollowingAuthority`, `FollowingRule` and `TrafficPattern`.<br>**D3 §13.9 J:** HC-4 bullet with the fleet cycle form, sweep-or-omit, and known answers.<br>**A-INF-1:** conditional.<br>**New PO-INF-15 and OPEN-INF-11.** | 120 mi dark span, one midpoint siding, 40 mph, u = 0.65:<br>• h_c = 15: balanced C = 936/(90+15) = 8.91 trains/day.<br>• Two fleets of 15 with 5-mi limits and h_f = 8 (H_f = 15.5): T = 2(180 + 15 + 14 × 15.5) = 824 ≤ 936 min, so the fleets fit.<br>• 10-mi limits: T = 1,034 min, which fails.<br>• 20-mi limits: T = 1,454 min, which fails.<br>**Correction during the round:** my first draft compared 1,034 with 1,440 and ignored u. That was caught by recheck and replaced in both §13.3 and §13.9. |
| **A-06** Adversarial mechanism discovery (primary expansion) | S | **D4 §14.4:** TF-E truth-family row and a new subsection "Adversarial mechanism discovery" with `MechanismProposal`, `MechanismAdmission`, `AdmissionCheck`, `AdversaryBudget` and `HeldOutMechanismSet`. It gives mechanics, M5 (with an M4 rehearsal), the demand-bunching demonstration, and the two planted refusals.<br>**New PO-GEN-7, GATE-GEN-ADVERSARY, KILL-GEN-3 and OPEN-GEN-5.** | Valuable: it searches for missing mechanisms rather than known knobs. Reservation: the validator's independence and the adversary's cost decide its worth, and an adversary can re-find known knobs, so KILL-GEN-3 tests both. An admitted TF-E family counts toward BET-7 only if it passes TF-D's independence test. |
| **§9 item 5** Form 71 catalog row (primary) | W | **App. J SRC-US-024:** `2025-01` is an upload directory serving the July 2016 guide (DOT/FRA/RRS-23, rev. 2016-07-19). The r5 readings are FACT; only the live endpoint's exact copy is unresolved. | Consistent with §11.4 step 4 (r5 reading of the UNT Libraries web-archive copy). FRA returned 403 to the plain-UA fetch on 2026-11-28. |
| **EX-02** Decouple generated worlds (secondary) | W | **D3 §11.4:** "Schemas and adapters" bullet.<br>**D3 §13.10:** Test Track row (BD-0066 split noted).<br>**D4 §14.4:** "Dependencies by purpose". The generated family uses the pure schema, sealed store, renderers and grammar. The Roadbed-derived family keeps BD-0036 and the adapters. Parser parity stays a qualification edge, and a clean-checkout fixture was added. | The review's own point 4 (keep source-parity prerequisites for public-network claims) is preserved as qualification edges. The bead split is I6's. |
| **E01** Region semantics consumers (secondary; with CO7-I1-1) | W | **D4 §21.3:**<br>• `LikelihoodTolerance.semantics: RegionSemantics`, defaulting to `Sensitivity(SensitivityDomain { rule: LikelihoodDrop { max_drop_millinat: 500, .. }, .. })` and equal to the existing field.<br>• `BoundBasis` and `BoundStatus` certify the enclosure over the supplied region only.<br>**D4 §21.4:** default-tolerance sentence, plus a new "Region semantics" subsection with fixtures.<br>**New PO-YC-9.**<br>**D3 §13.7 step 1:** consumer sentence. | 0.5 nat is ±1 SE, coverage 0.6826894921. 95% is ±1.959964 SE, or 1.920729 nat. Joint coverage at 0.5 nat: d = 2 gives 0.3935 and d = 3 gives 0.1987. At Y = 1.1 the domain is [0.1, 2.1], all positive. Two marginal 95% regions support a joint claim at 90% by Bonferroni. RC-201 is reused for a confidence label without a calibration receipt. |
| **E14** Step 6 consumer (secondary) | S | **D4 §21.4 step 6:** each offer is a D8 §27 `MeasurementAction`. Its value is computed on the strongest supported belief object (law → EVSI; family → EVSI range; support set → interval or regret reduction, with no invented weights). The decision cutoff applies. Fixtures: an irrelevant support member, and a late report. | Agree with the consumer rule. The belief layer itself is I5's and remains a hypothesis on performance. The I5 belief-object names are to be confirmed (CO7-I2-6). |
| **OP-03** Restriction inputs (secondary) | W | **D3 §13.8:** comment that `ClearanceClass` and `WeightClass` are screening indexes feeding D5 §16.6 `EquipmentRouteCompatibility`, never the admitting receipt. | The scalar class cannot carry consist-specific clearance or loading. |
| **OP-05** Local maneuver fixture (secondary) | W | **D4 §14.4 Shortline-1:**<br>• Every spot and pull carries a D5 §17.6 `ManeuverWitness`; an unwitnessed action is masked.<br>• C4 counterexample: facing-point single-ended spur, locomotive leading, no runaround.<br>• Five green controls, and two failing runaround cases.<br>• HOS and Paymaster consequences.<br>• Capacity-only mutant.<br>• The mini's 8,388,608 action bound is unchanged. | Graph path plus free length is not executability. The case is DR §6 "First" case 8. |
| **OP-13** T2b balance (secondary) | N/A | No edit: D4 §14 states no T2b energy balance (checked by search). | The finding is I3's (D5 §15.13). |
| **P-11** Demurrage clock (secondary) | W | **D4 §14.4:** the tariff book cites D7 §22.8.1's clock law without restating it, and declares the serving yard's `ZoneRulesId` (DESIGN default `America/Chicago`, which observes DST). | D4 had no restatement. D7 §22.8.1 (I4, r7) already holds the elapsed-millisecond law and its fixtures. |
| **A-07** Industrial world card (secondary expansion) | S | **D4 §14.4:** new card `gen:mine-rail/v1` with purpose, decision, topology and firms, information, demonstration, M6 with gates, a mass-identity known answer, a payment-as-mass mutant, a kill, and the bead. | A good use of D9 §34's contract (I6). Reservation: it is far from the core railroad loop, so it is staged at M6 behind the contract. |
| **DR §9 item 2** derivative (CO7-I1-1 (e)) | W | **D4:** §14.3 firms row, the `InitialCashState` comment, the §14.5 Tariff and Paymaster row, and §14.4 training all now say "truth economic event stream (`TruthEconomicEvent`)". | D7 §23.4.1 renamed `TruthCashEvent` → `TruthEconomicEvent` (verified at D7:1236). |

The DR §7 EP 724 wording needed no change: D3 already distinguishes the consolidated workbook.

## 2. Counterexample, green control and mutant per correction (for the DR §6 "First" suite)

| Item | Counterexample | Green control | Named mutant(s) |
|---|---|---|---|
| EX-01 | Plan text "FAF6 pending, register on release" while BTS released FAF 6 on 2026-07-31. A FAF5–FAF6 difference read without a bridge treats 132 → 134 zones, 2017 → 2022 base and dollars as demand change. | (a) An unchanged synthetic flow under two zone partitions agrees exactly on common support. (c) A committed FAF5.7 result is reproduced byte for byte. | `bridge-rescales-totals` (absorbs a planted 10% O-D change; fails b); `split-zone-as-observed` (fails a); `replace-pin-in-place` (fails c); `release-dated-from-acquisition` |
| E12 | Stable 96/4 stream, δ₀ = 0.01: P(alarm by 520) = 0.95. | δ₀ at the Clopper–Pearson envelope 0.089: 0/500 stable alarms; shifts to 0.25 and 0.40 are detected (medians 47 and 22). Seasonal-strata control. | `delta0-from-quantile` (refused a calibrated registration); `per-reference-threshold-as-lifetime` (the four-restart fixture records 40, 120, 240 and 400) |
| E11 | A prior-returning sampler passes θ-rank SBC (0/40 rejections). | Exact sampler: 0/40 on both quantities, and it matches the exact oracle. | `prior-returning`, `shuffled-data`, `dropped-factor`; each is detected by the joint log-likelihood quantity (40/40) |
| OP-01 | Level bridge: terrain-sampled ±10% grade (9.81 MN on 10,000 t). Tunnel under a ridge. | Cut and fill at-grade cases pass as `AtGrade`; the reconstructed bridge profile is level with ΔPE = 0. | `terrain-grade-on-structure`; `line-grade-as-train-grade` (the 0.6% straddle) |
| OP-02 | Warrant or OCS authority + ABS + PTC cannot be one `ControlMethod`. | Five combinations round-trip and compile to distinct rules (PO-INF-14). | `exclusive-label-state`; `unknown-protection-as-absent` (HC-2 must stay unresolved) |
| OP-16 | "120 mi with one siding cannot carry 30/day" fails for two fleets of 15 with 5-mi limits (824 ≤ 936 min). | A genuine balanced-meet bottleneck still raises siding mass; balanced C = 8.9/day. | `n-only-coupling` (all three PO-INF-15 cases get the same siding posterior) |
| §9-5 | Catalog row called the `2025-01` path "the current edition" and the readings HYPOTHESIS. | The §11.4 step 4 r5 reading (FACT). | A URL-directory date read as an edition date |
| EX-02 | The generated Shortline could not build without the full public parser bundle (BD-0066 ← BD-0036 ← BD-0032). | A clean-checkout generated run with adapters absent passes. | A public-network claim in that checkout is not refused (fails) |
| E01 | A 0.5-nat set labelled as a confidence region (68.27%, not 95%). | Exact Normal ±1 SE at 0.6826894921, and a registered 95% case at ±1.959964 SE. | `95-label-on-sensitivity-domain`; `same-extrema-same-label`; `marginal-pair-as-joint-95` |
| E14 | Particle weights invented on a `SupportSet`. | A law gives EVSI; a support set gives interval reduction. | An irrelevant support member changes the value; a late report keeps its value |
| OP-05 | C4 facing-point spur, locomotive leading, no runaround: path and length exist, but no witness does. | Locomotive trailing; a trailing-point spur; an adequate runaround; a second locomotive; an industry switcher. | `capacity-only-local-work` |
| §9-2 | "Truth cash event stream" for statements. | `TruthEconomicEvent` (D7 §23.4.1). | — (wording) |

## 3. Expansions

| | A-06 (TF-E) | A-07 (`gen:mine-rail/v1`) |
|---|---|---|
| **Purpose** | Discover credible missing mechanisms that change a decision | Score joint mine, rail and terminal operating and investment questions on known answers |
| **Types** | `MechanismProposal`, `MechanismAdmission`, `AdmissionCheck` (mass/custody, legal, observational, delivered-evidence immutability, plausibility), `AdversaryBudget`, `HeldOutMechanismSet` | D9 §34 `IndustrialScenarioContract` (I6), through pure adapters |
| **Decision enabled** | Whether a qualification survives missing mechanisms; which mechanism to buy evidence about | Extra service, cars, loadout window, or a joint investment vs isolated optima |
| **Milestone** | M5 (M4 rehearsal) | M6 |
| **First demonstration** | Missed service causes demand bunching. The policy fails on fresh held-out worlds; a slack policy does not. Car creation and a delivered-report edit are refused. | A rail delay fills the stockpile and caps production. Extra service has value only with loadout and terminal capacity. The joint investment wins. |
| **Gates** | PO-GEN-7; GATE-GEN-ADVERSARY | GATE-GEN-SEAL for the family; GATE-FA-3 scope; the contract's I6 gates; the mass identity known answer |
| **Kills** | KILL-GEN-3 (no novelty beyond knobs, or more than 10% of admitted proposals violate an `AdmissionCheck` on audit) | The family is not built if the contract needs a rail-kernel dependency on mining |
| **Open item** | OPEN-GEN-5 (search method, budget, reviewer roster) | — |

## 4. I1 hand-offs (received from the coordinator during the task)

| Row | Disposition | Where |
|---|---|---|
| CO7-I1-1 (a) | Applied | D4 §21.3 `LikelihoodTolerance.semantics`. The default uses D2's exact form `Sensitivity(SensitivityDomain { rule: LikelihoodDrop {…}, .. })`, and its drop is checked equal to `max_loglik_drop_millinat`. |
| CO7-I1-1 (b) | Applied | `BoundBasis` and `BoundStatus` comments |
| CO7-I1-1 (c) | Applied | §21.4's ε_L was already TARGET; it is now labelled a sensitivity domain. D3 §13.7 now cites D2 §7.3's worked values. |
| CO7-I1-1 (d) | Applied | §21.4 "Region semantics" (functional, joint selection, copy groups, observation model). RC-201 is reused; I minted no dedicated code. |
| CO7-I1-1 (e) | Applied | Four D4 places (see §1) |
| CO7-I1-2 | Applied and verified | All four facts are FACT, with the archive-capture caveat. "FAF6.0" as a label is HYPOTHESIS. Version bridge and the three acceptance tests: PO-SRC-13 (a)–(c). Reply in CO7-I2-2. |
| CO7-I1-3 | Confirmed | `RailProfile` and `StructureInterval` are defined in D3 §12.7 (the rail-profile block, after the coverage table); §13.3's grade row consumes them. The fields cover datum, support (`ProfileSupport::{AtGrade, Structure, Unsupported}`), method, `smoothing_m`, `CorrelatedError` and the unsupported intervals. `ControlState` is in D3 §13.8 with exactly the five coordinates. CROR 303(b) is verified (§13.9 J FACT). Reply in CO7-I2-2. |

## 4a. I3 hand-offs (received from the coordinator during the task)

| Row | Disposition | Where |
|---|---|---|
| CO7-I3-2 (a) | Applied | **D3 §12.7:** `StructureInterval` gains `key: StructureIntervalRef { span: SpanRef, s0, s1 }` (half-open; no overlap on one slot) and `asset: Option<AssetId>` (D6 §18). D5 §15.13's and D6 §18.3's `StructureIntervalRef` is this key. Their comments say "D3 §13.3"; the definition is in §12.7 (I3 to note). |
| CO7-I3-2 (b) | Applied | **D3 §13.8:** new `ClearanceProfile { side, basis, outline, support, curve, evidence, status }`, with `EnvelopeSide` (route free space, or vehicle loaded with its lading revision), `EnvelopeBasis` (static, or kinematic with allowances), `CurveGeometry`, `ClearanceStatus` and `ClearanceProfileRef` (content hash). One form serves the route side and the loaded-vehicle side.<br>**Comparison rule:** centre throw b²/(8R), end throw (L² − b²)/(8R), cant rotation atan(e/rail centres). `Unknown` maps to `EvidenceGap::ClearanceUnknown`.<br>**FACT (arithmetic):** b = 14.6 m, L = 20 m, R = 175 m gives 152 mm and 133 mm. A 100 mm cant on 1,500 mm gives 3.81°, moving a corner 4.8 m above the rail by 319 mm.<br>**Fixture:** a load that clears a tangent outline by 120 mm fails on the curve. The static-only mutant fails. |
| CO7-I3-2 (c) | Confirmed, no edit | D5 §15.6 `AuthorityUnit.control: ControlState` consumes §13.8 as defined. The consumer fixture in BD-0114 is the D5 side; PO-INF-14 (BD-0162) is the producer side. |
| CO7-I3-2 (d) | Applied | **D4 §14.4 Shortline-1:** a new "Shortline-1 inputs" paragraph:<br>• `ScenarioEnvelope` structure ratings keyed by `StructureIntervalRef`, plus route-side clearance profiles (PO-PLAN-10);<br>• dated block windows and cutoffs in `fx-flat-1` (PO-PLAN-11);<br>• a declared `DutyHistory` per employee, `DeclaredSynthetic` fresh start by default (PO-CREW-10).<br>The OP-05 fixture is renamed as FX-KERN-15's Shortline-1 instance. I also corrected my draft: a runaround shorter than the cut is feasible by split-and-double with the extra moves charged, not a failure. The reverse-direction and trapped-locomotive cases were added. |
| CO7-I3-2 (e) | Noted, no edit | `gen:shortline-mx/v1` keeps `RegimeScope::Synthetic`. |

## 4b. I5 hand-offs

| Row | Disposition | Where |
|---|---|---|
| CO7-I5-7 (a) | Confirmed and applied | The commitment digest is the right handle, so no `HeldOutMechanismSetRef` is needed. The D4 `HeldOutMechanismSet` comment now says so.<br>Aligned with D8 §28.8:<br>• Mechanics step (4): a candidate is confirmed only on mechanisms never in its discovery (tuned against, proposed while interacting with it, or descendants; RC-852, PO-ARENA-13).<br>• A reversal found against a candidate is a discovery finding, not its confirmation score.<br>• The demonstration now confirms the revised slack policy on a different held-out mechanism.<br>• PO-GEN-7's and GATE-GEN-ADVERSARY's text was updated to match.<br>• The `MassAndCustodyConservation` comment now covers money too (D8's conservation list). |
| CO7-I5-7 (b) | Noted, no edit | D8 §27.7's territory slice uses the factored `ControlState` plus track-use regime and indication coverage. That is consistent with §13.8. |
| Sandbox (coordinator note) | Applied, small addition | CO7-I5-7 itself asks nothing about the sandbox; R6's sandbox row CO6-I5-12 was applied in R6. D8 §29.8's r7 standing arm (DR P-04) runs "inside the same sandbox", so the D4 §14.5 "Interlocking sandbox connector" row now says three things:<br>• the instance also serves `StandingBasis::StandingTrial`;<br>• the reviewer script is a registered, versioned world parameter, so the contrast fixture's rescuing reviewer is declared;<br>• both arms' outcomes come from one sealed world under D8's sealed assignment key. |

## 4c. Late hand-offs

| Row | Disposition | Where |
|---|---|---|
| Operator ruling on CO7-I2-1 | Applied | ID-4 and the spine FAF clause were amended with the CO7-I2-1 wording and "FAF 6". In D3, the FAF release facts were already labelled FACT with the Internet Archive caveat. They now also cite the amended ID-4 in:<br>• the §11.4 FACT header;<br>• the §11.4 DESIGN (FAF) bullet;<br>• the §11.8 Tariff cell;<br>• App. J SRC-US-066 (caveats);<br>• App. J J.9;<br>• drafter note 9.<br>D4 has no FAF text (checked by search), so it needed no edit. "FAF6.0" stays HYPOTHESIS. |
| CO7-I5-13 (c) | Applied | D4 §21.4 step 6 now cites "D8 §27.8 `BeliefObject`" (was "I5's §27.6 belief interface") and names its variants `ProbabilisticLaw`, `LawFamily` and `SupportSet`. |
| CO7-I5-13 (b) | Confirmed, no edit | RC-201 stays the refusal for a confidence label without a calibration receipt (D4 §21.4). |
| CO7-I5-13 (e) | Applied | The D4 §14.5 sandbox connector row now registers four versioned world parameters beside the reviewer script: the standing arm's eligibility rule, its volume band, the exposure-regime caps, and the interference population (shared units, lanes and yards). These feed §29.8's `StandingBasis` scope and transport checks. |
| CO7-I5-13 (a), (d) | Noted, no edit | RC-220 and RC-221 are in §31.7; the §28.8 discovery-finding rule matches D4's TF-E text. |
| CO7-I4-2 | Applied; reply CO7-I2-8 | D3 §11.8's Tariff cell cites D7 §22.7.1, which applies the same bridge rule. D7 already reads FACT with "FAF 6" and the amended ID-4 (verified at D7:314), so no further change is asked. |

## 4d. Closing pass (CO7-I6-1)

| Part | Disposition | Where and why |
|---|---|---|
| (a) | Applied | **D3 §11.4**, FAF coverage row, Building cell: "New bead (I6 hand-off CO7-I2-5)" → "BD-0361, BD-0362". This was the cell that failed R35. |
| (b) BD-0361, BD-0362 | Confirmed | WP-07 at M2; upstream BD-0029 and BD-0032; proves PO-SRC-13. This matches the D3 coverage row's M2 and CO7-I2-5 (1). |
| (b) BD-0305 | Confirmed | Moved to WP-08, upstream BD-0032 and BD-0036, and upstream of BD-0162, which proves PO-INF-13 and PO-INF-14. D3 names only "BD-0305", with no WP, so nothing contradicts. |
| (b) BD-0363 | Confirmed | Upstream BD-0153 and BD-0158, and upstream of BD-0189. D4 §14.6 names no bead. |
| (b) BD-0220, BD-0157 | Confirmed | Already cited in D3 PO-INF-15 and D4 PO-YC-9. |
| (c1) TF-E | Confirmed; D4 corrected | BD-0399 and BD-0401 (WP-67) have no edge to BD-0241. Checked by closure: their ancestry includes BD-0330, BD-0175 (GATE-GEN-SHORTLINE), BD-0226 and BD-0384, and not BD-0241. D4's TF-E milestone bullet had listed GATE-GEN-INDEPENDENT as a prerequisite. It now says the validator reuses that gate's TF-D protocol by citation, with BD-0241 as an optional Rail Mill terminal ("was" note kept), and it names BD-0384, BD-0399 and BD-0401. |
| (c2) `gen:mine-rail/v1` | Confirmed; D4 corrected | BD-0402 (WP-67; upstream BD-0330 and BD-0354). The bead line "A WP-15 task" now reads BD-0402 (WP-67).<br>**My own error:** the card cited "GATE-FA-3's scope" for multi-firm FA certification, but GATE-FA-3 is the Mexican family's gate. It now cites GATE-FA-1 and GATE-FA-6 (BD-0212), which is in BD-0402's ancestry (checked). The card is sealed by its own receipt under BD-0330's generated-family protocol. |
| (c3) BD-0066 split | Confirmed; D3 and D4 updated | BD-0328 (generated producer; ancestry has no BD-0032 or BD-0036, checked), BD-0329 and BD-0330, plus BD-0066, BD-0067 and BD-0084. BD-0082's ancestry has no BD-0032, BD-0036 or BD-0066.<br>**D4 changes:** §14.4 "Dependencies by purpose" now names these beads. GATE-GEN-SEAL, which named BD-0084 alone, now says each family is isolated and sealed by its own receipt (BD-0330 generated, BD-0084 Roadbed-derived; "was" kept). PO-GEN-1's fixture cell says each family proves it separately.<br>**D3 change:** §13.10 names BD-0328 and BD-0066. |
| (d) | Confirmed | D3 §11 is `frr-src` (D3 §11 heading and crate table), so D9 §35.1's placement of `PublisherVersion`, `SourceVersionCandidate`, `VersionBridge` and `VersionBridgeRef` in `frr-src` is right. |
| (e) | Confirmed | Suite rows: case 1 → BD-0157; case 7 → BD-0162 and BD-0337, with the BD-0365 rerun; case 8 → BD-0351 with BD-0082's spur geometry. D4 cites the case numbers only. |

No placement is wrong. The closure checks used `scratchpad/r7/i2/scripts/closure.py` over the D10b bead table.

## 5. R6 carry-over

Every R6 row addressed to I2 had been applied in R6 except CO6-I6-6 (c), which was optional. It is now applied as the D3 §11.4 NAIP row (BD-0316 → GATE-INF-SIDING (BD-0189) → M2). CO6-I6-4 needs no D4 change.

## 6. Proposed changes to binding decisions (not applied; operator ruling, CO7-I2-1)

**(1) INTEGRATION_DECISIONS ID-4.**

Current text: "Per R5: FAF5.7 (June 2025) is current, and BTS announced a FAF6 benchmark release on 2026-07-31. Pin FAF5.7 and register FAF6 as a pending source version …"

Proposed replacement:

> Pin FAF5.7 where a committed study names it. FAF5.7.1 (released 2025-08-15) and FAF 6 (released 2026-07-31; base year 2022, zones consistent with the 2022 CFS; per BTS, read from Internet Archive captures because bts.gov returns 403 to plain clients) are published candidate vintages of SRC-US-066. Each is admitted per decision scope through §11's unmodified-reader rule, and any cross-vintage comparison uses a registered version bridge (zones, base year, commodity and mode maps, price bases, revisions, unmatched mass, allocation uncertainty; D3 §11.3–§11.4, PO-SRC-13). Failure to acquire or admit a vintage does not change its publisher-release status, and no vintage replaces a committed one in place.

This matches I1's proposal (CO7-I1-10), with "FAF6.0" replaced by "FAF 6" until the label is read.

**(2) PLAN_SPINE §-line 293.**

Current text: "FAF5.7 (FAF6 benchmark release announced 2026-07-31; R5)"

Proposed replacement: "FAF5.7 (committed pin; FAF5.7.1, released 2025-08-15, and FAF 6, released 2026-07-31, are candidate vintages; R7)".

**What I applied without a ruling.** I applied only the D3 and D4 text that is consistent with both the current and the proposed ID-4: FAF5.7 stays the pin, and the new vintages are candidates. Nothing replaces the pin.

No other binding text is touched. MF-1…18, B8 and the other IDs are unaffected.

## 7. Hand-offs by owner (rows in R7_carryover.md)

- **CO7-I2-1 (Operator):** ID-4 and the spine FAF line (§6).
- **CO7-I2-2 (I1):**
  - replies to CO7-I1-2 and CO7-I1-3;
  - relabel the D1 NS-3 and A.1 FAF facts as FACT, keeping "FAF6.0" as HYPOTHESIS or rewording it to "FAF 6";
  - App. A Grade glossary;
  - the `RegionSemantics` default form.
- **CO7-I2-3 (I3):**
  - D5 §15.13: `RailProfile` support mapping, units, StructureInterval §, and RC-221;
  - D5 §15.6: the `ControlState` projection and following rule;
  - OP-03: screening indexes;
  - OP-05: the case ID for the D4 C4 fixture;
  - OP-16: following separation.
- **CO7-I2-4 (I4):** D7 §22.7 FAF pin and bridge; P-11 pointer (for information).
- **CO7-I2-5 (I6), beads:** the FAF 6 interpreter and bridge bead; BD-0305 re-scope; BD-0162, BD-0220, BD-0073 and BD-0157 proof additions; the SBC potency test bead; the A-06 beads; the A-07 bead; the BD-0066 split and BD-0082 re-point.
- **CO7-I2-6 (I6), registers:**
  - D10a §40 rows for GATE-GEN-ADVERSARY and KILL-GEN-3;
  - §42.2 rows for OPEN-INF-10, OPEN-INF-11 and OPEN-GEN-5;
  - App. B.6 rows for RC-220 and RC-221;
  - App. I FAF;
  - DR §6 suite cases 1, 7 and 8.
- **CO7-I2-7 (I5):**
  - D8 §31.7 rows for RC-220 and RC-221;
  - RC-201 reuse;
  - the §28 fresh-rotation ledger for TF-E;
  - the E14 belief-object names;
  - `MeasurementAction`.

## 8. Verification record

| Source | Client and result | Use |
|---|---|---|
| `www.bts.gov/faf`, `/faf/versions`, newsroom notice | `curl -A "frr-source-check/0.1 (curl)"` and WebFetch: **HTTP 403** (Akamai) | Recorded as a refusal; not worked around |
| Internet Archive captures 20260812141603 (notice), 20260710113857 (versions), 20261019122413 (`/faf`) | Plain UA, HTTP 200 | FAF FACT block |
| `faf.ornl.gov/faf5/`, the FAF6 and FAF5 user guides | Plain UA, HTTP 200 | Version, regions, price basis |
| `ops.fhwa.dot.gov/freight/freight_analysis/faf/` | Plain UA, HTTP 200 | "FAF 6 is now available" |
| USGS Lidar Base Specification, DEM surface treatments | Plain client, 200 | OP-01 FACT |
| Transport Canada CROR, 2026-11-17 version PDF | Plain UA, 200, 2,101,427 B | OP-02 FACT |
| FRA Form 71 guide live endpoint | 403 (r6 and r7) | Stays unresolved |

## 9. Not verified

- **The "FAF6.0" label.** The publisher uses "FAF 6" in the notice, and no versions page after the release was captured. HYPOTHESIS.
- **Live bts.gov content.** Its 2026-11-28 state is unread because of the 403. The archive captures are dated 2026-07-10, 2026-08-12 and 2026-10-19.
- **Modrák et al.** (DOI 10.1214/23-BA1404): cited from the review. My simulation reproduces the blind spot independently.
- **Canadian and Mexican DEM structure treatment** (HRDEM, OGL-CA, CEM): not read. These intervals stay `Unsupported`, and the OGL-CA note is labelled HYPOTHESIS.
- **h_f prior.** LogNormal(log 8 min, 0.5) is a DESIGN default with no source.
- **OPEN-INF-11.** Directional mix and authority segmentation by regime remain to be sourced.
- **FRA Form 71 live endpoint.** Whether it serves the same July 2016 copy is unresolved.

## 10. New IDs, refusal codes and type names

- **PO:** PO-SRC-13, PO-INF-13, PO-INF-14, PO-INF-15, PO-GEN-7, PO-YC-9, PO-YC-10.
- **GATE:** GATE-GEN-ADVERSARY.
- **KILL:** KILL-GEN-3.
- **OPEN:** OPEN-INF-10, OPEN-INF-11, OPEN-GEN-5.
- **Truth family:** TF-E.
- **Refusal codes:**
  - RC-220: a cross-vintage comparison without an admitted `VersionBridge`.
  - RC-221: grade requested on an unsupported `RailProfile` interval.
  - RC-222…229 are unused.
- **Retired IDs:** none reused.
- **D3 types:** `PublisherVersion`, `PublisherRelease`, `SourceVersionCandidate`, `VersionBridge`, `ZoneCrosswalk`, `Allocation`, `PriceBasis`, `SemanticMonitorMode`, `SemanticNull`, `AlarmScope`, `SemanticReview`, `RailProfile`, `ProfileSupport`, `StructureInterval`, `StructureIntervalRef`, `StructureKind`, `CorrelatedError`, `VerticalDatum`, `ClearanceProfile`, `EnvelopeSide`, `EnvelopeBasis`, `CurveGeometry`, `ClearanceStatus`, `ClearanceProfileRef`, `ControlState`, `Dim`, `Known`, `OperatingStatus`, `AuthorityRegime`, `BlockProtection`, `SignalPresentation`, `InterlockingSchema`, `Enforcement`, `ControlPriorSpec`, `ControlFactorSpec`, `FollowingAuthority`, `FollowingRule`, `TrafficPattern`.
- **D4 types:** `MechanismProposal`, `MechanismAdmission`, `AdmissionCheck`, `AdversaryBudget`, `HeldOutMechanismSet`.

## 11. Lint

```
i6_rules_r3.py D10b --plan <all 11 drafts> --own D3 D4
```

**Result: FAIL (3)**, on rules R10 (c), R11 and R14. All 16 D3/D4 entries are the expected bead and register side of my new IDs, closed by CO7-I2-5 and CO7-I2-6:

- 7 POs with no proving bead;
- 3 gate-closure entries: GATE-INF-RULES needs PO-INF-13 and PO-INF-14, and GATE-YC-SYN-01 needs PO-YC-10;
- GATE-GEN-ADVERSARY: no filing gate bead, and no index row;
- KILL-GEN-3: no index row;
- 3 OPEN items with no §42.2 row.

No D3/D4 text defect remains:

- R15 type lint: 0 undefined in both D3 (0/68) and D4 (0/65). This is the final run, after the I3 and I5 hand-offs.
- R16 deny-list: 0 hits.
- The remaining failures in R10, R11 and R14 belong to D5–D8 and are other owners'.

## 12. Structural vs polish

About 75% of the round's edit volume is structural:

- the vintage lifecycle and bridge;
- the drift-null calibration;
- the SBC gate;
- rail elevation before grade;
- the factored control state;
- the capacity form;
- generated-world dependency purposes;
- region semantics;
- the TF-E subsystem;
- the industrial card;
- the maneuver fixture.

About 25% is polish or propagation:

- App. J rows and §9 item 5;
- the P-11 pointer;
- the economic-event wording;
- the OP-03 comment;
- the E14 consumer refinement.

## 13. Agreement summary

| Decision | Count | Items |
|---|---|---|
| Wholeheartedly agree | 13 | EX-01, E12, E11, OP-01, OP-02, OP-16, §9-5, EX-02, E01, OP-03, OP-05, P-11, §9-2 |
| Somewhat agree | 3 | A-06, A-07, E14 |
| Disagree | 0 | — |
| Not applicable | 1 | OP-13 (no T2b balance in D4) |

Sub-point reservations:

- **EX-01:** the review states "FAF6.0" as the publisher label; the read text says "FAF 6".
- **E12:** the empirical Bernstein envelope is about twice Clopper–Pearson at n = 100, so a non-binary source pays roughly double the detection delay.
