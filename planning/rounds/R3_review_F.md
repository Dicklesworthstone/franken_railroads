# Review round 3, slice F: Part V (substrate), Part VI (verification, gate register, risks, open questions), Part VII (milestones, work packages, seed beads) and Appendices A–K

| # | Title | Kind | Impact | Plan lines affected |
|---:|---|---|---|---|
| 1 | Make gate dispositions executable at each consumer | Architecture | High | 14328–14372, 14518, 14727–14737, 15257–15264, 15511–15517 |
| 2 | Put the schema compilation witness after its dependencies | Correctness | High | 15511–15517, 15713, 15735 |
| 3 | Prove that forecasts were durable before the target period | Correctness | High | 13242–13271, 15774–15778 |
| 4 | Earn the source-freeze receipt on the M0 path | Test | High | 14446, 15642–15644, 15691 |
| 5 | Model continuous rail testing’s two reporting clocks | Domain | High | 14183–14184, 15440, 15858–15860 |
| 6 | Make the E2E runner distinguish expected refusals from failed execution | Test | High | 14260–14264, 15586–15608, 15661–15663 |
| 7 | Calibrate border traffic at its actual direction and reporting support | Domain | Medium | 15270, 15815, 17176, 17311 |
| 8 | Turn the saturation budget into a reproducible tail test | Test | Medium | 13509, 13518, 14471, 15786 |
| 9 | Use one claim wire type and class-specific implementation proofs | Consistency | Medium | 14092–14094, 14121–14162, 16134 |
| 10 | Make mixed-unit speed comparisons exact over the declared range | Correctness | Medium | 13116–13123, 15625 |
| 11 | State campaign sample sizes in clusters per arm or paired clusters | Correctness | Medium | 16634–16636 |

The diffs use the assembled round-2 text as their preimage. Apply each hunk in the named owning draft, then regenerate the plan and its derived tables. I found no reason to reverse a binding ruling. The scheduling findings come from a read-only parse of all 269 bead rows and 501 blocking edges, checked against the relevant acceptance text. The proposed tests are specifications. The BTS container-series availability remains open at the individual port-month level.

## 1. Make gate dispositions executable at each consumer

**Analysis.** Section 40.1 already has the right vocabulary. Section 43 still puts delivery gates, claim gates, and external reviews in one “exit gates” list. For example, §43.14 says that if the executive panel is unavailable, Train Order makes no product claim. Section 43.7 lists GATE-DEC-2 as an exit gate, and BD-0202 requires a panel review. A strict importer can leave BD-0224 blocked even when the cards and workpapers are ready and the specified product consequence has been observed. A permissive importer can make the opposite mistake and count a descriptive EP 724 result as scoped validation. Both implementations can satisfy the current ID and filer checks.

Use the existing gate ledger as the source for a gate's **use**, including which artifact, claim, or connection consumes it. Keep the current gates, thresholds, and fallbacks. Give a filing bead a terminal outcome once it has recorded the disposition. Give a downstream consumer permission only when that disposition satisfies its registered predicate. This also gives `doctor` a precise answer when an agent asks which evidence would unblock a claim. Register the M3 program gate's any-of over its existing evidence arms and preserve the written re-scope requirement. A missing panel does not become a pass or an automatic permission to fund M4.

The same registry should render the consequential condition once. There is a surviving counterexample to the stated round-2 owner-text check. The §40 KILL-GEN-1 row still omits §14.9's adopted decision-relevant joint-shift trigger and its fresh-evidence reopening condition. This is a projection repair for the existing falsifier. The same check should catch §40's GATE-RT-3 row dropping §33.5's adopted exact-trajectory requirement.

**Diff · D10a §40 and D10b §§43–45**

```diff
@@ §40.1, rule 1 @@
    gate row specified that fallback in advance and the fallback was exercised. Admission fixture (round 1): the exit
    evaluator and `frr doctor` receive a passing receipt from the wrong scope, a typed claim without its required receipt,
    an optional `NotRun`, and a mandatory failure with and without an exercised fallback. The first two fail admission; the
    others give distinct, explained delivery outcomes, and `doctor` names the evidence that would unblock each (BD-0050).
+   Register each use in the gate ledger under `(consumer, gate, spec revision, scope selector)`. Name the trigger, required
+   check keys, their all-of or any-of rule, the permitted dispositions and any fallback witness. A disposition-only use
+   requires a filed record with its cause. A pass-or-fallback use requires a pass or an eligible witness that the named
+   fallback ran for this consumer at the declared scope. `NotRun` or `NotApplicable` satisfies only a use that explicitly
+   accepts that state and its cause. A gate-filing bead closes when it files the required disposition. A product, milestone
+   or connection advances when its own predicate is met. `frr doctor` renders the unsatisfied predicate and needed evidence.
@@ §40.3.10 @@
-| KILL-GEN-1 (was B4 KILL-B4-05) | §14 (D4:466) | A rendered observable fails its realism diagnostic on comparable supports (KS D > 0.15 for a continuous marginal; a pre-registered statistic otherwise) | Rendered vs real [PAR] | Retune on discovery data; hold back the synthetic qualification result until it passes on fresh support |
+| KILL-GEN-1 (was B4 KILL-B4-05) | §14.9 | Apply the owning rule on registered comparable supports, including KS D > 0.15 for a continuous marginal, registered discrete and clustered tests, and a planted decision-relevant joint shift that escapes the diagnostic and decision test (§14.4) | Comparable-support comparison [PAR] and planted joint-shift potency [KA], registered separately | Retune on discovery data. Reopen the affected qualification scope only with mutation potency and fresh comparable evidence. Keep unmatched real joint support explicit |
@@ §40.4 @@
-contradictory check specifications fail registry CI. The same CI diff compares each row's condition and fallback with
-its owner row and fails on any divergence (`plan-check`, §44.4, BD-0003).
+contradictory check specifications fail registry CI. Render the register and exit checklists from the owner check and
+consumer-use records. `plan-check` checks parity of trigger, inputs, predicate, scope, kind and fallback against the owner.
+Changing any of those fields invalidates the generated view until it is rebuilt (BD-0003).
@@ §43.7, immediately after the exit-gate list @@
   - The spine's examples are "flows beat baseline" and "certification to the cent" (spine §9). They are GATE-YC-HOLD-02 and GATE-FA-1/2.
+  - File M2 dispositions for GATE-DEC-2 and GATE-YC-PROSP-01. Their passes govern the Train Order product claim and scoped
+    prospective validation, respectively. An unavailable panel leaves the decision workpaper and its disposition. Insufficient
+    prospective information leaves the enrolled forecasts and descriptive scores. BD-0224 requires the recorded delivery of
+    the corresponding workpaper or descriptive cohort in these cases. The stronger claims stay closed. GATE-KERN-9 requires
+    delivery of the three-country screen. GATE-KERN-8 governs its distinct T1 performance claim and budget.
@@ §45.5 @@
-| BD-0202 | gate: GATE-CAP-1…3, GATE-DEC-2, GATE-DEC-3, GATE-ECON-1, GATE-ECON-8, GATE-EPI-4 | WP-39 | gate | P0 | 0201 | Panel review recorded (A-DEC-3) |
+| BD-0202 | gate: GATE-CAP-1…3, GATE-DEC-2, GATE-DEC-3, GATE-ECON-1, GATE-ECON-8, GATE-EPI-4 | WP-39 | gate | P0 | 0201 | File the panel review (A-DEC-3), or GATE-DEC-2 `NotRun` with cause and the delivered decision workpaper. Apply the registered use for each other check. |
```

Extend BD-0050 with the unavailable-panel and underpowered-cohort cases. Also offer a valid scoped receipt from the wrong producer build for a build-bound check. The exit and claim evaluators should produce different outcomes from the same ledger, and `doctor` should explain both. Preserve the dated evaluation notes and alias history when generating the active tables.

## 2. Put the schema compilation witness after its dependencies

**Analysis.** BD-0095 requires compiled examples using the yard step, maintenance reducer, crew journal, and injected kernel implementation. The yard step in BD-0100 already depends on BD-0095. The kernel adapter in BD-0111 depends on that yard step and on BD-0096, which also depends on BD-0095. Adding the missing producer edges to BD-0095 would create a cycle. Stubbing the downstream types at BD-0095 would let two independently declared `EventKey` types escape the positive test.

Keep the negative topology tests with the schema bead. Run the positive, real-package composition after the kernel implements the interface. BD-0117 already verifies kernel purity and is on the path to BD-0120. Add the missing crew inputs there and require the same nominal values to cross the actual public interfaces without conversion. This makes the test of ID-57 stronger while retaining the split.

A neighboring overclaim has the same cause. BD-0116 can prove kernel snapshot and replay semantics, but it cannot yet replay through CLI, MCP and the Gymnasium annex under PO-DET-6. Resolve the native kernel subset there, and use the already scheduled surface runs for the full claim.

**Diff · D10b §§44.4, 45.4 and 45.5**

```diff
@@ §44.4 @@
 - **rule (a), verification inputs:** every PO that a test bead proves has its verification method's inputs (crates, fixtures, gates) produced by that bead or an ancestor bead. The inputs come from the Verification column of the PO tables; until `registries/obligations.toml` carries them (§40.4), the checker declares the map. A bead that proves only part of a PO writes "PO-X-n (… part …)", is checked against that part's inputs, and names the bead that proves the rest. The proved set is the bead's "Proves …" sentence (round 2);
+- Apply rule (a) to acceptance witnesses on task, spike and gate beads too. Check the named real-package positive fixture
+  separately from a synthetic negative graph. Plant a positive witness on a producer that its own fixture needs downstream
+  (BD-0095 requiring BD-0100). Report the misplaced witness and the induced cycle without adding the edge.
@@ §45.4 @@
-| BD-0095 | `frr-plan::schema` (integer only) with the `ReplayOracle` trait (§44.5), and the package-level kernel-closure check (ID-57) | WP-18 | task | P0 | 0012, 0066, 0092 | No Cargo edge to `frr-kernel`; `CrewPlanRef` imported one way. Carries §15.5's schema compilation witness: an import-only composition of `frr-core::key`, `frr-core::service`, the operating-plan input, the yard step, the crew journal, the maintenance reducer state and the injected replay implementation compiles, with each shared nominal type resolving at its one permitted owner; a planted leaf → `frr-kernel` import fails the topology witness and a planted second `EventKey` definition fails the interface witness. `xtask check-deps` gains the D9 §35.2 closure rule: for every supported package, target and feature selection, including any combined build, `frr-kernel`'s resolved closure contains neither `frr-plan-solve` nor `fsci-opt`; planted `kernel` → `plan-solve`, `plan` → `fsci-opt` and co-selected solver-feature cases each fail with the rule name |
+| BD-0095 | `frr-plan::schema` (integer only) with the `ReplayOracle` trait (§44.5), and the package-level kernel-closure check (ID-57) | WP-18 | task | P0 | 0012, 0066, 0092 | Compile the solver-free schema against actual core and crew inputs. `CrewPlanRef` imports one way. Register the §35.2 kernel-closure rule for every supported package, target and feature selection, including combined builds. Exercise planted reverse edges, a leaf → `frr-kernel` edge, `kernel` → `plan-solve`, `plan` → `fsci-opt` and co-selected solver-feature cases on graph fixtures. BD-0117 runs the positive §15.5 witness on the actual packages. |
@@ §45.4 @@
-| BD-0116 | test: snapshot identity, empty forks, keyed draws, D0 and D2 replay | WP-22 | test | P0 | 0112 | Proves PO-KERN-11, PO-KERN-12, PO-KERN-13, PO-KERN-14, PO-DET-3, PO-DET-6 |
-| BD-0117 | test: kernel purity and no jurisdiction branching | WP-22 | test | P0 | 0111 | Proves PO-KERN-2, PO-REG-6 |
+| BD-0116 | test: snapshot identity, empty forks, keyed draws and kernel replay | WP-22 | test | P0 | 0112 | Proves PO-KERN-11, PO-KERN-12, PO-KERN-13, PO-KERN-14 and PO-DET-3. Supplies the fixed-input trajectory for PO-DET-6. BD-0172 proves M1 actor replay and BD-0214 completes the admitted surface matrix. |
+| BD-0117 | test: kernel purity, schema composition and no jurisdiction branching | WP-22 | test | P0 | 0093, 0109, 0111 | Proves PO-KERN-2 and PO-REG-6. Compile §15.5's import-only composition using actual core key and service values, plan input, yard step, crew journal, maintenance reducer state and injected kernel replay. Pass the shared values between the real interfaces. Plant a second `EventKey` definition and require the type witness to fail. Run BD-0095's rule on the actual kernel closure in the combined build as well. |
```

In BD-0214, name the full PO-DET-6 surface receipt and compare the action digest and actor-visible trace at the same anchors with the same input bytes. Point §15.5's positive witness at BD-0117 and retain BD-0095 as the closure-rule owner.

## 3. Prove that forecasts were durable before the target period

**Analysis.** The round-2 clock witness solves the caller-supplied timestamp problem. Its current type still collapses two different observations. A host reading before a database commit can be earlier than the target cutoff even when durability comes after it. An external timestamp token supplies evidence that a digest existed by a time. The token's lower time bound describes token creation, so it supplies no lower bound on when the database committed. It is also possible to timestamp an already computed digest before its write becomes durable. The separation matters on retries, delayed acknowledgments, and process loss. [RFC 3161, §§1 and 2.4.2](https://www.rfc-editor.org/rfc/rfc3161.html)

Have the trusted writer bracket the durable commit locally, or submit a digest of a verified **committed** prefix through a registered external route. An external service may remain unselected. The first implementation can run the local and synthetic profiles. Also split fixture execution from prospective enrollment. BD-0159 currently waits for BD-0156's live first run, although BD-0160 needs BD-0159 to file the gate that makes that run count. Run the validator on synthetic records, file the receipt, then enroll live weeks and require that enrollment at M1 review.

**Diff · D9 §32.4 and D10b §45.4**

```diff
@@ §32.4 @@
-pub struct ClockReading {             // one per witnessed commit, stored with the commit
+pub struct ClockReading {             // immutable evidence attached by commit anchor
@@
-    earliest: UtcMillis,              // reading − bound
-    latest: UtcMillis,                // reading + bound
+    earliest: Option<UtcMillis>,      // lower bound when the observation proves one
+    latest: UtcMillis,                // conservative upper bound on the durable commit
@@
-- **What it attests.** Only that the ledger commit at `commit` happened inside `[earliest, latest]` on the UTC timescale, from the named source under its declared bound. It attests nothing about a source's valid time, publication time or first knowledge (the other three clocks above), and nothing about the ledger's internal order, which the commit anchor already fixes.
-- **Use in D2 §10.2.** A prospective forecast is eligible only if `latest` precedes the target period's start instant, resolved under the operating calendar above. If `earliest < start ≤ latest`, precedence stays unresolved. A reading with status `BoundExceeded` or `EvidenceMissing` cannot establish precedence. The candidate's and the baseline's commitments each need their own reading. D2 cites the witness as `ClockWitnessRef` (resolved to `ClockWitness` plus the stored `ClockReading`) and this section as its registry owner.
+- **What it attests.** The trusted writer samples before the write and after durable publication (§33.4) for `HostRealtime`.
+  Widen each endpoint outward for precision and synchronization uncertainty. `ExternalTimestamp` proves an upper bound
+  when the trusted writer submits a domain-separated digest of the verified committed prefix after durability and validates
+  the returned imprint, authority and time bound. Keep `earliest = None` for that observation. `SimulatedEpoch` witnesses
+  the simulated commit only. Preserve the source clocks and the internal ledger order as separate evidence.
+- **Use in D2 §10.2.** Each candidate and baseline commitment needs an eligible reading whose `latest < period_start`.
+  A lower bound at or after start establishes lateness. An upper bound at or after start without such a lower bound leaves
+  precedence unresolved. `BoundExceeded` or `EvidenceMissing` confers no prospective eligibility. Store the immutable forecast
+  and commit anchor first, then attach the witness to that exact anchor. The committed prefix covered by the witness excludes
+  the attachment itself. Recovery with an absent attachment keeps the forecast unqualified until an eligible bound exists.
@@ §45.4 @@
-| BD-0156 | First EP 724 blind run: named-yard dwell forecasts registered before resolution | WP-29 | task | P0 | 0022, 0035 | Forecasts in the ledger under §10's prospective registration, with the forecast start date, the original-versus-restated target rule and the dependence method frozen; the dependence-adjusted count is planned (MF-11) |
+| BD-0156 | First EP 724 blind run: prospective named-yard dwell enrollment | WP-29 | task | P0 | 0022, 0035, 0160 | Open the scheduled cohort after the GATE-EPI-5 fixture receipt. Freeze start, target revision and dependence rules. Record candidate and baseline commitments and eligible clock evidence before each period starts (§10.2, §32.4). Ineligible or missed weeks retain their original disposition. Plan the dependence-adjusted count (MF-11). |
@@ §45.4 @@
-| BD-0159 | test: late, wrong-scope and duplicate resolutions fail admission | WP-29 | test | P0 | 0156 | Proves PO-YC-2, PO-EPI-14 |
+| BD-0159 | test: forecast admission and resolution on controlled clock and release fixtures | WP-29 | test | P0 | 0023, 0035 | Proves PO-YC-2 and PO-EPI-14. Exercise late and wrong-scope commitments and duplicate resolutions. Plant a pre-cut host reading with a post-cut durable commit, a token over a prepared or wrong root, a crash before witness attachment and a late token with no lower bound. Verify a correctly witnessed pre-cut candidate and baseline. Run before the primary cohort opens. |
```

BD-0176 should depend on both BD-0156 and BD-0160 after this rewire. The §10.2 owner should use the anchor-bound attachment as the source of prospective eligibility. BD-0022 builds the ledger with an injectable witness and controlled fixtures. Actual host synchronization or a third-party authority is a measured admission choice before live enrollment.

## 4. Earn the source-freeze receipt on the M0 path

**Analysis.** BD-0031 has no ancestry path to BD-0026, which registers the licensed M0 source set. It also has no path to BD-0073, the only bead that claims PO-SRC-11. GATE-SRC-FREEZE expressly requires both. Waiting for every mirror and all M1 source drift evidence would pull tracked work onto the M0 exit. Issuing a freeze receipt from registry shape alone would miss the exact crash and mixed-release cases that the freeze is supposed to cover.

Implement the release-set transition and its proof over the M0 registered contract and reference store. Keep the existing M1 native mirror tests as the proof over live acquisitions. Give the freeze receipt a scope that states this boundary and preserves all substantive M0 checks.

**Diff · D10a §40.3.3 and D10b §§45.3–45.4**

```diff
@@ §40.3.3 @@
-| GATE-SRC-FREEZE | §11 (D3:492) | M0 exit | `SourceEntry` v1, `Snapshot` v1, the `Taint` lattice and LIC-1…LIC-11 frozen in an ADR; **per-principal availability or an explicit visibility relation in the evidence schema (MF-2; the round-0 draft row omitted it; D3 §11 now freezes it with the evidence-cut contract)**; `SourceEntry` v1 carries a typed `RefusalBasis`, and `Interpretation` and `AdmissionReceipt` v1 are frozen with it; every M0 source registered with licence evidence; PO-SRC-1…4 and PO-SRC-10…12 green (evidence cut, atomic admission, refusal basis; added by I2 in round 1) | ADR plus PO receipts [INT] | Schema frozen | M0 does not exit |
+| GATE-SRC-FREEZE | §11 | M0 exit | Freeze the §11 provenance, rights and evidence-cut contract, including `RefusalBasis`, the visibility relation (MF-2), `SourceEntry`, `Snapshot`, `Interpretation` and `AdmissionReceipt` v1, `Taint` and LIC-1…LIC-11. Every M0 source has licence evidence. PO-SRC-1…4 and PO-SRC-10…12 pass at M0 contract scope, including earlier pinned results across a correction and later desk delivery, and atomic release-set admission against the reference store. | ADR, registered source census and fixture receipts from BD-0029 and BD-0026 [INT] | Schema frozen | M0 does not exit |
@@ §45.3 @@
-| BD-0029 | test: registry closure, taint monotonicity, exclusion, holdout tamper | WP-06 | test | P0 | 0027 | Proves PO-SRC-1, PO-SRC-2, PO-SRC-3, PO-SRC-6, PO-SRC-7, PO-EPI-7, PO-SRC-10, PO-SRC-12: the evidence-cut fixture (one corrected row, two principals, three cutoffs) through the real query surfaces, and a source with an empty `RefusalBasis` failing registry validation (D3 §11, added by I2 in round 1) |
+| BD-0029 | test: registry closure, evidence cuts, atomic admission, taint, exclusion and holdout tamper | WP-06 | test | P0 | 0026, 0027 | Proves PO-SRC-1…4, PO-SRC-6, PO-SRC-7, PO-EPI-7 and PO-SRC-10…12 at M0 contract scope. Through the actual Waybill API, check one corrected row, two principals and three cutoffs, an empty `RefusalBasis` and acquired-byte digests. Exercise §11.4 atomic release-set admission on the WP-05 reference store: an exact retry, racing successors, interruption, duplicate page, equal-cardinality mixed cut, and unchanged frozen reader. The old cut stays whole until an eligible successor commits. BD-0073 runs PO-SRC-11 through the shipped mirror path. |
@@ §45.4 @@
-| BD-0073 | test: drift potency; licence evidence per snapshot | WP-06 | test | P0 | 0026, 0072 | Proves PO-SRC-8, PO-SRC-9, PO-SRC-11: crash and retry, duplicate-page and same-cardinality mixed-release admission fixtures, with readers keeping the last good cut on a failed frozen-reader check (R001, ID-48) |
+| BD-0073 | test: drift potency and native mirror admission | WP-06 | test | P0 | 0029, 0072 | Proves PO-SRC-8 and PO-SRC-9. Run the PO-SRC-11 fixture suite from BD-0029 through the shipped acquisition and publication path. Verify licence evidence per snapshot and compare live-reader behavior with the frozen reference reader. Preserve the last good cut on failure (R001, ID-48). |
```

Add the §11.4 release-set transition to the scope of BD-0025, which already consumes BD-0024's reference store. Keep the native driver and live mirror proof in the shipped path. The owner section and register should name the same M0 proof profile.

## 5. Model continuous rail testing’s two reporting clocks

**Analysis.** Round 2 correctly added the field-verification branch. It left carry-over CO-9 open because the Section Gang and Rule Book integrators disagreed about whether the annual report exists. The primary text settles it. Section 213.240(g) requires a report within 45 days after the end of the **calendar year** for owners using continuous rail testing. It covers segments requiring internal inspection under §213.237 or §213.339. Section 213.237(d) separately triggers a notice after a target miss on the owner's designated 12-month calculation period. Both rules use 45 days, which makes using one accumulator or one due-date reducer a plausible error. An owner with zero service failures can still have a reporting obligation under §213.240(g). [49 CFR §213.240](https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-213/subpart-F/section-213.240), [official CFR Part 213](https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol4/xhtml/CFR-2025-title49-vol4-part213.html)

Add the orthogonal annual-report fixture to the existing M3 work. A non-calendar §213.237 period and a segment tested exclusively by stop-and-verify in that year make it possible to catch two different shortcuts in one case. Also test the paragraph (e)(6) elective-purpose exception separately from paragraph (e)(3), which still requires immediate protection for an indicated broken rail with separation. These are simulated records and responses. Keep §213.339 scope explicit wherever its inspection rules remain unimplemented.

**Diff · D10a §39.5 and D10b §45.6**

```diff
@@ §39.5, after FX-MOW-1…5 @@
+| **Continuous-test annual report** (FX-MOW-6, proposed) | An owner uses continuous testing. Its §213.237 calculation period ends on a date other than December 31. The retained calendar-year portfolio includes one otherwise covered segment with only stop-and-verify tests and zero service failures. | An independent §213.240(g) report is due within 45 days after calendar year-end. Include every eligible segment and its required fields, including zero values and both test-mode counts. A timely simulated report discharges it. A missing report remains due even without a §213.237(d) notice. Plant a shared date reducer, a filter that drops segments without a continuous run and a filter that drops zero failures. | PO-MOW-1, GATE-MOW-1, GATE-REG-3 | §213.240(g), verified against the primary eCFR and 2025 official CFR |
 | **Two-book half-commit** (FA-RAIL-ACC-14) | Commit side A of an interline settlement; refuse or interrupt side B; resume by key | The pair ends `CompensationRequired`, no certificate issues, resume restores the same state; with the pending-pair state disabled the test must fail | GATE-FA-6, GATE-FA-5 | C-B5-03; D7:661, :844 |
@@ §45.6 @@
-| BD-0230 | Section Gang v1: degradation cards, the full §213.237 machine, joint paired replay of track time, detours and service | WP-49 | task | P1 | 0091, 0104, 0111, 0224 | Congested ranks cite the joint receipt (CF-08) |
-| BD-0231 | test: realized obligations, paired-replay citation, partial replay, renewal split, kernel scale, congested ranking | WP-49 | test | P1 | 0230 | Proves PO-MOW-1, PO-MOW-2, PO-MOW-4, PO-ASSET-4, PO-ASSET-7, PO-ASSET-8, PO-ASSET-9, PO-ECON-13 |
+| BD-0230 | Section Gang v1: degradation cards, §213.237 machine and §213.240 continuous testing, joint paired replay of track time, detours and service | WP-49 | task | P1 | 0091, 0104, 0111, 0224 | Congested ranks cite the joint receipt (CF-08). Pin the Rule Book's separate field-verification, service-failure notice and calendar-year reporting predicates. Build simulated report artifacts with unresolved coverage explicit. |
+| BD-0231 | test: realized obligations, paired-replay citation, partial replay, renewal split, kernel scale, congested ranking | WP-49 | test | P1 | 0230 | Proves PO-MOW-1, PO-MOW-2, PO-MOW-4, PO-ASSET-4, PO-ASSET-7, PO-ASSET-8, PO-ASSET-9, PO-ECON-13. Run FX-MOW-6 alongside FX-MOW-5. Test a properly recorded alternate-purpose run with the (e)(6) exemptions and an indicated broken rail with separation that still needs immediate protection under (e)(3). |
```

Mirror the reference and fixture in §§18.5, 18.11 and 26.9, and regenerate the GATE-MOW-1 and GATE-REG-3 views. Keep the annual report’s underlying segment quantities within their existing disclosure scopes.

## 6. Make the E2E runner distinguish expected refusals from failed execution

**Analysis.** The current schema is described as one set of required fields for every line, but archive steps have no `frr` verb or envelope, terminal summaries have different fields, and command launch failures have no `frr` exit/refusal. A script running under `set -e` also needs to capture an **expected** nonzero Cab exit as part of the test, then continue to assertions on the envelope and state. BD-0050 compounds the bootstrap issue by claiming every real registry example before BD-0053's CLI exists. Adding that dependency to WP-10 would invert the existing WP-10 → WP-11 relationship.

Keep one NDJSON stream and make the runner own its interpretation. Manifested step IDs make a script that runs zero checks or supplies a forged summary mechanically ineligible. A tagged record also distinguishes successful archive verification from a Cab command that returned its expected refusal. Keep bounded diagnostics and reserve a fixed portion of the byte budget for terminal evidence before producing samples.

**Diff · D10a §39.9 and D10b §§45.2–45.3**

```diff
@@ §39.9 @@
-expected-red case carries a marker naming the capability. The harness integrity checks (registry load, fixture data, claim lint,
+expected-red case carries a marker naming the capability and the exact check or admission outcome for the missing capability.
+The runner verifies the capability is absent at the tested profile. A launch error, skipped step or arbitrary exit fails
+runner integrity. The harness integrity checks (registry load, fixture data, claim lint,
@@ §45.2 @@
-Every `e2e/*.sh` script:
-- runs with `set -euo pipefail`;
-- writes its artifacts under `target/e2e/<script>/<run_id>/`;
-- emits one JSON line per step to `log.jsonl`;
-- ends with exactly one summary line.
-
-The validator (BD-0048) rejects any line that is missing a field.
+Every `e2e/*.sh` script runs under `set -euo pipefail` and calls the shared runner for declared steps, including expected
+refusals. The runner writes `log.jsonl` under `target/e2e/<script>/<run_id>/` on the configured scratch or target root.
+Before execution it binds the required step IDs, artifact and fixture identities, and expected outcomes. Records are tagged
+`cab_step`, `artifact_step`, `runner_fault` or `summary`. Validate required fields for that tag and the record sequence.
+Cab steps check exit, envelope, refusal when expected, and their declared state assertions. Artifact steps check the
+declared object and expected digest or predicate. Setup, launch and malformed-output failures are runner faults.
@@ §45.2 @@
-| `exit_code`, `refusal_code` | Process exit (never 1, PO-CAB-4) and the registry code, or `null` |
+| `exit_code`, `refusal_code` | On a Cab step, the actual Cab exit and registered refusal if present. The runner records execution faults independently of Cab's exit vocabulary (PO-CAB-4). |
@@ §45.2 @@
-The summary line carries: counts by verdict, the first failing step, the run-manifest reference (§39.11), the replay digest where the script replays (a sampled-projection digest, never compared against a full-trace digest), and the bead ID the script serves. Stateful steps also log their before and after anchors and receipt references. A script that skips a step must say why. A skip is never counted as a pass.
+The runner computes one terminal summary from the validated steps. It includes the declared denominator, passed, failed,
+skipped and unexecuted counts, first failing step, manifest, bead ID, and replay receipt references with their projection
+kind (§39.11). Stateful steps carry both anchors and receipt references. Reject absent, repeated or unexpected step IDs
+and inconsistent totals. A required skip or unexecuted step leaves its criterion unmet. Reserve summary and interruption
+space before admitting sampled diagnostic output.
@@ §45.3 @@
-| BD-0048 | Structured e2e log schema and validator (§45.2) | WP-10 | task | P0 | 0047 | The validator rejects a line missing any required field |
-| BD-0049 | e2e runner contract for `e2e/*.sh` (§45.2) | WP-10 | task | P0 | 0048 | A failing step stops the script, logs its refusal code and exits non-zero |
+| BD-0048 | Structured e2e log schema and validator (§45.2) | WP-10 | task | P0 | 0047 | Validate each record variant and cross-check the planned step IDs, observed records and summary counts. Reject a zero-step success, duplicated summary, omitted required step and bad digest. |
+| BD-0049 | e2e runner contract for `e2e/*.sh` (§45.2) | WP-10 | task | P0 | 0048 | An expected typed refusal passes its step and the next assertion runs. A missing executable, wrong refusal or failed assertion produces a failing receipt. Verify the byte cap still leaves room for the terminal summary. |
```

Use controlled fixture commands in BD-0050 to prove harness integrity and the gate evaluator. Assign the actual Cab transport assertions to BD-0056, BD-0168 and BD-0214 at their existing delivery points. A fixture executable can test the runner, while the corresponding capability remains expected-red until the real binary is present.

## 7. Calibrate border traffic at its actual direction and reporting support

**Analysis.** The scripted border witness already keeps filings, releases and custody separate. Its calibration inputs still need a similarly sharp boundary. BTS Border Crossing/Entry data count **entries into the US**, at CBP port support. The same equipment can enter more than once. A port may cover multiple facilities, and train-passenger measures include crew requiring processing. BTS documentation describes loaded and empty rail-container measures, and its published historical table contains them. I confirmed train observations in the current endpoint page, but neither its first 1,000 rows nor the publisher documentation establishes which current port-months have container observations. “Rail-container measures dropped” is too broad as a catalog assertion. [BTS definitions and reporting support](https://www.bts.gov/explore-topics-and-geography/geography/border-crossingentry-data), [BTS historical rail-container table](https://www.bts.gov/content/us-mexican-border-land-freight-gateways-number-incoming-truck-or-rail-container-crossings), [publisher data endpoint](https://data.bts.gov/resource/keg4-3bc2.json)

An aggregate entry series can check a simulated entry marginal in either border study. A model that copies it into both directions, the number of cars interchanged, or the service capacity of one bridge would produce confident but unsupported answers. Add one inexpensive negative control to the existing M2 border fixture. It tests the consumer without making an additional live source a prerequisite.

**Diff · D3 Appendix J and D10b §45.5**

```diff
@@ Appendix J.3 @@
-| SRC-US-065 | BTS Border Crossing Entry Data | BTS / CBP | `keg4-3bc2` | PD | Monthly through 2026-10 | Ports | Trains, train passengers | Mon | [V] | Rail-container measures dropped (R5 key finding 4) |
+| SRC-US-065 | BTS Border Crossing Entry Data | BTS / CBP | `keg4-3bc2` | PD | Monthly. Train rows observed in the 2026-10 endpoint page. Record coverage and last observation separately by measure and port. | US inbound at CBP port support on the Canada and Mexico borders | Train entries and train passenger/crew entries. Historical loaded and empty rail-container totals are separately published. | Mon | Train rows and publisher definitions [V]. Current container rows OPEN. | Count entries. Keep reporting ports distinct from physical links and interchange points. R5 found no container rows in its live query. Retain historical publication support and verify live coverage by measure before use. Missing, reported zero and observed values have distinct dispositions. |
@@ Appendix J.9 @@
-| BTS Border Crossing (SRC-US-065) | Rail-container measures dropped (R5 key finding 4) | Trains and passengers only |
+| BTS Border Crossing (SRC-US-065) | Historical container measures are documented. Their continuation by port-month is unresolved following the R5 query. | Census each measure in pinned releases. Keep historical and live coverage explicit and use the US-inbound port key. |
@@ §45.5, BD-0192 acceptance, append @@
+Exercise a synthetic BTS port-month with three inbound train entries that include two entries by the same train identity.
+Two admissible physical assignments share the same port total and differ in bridge and custody outcomes. The aggregate query
+returns three entries. Outbound, unique equipment, bridge utilization and custody queries require separate evidence. A missing
+container observation stays unknown. Plant port-as-bridge, inbound-as-bidirectional and missing-as-zero conversions.
```

For the last hunk, append the text inside BD-0192's acceptance cell. Keep real observations in their admitted lane and preserve the existing GATE-KERN-9 delivery path when the optional source is unavailable.

## 8. Turn the saturation budget into a reproducible tail test

**Analysis.** Round 2 fixed the major problem by moving the runtime gate to the actual daemon build. Two implementers can still produce different p99 results from one run. The plan leaves “sufficient tail denominators” unnamed, and gives no rule for the measuring origin, the quantile estimator, or which completions qualify. Repeated probes against one saturated sweep can also share the same congestion episode. The receipt can accurately describe that finite benchmark while still providing weak evidence about repeated deployments.

Use a finite workload gate with an explicit order statistic and lifecycle endpoints. Calculate interactive and drain verdicts within each frozen stratum. Track all requests from their registered issue time, and treat an unfinished probe as exceeding its threshold. Report component timings to support repair. Check resource caps and completed retirement separately. For a statistical claim about a workload population, predeclare independent units and inference. As a scale check, with no exceedances in 299 independent trials, the probability of seeing zero exceedances at a true 1% rate is \(0.99^{299}\approx0.0495\). One hundred probes against a single queue do not give that result.

**Diff · D9 §33.5 and D10b §45.4**

```diff
@@ §33.5, before the runtime experiment table @@
+**DESIGN (T-KERN-17 measurement).** Freeze queued-cancel, active-cancel and interactive-under-sweep strata, including
+the skewed batch and longest admitted handler, before running the daemon. Use at least 100 enrolled probes per stratum
+for the initial finite-workload p99 check. Measure from client request issue to an eligible response for an interactive
+step, and from client cancel issue to observed retirement of owned work and durable disposition for drain. Record
+request arrival, cancel acceptance and finalizer timing for diagnosis. At each threshold, the test passes when at least
+`ceil(0.99 × enrolled)` probes meet it. Treat unfinished, timed-out and invalid probes as exceeding the threshold.
+Report the nearest-rank p95 and p99, or a censored bound, by stratum. The GATE-RT-1 caps check records any overrun
+and the owned-work census independently. A statistical tail claim names independent workload repetitions and a
+separate predeclared inference rule.
@@ §33.5 @@
-| OPEN-RT-2 | **OPEN.** Reference interactive and drain latency budgets. | Ballast and Cab freeze the workload and interactive envelope from T-KERN-1 (was the spine's T-001, ID-23) and representative dispatcher and agent sessions before T-KERN-17 and before claiming `GATE-RT-1`. The registered default is 50 ms p99 cancel-to-drain per GATE-KERN-5. A later budget change versions both gate uses. |
+| OPEN-RT-2 | **OPEN.** Reference interactive and drain latency budgets. | Ballast and Cab publish the numeric interactive budget and the T-KERN-17 workload manifest from T-KERN-1 and representative sessions before BD-0168 starts. Start with the registered 50 ms p99 drain budget (GATE-KERN-5). An unspecified interactive threshold yields `NotRun` for its check. A later budget change versions both gate uses. |
@@ §45.4 @@
-| BD-0168 | gate: GATE-CAB-1 (T-GYM-6 ≥ 18 of 20), GATE-CAB-3, GATE-EPI-3, GATE-KERN-5 and GATE-RT-1/2 | WP-31 | gate | P0 | 0018, 0056, 0081, 0165, 0167 | Use the actual daemon build. File the T-KERN-17 socket-to-disposition saturation receipt (GATE-KERN-5 and GATE-RT-1 from one run), the restart and protocol receipts (GATE-RT-2), and the Cab receipts |
+| BD-0168 | gate: GATE-CAB-1 (T-GYM-6 ≥ 18 of 20), GATE-CAB-3, GATE-EPI-3, GATE-KERN-5 and GATE-RT-1/2 | WP-31 | gate | P0 | 0018, 0056, 0081, 0165, 0167 | Freeze the §33.5 T-KERN-17 manifest and numeric budgets before execution. On the actual daemon, file the shared run with separate interactive, drain and resource-cap measurements. Plant omission of unretired probes and show the verdict changes to fail. File the restart, protocol and Cab receipts independently. |
```

Project this measurement into §40.3.4 and the §15 T-KERN-17 reference. The 100-probe engineering minimum is a proposed design choice. The 50 ms target comes from the existing plan.

## 9. Use one claim wire type and class-specific implementation proofs

**Analysis.** Round 2 assigns the `ClaimType` wire definition to `frr-core` in §8.3. Section 39.3 still looks like a second declaration in `frr-harness`, and Appendix A calls `CheckKind` and `ClaimType` synonyms even though integrity and decision-evidence checks deliberately have no MF-1 claim type. A generated renderer could follow either convention and promote the wrong evidence.

The implemented checker has a similar projection problem. Section 39.6 and the amended Part 0 describe class-specific verification. Section 39.4 still demands a replay digest for every class, and equates freshness of documentation with a docs diff after the last code change. A D3 producer needs an error envelope and downstream decision test. A D4 integration needs capture and fixed-input replay, while rerunning the producer is a new measurement. An unrelated code edit should not require a meaningless docs change. Validate the docs and `doctor` examples against the shipped contract.

**Diff · D10a §§39.1–39.4 and D1 Appendix A**

```diff
@@ §39.1 @@
-- **DESIGN. Determinism is checked, not declared.** A determinism class (D0–D4) is a digest test at that class (§36). An
-  integrated run is certified at its weakest participating class (CF-03).
+- **DESIGN. Determinism is checked at its declared class.** Use §36's class-specific evidence and independently record
+  the fixed-input replay class. An integrated run is certified at its weakest participating class (CF-03).
@@ §39.3, Rust sketch @@
-    pub det_class: DetClass,          // condition 5; D0..D4
+    pub det_class: Determinism,       // condition 5; §36.2 owns D0..D4
@@
-pub enum ClaimType { KnownAnswer, Parity, ValidatedScoped(PublicLeg), Reconciliation { partner: PartnerId }, Performance }
-pub enum PublicLeg { Holdout, Prospective }
+// ClaimType and PublicLeg are the shared frr-core wire types (§8.3).
+// §39.2 owns their semantics. §40.2's CheckKind resolves through the §8.3 mapping.
@@ §39.4 @@
-| 5 Determinism class | Declared class plus a replay-digest test at that class (GATE-DET-REPLAY, GATE-DET-TABLE) | Undeclared class, or no digest test |
+| 5 Determinism class | Apply §36 evidence: D0–D2 exact comparisons at their declared scope, D3 predeclared numeric and decision bounds, D4 producer provenance and verified capture with the separate fixed-input replay receipt | Undeclared class or absent, failing or out-of-scope proof for the declared class |
@@ §39.4 @@
-| 7 Docs and `doctor` | A docs diff since the capability's last change, and a `frr doctor` check registered for it | No doctor check, or docs older than the code |
+| 7 Docs and `doctor` | Verify registered docs, examples and the `frr doctor` result against the artifact's current verb, refusal and receipt contracts | Missing check, stale contract, or a failing documented example |
@@ Appendix A.2 @@
-| Check kind (claim type) | What a check establishes, recorded on its receipt independently of evidence class, role and colour: known-answer, parity, holdout validation, prospective scoring, partner reconciliation or performance (MF-1). §39.2 owns the `ClaimType` registry and `GATE-EPI-7` lints receipts and wording against it. | §8, §39, §40 |
+| Check kind / claim type | `CheckKind` records a measurement's evidence kind (§40.2). Through §8.3 it determines the applicable shared `ClaimType`: known-answer, parity, holdout validation, prospective scoring, partner reconciliation or performance. Integrity and decision evidence carry their own check kinds. §39.2 owns claim semantics and `GATE-EPI-7` checks their use. | §8, §39, §40 |
```

Instantiate the two §39.4 failure cases in the checker: a truthful D4 producer with a passing fixed-input replay must be reportable at D4, and a claim renderer attempting to turn an integrity receipt into a holdout claim must fail.

## 10. Make mixed-unit speed comparisons exact over the declared range

**Analysis.** `ExactSpeed` uses `Ratio<u32>` and tells consumers to convert the observed value to the threshold unit. The type has no stated arithmetic bounds for that intermediate. For an illustrative input of `60.12345 mph`, the reduced numerator is 1,202,469. Multiplying it by the reduced mph-to-km/h numerator 25,146 gives 30,237,285,474, which exceeds `u32` even though the original input is an ordinary finite speed. Returning an overflow here would be unnecessary and would make eligibility depend on the numeric spelling or declared unit.

Compare in a widened domain without constructing a converted `ExactSpeed`. A `u128` cross-product is enough for two `u32` factors and the fixed conversion numerator or denominator. Pin the comparator and the direction of later rounding. A runtime representation of a maximum permissible speed must stay at or below that cap. A display conversion can still select its own reporting law. The statute-mile arithmetic uses the existing international-mile factor. [NIST Handbook 133, Appendix E](https://www.nist.gov/system/files/documents/2025/12/23/2026_NIST_HB133_AppendixE-20251222.pdf)

**Diff · D9 §32.2 and D10b §45.3**

```diff
@@ §32.2, ExactSpeed sketch @@
-    value: Ratio<u32>,      // exact rational in `unit`; never a converted float
+    numerator: u32,        // canonical reduced nonnegative rational in `unit`
+    denominator: core::num::NonZeroU32,
@@ §32.2 @@
-- Comparison against a threshold happens in the threshold's own unit: an observed speed in the other unit is converted with the exact rational law (1 mi = 1.609344 km, so `mph × 1609344/1000000 = km/h`), and the comparison is exact. Two `ExactSpeed` values in different units compare only through that law.
-- Quantization to §15's runtime speed unit happens only after the comparison, through a registered `ConversionLawId` with its `Rounding`, and the receipt keeps the native value.
+- Compare the two rationals in checked `u128` cross-products. For `a/b` mph and `c/d` km/h, compare
+  `a × 25146 × d` with `c × 15625 × b`; swap the sides for the inverse comparison. Same-unit comparisons use
+  the ordinary cross-product. Constructors reduce values, canonicalize zero and refuse fractions outside the wire range.
+- Quantize to §15's runtime speed unit only after comparison, through a registered `ConversionLawId` and `Rounding`.
+  An executable upper speed limit rounds downward unless it is exact. Retain the native value and residual. The report
+  uses its own reporting law.
@@ §45.3 @@
-| BD-0012 | `frr-core` quantities, money (`i128` minor units; USD, CAD, MXN; FX only through a named law), CRS and typed IDs | WP-03 | task | P0 | 0004 | No implicit cross-currency or cross-unit arithmetic compiles; an unsupported CRS takes its refusal |
+| BD-0012 | `frr-core` quantities, money (`i128` minor units; USD, CAD, MXN; FX only through a named law), CRS and typed IDs | WP-03 | task | P0 | 0004 | No implicit cross-currency or cross-unit arithmetic compiles. Unsupported CRS refuses. For `ExactSpeed`, verify equality and ±0.00001 km/h around an illustrative 15 km/h threshold using the exact mph-side equivalent `234375/25146`. Compare 60.12345 mph against same- and mixed-unit controls without a narrow intermediate. Plant input rounding before comparison and upward rounding of an executable cap. |
```

Use the existing PO-DET-1 and PO-DET-5 fixtures for these cases. Pin the expected rational values independently of the production conversion.

## 11. State campaign sample sizes in clusters per arm or paired clusters

**Analysis.** Appendix E.7 says “392 clusters unpaired,” which can be implemented as 196 per arm. The owning GB-ARENA-1 card states about 392 **per arm**. The paired estimate of about 40 is a count of distinct matched clusters, each evaluated in both arms. With the full normal quantiles and the illustrative parameters, the planning ceilings are 393 per arm and 40 pairs. That roughly twofold ambiguity in the unpaired execution count propagates directly into an M3 budget. The normal approximation is a planning calculation. Section 28.8's registered test and roster actually determine eligibility. Its GATE-ARENA-1 engineering fixture has both a false-promotion battery and a planted-gain power battery, and the appendix currently summarizes only the former.

**Diff · D10b Appendix E.7**

```diff
@@ Appendix E.7 @@
-- **Sizing.** `n = (z_{1−α_i} + z_{1−β})²·σ_d²/δ²`. With α₁ = 0.025 and power 0.8, the multiplier is 7.84. At σ = $1.0M and δ = $0.2M, that is 392 clusters unpaired and about 40 at ρ = 0.9.
-- **Gate.** GATE-ARENA-1: at most 123 false promotions in 2,000 no-signal campaigns of 500 retries each.
+- **Sizing (illustrative normal approximation).** `n = ceil((z_{1−α_i} + z_{1−β})²·σ_d²/δ²)`. Equal-variance
+  independent arms use `σ_d² = 2σ²` and `n` clusters per arm. Matched arms use the variance of cluster-level paired
+  differences, equal to `2σ²(1−ρ)` under equal variance, and `n` distinct paired clusters. With α₁ = 0.025, power 0.8,
+  σ = $1.0M and δ = $0.2M, the ceilings are 393 per arm unpaired (about 392 in GB-ARENA-1) or 40 pairs at ρ = 0.9.
+  Count within-cluster episodes for compute separately. The registered §28.8 decision program supplies the actual roster and test.
+- **Gate.** Apply GATE-ARENA-1's two §28.15 fixture batteries: at most 123 of 2,000 no-signal campaigns ever promote within
+  500 requests each, and the registered planted gain promotes within ten requests in at least 80% of its independent
+  campaigns. Report both denominators and the separate retry, cluster-reuse and budget-reset controls.
```