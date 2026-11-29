# Polish round 1 — slice L-expansions (WP-66, WP-67)

Actor: `polish-r1-L-expansions`. Scope: the 115 issues labelled `wp:WP-66` or `wp:WP-67` (2 WP epics, 38 plan beads, 75 children; no BDX bead carries these labels). Every mutation went through `br` with `--lock-timeout 30000 --no-auto-flush`. No status change, no close, no delete, no `dep remove`, no sync.

Subagents could not be started (the session's concurrent-subagent limit was full with the other slices' agents), so one agent did the whole slice. The run was also interrupted once by an API rate limit; work resumed from the tracker state, checked read-only.

Three operator rulings arrived during the run: CV-8, CV-9, and the CV-1 folder-case ruling together with the note that no BD-0048 edges are needed. All three were applied to every issue revised in this round, including the ones revised before the rulings arrived. Before each re-apply, the scratch file was checked byte-equal to the tracker description, so no one else's change was overwritten.

**Coverage: 66 of 115 issues revised.** All 24 gate-bearing issues are done, and so are all WP-66 children. The 49 issues not revised are listed under Size.

## Systemic fixes applied to every revised issue

1. **Gate-record paths (CV-1).** `docs/delivery/gates/<GATE-ID>.md (path HYPOTHESIS)` became `docs/delivery/gates/<GATE-ID>/<YYYY-MM-DD>-<check-key>.md`, with a named check key, BD-0005's `GateReceipt` fields and its verdict vocabulary (`NotRun { cause }` instead of "pending"). Kill evaluations are filed the same way under the KILL ID; a fired kill also logs a decision event under `docs/delivery/events/` and executes its consequence (§40.1 rule 8).
2. **Close evidence (CV-7).** Each bead names its receipts as `docs/delivery/receipts/<bead-key>/<YYYY-MM-DD>-<test-or-script>.json`.
3. **Unit tests.** Each test is numbered and named, with its input, its expectation and what a failure means. Potency controls were added (a planted defect the test must catch, an honest case that must pass), as were negative and mutation cases.
4. **E2E scripts (§45.2).** Each script names the BD-0049 runner and the BD-0048 validator and lists its numbered steps with tag, command and expected outcome, including the expected-refusal steps. It also lists the `cab_step` and `artifact_step` record fields, the runner-computed summary with its denominator, the failure cases it must catch, and its exit codes per CV-4 (0, 2 or 3; Cab exits per CV-3). Following CV-5, no edges to BD-0048 or BD-0049 were added.
5. **Self-containment.** Children used to point at the parent. They now carry the signatures, rules, worked numbers and PO, gate and kill text they implement.
6. **Gate and kill criteria in full.** Every gate and kill owner row was checked against the plan and copied in full: claim, When, record kind, pass and its consequence, fail and its consequence, kill trigger and consequence. So was the research-lane rule: never an exit gate, and the milestone review waits only for each record to be filed.
7. **Conversion rulings folded in.** Each `[CX-…]` comment that names a BDX-0010 conversion-proposed code is now in the description. The code is written without the `RC-` prefix, with the row name, and marked final on BD-0014's registry review (HYPOTHESIS until registered). Refusals that BDX-0010 does not list keep the CV-6 wording. No RC number was invented. Rulings folded in this round: CX-x2-64, CX-x3-60 to -63, -67 to -74.
8. **CV-9 check keys.** Every gate issue (16 WP-67 gate issues and the WP-66 gate issues BD-0371, BD-0373, BD-0375 and BD-0377, together with their filing children) lists its lower-case kebab check keys under "Proof obligations, gates and kills", and every CV-1 file name uses exactly one of them. BD-0396.2's variable `<family-slug>` file name became the fixed key `joint-plan-vs-car-type`; the family identity moved to `scope`. A final scan found every gate folder in upper case and every key in kebab case.
9. **CV-8.** No `cab_step` in this slice runs `cargo`, `xtask` or `plan-check`; a scan of both WPs found none. Batteries and digest checks are `artifact_step`s, with the report digest and a predicate.
10. **BD-0048 edges.** 14 issues said the operator adds edges to "BD-0049 and BD-0048". They now say that only the BD-0049 edge is needed, because the runner already blocks on BD-0048.
11. **Gate record states.** Research-lane records never read a missing receipt as a pass. They use `NotRun { cause }` and take the fail consequence. A kill with no evaluation is `NotRun`, never "not fired". A kill not reached because its gate passed is `NotApplicable { trigger_basis }`. An M4 rehearsal is filed as `NotRun`, and the M5 record supersedes it. Each record adds planted checks: fired-kill-without-event (rule 8), edit-instead-of-supersede (rule 6), and an honest-record potency control.

## Changes (issue key, tracker ID, what and why)

### WP-66 part 1 — NS-11, DecisionAtlas, causal disagreement

- **BD-0370** (frr-idd.1): added BD-0338 as a direct producer (suite case 12). Added ruling CA-008's absolute-maximum and midspan cross-check numbers to the equipment control. Mapped the children's tests and the 9-step e2e. CV-7 close evidence.
- **BD-0370.1** (frr-idd.1.1): rewrote it to stand alone. It now carries the full bundle member list, the header fields (Open, `Synthetic`, `reality: no-claim`) and the three controls with their numbers (RC-413; RC-410 with 8,344 / 6,430 / 7,500 kN·m; 2.3 / 0 / −1.2), plus the `FlipBoundary` signature and the "nearest witnessed" rule. 12 specified tests, up from 8 names.
- **BD-0370.2** (frr-idd.1.2): specified replay equality (full-trace projection only), the scope of the separately scoped substitution, the refusal for writing into the published scope, the bundle-only read guard and the missing-member refusal (CV-6 placeholders). 10 tests.
- **BD-0370.3** (frr-idd.1.3): copied PO-EPI-8's fixed-shape and guarantee-kind fixtures and their mutants in full. The e2e grew from 8 underspecified steps to 9 fully specified ones, adding a planted out-of-bundle read; the step count now matches the summary denominator, and CV-4 exits were added. 9 tests.
- **BD-0371** (frr-idd.2): copied the full GATE-HARN-8 owner row (When, claim, record kind, pass, fail) and the NS-11 TARGET and fallback. CV-1 record `GATE-HARN-8/<date>-ns11-v0.md`. 6 record checks.
- **BD-0371.1** (frr-idd.2.1): defined the item predicates and the transcript audit. 7 tests. CV-7 receipts.
- **BD-0371.2** (frr-idd.2.2): listed the `GateReceipt` fields, the verdict vocabulary and the immutability rule. 5 record checks.
- **BD-0372.1** (frr-idd.3.1): copied the atlas types, the manifest contents for bit-for-bit rebuild and the 265 certificate refusal. 6 tests.
- **BD-0372.2** (frr-idd.3.2): copied the `MeasurementAction` and `MeasurementCost` signatures, kernel costing, valuation on the strongest belief object (RC-621), the deadline and permission (RC-323) rules and the delivery-only-to-requester rule. 7 tests.
- **BD-0372.3** (frr-idd.3.3): added the out-of-domain and unresolved rendering rules. The e2e now has 9 specified steps with CV-4 exits. 6 tests.
- **BD-0373** (frr-idd.4): copied the full GATE-HARN-8 owner row and the v1 pass conditions. CV-1 record `…-ns11-v1.md` beside the unchanged v0 record. 6 record checks.
- **BD-0373.1** and **BD-0373.2** (frr-idd.4.1, frr-idd.4.2): stand-alone trial and filing children with tests and CV-7 and CV-1 paths.
- **BD-0374.1** (frr-idd.5.1): copied the atlas types and the consumed BD-0341 types. The certificate overclaim maps to the BDX-0010 row "Guarantee above method" (conversion-proposed 265, ruling CX-x3-68); the other `AtlasRefusal` variants use CV-6 placeholders. 9 tests, including the honest-case control.
- **BD-0374.2** (frr-idd.5.2): copied the builder contract, the `CategoryChange` rule and the `bound: None` rule. 7 tests, including a potency plant.
- **BD-0374.3** (frr-idd.5.3): fixed the e2e, whose 7 steps did not match its stated denominator of 8. It now has 9 specified steps with the 265 refusal and an out-of-domain viewer step. 7 tests.
- **BD-0375** (frr-idd.6): the GATE-DEC-4, KILL-DEC-2 and GATE-DEC-2 owner rows are now copied in full, including KILL-DEC-2's `AttributionBasis` consequence, which had been dropped. Each record has its own CV-1 path (GATE-DEC-4 `…/atlas-battery`, KILL-DEC-2 `…/atlas-half`) and the fired-kill event file. An unavailable panel is recorded as `NotRun` instead of "unjudged". 6 record checks.
- **BD-0375.1** (frr-idd.6.1): added the pre-registration, the two-distinct-decisions rule, the randomized-order audit and CV-7 review receipts, replacing the HYPOTHESIS `docs/delivery/reviews/` path. 5 checks.
- **BD-0375.2** (frr-idd.6.2): two records plus the event file; added the fired-kill-requires-event check (§40.1 rule 8).
- **BD-0376.1** (frr-idd.7.1): copied the `CausalDecisionSpec`, `IdentificationBasis` and `ModelDisagreement` signatures and the binding rules. Folded ruling CX-x3-67 in: 271 "Intervention claim without spec" and 272 "Causal receipt reused after change", both conversion-proposed. 8 tests.
- **BD-0376.2** (frr-idd.7.2): added a fixture-reality check (the observational summaries are digest-equal) and a second reuse step (reviewer policy). The e2e has 7 specified steps with 271 and 272 at exit 3. 8 tests.
- **BD-0377** (frr-idd.8): owner row in full; CV-1 path `GATE-DEC-6/<date>-causal-disagreement.md`; 5 record checks, including both reuse-mutant failures.
- **BD-0378.1** (frr-idd.9.1): copied the `BeliefTwin`, `BeliefObject` and fork-shape signatures, plus the one-to-one weighting-basis map and the principal and epoch scoping. 9 tests.
- **BD-0378.2** (frr-idd.9.2): wrote out the four PO-GYM-17 mutants as separate tests and e2e steps. Added the budgeted-solver bounds, the honest-case control and the full PO-GYM-17 statement. The e2e is 10 of 10. 15 tests.
- **BD-0379.1** (frr-idd.10.1): copied the type signatures. Folded rulings CX-x2-64 (BDX-0015 `SeparatingCandidate` one-to-one mapping) and CX-x3-69 (331 "Measurement kind not listed") in. Added the planted-probe and honest-mechanism controls. 8 tests.
- **BD-0379.2** (frr-idd.10.2): added valuation on the strongest belief object, RC-621 on support sets, delivery replay, and the kernel conflict rule. New [contract] edge to BD-0378.1. 10 tests.
- **BD-0379.3** (frr-idd.10.3): added the unlisted-kind (331) control and BDX-0015's two step-6 fixture reruns. The e2e is 9 of 9, and the RC-323 and 331 steps exit 7. 12 tests.

### WP-66 part 2: configuration facts, suitability, mechanism forks, study design, TF-E rehearsal

- **BD-0380** (frr-idd.11): folded in CX-x3-70. A configuration claimed without an installation fact gets 264 "State without its evidence fact"; overlapping intervals keep the CV-6 wording. 9 specified tests with day-100 reline numbers.
- **BD-0381.1** (frr-idd.12.1): copied the full witness type block. Folded in CX-x3-71 (421 "Assignment without suitability"; RC-410 stays route compatibility). Added a `clean_fail_no_facility_ineligible` control. 8 tests.
- **BD-0381.2** (frr-idd.12.2): worked numbers for the one-bay wait (second car starts at tick 6) and for the dirty-near/clean-far trade, including the flip at an 8-hour task. Added the invalid-target-level and replay tests. 8 tests.
- **BD-0381.3** (frr-idd.12.3): folded in CX-x3-72 (step 5 exits 7 with 421). Split the mutant into two tests, one per case. The e2e is 7 of 7 with CV-4 exits.
- **BD-0382.1** (frr-idd.13.1): copied the `WaitRef`, `MechanismPatch` and `WaitDependency` signatures and the blocker-to-patch table. Added `NotCovered` reporting for underivable causes (GATE-KERN-10's no-second-classifier rule). 8 tests.
- **BD-0382.2** (frr-idd.13.2): copied the `InterventionBody`, `Intervention`, `InjectAt` and `fork` signatures, and the RC-603, RC-604 and RC-610 repairs (6xx, exit 3). A-KERN-4 fork time is reported, not gated. 11 tests.
- **BD-0382.3** (frr-idd.13.3): the e2e had "`cab_step` × 3" inside a stated denominator of 9 and 7 listed steps. It now has 9 individually specified steps. The GATE-KERN-10 owner row is copied in full, and a rehearsal receipt is added for BD-0389 to cite. 7 tests.
- **BD-0383.1** (frr-idd.14.1): copied the `StudyPlan` type block. Folded in CX-x3-73: 871 "Selection reads evaluation data" and 336 "Draft arm as real action". Added a draft-admitted control. New [contract] edge to BDX-0010. 8 tests.
- **BD-0383.2** (frr-idd.14.2): added the `NoPossession` and `NonSeparating` flags, the feasibility rule (EVSI on feasible choices) and per-span coverage. 6 tests.
- **BD-0383.3** (frr-idd.14.3): spelled out the worked values 30 / 20 / 40, added the no-separating-arm fallback test, and put the 871 (exit 3) and 336 (exit 7) steps in the e2e (6 of 6). The full PO-MAT-9 statement is copied. 9 tests.
- **BD-0384.1** (frr-idd.15.1): copied the TF-E type block. RC-840 applies for sealed access (exit 7). Admission refusals use the CV-6 wording. Added an honest-proposal control. 7 tests.
- **BD-0384.2** (frr-idd.15.2): carries the full PO-GEN-7 statement and the split with BD-0399 (two planted cases here, two at M5). Added a no-robustness-receipt test. The e2e is 7 of 7. 8 tests.

### WP-67: industrial contract, reliability, learning, attribution, explanations, inverse design, suitability, study design, TF-E

- **BD-0354.1 to BD-0354.4** (frr-oma.1.1 to .1.4): folded in CX-x3-60 (157), CX-x3-61 (RC-525 reuse and 541) and CX-x3-62 (261, 264). Tests are numbered with worked inputs, and honest-case controls were added. BD-0354.4's HYPOTHESIS review path `docs/delivery/reviews/BD-0354-tariff.md` became a CV-7 review receipt.
- **BD-0355.1** (frr-oma.2.1): folded in CX-x3-63 (158 "Blending law misapplied", 264). Added a worked blend (6,000 t at 60 plus 4,000 t at 55 gives 58). 11 tests.
- **BD-0355.2** (frr-oma.2.2): the 12 e2e steps were written as "× 3" and "× 4" groups and are now numbered one by one. Battery runs are plain children per CV-8, and CV-4 exits are added.
- **BD-0385.3** (frr-oma.4.3): folded in CX-x3-74 (273 "Offer without capacity witness", 166 "Undeclared risk charge"). Profitability was written as "|mean Δ| > h" and is now one-sided (mean margin > h). The e2e's "× 3" mutant step became 3 numbered steps (10 of 10). 7 tests.
- **Gate issues filed through CV-1 and CV-9**:
  - BD-0356 (GATE-SUITE-10, KILL-SUITE-3);
  - BD-0387 (GATE-ECON-11, KILL-ECON-4);
  - BD-0388 and BD-0388.3 (GATE-GYM-8, KILL-GYM-ACTIVE);
  - BD-0389 (GATE-KERN-10);
  - BD-0391 and BD-0391.2 (GATE-ARENA-5, KILL-ARENA-ATTRIB);
  - BD-0393 and BD-0393.2 (GATE-DEC-5, KILL-DEC-2 explanation half);
  - BD-0395 (GATE-CAP-5, KILL-CAP-3);
  - BD-0396 and BD-0396.2 (GATE-PLAN-6);
  - BD-0398 (GATE-MAT-5, with KILL-MAT-6's row);
  - BD-0401 and BD-0401.3 (GATE-GEN-ADVERSARY, KILL-GEN-3);
  - BD-0403 and BD-0403.3 (KILL-PLAN-SUIT, KILL-MAT-6).

  Each owner row was checked against the plan and copied in full. Each record has its own CV-1 file, its record kind, the record states from systemic fix 11, the event file for a fired kill, and 5 to 7 numbered planted checks. The thin filing children (1.7 to 2.3k characters, three-line test sections) now stand alone at 4 to 6k characters.
- **BD-0388.2** (frr-oma.7.2): defined the ratio statistic (median over decision points, worst kind against 10×), the cost model (64 runs for a 2-member family at K = 32) and the cost-branch rule. The receipt is kind `Performance`, with `host-contended`. 6 tests.
- **BD-0403.1 and BD-0403.2** (frr-oma.22.1, .22.2): added a mechanical independence check and "registration precedes outcome" for the re-attempt. BD-0403.2's A-MAT-7 reading (vacuous trigger) now matches the parent's.

## Edges added (all `{"plan":"polish round 1", …}`)

| Dependent | Dependency | Purpose | Why |
|---|---|---|---|
| BD-0370 (frr-idd.1) | BD-0338 (frr-2hg.5, M1) | contract | NS-11's capital control is DR suite case 12, whose fixture BD-0338 owns. Before, it was reached only through BD-0224 (slice note D-NS-1) |
| BD-0379.2 (frr-idd.10.2) | BD-0378.1 (frr-idd.9.1, M4) | contract | Measurement valuation dispatches on the `BeliefObject` kinds that BD-0378.1 defines (slice note D-GYM-3). Both are M4, and the edge is acyclic |
| BD-0383.1 (frr-idd.14.1) | BDX-0010 (frr-877.15, M0) | contract | BD-0383.1 emits rows 871 and 336 (ruling CX-x3-73). Before this edge, only BD-0383.3 carried one |

`br dep cycles` reported no cycles after each batch.

## Children created

None. Every plan bead in the slice already had children for its build, test and filing parts.

## Comments added

None. The `[CX-…]` rulings were folded into the descriptions, and the original comments were kept.

## Proposals for the operator

- **bv hints (all rejected after checking).** The `BD-0233.1 / BD-0233.2 → BD-0371.2` hints are keyword false positives. BD-0233 is the Rule Book v1 quarterly audit and GATE-CREW-4 (WP-50), and an edge into GATE-HARN-8's record would make a research-lane demonstration gate an M3 bead. The other hints (`BD-0233 → BD-0225…0231`, `BD-0284 → …`) have dependents outside this slice; they are left to the WP-50 slice.

- **The capacity-conflict refusal in BD-0385.3 step 3** comes from `frr-plan::check` (BD-0386). Neither BD-0386 nor BDX-0010 names a code for it. Proposal: BD-0014 registers it, or BD-0386 names the row. Until then it uses the CV-6 wording.
- **The admission refusal in TF-E** (BD-0384.1 and .2, and later BD-0399) has no BDX-0010 row. Proposal: add one, in the domain family with exit 3. Until then it uses the CV-6 wording.
- **The BD-0372.2 to BD-0378 relation.** BD-0372.2 values measurements on `LawFamily` and `SupportSet` cuts, as BD-0379.2 does. It reaches BD-0378 only through BD-0379. No edge was added, because the transitive path exists. If BD-0372.2 is built before BD-0379.2, the operator may want a direct [contract] edge to BD-0378.1.
- **Outside the slice.** BD-0256 and BD-0263 should write the `docs/delivery/uses/<consumer>/<GATE-ID>.md` files that the gate records here expect. The WP-25 and WP-26 slice owns them.

## Size

**Needs another round.** 66 of 115 issues were revised, and the 49 below were not. They were checked read-only. None of them carries an old CV-1 path or a CV-8 violation. Their gaps are the systemic ones: CV-7 receipts, numbered tests with inputs and expectations, an e2e written out step by step, and the `[CX-…]` comments still to be folded in (BD-0392 159, BD-0397 871, BD-0402 860, BD-0385.1 and .2 273/166, BD-0355 parent).

- WP-66 parents and epic (rich, 6.7 to 11k characters): BD-0372, BD-0374, BD-0376, BD-0378, BD-0379, BD-0381, BD-0382, BD-0383, BD-0384, WP-66.
- WP-67:
  - BD-0354 and BD-0355 (parents)
  - BD-0385, BD-0385.1 and BD-0385.2
  - BD-0386
  - BD-0388.1
  - BD-0390 and its children .1 and .2
  - BD-0391.1
  - BD-0392 and its children .1 and .2
  - BD-0393.1
  - BD-0394 and its children .1 to .3
  - BD-0396.1
  - BD-0397 and its children .1 and .2
  - BD-0399 and its children .1 to .3
  - BD-0400 and its children .1 and .2
  - BD-0401.1 and BD-0401.2
  - BD-0402 and its children .1 and .2
  - BD-0404 and its children .1 and .2
  - WP-67

  Of these, BD-0393.1, BD-0397.1, BD-0399.1, BD-0399.2 and BD-0400.1 are the thinnest, at about 1.9 to 2.4k characters each.
