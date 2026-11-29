# Round 7 integration log: I6 (D9, D10a, D10b)

Integrator I6, 2026-11-28. Input: the external deep review `FRANKEN_RAILROADS_DEEP_REVIEW_AND_PROPOSED_REVISIONS.md` ("DR"), `R7_contract.md`, `R7_common.md` and every CO7 row addressed to I6. Edited with the Edit tool only: `planning/drafts/D9_partV_substrate.md`, `D10a_partVI_appB_D_G.md`, `D10b_partVII_appC_E_F_H_I_K.md`, and `planning/rounds/R7_carryover.md`, where CO7-I6-1…6 were appended. App. K.3's round row and App. L are not touched. Each edit is marked "r7 (DR <item>)", with a "was" note wherever the old meaning matters. Every R6 carry-over row addressed to I6 was already applied in R6 (each is cited in `R6_integration_I6.md`).

## 1. Summary

- **Verdicts.** 27 W, 5 S, 0 D over the 32 rows in §2. Bead minting for items owned by other integrators is listed separately in §2.3, with no verdict, because those verdicts belong to their owners.
- **Graph.**
  - New: 78 beads (BD-0327…BD-0404: 32 task, 27 test, 19 gate; BD-0404 came in the closing pass, §11) and 2 WPs (WP-66, WP-67).
  - Totals: 404 beads and 938 bead edges (230 added, 9 removed); 67 WPs and 213 WP edges (5 added; one advisory, WP-36 → WP-37, as before).
  - Chains: the bead chain is 55 (was 54) and the WP chain is 29.
  - The next free bead is BD-0405.
- **New IDs in my parts.**
  - POs: PO-DET-7, -8, -9 and PO-SUITE-2.
  - Gates, kill and OPEN: GATE-SUITE-10, KILL-SUITE-3, OPEN-SUITE-3, and GATE-HARN-6, -7, -8.
  - Checks and codes: §44.4 rules 34–38, and RC-530…533 (App. B.6, mirrored in D8 §31.7).
  - Registers: §40.3 rose to 259 rows (24 new), §42.2 to 179 (8 new), and the PO definitions to 310, all proved.
  - No ID was retired. RC-140 was never registered; it is tombstoned to RC-415 (ID-58 (b)).
- **Checkers.** All eight scripts ran through `r7run.sh`, and every rule passes, R1–R40. R35 (a) failed on a D3 cell until I2 applied CO7-I6-1; see §11, Closing pass.

## 2. Decisions per item

### 2.1 Primary items and contract obligations

| Item | Role | Verdict | What changed (file, section) | Reason, with calculation or source |
|---|---|---|---|---|
| EX-02 decouple generated worlds | primary | W | **D10b:** §43.2, §43.5, §43.6; §44.2 (WP-08, WP-15, WP-32 cells); §44.4 rule 34. **D10b §45, new beads:** BD-0327 (`frr-net::schema`, WP-08, M0), BD-0328 (generated-topology producer on the schema and BD-0065's renderer), BD-0329 (generated-family isolation test, PO-GEN-1 part), BD-0330 (generated-family GATE-GEN-SEAL), BD-0331 and BD-0332 (the earliest loop, GATE-HARN-6). **D10b §45, re-pointed:** BD-0036, -0066, -0067, -0082, -0084, -0095, -0102, -0126, -0158, -0273, -0291 and -0321. **Edges:** nine removed: (82,66), (95,66), (102,36), (126,84), (158,84), (273,66), (291,66), (291,84), (321,84). **D9:** §35.1 `frr-net::schema`. **D10a:** §39.12, §40.3 | Before r7, BD-0082 (both Shortline worlds) depended on BD-0066, which depended on BD-0036 and through it on BD-0032. Every synthetic world therefore waited on WP-07's parsers (25 predecessors). §44.4 rule 34 (R36) now checks the closure. The union closure of the six loop roots (BD-0331, -0332, -0328, -0329, -0330, -0082) is 103 beads and contains no WP-07 bead, BD-0036 or BD-0305. The WP-08 → WP-15 edge stays, but it carries only BD-0327, and the bead closure is authoritative (§44.2 WP-15 cell). BD-0142 ← BD-0032 was added directly, because the removed BD-0102 ← BD-0036 edge had carried its FAF5 path (R28) |
| EX-02, "represent dependencies by purpose" | primary | S | D10b §45.1: each of the 19 new ID-55 rows is tagged [build], [contract], [calibration], [qualification], [publication] or [release], with a DESIGN paragraph | Agreed: the purpose should be visible, and a publication prerequisite must not block a synthetic test. Correction: every tagged edge stays a blocker in r7. The only binding non-blocking form is the advisory edge (WP-36 → WP-37), and turning tags into scheduling semantics would change the `br` export (§44.4 rule 21). EX-02's real decoupling is done by the graph surgery above, not by the tags. Tagging the 26 pre-r7 rows and carrying the tags into `br` labels is proposal P1 |
| EX-03 FA money core | primary | W | **D9:** §32.3 `MoneyRegistryBinding`, `MoneyFault::RegistryAlias` and `InexactRounding`; §32.7 PO-DET-9; §34.2 `fa-money-core` row (Evaluate) and "Money core reuse"; §34.4 GATE-SUITE-1. **D10b:** BD-0346 (battery, suite case 16, M0) and BD-0347 (GATE-SUITE-1 admission, M0); App. F.2 FD-FA-RAIL-17. **D10a:** App. B.6 RC-532; §40.3.9 | **FACT** (`git show` on the local FA clone at `f32c64a6`): `publish = false`, `#![no_std]`, `#![forbid(unsafe_code)]`, no dependencies, `Amount { unit: UnitId, mantissa: i128 }`, and a registry-local `UnitId(pub u32)`. Because a `UnitId` is an index into one book's registry, a mantissa forwarded with a bare unit from another registry can alias silently. That is why the adapter has its own binding and RC-532. Adoption is gated: if any battery case disagrees, the in-repo core stays the reference. I also fixed App. F.2's section pointer, from §32.2 to §32.3 and §34.2 |
| EX-04 executable semantic contracts | primary | W | **D9:** §32.2 typed equations; §35.2 `xtask plan-check` row. **D10a:** §39.3 `CounterexampleRef`; §39.5 suite table. **D10b:** BD-0333 (WP-01, M0; registries and contract checks); §44.4 rules 34–37 and BD-0003's rule 38; BD-0334 (Claim projection fixture); BD-0344 (typed equations). **Prototype:** `i6_rules_r7.py` | This extends the existing registries and plan-check instead of adding a parallel approval system, which is what the review asks. Rule 36 (R38) holds 53 shared types to one Rust definition and one §35.1 home each. Its first run found five r7 types with no home (`RegionSemantics`, `SensitivityDomain`, `ConfidenceRegion`, `VersionBridge`, `CounterexampleRef`), which shows that the rule catches real drift |
| P-12 UtcMillis time scale | primary | W | **D9:** §32.4 `TimeScale`, `ConversionPolicy`, `TimeLabelEvidence` and `SmearFunctionId`; `UtcMillis` is the POSIX-millisecond profile; `CalendarFault::UndeclaredScale` (RC-530) and `LeapSecondLabel` (RC-531); `ClockWitness` gains scale and conversion; §32.7 PO-DET-7; §33.1 separates the monotonic clock from the civil clock. **D10b:** BD-0345 (M0, WP-03; suite case 15); §43.5. **D10a:** App. B.6 | **FACT**, fetched with a plain client: IERS `Leap_Second.dat` (through Bulletin C 72, July 2026; expires 2027-06-28) gives TAI−UTC = 36 s from 2015-07-01 and 37 s from 2017-01-01. So 2016-12-31T23:59:60Z existed, and no leap second has been added since. RFC 3339 and RFC 9557 were read for the label grammar and the UTC reference note. The smear arithmetic is in §5 |
| P-13 milestone summaries | primary | W | **D10b:** §43.7 "Kill and fallback": KILL-ECON-1 retires routine C3 only within qualified C2 or bounded-approximation support, KILL-ECON-2 keeps decision-preserving admission, and KILL-AGENT-PLANEX's reference is the evidenced winning baseline with its registered coordinator. §43.10 Demo: revocation blocks later admissions under an older epoch, and already-admitted effects keep their identity, charge and recovery obligations. BD-0202, BD-0198 and BD-0235 carry P-13 acceptance 1, 2 and 3. §44.4 rule 37 (R39) | All three contradictions are real. I compared each milestone line with its owner text: D7 §22.15, D8 §30.17, and D8 §29.7 step 8 with PO-AUTH-9. The review's three acceptance tests are now bead acceptance, so the milestone demonstrations run the owner predicates instead of matching prose |
| §4 GitHub: consumer admission record | primary | W | **D9:** §34.1 doctrine (reuse is admitted per capability, never per repository); §34.2 rows re-read at the review's commits; §34.4 `ConsumerAdmission`, `ArithmeticClass`, `ProblemClassId` and `DeterminismClassId`; GATE-SUITE-1 requires one record per reused capability; RC-533 for a call outside the admitted class. **D10b:** BD-0333's `registries/consumer_admissions.toml` and `problem_classes.toml` schemas; App. F. **D10a:** App. B.6 | Each of the review's eight observations was re-read in the local clones; the FACT cells are in D9 §34.2. Seven were confirmed. **asupersync:** discrete `Posterior { probs: Vec<f64> }`, with no credal or interval constructs. **fastmcp_rust:** HEAD `83e91863` pins `=0.6.2`; the review's commit `b560b529` is not in the local clone. **FA README:** cross-book translation and CTA are "not available yet". **fmine-lp:** PDHG in `f64`, with a certified bound under outward rounding. **fmine-optimize:** pseudoflow with the input cap 2⁶². **fsci-opt 0.5.2:** dense LU; HiGHS is not linked. **fs-tropical:** dense `f64`, capped at 256 nodes. **frankensqlite:** `fsqlite-core` declares asupersync unconditionally, so the review's point is confirmed and understated. One correction: franken_networkx checks its arithmetic at the boundary (inputs and outputs, with unchecked `i128` internals justified by the entry bound), not at every operation |
| §6 "First": counterexample suite | primary | W | **D10a:** §39.5 suite table (18 cases); §39.12 GATE-HARN-7. **D10b, new beads:** BD-0335…0346, BD-0351, BD-0353 and BD-0357. **D10b, amended:** BD-0157 and BD-0162. BD-0348 files GATE-HARN-7 at the M1 exit and lies in BD-0176's closure. §43.6; §44.4 rule 35 (R37) | The suite has the review's twelve cases plus six r7 corrections that need the same treatment (cases 13–18). Each has a counterexample, a green control, a named mutant, an owner PO and an M0–M1 bead. The cases are named "DR suite case n", not with a new F-DR prefix (I5 suggested F-DR), to avoid a new ID family. All arithmetic was rechecked (§5) |
| §6 "Second": regenerate indexes and owner views (my part) | partial | W | **D10a:** §40.3, §42.2, App. B.6, App. D. **D10b:** §44.3, §44.4 result cells, §45.7; App. E, F and I | Regenerated, not appended as errata. App. D rows were copied from the live owner cards |
| §6 "Third": earliest synthetic company loop | primary | W | **D10b:** BD-0331 (one logged run on `gen:shortline-mini/v1` from a clean checkout, with no source snapshot and no parser); BD-0332 (GATE-HARN-6, M1); §43.6. **D10a:** §39.12 | The loop crosses operations, evidence, agent action, C3-priced economics and arena evaluation. Its closure is parser-free (R36) |
| §6 "Fourth": highest-value demonstrations | primary | S | **WP-66:** the atlas (BD-0374, BD-0375 at M4), NS-11 v0 (M3) and v1 (M4). **WP-67:** reliability products (BD-0385…0387, M5), choose-how-to-learn (BD-0388) and inverse design (BD-0394, BD-0395). Both WPs are research lanes whose records the exit reviews wait to see filed, never to see pass | I agree with the pairing. Correction: both are staged after their prerequisites. The atlas needs BD-0201's capital cards and BD-0341's `FlipBoundary` (M1–M2). The reliability product needs portfolio-aware C3 pricing (BD-0203) and Trip Plan's reservation constraint. The first small demonstration is NS-11 v0 at M3. I read the review's "initial pair" as the first expansions, not as M1 work |
| §9 item 3: GB-ECON-1 index | primary | W | D10a App. D GB-ECON-1 | The index now states KILL-ECON-1's canonical trigger (D7 §22.15, D1 BET-4). A flip rate below 2% is a diagnostic and never the trigger alone. R39 fails any KILL-ECON-1 cell that pairs it with "below 2%" without "diagnostic" |
| §9 item 4: GB-ARENA-3 index | primary | W | D10a App. D GB-ARENA-3 | The title and falsifier are copied from D8 §28.14's live card, which I5 confirmed as canonical (CO7-I5-4 (b)). "The terminal reference is free" is on R39's retired-phrase list |
| A-07 industrial scenario contract | primary | S | **D9:** new §34.5 (`IndustrialScenarioContract`, six laws as PO-SUITE-2, GATE-SUITE-10, KILL-SUITE-3, OPEN-SUITE-3); §35.1 `frr-interchange::industry`. **D10b:** BD-0354…0356 (WP-67, M5) and BD-0402 (M6). **D10a:** §40.3.8, §42.2 | Adopted, with three corrections. (1) No new crate: spine §8's crate list is binding, and Tariff's `frr-interchange` already owns commitments and settlement between firms; the kernel does not depend on it. (2) No Cargo edge to any `fmine-*` crate: the mine adapter reads a digest-pinned export. (3) Staged M5–M6. A separate `frr-industry` package is proposal P2 |
| A-08 flagship decision case (§43 demo) | secondary | W | **D10b:** §43.8 Demo (NS-11 v0 beside the program gate, not an M3 exit gate) and §43.9 (v1); BD-0370…0373 (WP-66, with an M3 exception for BD-0370 and BD-0371). **D10a:** §39.12 GATE-HARN-8 (items (a)–(d)) | Done as CO7-I1-9 asked. GATE-HARN-8 is never an exit gate |
| E07 / `AmountResult` registration | contract | W | **D9:** §32.2 `AmountResult<T>`, `UnresolvedReason`, `PairingWitness` and the paired-difference rule; §32.7 PO-DET-8; §35.1 `frr-core` home. **D10b:** BD-0344 (M0), BD-0341, BD-0138; §43.5 | The unpaired difference Point{100, (90, 110)} − Point{95, (85, 105)} is enclosed by [90 − 105, 110 − 85] = [−15, 25]. A midpoint fill would invent Point{5}. Only a `PairingWitness` justifies the point |
| D9 §35.1 homes for every r7 type | contract | W | D9 §35.1 sub-bullets "From I1, I2 and this part", "From I3", "From I4" and "From I5", plus the edge adjustments; §35.2 adds `plan` → `assets` | Each shared type has one definition and one home (R38: 53 types). Three placements changed to keep the DAG acyclic, with meaning unchanged. `RegretAttribution`, `RegretChannel`, the `AttributionBasis` family and `MeasurementCost` go to `frr-core`. `ValueBasisRef`, `ReliabilityProductId` and `ReliabilityProductRef` go to `frr-core::key` (CO7-I6-3, CO7-I6-4) |
| App. B.6 refusal codes | contract | W | D10a App. B.6: RC-220/221, RC-320–323, RC-410–415, RC-530–533, RC-620/621, RC-731–734 and RC-850–852; RC-307 amended; the RC-140 tombstone, pointing to RC-415 (ID-58 (b)); an RC-406 note | Each code has its D8 §31.7 row (I5), and its family and exit code follow the registry: 2xx exit 3; 3xx and 4xx exit 7; 5xx exit 8; 6xx and 8xx exit 3; 7xx private |
| §40.3 and §42.2 registers | contract | W | D10a §40.3: 24 new index rows, filing cells, and alignment of the amended rows (GATE-ARENA-3; GATE-AUTH-4, -5 and -MATRIX; GATE-CAB-2; GATE-KERN-4 and -9; GATE-MICRO-1; GATE-PLAN-4; GATE-YARD-1; GATE-CREW-1). §42.2: 8 OPEN rows (OPEN-INF-10, OPEN-INF-11, OPEN-GEN-5, OPEN-DEC-4, OPEN-CAP-5, OPEN-KERN-12, OPEN-MICRO-5, OPEN-SUITE-3) | R10, R11, R14 and R27 pass over 259 index rows, 179 OPEN rows and 142 timed rows |

### 2.2 Secondary items

| Item | Role | Verdict | What changed | Reason |
|---|---|---|---|---|
| EX-01 FAF 6 | secondary | S | **D10b:** App. I FAF row; BD-0361 and BD-0362 (WP-07, M2 by exception); BD-0224; §44.2; §45.1 | I adopted the version-migration design: FAF5.7 stays the committed pin, FAF5.7.1 and FAF 6 are candidates, and comparison goes through `VersionBridge`. Correction: the label is "FAF 6", as in BTS's release record per I2's D3 FACT, and "FAF6.0" stays HYPOTHESIS. bts.gov answered "Access Denied" to my plain client (2026-11-28), so I did not re-verify the dates. faf.ornl.gov redirects to `/faf6/`. Amending ID-4 belongs to I2 and the operator |
| EX-05 exclusion vs legal impossibility | secondary | S | **D9:** §37.2 table row and intro ("Kind of limit"; an approval in one control program widens no other); §37.5 adds three fixtures to GATE-SEC-2's battery. **D10a:** §40.3.4. **D10b:** BD-0125 (EX-05 fixture), BD-0360 (`LimitBasis`) | The review is right that a project exclusion is not a statement that the act is illegal. I adopted that as wording inside OD-06 and OD-10. ID-51 and MF-13 are binding, and their rewording is I1's proposal CO7-I1-10. I applied nothing that needs that ruling, and EC-5 stays absent |
| E03 integrated hazard | secondary | W | **D10b:** App. E.13. **D10a:** App. D GB-ARENA-2. Suite case 2 (BD-0343) | Stopped exponential with λH = 3: Var N = 0.04731 and Var Λ = 0.69880 at the same mean 0.95021. The integrated hazard is therefore not a lower-variance substitute in general. The 21,560 / 43 figure is now scoped to GB-ARENA-2's `ExogenousExposure` reading at CV 0.3 (I5's text) |
| E05 bundles vs commitment groups | secondary | W | BD-0201 (PO-CAP-10, `CommitmentGroup`) and BD-0338 (suite case 12, M1) | The staged policy is worth −1 − 0.2 + 0.5 × (12 − 5) = 2.3, against 0 for committing to both and −1.2 for the study without B |
| E11 data-dependent SBC | secondary | W | BD-0363 (M2, WP-36; depends on BD-0153 and BD-0158) is upstream of BD-0189 (GATE-YC-SYN-01); D10a §40.3.5 | Its prior-returning, shuffled-data and dropped-factor mutants must fail against an exact oracle |
| OP-01 elevation before grade | secondary | W | BD-0305 is re-scoped to the `RailProfile` producer and moved from WP-07 to WP-08. BD-0162 now depends on BD-0305 and proves PO-INF-13 and -14. BD-0337 and BD-0365 are new. §44.2; §40.3; §42.2 OPEN-INF-10 | Suite case 7: a level bridge read from terrain shows a 20 m drop over 200 m, a 10% grade, i.e. W·G = 10,000 t × 9.81 m/s² × 0.1 = 9.81 MN. That uses the railway grade-resistance convention; sin(atan 0.1) gives 9.76 MN |
| OP-08 hybrid boundary | secondary | W | BD-0281 runs the rewritten T-KERN-11 (boundary ports, port ledgers, circulation), and BD-0193 cites it | As D5 §15.19 specifies |
| OP-11 verifier data-only | secondary | W | **D9:** §35.1 `frr-crew::project`; §35.2 symbol-level forbidden-imports row. **D10b:** BD-0092, BD-0093, BD-0094; §44.2 | `verify` reaches none of `project`, `plan` or `check` at symbol level. A crate-level rule cannot see a module edge inside one crate |
| OP-14 RNG address uniqueness | secondary | W | D9 §36.3 bullet | Addresses are unique, values are not. A repeated 32-bit value becomes more likely than not at n ≈ √(2 ln 2) · 2¹⁶ = 77,163 draws |
| P-02 role instance isolation | secondary | W | BD-0335 (suite case 4, M1), BD-0196 (seven execution-state cases, M2) and BD-0272 (RC-320's mixed batch) | As D8 §30.8 specifies |
| P-10 variance vs standard deviation | secondary | W | D10b App. E.11 GB-ECON-2 fixture | Recomputed in §5. The mutant halves σ under a "variance" label and must fail |
| A-01 decision validity atlas (beads) | secondary | W | BD-0374 and BD-0375 (WP-66, M4; GATE-DEC-4 and the atlas half of KILL-DEC-2); BD-0372 (NS-11 v1) depends on BD-0374 | As CO7-I4-7 (9) asked |
| P-11 demurrage clock (D9 touch) | secondary | W | D9 §32.4's DST example cites D7 §22.8.1's separately registered demurrage instrument | One clock law, owned by D7 |

### 2.3 Beads minted for other owners' items (applied as requested unless marked)

- **A-02.** BD-0369 (M2), BD-0379 (M4) and BD-0388 (M5). *Adjusted:* BD-0369 does not depend on the A-02 bead. BD-0379 reads BD-0369's EVSI, so that edge would have made a cycle.
- **A-03.** BD-0382, and BD-0389…0393. *Adjusted:* BD-0391 (GATE-ARENA-5) now also depends on BD-0393 (GATE-DEC-5), as D8's owner row requires (CO7-I5-14).
- **A-04.** BD-0385…0387, and BD-0386 (PO-PLAN-1's `ClaimSource::Reservation` part).
- **A-05.** BD-0394 and BD-0395.
- **A-06.** BD-0384 (the M4 rehearsal) and BD-0399…0401. *Adjusted:* they sit in WP-67, not WP-15. They reuse GATE-GEN-INDEPENDENT by citation and have no edge to BD-0241, the optional Rail Mill terminal, because §44.4 rule 4 keeps optional branches out of every exit review's ancestry.
- **E01.** BD-0157.
- **E02.** BD-0343.
- **E04 and E06.** BD-0201 and BD-0341.
- **E08.** BD-0334 and BD-0367, with BD-0168, -0214 and -0215.
- **E12.** BD-0073.
- **E13.** BD-0368, BD-0376 and BD-0377.
- **E14.** BD-0378 (with BD-0369 and BD-0388).
- **EX-06, P-05, P-07 and P-08.** BD-0340.
- **OP-02.** BD-0162.
- **OP-03.** BD-0352, BD-0358 and BD-0366. *Adjusted:* a downward `plan` → `assets` edge (D9 §35.2), and the WP edge WP-18 ← WP-21.
- **OP-04 and OP-07.** BD-0349 and BD-0359, with BD-0120.
- **OP-05.** BD-0350 and BD-0351.
- **OP-06.** BD-0359, BD-0364 and BD-0266.
- **OP-09.** BD-0175 and BD-0353.
- **OP-10 and OP-12.** BD-0357.
- **OP-13.** BD-0336, with the BD-0265 rerun.
- **OP-15.** App. D GB-PLAN-3.
- **OP-16.** BD-0220.
- **OP-17.** BD-0380, BD-0381 and BD-0396.
- **OP-18.** BD-0383, BD-0397 and BD-0398.
- **P-01.** BD-0360. *Adjusted:* WP-17 at M1, not WP-40, because WP-40 and BD-0206 are M2 work.
- **P-03.** BD-0342 and BD-0258.
- **P-04.** BD-0257, BD-0258 and BD-0326.
- **P-06.** BD-0339.
- **E10.** App. D GB-GYM-2.

## 3. Counterexample, green control and named mutant

The 18 DR suite cases are tabulated with their owners and beads in D10a §39.5. In summary:

| Case | Mutant that must fail | Bead |
|---|---|---|
| 1 | The 0.5-nat domain labelled "68% confidence"; a scalar region reused as a joint one | BD-0157 |
| 2 | `rao-blackwell-everywhere` | BD-0343 |
| 3 | `summed-hazard` | BD-0343 |
| 4 | `shared-self`, `mixed-batch` | BD-0335 |
| 5 | `floor-as-receipt` | BD-0342 |
| 6 | `no-storage-term`, `storage-as-dissipation` | BD-0336 |
| 7 | `terrain-on-structure` | BD-0337, BD-0162 |
| 8 | `capacity-and-length-only` | BD-0351 |
| 9 | `static-count` | BD-0353 |
| 10 | `None`-as-fresh, crew-hours | BD-0357 |
| 11 | `c3-plus-cvar` | BD-0339 |
| 12 | `no-stop-option`; D7's `split-forced-bundle` | BD-0338, BD-0201 |
| 13 | `mut-dr-13-midpoint` | BD-0344, BD-0341 |
| 14 | `mut-dr-14-units` | BD-0344 |
| 15 | `mut-dr-p12-clamp`, `mut-dr-p12-smear-as-utc` | BD-0345 |
| 16 | `mut-dr-ex03-bare-unit` | BD-0346 |
| 17 | `all-cash-as-enterprise`, `open-legs-only` | BD-0340 |
| 18 | `midpoint-fill` | BD-0341 |

Case 1's mutants are behaviours (D2 §7.3), not identifiers. BD-0157's acceptance quotes them ("68% confidence"), and R37 matches on that quote. Case 7's BD-0162 is the only row that passes through its owner PO (PO-INF-13), whose D3 row names the mutant. The corrections outside the suite:

| Correction | Counterexample | Green control | Named mutant or planted violation (must fail) | Checked by |
|---|---|---|---|---|
| EX-02 | The planted edge BD-0328 ← BD-0036 brings the claim ledger, and through it the parsers, into the loop's closure | The live 103-bead closure has no WP-07 bead, BD-0036 or BD-0305 | R36 `--selftest` plant | §44.4 rule 34 |
| EX-04 | A second `enum GuaranteeKind` in D8 | One definition, in D2 §8.3 | R38 `--selftest` plant; suite case 14 | Rule 36; BD-0333 |
| §4 | `fsci_opt::linprog` admitted as "HiGHS"; `fmine_lp` admitted as a MILP solver | The `fmine_lp` LP-relaxation bound with its certificate, inside its admitted class and size | Both plants fail GATE-SUITE-1; a call outside a record returns RC-533 | D9 §34.4 |
| EX-03 | `UnitId(1)` means USD at scale 2 in one registry and CAD at scale 2 in another | Every battery case agrees between the in-repo core and `fa-money-core` | `mut-dr-ex03-bare-unit` | BD-0346 |
| P-12 | 2016-12-31T23:59:60Z; a smeared stamp read as UTC | A no-leap interval under `NoLeapInSupport` | `mut-dr-p12-clamp`, `mut-dr-p12-smear-as-utc` | BD-0345 |
| P-13 (1) | A C3 cost failure while the cheap model's error band crosses the threshold | Escalation, or an unresolved or screen-only result | Admitting the cheap answer because the budget failed | BD-0202 |
| P-13 (2) | A qualifying OR or default baseline wins while the LLM coordinator has no scoped evidence | The admitted winning composition is selected | Silently adding the LLM | BD-0198 |
| P-13 (3) | Admit one send, revoke the epoch, then a late acknowledgement arrives | The effect reconciles exactly once and stays charged until settlement; a stale-epoch send is refused | Clearing all old charges, or rejecting every old receipt | BD-0235 |
| §9 items 3–4 and P-13 text | "invalidates every older release" restored in §43.10 | The live §43 and App. D | R39 `--selftest` plant | Rule 37 |
| Milestone exceptions | WP-66's exception widened to BD-0373, an M4 record that depends on BD-0372 | The 11 live exception beads | R40 `--selftest` plant | Rule 38 |
| OP-14 | Two distinct addresses that return equal `u32` values | Address aliasing refused with `DrawFault::KeyMismatch` | Using a drawn value as an identity | D5 §15.10 (owner) |
| P-10 | σ_rail = 0.6 d labelled "variance halved" | `var_rail_days2 = sigma_rail_days²` checked before use | Halving σ under a "variance" label | App. E.11 fixture |
| E03 | Stopped exponential with λH = 3 | Fixed-exposure Poisson | `rao-blackwell-everywhere` | Suite case 2 |

## 4. Checker results (2026-11-28, `r7run.sh`, `python3 -I`, all eleven drafts)

| Script | Result |
|---|---|
| `i6_amended_rules.py`, `i6_rules_r2.py` (R1–R9) | PASS: 67 WPs, 213 edges, sinks WP-53, -60, -61 and -65; 404 beads, 938 edges; leaves BD-0241, -0254, -0255 and -0263; 45 map rows |
| `i6_rules_r3.py` (R10–R17) | PASS: 310 PO definition rows, all proved; 258 register gate rows; 179 register OPEN rows; 0 undefined types in every part; 0 deny-list hits; §43.6 lists 55 gates and all 55 are filed. Self-test: all 8 plants fail |
| `i6_rules_r4.py` (R18–R24) | PASS: R18 over 52 pairs; R19 over 38 rows; R20 lists 30 terse rows; R21 over 7 dated cells; R22 over 18 multi-milestone WPs; R23 0 hits; R24 404 references and 938 edges round-tripped. Self-test: all 7 plants fail |
| `i6_rules_r5.py`, amended in r7 (R25–R30) | PASS: R25 over 7 pairs. R26 exit sets: M0 11/11, M1 55/55, M2 43/43, M3 19/19, M4 6/6, M6 5/5. R27 over 142 rows. R28 over 62 pairs and 31 artifacts. R29 65/65 (64/64 before the closing pass). R30 over 88 gate beads. Self-test: all 6 plants fail |
| `i6_rules_r6.py` (R31–R34) | PASS: chain 29, L0–L28; the §45.7 facts match (bead chain 55); next free BD-0405; 11 exceptions. Self-test: all 4 plants fail |
| `i6_rules_r6b.py` (R35) | PASS after I2's fix. Before it, (a) failed because D3:562 had no building bead; I handed that off as CO7-I6-1, and the scratch copy with the fix passed. Self-test: all 4 plants fail |
| `i6_rules_r7.py`, new (R36–R40) | PASS: R36 over 103 beads; R37 over 18 rows; R38 over 53 types; R39 over 4 phrases and 3 fixtures; R40 over 11 exception beads. Self-test: all 6 plants fail |

Failures found and fixed along the way:
- **R8:** seven new test beads had no PO. I added Proves sentences, and PO-DET-8 and PO-DET-9 for BD-0344 and BD-0346.
- **R19:** BD-0336's sentence also claimed all of PO-MICRO-4. I reworded it.
- **R27:** GATE-HARN-8's and KILL-DEC-2's M4 parts failed. I amended `mile()` in r5 and wrote WP-66's milestone cell as "M4; M3 for BD-0370 and BD-0371".
- **R28:** BD-0142 lost its path to BD-0032. I added the direct edge.
- **R37:** BD-0341 did not name `mut-dr-13-midpoint`. It does now.
- **R38:** five types had no §35.1 home. They have one now.
- **R32:** after the late BD-0391 ← BD-0393 edge, §45.7 still stated chain 54 while the computed chain was 55. I regenerated §45.7.

Simulation: `scratchpad/r7/i6/sim/D3_waybill_roadbed_fieldbook.md` differs from the live D3 only on line 562, and R35 passes on it.

## 5. Calculations (all recomputed in `scratchpad/r7/i6/math.py` or inline)

- **Case 1.** Coverage of the 0.5-nat domain is erf(1/√2) = 0.682689. The 95% likelihood drop is χ²₁(0.95) / 2 = 3.841459 / 2 = 1.920729 nats, so the region is 1.1 ± 1.959964 = [−0.860, 3.060].
- **Case 2.** With T ~ Exp(1) and H = 3:
  - E N = E Λ = 1 − e⁻³ = 0.950213.
  - Var N = p(1 − p) = 0.047308.
  - E[min(T, 3)²] = 2(1 − 4e⁻³) = 1.601703, so Var Λ = 1.601703 − 0.902905 = 0.698799.
- **Case 6.** ½ × 10⁶ N/m × (0.01 m)² = 50 J.
- **Case 7.** 20 m / 200 m = 10%. 10⁷ kg × 9.81 m/s² × 0.1 = 9.81 MN. The exact sine gives 9.761 MN.
- **Case 10.** 30 starts × 8 h × 2 persons = 480 employee-hours, and 480 / 160 = 3 employees. The crew-hours mutant gives 240 h, i.e. 1.5 employees.
- **Case 11.** Two USD 1,000 penalties, each with p = 0.1, give E[L] = 200. CVaR₀.₉ by dependence:
  - Exclusive: P(1,000) = 0.2, so the worst 10% is all 1,000, giving 1,000.
  - Independent: P(2,000) = 0.01 and P(1,000) = 0.18, so (0.01 × 2,000 + 0.09 × 1,000) / 0.1 = 1,100.
  - Correlated: P(2,000) = 0.1, giving 2,000.
- **Case 12.** Staged: −1 − 0.2 + 0.5 × 7 = 2.3. Commit to both: −1 − 5 + 0.5 × 12 = 0. Study without B: −1.2.
- **Case 13.** [90 − 105, 110 − 85] = [−15, 25].
- **Case 15.** The 24-hour linear smear runs from 12:00 to 12:00 and puts 86,400 labelled seconds over 86,401 SI seconds.
  - The stamp 00:00:00.300 is 43,200.3 labelled seconds after the smear starts. That is 43,200.3 × 86,401 / 86,400 = 43,200.800 SI seconds, i.e. UTC 23:59:60.800.
  - The cutoff falls at 43,201 SI seconds, so the stamp is 0.19999653 s, about 0.2 s, before it.
  - Read as plain UTC, the stamp looks 0.3 s late.
  - Across the leap second, 23:59:59 → 00:00:01 is 2 s apart in POSIX time and 3 s in SI time.
- **Case 17.** 100 − 105 / 1.10 = 4.5454… = 50/11. The matched 5% kernel gives 100 − 105 / 1.05 = 0.
- **GB-ECON-2 (P-10).** Inputs: V = $80k, r = 12%, Δt = 2.5 d, z = 1.65, σ_truck = 0.3 d, P_late,truck = 1%, $1,400 dray plus lift, and $1.40/mi. Results:
  - Base: 1,246.2935 mi at L = $8k and 2,146.2935 mi at L = $50k.
  - Standard deviation halved (σ_rail = 0.6 d, P_late 2%): 1,113.4090 and 1,413.4090 mi, worth $1,026.0384 per JIT load.
  - Variance halved (σ_rail = 1.2 / √2): 1,121.1129 and 1,421.1129 mi, worth $1,015.2529 per JIT load.
- **GB-PLAN-3 (OP-15).** Saving per car: 17 h × $1.37 + $50 = $73.29, so 2,000 / 73.29 = 27.29 cars/day. The mutant compares v · (17 + 50 / 1.37) with $2,000 and gives 2,000 / 53.50 = 37.39 cars/day.
- **OP-14.** √(2 ln 2) × 65,536 = 77,162.7.

## 6. Proposed changes to binding decisions (for the operator; applied only where no ruling is needed)

- **P1. Dependency purposes as `br` labels.** §45.1's purpose tags are documentation in r7, and every tagged edge remains a blocker. Proposed: export each edge's purpose as a `br` label, tag the 26 pre-r7 ID-55 rows, and let a later ruling decide which purposes, such as [publication] into a synthetic test, may become advisory under §44.4 rule 6's advisory mechanism. This would change ID-55's direct-edge semantics and the `br` export (rule 21), so it needs a ruling.
- **P2. A separate `frr-industry` package (spine §8).** A-07's contract is the module `frr-interchange::industry` (D9 §34.5, §35.1). If terminals or energy firms join, a separate package would add to spine §8's binding crate list. Proposed for a ruling at that time; nothing depends on it now.
- **P3. Extending ID-54 to the research lanes.** The M4 and M5 exit reviews (BD-0249, BD-0256) and the M6 review (BD-0263) now wait for WP-66's and WP-67's records to be filed, whatever their outcome (WP-58 ← WP-66, WP-62 ← WP-67). They never wait for those records to pass. This extends ID-54's "dispositions recorded at the exit review" rule, which the spine's M5 row applies to GATE-AUTH-4 and GATE-FA-3, to the deep-review expansions. Proposed for confirmation; the alternative is to make the two WPs branch terminals like WP-53.
- **P4. Checker convention.** §44.4 said that no checker script changes an earlier one. r7 amended `i6_rules_r5.py`'s `mile()` to honour §44.2's "Mk for BD-nnnn" exceptions, and §44.4 rule 38 (R40) now guards that order. Proposed: accept the amendment, or require a standalone r7 replacement for R27 in the next round.
- **Proposals I raise no ruling on:** EX-05's ID-51 and MF-13 wording is I1's CO7-I1-10, and EX-01's ID-4 amendment is I2's and the operator's.

## 7. Hand-offs by owner (rows in R7_carryover.md)

- **I2: CO7-I6-1.**
  - Set D3:562's Building cell to "BD-0361, BD-0362". I2 has applied this, and R35 passes.
  - Confirm the TF-E harness in WP-67 with no edge to BD-0241, `gen:mine-rail/v1` in WP-67, and the BD-0066 split with per-family PO-GEN-1 and seal receipts.
  - Confirm the `frr-src` homes, and the suite cases 1, 7 and 8.
- **I3: CO7-I6-2.**
  - Name the parts in D5's PO rows: BD-0336 and BD-0337 prove only parts of PO-MICRO-4 and PO-MICRO-7.
  - Confirm the `plan` → `assets` edge and the PO-PLAN-1 Reservation part (BD-0386).
  - For information: the bead placements.
- **I5: CO7-I6-3.**
  - Update D8's home cells for `RegretAttribution`, `RegretChannel` and `MeasurementCost` (now `frr-core`).
  - Use the suite naming and mutant spellings.
  - For information: the placements from CO7-I5-2, and BD-0391 ← BD-0393.
- **I4: CO7-I6-4.**
  - Update D7's home cells for the `AttributionBasis` family (`frr-core`), `ValueBasisRef` and `ReliabilityProductId`/`Ref` (`frr-core::key`).
  - For information: BD-0369 without the A-02 edge, BD-0360 in WP-17, and the placements from CO7-I4-1 and CO7-I4-7.
  - Fix D7:1859's "D9 §32.2" pointer to §32.3 and §34.2.
- **I1: CO7-I6-5.**
  - For information: §39.5's suite, CO7-I1-8 and CO7-I1-9 applied.
  - Confirm the `RegionSemantics` family in `frr-claim`.
- **Operator: CO7-I6-6.**
  - Regenerate `_ID_INDEX.md`.
  - Write the App. K.3 round-7 row.
  - Rule on P1–P4.
  - Relay CO7-I6-1 (a) to I2.

**CO7 rows received and applied:**
- CO7-I1-8 and CO7-I1-9.
- CO7-I2-5 and CO7-I2-6 ((f) is moot: D10a has no PO register).
- CO7-I3-6 … CO7-I3-10.
- CO7-I4-1, -3, -6, -7, -8 and -9 (CO7-I4-8's guard rows have no App. B home).
- CO7-I5-1 … CO7-I5-4, CO7-I5-12, and CO7-I5-14 (BD-0391).

## 8. What I could not verify

- **The FAF 6 release record and dates.** bts.gov returned "Access Denied" (Akamai) to a plain client on 2026-11-28, so I made no second request and no workaround. The FAF 6 FACT is I2's D3 §11.4 record, and the "FAF6.0" label is HYPOTHESIS.
- **The review's fastmcp_rust commit `b560b529`.** It is not in the local clone, so its pin is the review's observation. It agrees with HEAD `83e91863`.
- **GB-ARENA-2's 21,560 / 43 episode figures.** I did not re-derive them; they are D8's numbers at an assumed CV of 0.3. App. E.13 now scopes them instead of generalizing them.
- **Builds and benchmarks.** None of the sibling-library statements are builds or benchmarks; they are file reads at pinned commits, as in the review.
- **The ownership checker with the spine argument.** It flagged pre-r7 prose in WP-35's crate cell as second owners of `frr-micro` and `frr-kernel`. I reworded that cell in the closing pass, and the check now passes: 60 required, none missing, none owned twice (§11).
- **The `mut-*` mutant names.** They are plan-level names. No code exists yet to show that each mutant fails; BD-0333 and the suite beads must do that.

## 9. Structural versus polish

By r7-marked lines in my three drafts (about 350, plus 16 new bead rows without a marker), roughly three-quarters is structural: new or rewired beads and WPs, the nine removed and 230 added edges, the P-12, EX-03 and §4 types, A-07's contract, the §35.1 home changes, rules 34–38 and their prototype, and the register rows. The remaining quarter is polish: §43 and App. D, E, F and I wording, derived §44.3 and §45.7 figures, and §44.4 result cells. This is an estimate from line counts, not a measured split.

## 10. Agreement

- **Wholehearted agreement.**
  - EX-02's decoupling.
  - EX-03's narrow adapter.
  - EX-04's extension of the existing checks.
  - P-12, P-13, and §4's per-capability admission.
  - The §6 "First" suite and the "Third" earliest loop.
  - §9 items 3 and 4.
  - E03, E05, E07, E11, OP-01, OP-08, OP-11, OP-14, P-02, P-10 and A-08.
- **Partial agreement, adopted with corrections.**
  - **EX-02's purpose-typed dependencies:** kept as documentation; the semantics change is P1.
  - **§6 "Fourth":** staged at M3–M5, after its prerequisites.
  - **A-07:** a module, not a crate; no Cargo edge to mining; staged M5–M6.
  - **EX-01:** labelled "FAF 6"; "FAF6.0" stays HYPOTHESIS.
  - **EX-05:** wording inside the binding decisions; their rewording awaits the operator.
- **Disagreement.** None in my items. The review's one factual overstatement in my area is "checked arithmetic" for franken_networkx, which holds only at the boundary; that is recorded as a FACT correction, not a disagreement with the disposition.

## 11. Closing pass (coordinator rulings on CO7-I3-11, I5's closing note and I4's closing note)

- **CO7-I3-11, `InfluenceCard` home (ruling applied).** `frr-plan::check` calls `load_effect` for the `RatingForm::InfluenceEnvelope` form (BD-0366, M2). That call had no path, because `plan` → `assets` does not reach `frr-fatigue`.
  - **D9 §35.1.** The I3 sub-bullet now homes `InfluenceCard` and the pure integer `load_effect` reader in a new module, `frr-assets::influence`, beside `StructureRating`, which already holds `InfluenceCardRef`. `frr-fatigue` keeps only the offline generator that compiles influence lines into a card. A "was" note keeps the old wording. The `frr-assets` crate-map row names `::influence`.
  - **D9 §35.2.** The pure-leaves row adds `fatigue` → `assets`, a lateral edge inside the pure leaves; no such edge existed before. `assets` depends on no Rail Mill crate, and there is no `plan` → `fatigue` edge. WP-45 → WP-21 already exists, so no WP edge changes.
  - **D10b §44.2.** WP-45's crate cell now reads "(extends `frr-assets::influence`, BD-0366; r7, CO7-I3-11)". WP-21 keeps sole ownership of `frr-assets`.
  - **BD-0366.** The title and acceptance name the new home. The bead stays in WP-45 (P2, non-blocking), and with no admitted card the envelope form is refused, as before.
  - I3 is making the matching D6 §19.5 edit.
- **I5's note, role-type pointer.** D9 §35.1 now cites D8 §30.10, which defines `CompanyArtifact`, `RoleInstance`, `RoleBinding` and `RoleSnapshot`, instead of §30.8. Two other citations of §30.8 stay, because they refer to the isolation rule and its fixtures, which really are in §30.8 (D8:2669–2670): D10a §39.5 suite case 4 and App. B.6's RC-320 row.
- **Found while checking.** WP-35's crate cell said, in code style, that the tier-agreement runs use `frr-micro` and `frr-kernel`. The ownership check with the spine argument read those names as second owners. The cell now names them in plain words, so the check passes: 60 required, none missing, none owned twice. The wording dates from before r7.
- **R35.** I2 applied CO7-I6-1: D3:562's Building cell reads "BD-0361, BD-0362". R35 passes, and the §44.4 rule 33 result cell and the §45.7 checker table now say so.
- **Counts after the closing pass.**
  - Graph after the `InfluenceCard` fix: 403 beads and 934 bead edges, 67 WPs and 213 WP edges (unchanged). After BD-0404 (below): 404 beads and 938 bead edges. Bead chain 55, WP chain 29, next free bead BD-0405.
  - Crates and modules: 60 required, each with one owning WP. R29 rises from 64 named modules and registries to 65, all with a builder, because `frr-assets::influence` is built by BD-0366 and the WP-45 cell. §44.4 row 25 and §45.7 are updated.
  - §44.3 and §45.7's graph figures needed no regeneration.
- **I4's closing note: BD-0404, the Reservation builder.** D5 §16.6 defines `ClaimSource::Reservation { product: ReliabilityProductRef, term: u16 }` in `frr-plan::schema`, and D7 §22.8.2 needs `frr-plan::check` to enforce the reservation capacity family. No bead built either one. BD-0385 only emits reservations, and BD-0386 only tests the refusal.
  - **Minted:** BD-0404, "`frr-plan` `ClaimSource::Reservation` variant and its `frr-plan::check` capacity family (r7, DR A-04; D5 §16.6, D7 §22.8.2)". It is a WP-67 task, P1, at M5.
  - **Dependencies:** BD-0095 (owner of `frr-plan::schema`) and BD-0096 (owner of `frr-plan::check` and `registries/plan_constraints.toml`), both checked against §45.4. The coordinator suggested BD-0097 and BD-0098, but BD-0097 builds the `frr-plan-solve` engines and BD-0098 is the checker-potency test, so neither owns the schema or the checker.
  - **Acceptance:** the variant carries its `ReliabilityProductRef` and its `term`, which indexes that product revision's `CapacityReservation.claims`. On every scenario, the checker sums the reserved quantity per bottleneck resource, direction and interval, together with the occurrences and surviving commitments, and issues the `CapacityWitnessRef` only when nothing is overloaded. The fixtures are a joint overload that names both reservations, and a reservation that fits and gets its witness.
  - **Edges:** BD-0385 ← BD-0404, because BD-0385 constructs the reservations, and BD-0386 ← BD-0404. That adds 4 bead edges and no WP edge: WP-67's cell already extends `frr-plan`, and WP-67 already reaches WP-18 through WP-66.
  - **Regenerated:** §45.7's column (404 beads, 938 edges, types 209 / 102 / 88 / 3 / 2, priorities 268 / 119 / 17, by table 78 / 154 / 76 / 96, by WP milestone 106 / 139 / 59 / 100, next free BD-0405), its Round 7 paragraph, and §44.4 result rows 1, 5, 21, 30 and 31. §44.3 needed no change. The first run after the mint failed R32 on the old column, and R32 passed after the regeneration.
  - **Answer to I4: which bead carries the Reservation implementation.** BD-0404 builds the variant in `frr-plan::schema` and the capacity family in `frr-plan::check`. BD-0385 constructs reservations from the products through it. BD-0386 tests the refusal and proves PO-PLAN-1's Reservation part. BD-0387 files GATE-ECON-11 and KILL-ECON-4.
- **`r7run.sh` (2026-11-28, after BD-0404).** All eight scripts pass (R1–R40), and every self-test fails as planted. The spine-mode ownership check also passes (60 crates and modules, none owned twice).
