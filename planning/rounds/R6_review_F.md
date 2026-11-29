# Review round 6, slice F: Part V (substrate), Part VI (verification, gate register, risks, open questions), Part VII (milestones, work packages, seed beads) and Appendices A–K

| # | Title | Kind | Impact | Plan lines affected |
|---:|---|---|---|---|
| 1 | Resolve gate-use decisions at the requested evidence cut | correctness | high | 17919–17928 |
| 2 | Give the M1 input gate access to its required fixture receipts | test | high | 18031, 18800, 18976, 18995, 19007, 19468, 19526 |
| 3 | Measure the continental event-rate and annual-budget targets separately | correctness | high | 19564, 19638 |
| 4 | Compile Shortline-1’s T2a tables from its pinned physical cards | consistency | high | 18989, 19430 |
| 5 | Put FX conversion amounts in the receipt that certifies them | correctness | high | 16397 |
| 6 | Wire the kernel replay oracle in the trusted test composition | architecture | high | 19244, 19590 |
| 7 | Apply Tariff’s C2 admission rule in the mathematics compendium | correctness | high | 20418–20421 |
| 8 | Distinguish Schedule 720 freight-density classes from switching track and speed averages | domain | medium | 19827, 21059 |
| 9 | Keep the partner-branch R1 replay on public inputs | consistency | medium | 19032 |

These revisions preserve the binding rulings. Line numbers refer to `PLAN_round5.md`. Diff paths name the owning drafts.

## 1. Resolve gate-use decisions at the requested evidence cut

§8.2 gives the evidence adapter an authenticated principal, a resolved evidence cut and either a recorded assessment or a trusted current-use view. §40.2 accepts `use_at` but specifies checks only on `use_spec`, `request_subject` and the verdict. “Committed” alone leaves the adapter free to resolve a decision against the newest ledger head.

An authentic pass filed at head 12 can therefore satisfy an assessment pinned to head 11 if the subject and specification match. The same ambiguity applies when the decision is visible to an evaluator but its authorized projection has yet to reach an actor. The existing same-run fixture catches an invalid join, while both receipts in this case can join correctly. The rule below uses the existing committed position and principal-specific projection. It supplies a contract for the adapter already assigned in CO5-I6-6.

```diff
--- a/planning/drafts/D10a_partVI_appB_D_G.md
+++ b/planning/drafts/D10a_partVI_appB_D_G.md
@@ -432,10 +432,11 @@
 **DESIGN (gate-use port; r5, CO5-I1-6 (a), D2 §8.3).** The same adapter implements D2's
-`EvidenceRead::verify_gate_use(decision, expected_use, subject, use_at)` against the committed `GateUseDecision`. It
-refuses unless the record's `use_spec` equals the registered use (`expected_use`), its `request_subject` equals the
-subject the consumer operates on, and its `verdict` is one the registered use accepts (`Pass`, unless that use registers
-an exercised fallback). It then returns
-`selected` exactly as filed, and Gauge resolves each returned receipt with `resolve_check` under the rules above, so the
-join stays on verified manifest fields rather than on a caller's assertion. A decision record outside the evidence
-custody, or one whose selected receipts do not resolve, leaves the use unmet. The pure port takes fixed `GateUseDecision`
-records; BD-0070 runs D2's PO-EPI-4 gate-use fixtures through this adapter, reusing BD-0050's same-run and different-run
-cases.
+`EvidenceRead::verify_gate_use(decision, expected_use, subject, use_at)` through the authorized evidence view in §8.2.
+Resolve the decision and selected receipts at the recorded qualification-ledger position for historical replay or at
+the trusted current-use view for a current assessment. Require committed membership at that position and eligibility
+under `use_at`'s principal, visibility, lane, purpose and scope. Require matching `use_spec` and `request_subject`
+and a verdict accepted by the registered use (`Pass`, or its registered exercised fallback).
+Return the exact `selected` references as filed. Gauge resolves each through `resolve_check` in the same view and
+checks the registered relationship on verified manifest fields. An unavailable decision or selected receipt leaves
+the use unmet. The pure port takes fixed records with their committed positions and visibility. BD-0070 reuses
+BD-0050's same-run and different-run cases and checks that a genuine pass first recorded at head 12 cannot qualify
+an assessment at head 11. The eligible control at head 12 passes, and an undelivered decision leaves the actor view unchanged.
```

## 2. Give the M1 input gate access to its required fixture receipts

GATE-DET-INPUTS requires the frozen quantity, clock, ID and conversion fixtures on both reference ISAs. BD-0120 can reach BD-0016 and BD-0115, but its predecessor closure misses BD-0017, BD-0018 and BD-0159. The last of those owns the native forecast clock-witness evidence that BD-0016 explicitly delegates. A successful kernel replay and calendar test could thus be filed as an input-gate pass before the native commit-clock case has run.

BD-0176 already reaches all five producers. Filing the composite gate there preserves the kernel checkpoint and requires no new blocking edge. Keep the two-ISA requirement and the existing synthetic-only scope for the M1 Canadian-shaped crew fixture.

```diff
--- a/planning/drafts/D10a_partVI_appB_D_G.md
+++ b/planning/drafts/D10a_partVI_appB_D_G.md
@@ -544,1 +544,1 @@
-| GATE-DET-INPUTS | §32 | Before M1 exit | BD-0120 | INT | owner row (§32.7; r3 moved) |
+| GATE-DET-INPUTS | §32 | Before M1 exit | BD-0176 | INT | owner row (§32.7; r3 moved) |
--- a/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
+++ b/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
@@ -141,1 +141,1 @@
-  - Recorded by the review itself: GATE-ASSET-1's M1 default-prior clause (§19; BD-0176).
+  - Filed by BD-0176 before the exit decision: GATE-DET-INPUTS (§32.7), joining the core, actual-duty and native forecast clock fixtures on both reference ISAs, and GATE-ASSET-1's M1 default-prior clause (§18.11).
@@ -317,1 +317,1 @@
-| WP-03 | Core substrate | Units, money, ticks and clocks, CRS, typed IDs, the refusal registry and keyed draws | `frr-core` (`::time`, `::rng`, `::refusal`) | M0 | WP-01, WP-10 (GATE-HARN-1 only: BD-0012 ← BD-0293; r5) | Fixtures and registry evidence only (GATE-DET-INPUTS closed in WP-22; GATE-CAB-3 closed in WP-31) | L |
+| WP-03 | Core substrate | Units, money, ticks and clocks, CRS, typed IDs, the refusal registry and keyed draws | `frr-core` (`::time`, `::rng`, `::refusal`) | M0 | WP-01, WP-10 (GATE-HARN-1 only: BD-0012 ← BD-0293; r5) | Fixtures and registry evidence only (GATE-DET-INPUTS closed in WP-34; GATE-CAB-3 closed in WP-31) | L |
@@ -336,1 +336,1 @@
-| WP-22 | Train Sheet v1 | D0 meso kernel: committed frontier, zero-time guard, safety, deadlock and progress obligations, HOS on duty intervals, snapshots, and the Yard-phase adapter over `frr-yard` | `frr-kernel` (`::queue`, `::frontier`, `::authority`, `::legal`, `::entity`, `::baseline`) | M1 | WP-04, WP-12, WP-16, WP-18, WP-19, WP-20, WP-21 | GATE-KERN-1 (M1), -2, -3 (blocking), -4; GATE-DET-INPUTS, GATE-DET-REPLAY; GATE-CREW-2; GATE-REG-3 (HOS predicate); (GATE-KERN-5 closed in WP-31, on the actual daemon); (GATE-CREW-1 closed in WP-32, from the Shortline-1 run) | XL |
+| WP-22 | Train Sheet v1 | D0 meso kernel: committed frontier, zero-time guard, safety, deadlock and progress obligations, HOS on duty intervals, snapshots, and the Yard-phase adapter over `frr-yard` | `frr-kernel` (`::queue`, `::frontier`, `::authority`, `::legal`, `::entity`, `::baseline`) | M1 | WP-04, WP-12, WP-16, WP-18, WP-19, WP-20, WP-21 | GATE-KERN-1 (M1), -2, -3 (blocking), -4; GATE-DET-REPLAY; GATE-CREW-2; GATE-REG-3 (HOS predicate); (GATE-DET-INPUTS closed in WP-34); (GATE-KERN-5 closed in WP-31, on the actual daemon); (GATE-CREW-1 closed in WP-32, from the Shortline-1 run) | XL |
@@ -348,1 +348,1 @@
-| WP-34 | M1 exit review | File the M1 gate records, including the expected GATE-NET-PARTY failure | — | M1 | WP-17, WP-23, WP-29, WP-30, WP-32, WP-33 | M1 exit (§43.6) | S |
+| WP-34 | M1 exit review | File the M1 gate records, including the expected GATE-NET-PARTY failure | — | M1 | WP-17, WP-23, WP-29, WP-30, WP-32, WP-33 | GATE-DET-INPUTS, GATE-ASSET-1 (M1 default-prior clause), M1 exit (§43.6) | S |
@@ -809,1 +809,1 @@
-| BD-0120 | gate: GATE-KERN-1 (M1), GATE-KERN-2, GATE-KERN-4, GATE-DET-INPUTS, GATE-DET-REPLAY | WP-22 | gate | P0 | 0016, 0114, 0115, 0116, 0117, 0118 | File the kernel receipts, each stating pass or fail against its owner row, including the actual-duty and movement-envelope witness for GATE-KERN-4. BD-0168 files GATE-KERN-5 from the actual daemon under saturation |
+| BD-0120 | gate: GATE-KERN-1 (M1), GATE-KERN-2, GATE-KERN-4, GATE-DET-REPLAY | WP-22 | gate | P0 | 0016, 0114, 0115, 0116, 0117, 0118 | File the kernel receipts, each stating pass or fail against its owner row, including the actual-duty and movement-envelope witness for GATE-KERN-4. Preserve the actual-duty fixture receipt for BD-0176's GATE-DET-INPUTS. BD-0168 files GATE-KERN-5 from the actual daemon under saturation |
@@ -867,1 +867,1 @@
-| BD-0176 | gate: M1 exit review, including GATE-ASSET-1's M1 default-prior clause | WP-34 | gate | P0 | 0068, 0071, 0074, 0079, 0084, 0086, 0091, 0099, 0104, 0119, 0120, 0125, 0152, 0156, 0160, 0163, 0173, 0175, 0270, 0310 | Every M1 gate of §43.6 filed; the expected GATE-NET-PARTY failure recorded; GATE-ASSET-1's M1 clause (default maintenance policy, BD-0104) recorded; BD-0310's PO-NET-17 rerun recorded, with any superseded M0 rights verdict reported against GATE-NET-RIGHTS's M0 record (r5, CO5-I4-4 (d)) |
+| BD-0176 | gate: M1 exit review, GATE-DET-INPUTS and GATE-ASSET-1's M1 default-prior clause | WP-34 | gate | P0 | 0068, 0071, 0074, 0079, 0084, 0086, 0091, 0099, 0104, 0119, 0120, 0125, 0152, 0156, 0160, 0163, 0173, 0175, 0270, 0310 | Every M1 gate of §43.6 filed; the expected GATE-NET-PARTY failure recorded; GATE-ASSET-1's M1 clause (default maintenance policy, BD-0104) recorded. For GATE-DET-INPUTS, cite the frozen §32.7 fixture inventory and eligible results on both reference ISAs, including BD-0016's core fixtures, BD-0017's draw identity, BD-0018's refusal encodings, BD-0115's synthetic duty scope and BD-0159's native forecast clock-witness cases. A missing required result leaves the use unmet, even with a green BD-0120 kernel receipt. Record BD-0310's PO-NET-17 rerun and any superseded M0 rights verdict against GATE-NET-RIGHTS's M0 record (r5, CO5-I4-4 (d)) |
```

## 3. Measure the continental event-rate and annual-budget targets separately

The revision from R5 review C item 11 is already in §15.22. BD-0193 still presents `≤ 1.1 µs/event` as equivalent to `≤ 40 min` per year. At the owner row’s illustrative 6.5 million events per day, 365 days at that event rate consume **43.50 core-minutes**. The bead as written can approve a study budget the owner gate rejects. Conversely, a lighter workload can meet the annual budget while missing the event-rate target.

Align the filing bead with the existing two-outcome rule. Give the M4 measurement the same two checks on its own workload. The GATE-KERN-9 delivery verdict remains independent of either performance outcome.

```diff
--- a/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
+++ b/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
@@ -905,1 +905,1 @@
-| BD-0193 | gate: GATE-KERN-8 and GATE-KERN-9 | WP-37 | gate | P0 | 0192, 0282 | GATE-KERN-8 passes only at ≤ 1.1 µs/event (≤ 40 min per simulated year per core) on BD-0282's production continental workload, with its actual event count, workload digest and scheduled allocation on the receipt; otherwise continental studies are budgeted from the measured cost and its uncertainty, and the 72-minute projection is used only on a workload where GATE-KERN-1's 2 µs floor was demonstrated. GATE-KERN-9 passes only if T0 executes the one-year three-country v0 scenario with T1 refinement exercised on a trigger, every output carries per-country and boundary coverage by layer, and the scripted border fixture conserves custody and suppresses advancement on a notice alone; otherwise the slip and the BET-9 shortfall are recorded. Each is filed separately under its owner row (§15.22). Was "Independent delivery and T1 performance receipts filed. Measured T1 cost compared with both ID-33 targets" (r4; R3 fresh-eyes §1.7 acceptance-criterion fix) |
+| BD-0193 | gate: GATE-KERN-8 and GATE-KERN-9 | WP-37 | gate | P0 | 0192, 0282 | On BD-0282's production workload, GATE-KERN-8 files separate outcomes for ≤ 1.1 µs per committed event and ≤ 40 core-minutes per completed year under §15.22. Record the actual event count, workload digest, scheduled allocation and core time including required bounded outputs and verifier work. Admit the 40-minute budget only when both outcomes pass. Otherwise budget from measured work and uncertainty. Use the 72-minute projection only when the demonstrated GATE-KERN-1 rate and measured workload count support it. GATE-KERN-9 passes only if T0 executes the one-year three-country v0 scenario with T1 refinement exercised on a trigger, every output carries per-country and boundary coverage by layer and the scripted border fixture conserves custody and suppresses advancement on a notice alone. Otherwise record the slip and BET-9 shortfall. File delivery independently of both performance outcomes (§15.22) |
@@ -979,1 +979,1 @@
-| BD-0244 | gate: GATE-KERN-8 re-measured on the refined scenario | WP-55 | gate | P1 | 0243 | The record states pass or fail against GATE-KERN-8's owner row on the refined scenario (r4, §44.4 rule 22; was "Record filed") |
+| BD-0244 | gate: GATE-KERN-8 re-measured on the refined scenario | WP-55 | gate | P1 | 0243 | Repeat BD-0193's two GATE-KERN-8 measurements on BD-0243's refined workload. Record its own digest, committed event count, scheduled allocation and measured core time including the required output and verification work. File the two outcomes and §15.22's measured-budget fallback, where applicable |
```

## 4. Compile Shortline-1’s T2a tables from its pinned physical cards

§16.6 and BD-0096 require a frozen tonnage table compiled by BD-0085 on Shortline-1’s §14.4 cards. BD-0085 currently depends only on the time substrate and can close when the table digest changes on a change to the table. It can close before BD-0082 commits the Davis, tractive-effort and grade input identities. Trip Plan then has a generic table producer but no required artifact matching the scenario’s consist and ruling grade.

The M1 compiler bead should publish the actual table with the manifest that pins its cards. The existing `BD-0096 ← BD-0085` edge then delivers the required data. Adding `BD-0085 ← BD-0082` introduces no bead cycle. Regenerate the graph view and current counts in §§44.3 and 45.7 when applying this change.

```diff
--- a/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
+++ b/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
@@ -330,1 +330,1 @@
-| WP-16 | Timetable | T2a tables (M1), T2b energy and the T2b longitudinal oracle with its TA-5 check (M2), table quantization | `frr-micro` (`::tpc`, `::ltd`, `::table`, `::energy`) | M1–M2 | WP-03 | (GATE-MICRO-1…3 and GATE-DET-TABLE closed in WP-35, after the kernel exists; r4, was filed here) | L |
+| WP-16 | Timetable | T2a tables compiled on Shortline-1's pinned physical cards (M1), T2b energy and the T2b longitudinal oracle with its TA-5 check (M2), table quantization | `frr-micro` (`::tpc`, `::ltd`, `::table`, `::energy`) | M1–M2 | WP-03, WP-15 (physical cards, BD-0085 ← BD-0082) | (GATE-MICRO-1…3 and GATE-DET-TABLE closed in WP-35, after the kernel exists; r4, was filed here) | L |
@@ -771,1 +771,1 @@
-| BD-0085 | `frr-micro::tpc` and `::ltd` T2a producers; `::table` quantization (ties to even) | WP-16 | task | P0 | 0013 | Table digest changes on any table change |
+| BD-0085 | `frr-micro::tpc` and `::ltd` T2a producers; `::table` quantization (ties to even) | WP-16 | task | P0 | 0013, 0082 | Compile the frozen §15.13 T2a tables for Shortline-1's running-time and tonnage-rating inputs. File canonical table bytes and `ProducerManifest` binding the three §14.4 card digests committed by BD-0082. BD-0096 and BD-0111 consume that artifact by digest. A changed table changes its digest. Substituting a physical card while retaining the original manifest must refuse |
```

## 5. Put FX conversion amounts in the receipt that certifies them

§32.3 requires a receipt that binds the input amount, output amount, rate selection and rounding residual. Its `FxReceipt` sketch contains a rate digest, a `RationalReceipt` and a policy. §32.2 defines `RationalReceipt` as the residual left by rounding. If an implementation follows that definition, USD 10 → MXN 180 and USD 20 → MXN 360 at the same illustrative exact rate produce the same receipt fields. If it instead stores the full unrounded result in `unrounded`, it still lacks the separately bound rounded amount and residual required by the prose.

The missing binding matters to the cross-currency settlement in §23.6 and the same-basis exposure check at §23.4.1. This implements the existing round-four receipt requirement in the type. The fixed rate digest resolves the dated rate and its selection witness. The receipt also has enough information to verify its own conversion and reject reuse for another amount.

```diff
--- a/planning/drafts/D9_partV_substrate.md
+++ b/planning/drafts/D9_partV_substrate.md
@@ -132,1 +132,7 @@
-pub struct FxReceipt { rate: Digest, unrounded: RationalReceipt, policy: ReportScale }
+pub struct FxReceipt {
+    rate: Digest,              // canonical FxRate, including its selection witness
+    input: Money,
+    output: Money,
+    residual: RationalReceipt, // exact translated amount less output, in target minor units
+    policy: ReportScale,
+}
```

## 6. Wire the kernel replay oracle in the trusted test composition

§44.5 names `frr-agent-ref` as a host that can construct and inject the kernel replay implementation. §35.2 restricts that crate to actor-facing contracts and scoped plan interfaces. §16.4’s `ReplayOracle` accepts world identities and returns paired replay evidence including a trace digest. That is the evaluator-side interface, while Dispatcher operates on delivered belief.

A fresh implementer can follow §44.5 and add a forbidden kernel path to Dispatcher, or follow §35.2 and leave BD-0216 without a package that composes the two implementations. `frr-harness` already has permission to link both pure packages and owns the T-PLAN-1 proof path. Name it for the concrete M2 run and keep the actor-facing projection. When integrating, align the explanatory caller lists in §15.5 and §16.4 with §44.5. ID-57’s package boundary remains authoritative.

```diff
--- a/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
+++ b/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
@@ -585,1 +585,1 @@
-- The trusted composition injects the implementation into `frr-plan-solve::decomp`. That composition is `frr-macro`, `frr-gym` or `frr-agent-ref`, all of which sit above the kernel and both Trip Plan packages. An actor caller receives only a belief-scoped projection through the ordinary decision interface; privileged replay stays evaluator-scoped.
+- The evaluator composition in `frr-harness` injects the kernel implementation into `frr-plan-solve::decomp` for BD-0216's T-PLAN-1 run. Other trusted compositions follow §35.2's dependency and custody rules. Dispatcher receives a belief-scoped projection through the ordinary decision interface. The oracle and its private trace stay in evaluator custody.
@@ -931,1 +931,1 @@
-| BD-0216 | `frr-plan-solve::decomp` with the injected `ReplayOracle` (ID-57); INFORMS flat-yard and blocking instances after a reuse-terms check (MF-9) | WP-43 | task | P1 | 0097, 0111, 0176 | Plans ranked by the kernel through T-PLAN-1 part 2 for GATE-PLAN-5 (D5 §16.11): 30 candidate plans on Shortline-1 and a synthetic three-yard, two-subdivision network, ranked by static objective and by paired kernel replay over 50 CRN worlds, with the shortlist size, evaluation budget, regret margin and disruption strata registered before scoring; the shortlist contains a requirements-passing plan within the margin, and rank correlation and top-plan agreement are reported as diagnostics (r4, §44.4 rule 10; was "Plans ranked by the kernel") |
+| BD-0216 | `frr-plan-solve::decomp` with the injected `ReplayOracle` (ID-57); INFORMS flat-yard and blocking instances after a reuse-terms check (MF-9) | WP-43 | task | P1 | 0097, 0111, 0176 | Run T-PLAN-1 part 2 for GATE-PLAN-5 (D5 §16.11) in `frr-harness`'s evaluator composition, injecting the real kernel oracle into `decomp` under §44.5. Rank 30 candidate plans on Shortline-1 and a synthetic three-yard, two-subdivision network by static objective and by paired kernel replay over 50 CRN worlds. Register shortlist size, evaluation budget, regret margin and disruption strata before scoring. The shortlist must contain a requirements-passing plan within the margin. Report rank correlation and top-plan agreement as diagnostics |
```

## 7. Apply Tariff’s C2 admission rule in the mathematics compendium

Appendix E.3 retains the old utilization rule. §22.4.1 requires a separability witness or scoped C3 audit even when every resource window is lightly loaded. A low-load quote that causes a missed connection or a discrete crew start is the concrete counterexample in PO-ECON-3. Implementing the appendix’s rule can underprice that quote while the owner’s proof explicitly rejects it. The same appendix also says C3 is required above 0.7, although §22.4 admits a DR-5 bounded approximation when its error band preserves the decision.

Replace the three incomplete branches with the owner’s decision rules. The utilization thresholds still guide escalation.

```diff
--- a/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
+++ b/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
@@ -1209,4 +1209,4 @@
-- **Validity by utilization** (G-ECON-1):
-  - C2 is valid only when every touched `ρ_window ≤ 0.5`.
-  - 0.5–0.7 is a gray zone.
-  - Above 0.7, C3 is required.
+- **C2 admission (§22.4.1, G-ECON-1).** Measure utilization per resource, direction and time window.
+  - If every touched `ρ_window ≤ 0.5`, require a checked separability witness or a scoped C3 audit.
+  - If the maximum touched `ρ_window` is in `(0.5, 0.7]`, require a scoped C3 audit whose error allowance is smaller than the current decision margin.
+  - Above 0.7, with unknown load or with a reachable threshold crossing outside the audited scope, use C3 or an admitted DR-5 bound. Return an unresolved decision if neither is available.
```

## 8. Distinguish Schedule 720 freight-density classes from switching track and speed averages

The 2025 BNSF filing and §14.4 agree that A–D are freight-density categories and E is way and yard switching track. Schedule 720 reports average running speed limit in a separate column by track category. A parser following Appendix A could classify all switching track as a fifth density band. A Fieldbook consumer following Appendix J could key a category average as a speed class. Either choice changes the observation operator’s support. Preserve the two fields and their respective populations. [BNSF Railway 2025 R-1, Schedule 720 and instructions](https://www.bnsf.com/about-bnsf/financial-information/pdf/25R1.pdf)

```diff
--- a/planning/drafts/D1_part0_partI.md
+++ b/planning/drafts/D1_part0_partI.md
@@ -1299,1 +1299,1 @@
-| Density class | R-1 Schedule 720 track-miles by traffic density class A–E (E087). This plan publishes density as a class only (OD-05). | §21 |
+| Density class | R-1 Schedule 720 categories A–D group track-miles by freight density on the respondent-maintained population in §14.4 (E087, SRC-US-094). Category E records way and yard switching track separately. OD-05 governs class-only publication of density. | §21 |
--- a/planning/drafts/D3_waybill_roadbed_fieldbook.md
+++ b/planning/drafts/D3_waybill_roadbed_fieldbook.md
@@ -2143,1 +2143,1 @@
-| Authorized speed | partial: dated speed fields in US-021 and US-026 at their sampled support; US-032 Schedule 720 mean speed-limit bins at system support only | partial: CA-004 (2023) | **none verified at segment support**; MX-005 supplies a running-performance indicator, not a speed limit |
+| Authorized speed | partial: dated speed fields in US-021 and US-026 at their sampled support. US-032 Schedule 720 column (d) reports average running speed limit by track-category row at respondent-year support. Use the applicable reporting population in §14.4 | partial: CA-004 (2023) | **none verified at segment support**; MX-005 supplies a running-performance indicator, not a speed limit |
```

## 9. Keep the partner-branch R1 replay on public inputs

WP-59 calls for “R1 replay on partner data.” The ladder defines R1 as replay of public data and §43.11 sequences R1 public replay, then R2 partner shadow. §29.8 also requires public forecast evidence for R1 → R2. The WP row can lead a delivery owner to treat a private replay as that promotion evidence, or to route partner records through the R1 public replay profile.

WP-59 still needs its private regional holdout and reconciliation work. The patch keeps those deliverables and names the public replay required before WP-60 can seek R2 admission.

```diff
--- a/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
+++ b/planning/drafts/D10b_partVII_appC_E_F_H_I_K.md
@@ -373,1 +373,1 @@
-| WP-59 | M-P partner admission | Private-lane deployment, steward scope, partner dialects, regional holdout, R1 replay on partner data | Deployment profile `private` (extends `frr-src`, `frr-recon`) | Opens on OD-11 | WP-06, WP-09, WP-14, WP-29, WP-33 | GATE-SEC-1, GATE-SRC-INTEROP, GATE-YC-PARTNER (scoring) | XL |
+| WP-59 | M-P partner admission | Private-lane deployment, steward scope, partner dialects and private regional holdout scoring. R1 replay uses public inputs and supplies the public forecast evidence for §29.8's R1 → R2 admission in WP-60 | Deployment profile `private` (extends `frr-src`, `frr-recon`) | Opens on OD-11 | WP-06, WP-09, WP-14, WP-29, WP-33 | GATE-SEC-1, GATE-SRC-INTEROP, GATE-YC-PARTNER (scoring) | XL |
```