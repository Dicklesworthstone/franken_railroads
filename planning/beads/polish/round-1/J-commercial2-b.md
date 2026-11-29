# Polish round 1, completion pass — J-commercial2 (WP-39 remainder, WP-40, WP-41, WP-57, WP-61)

Actor: `polish-r1b-J-commercial2`. Every mutation used `--lock-timeout 30000 --no-auto-flush`. No deletes, closes, dep removals, status changes or syncs. No title or `acceptance_criteria` field was changed. No helper agents were started. Scratch: `J2b/` in the session scratchpad (one description file per revised bead).

The first pass (`J-commercial2.md`) covered WP-50 and BD-0199 with BD-0199.1–.3; this pass does not redo them.

Conventions applied to every revision: CV-1 (gate folder = gate ID verbatim, upper case, per the folder-case ruling; check keys lower-case kebab), CV-4, CV-5 (no BD-0048/BD-0049 edges added; one edge to BD-0049 suffices), CV-6, CV-7, CV-8 (only `frr <verb>` commands are `cab_step`s) and CV-9 (each gate bead declares its check keys under "## Proof obligations, gates and kills").

## 1. Changes — WP-39 (remainder)

| Key | Tracker ID | What changed | Why |
|---|---|---|---|
| WP-39 | frr-rka | Bead map adds BDX-0008, BDX-0009, BDX-0029 and the BD-0283.2 e2e; scope adds `frr-regime::branch` and the T-ECON-5 runner; dependencies add BD-0087/0136/0147/0328/0330/0289; gates section states the KILL-DEC-1 routing (CX-x3-108) and CV-1/CV-7/CV-9; risk list retires "unowned §25.8 and T-ECON-5" (CX-x2-48). | The epic did not show the conversion-added beads or the rulings that gave them owners. |
| BD-0199.4 | frr-rka.1.4 | 11 named tests with input, expectation and failure meaning (was 8 one-liners), adding `replacement_disables_local_terms`, `unchecked_context_no_coefficient`, `solver_status_mapping` (fsci-opt status 1–4); a CVaR known answer (10 and 19.5); PO-CAP-2/-3/-5 and G-CAP-9 text copied in; CV-7 receipts. | Tests were summaries; PO statements were cited only by ID. |
| BD-0199.5 | frr-rka.1.5 | Criterion (a) is read at run time from BDX-0009's receipt (CX-x2-41: absent or `Inconclusive` → not `Additive`; no build edge). 14 named tests (was 7), incl. `additivity_criterion_a_receipt`, `renewal_encoding`; G-CAP-4 cites conversion-proposed code 164; KILL-CAP-1/-2 rows verbatim; stale risk retired. | The ruling sat only in a comment; the "no owning bead" risk was stale. |
| BD-0200 | frr-rka.2 | KILL-DEC-1 routing per CX-x3-108 (BD-0202.2 first strike, BDX-0029 second review, BD-0242 judges); BDX-0008 hand-off and the "option value never folded" decision; 4 named integration tests incl. `it_gb_cap_3_branch_section`; consumers add BDX-0029 and BD-0370; CV-7 receipts. | The bead said BD-0202 evaluates KILL-DEC-1, contradicting CX-x3-108; the branch hand-off was missing. |
| BD-0200.1 | frr-rka.2.1 | 11 named tests (was 7) with failure meanings, adding idle-branch reverse error, G-ECON-7, G-ECON-10 and four-arm hand-off cases; the five G-ECON owner rows copied verbatim; CV-7. | Self-containment and test potency. |
| BD-0200.2 | frr-rka.2.2 | Branch section per CX-x2-44 (separate option lines, `by_party` with `ValueBasis`, labelled branch-only DCF, next step with controller and dates, support-only and unresolved-premise rules); GB-CAP-3 numbers; 12 named tests (was 7) incl. `fold-option` render mutant; BDX-0008 listed as a build dependency. | The bead had the BDX-0008 edge but no text about what it renders. |
| BD-0200.3 | frr-rka.2.3 | 9 named tests (was 6) with failure meanings, incl. the GB-DEC-1 table check (arithmetic re-verified), exact-zero no-buy and the `Assumed` banner; CV-7. | Test completeness. |
| BD-0200.4 | frr-rka.2.4 | Abandonment card per CX-x2-45 (dated branch state and valuation from BDX-0008; unresolved premises unranked); KILL-DEC-1 first-strike routing; 8 named tests (was 5) incl. `abandonment_branch_state_as_known`, `panel_packet_blind`; packet receipt under CV-7. | The ruling and the BDX-0008 edge were not reflected in the text. |
| BD-0200.5 | frr-rka.2.5 | e2e grows from 10 to 13 steps: `branch_card_gb_cap_3` and `branch_latent_arrival_refused` (CX-x2-46) and `branch_same_paths_refused` (code 256); codes 163, 164, 165, 167, 271, 272 cited from BDX-0010 where they apply; CV-4 exits, CV-8, a negative run; harness line per CV-5. | CX-x2-46 was unapplied. |
| BD-0201 | frr-rka.3 | CX-x2-42 applied (BD-0201.1 runs `BranchAction` cases); denominators corrected (BD-0201.1: 17); parent check `it_before_gates`; close evidence moved to CV-7; stale T-ECON-5 risk retired; plan acceptance referenced to the bead's own field (not re-transcribed) and decomposed into the checklist. | Pre-CV paths ("slice convention"), stale risk. |
| BD-0201.1 | frr-rka.3.1 | Added `branch_action_exact` (13.8 / 3.8; 14.4 only as a labelled bound), `branch_state_cash` (OFA escrow 47,600 from 476,000; three CAD 200,000 payments; late intent refused with code 168) and `per_class_receipt` (six `CapitalDecisionClass` rows, < 10 cases flagged); every test has a failure meaning; CV-7. | CX-x2-42; GATE-CAP-3 needs a per-class receipt, including `BranchAction`. |
| BD-0201.2 | frr-rka.3.2 | PO-CAP-2 owner row and verification copied in; a concrete joint-saving fixture (45 + 45 vs 70 with a 20 saving; DESIGN, illustrative); failure meanings; CV-7. | "A joint saving makes a pair feasible" had no fixture. |
| BD-0201.3 | frr-rka.3.3 | G-CAP-6 owner row verbatim; low-hazard arithmetic shown; failure meanings; CV-7. | Self-containment. |
| BD-0201.4 | frr-rka.3.4 | PO-CAP-10 owner row and G-CAP-10 fixture copied in; failure meanings; CV-7. | Self-containment. |
| BD-0201.5 | frr-rka.3.5 | Knee curve D(λ) stated (D′ re-verified); failure meanings; CV-7 receipts incl. the knee receipt for BD-0202.3. | Self-containment. |
| BD-0201.6 | frr-rka.3.6 | GATE-ECON-1 owner row verbatim; pre-registration file; failure meanings; CV-7 receipt paths for both studies. | Close evidence named no path. |
| BD-0202 | frr-rka.4 | Rewritten to CV-1 (upper-case gate folders, events, `uses/M2-exit/` and `uses/BD-0207/`), CV-9 check-key list for all eight gates and four kills, KILL-DEC-1 first strike only (CX-x3-108), economics fallback filed as a disposition, named record tests. | P1 of the first pass; CX-x3-108. |
| BD-0202.1 | frr-rka.4.1 | CV-1/CV-9 records (GATE-CAP-3 one key per class; KILL-CAP-1 one key per class); KILL-CAP-1's first term from BDX-0009 (CX-x2-43, cite path and registration digest); 7 named tests incl. the 49%/51% KILL-CAP-2 boundary. | P1; CX-x2-43 was unapplied. |
| BD-0202.2 | frr-rka.4.2 | CV-1/CV-9 records; `NotRun` as an event; KILL-DEC-1 record retitled as the M2 first-strike record (CX-x3-108); 7 named tests incl. `first_strike_recorded`, `placebo_positive_invalid`. | P1; the bead said "evaluate KILL-DEC-1", which CX-x3-108 moved to BD-0242. |
| BD-0202.3 | frr-rka.4.3 | CV-1/CV-9 records; fallback fixture filed under key `m2-budget-exhaustion-escalation` as a disposition, never `FallbackExercised` (§40.1, defect 4); KILL-ECON-1 input record; 6 named tests. | P1. |
| BD-0283 | frr-rka.5 | Adds the BD-0283.2 e2e, the GB-CAP-3 seed (BDX-0008), `it_task_id_stability`, §31.3 verbs; CV-7. | User-visible desk refusals had no e2e. |
| BD-0283.1 | frr-rka.5.1 | GB-CAP-3 seed from BDX-0008 hashed with GB-CAP-1/-2 (CX-x2-47); a checked decision-test feasibility example (n = 4 refused, n = 400 feasible); 6 named tests; BDX-0008 dependency stated. | CX-x2-47 was unapplied; "None among siblings" ignored the BDX-0008 edge. |
| BD-0283.2 | frr-rka.5.2 | New `e2e/m2_task_capital_desk.sh` (10 steps: `world.new`, `desk.pending`, four `decide.propose` cases, `eval.audit-task`, report artifact, `eval.qualify` refusal) with a negative run; failure meanings; CV-7. | The desk refusal is user-visible through `decide.propose`, but the bead said e2e "not applicable". |
| BDX-0029 | frr-rka.8 | Folder `KILL-DEC-1` (CV-1 folder-case ruling); `NotApplicable`/`NotRun` as dated events; check key `m3-second-review` (CV-9); reads BD-0202.2's first-strike record; tests carry failure meanings. After CV-10: the M3 exit (BD-0242) writes `gates/KILL-DEC-1/<date>-m3-exit-kill-judgment.md` and `uses/M3-exit/KILL-DEC-1.md`, so this bead no longer writes the use. | Lower-case folder conflicted with CV-1; CV-10 gives the judgment and the use to the exit review. |

**CV-10 / CV-11 re-application (operator note received mid-pass; already-applied beads re-revised):**
- BD-0202 (frr-rka.4): proof paragraph names the CV-10 paths (exit judgment, `uses/M<n>-exit/<KILL-ID>.md`, fired event, `_repeats.log`).
- BD-0202.1 (frr-rka.4.1): new scope item on judgment routing; KILL-CAP-1/-2 records are trigger evaluations ("trigger met/not met"), never per-class fired events; the M2 exit's single `events/<date>-kill-cap-1-fired.md` names the classes; test renamed `kill_cap_1_trigger_met`.
- BD-0202.2 (frr-rka.4.2): KILL-DEC-1's first strike feeds the M3 exit's CV-10 judgment.
- BD-0202.3 (frr-rka.4.3): KILL-ECON-1's `m2-inputs` feeds the M2 exit's CV-10 judgment.
- BD-0200 (frr-rka.2) and BD-0200.5 (frr-rka.2.5): summary `bead` field and receipt folder are BD-0200.5 (CV-11; was BD-0200).
- BD-0283.2 (frr-rka.5.2): summary `bead` field BD-0283.2 (CV-11; was BD-0283).
- BDX-0029: as in the table row.

**Reviewed with no change:** BDX-0008 (complete; its CV-6 codes 168 and 256 sit in comment CX-x3-82, see P-B3) and BDX-0009 (complete, CV-7 receipt, mutants named).

## 2. Changes — WP-40

| Key | Tracker ID | What changed | Why |
|---|---|---|---|
| WP-40 | frr-bf5 | Scope names the three e2e scripts (`e2e/m2_task_billing_audit.sh`, `e2e/m2_register_audit.sh`, `e2e/m2_public_products.sh`) and their owners; gate records under CV-1 with BD-0208's keys; CV-10 routing for KILL-ECON-3 and KILL-REG-1. | Pre-CV paths; two user-visible flows had no e2e. |
| BD-0203 | frr-bf5.1 | Named parent tests `it_rulecite_per_family`, `it_material_dependency_gating`, `it_scope_labels`; CV-7. | Parent integration was a one-liner. |
| BD-0203.1 | frr-bf5.1.1 | 9 named tests with failure meanings, incl. G-REG-1 at 90 and 91 days and G-REG-4. | Boundary of the 90-day rule was untested. |
| BD-0203.2 | frr-bf5.1.2 | 9 named tests; GATE-ECON-5 cited by its one key `engine-and-user-class` (owner row: two dispositions on one receipt; was two invented keys). | Key consistency with BD-0208.1. |
| BD-0203.3 | frr-bf5.1.3 | 9 named tests; CPKC fixture arithmetic re-verified (133,012.50; 2,793,262.50). | Test potency. |
| BD-0203.4 | frr-bf5.1.4 | 11 named tests incl. edge dates 2023-09-19/20 and 2025-03-19/21 (FACT: the Prairie interval expired from 2025-03-20). | Validity-interval edges were untested. |
| BD-0204 | frr-bf5.2 | Named parent tests `it_pack_admitted_only`, `it_lift_unqualified_fallback`, `it_exclusions`; CV-7. | Parent integration was a one-liner. |
| BD-0204.1 / .2 / .3 | frr-bf5.2.1–.3 | 6 / 9 / 8 named tests with failure meanings; GATE-ECON-10 owner row verbatim in .3; CV-7. | Self-containment and test potency. |
| BD-0205 | frr-bf5.3 | Named parent test `it_smoke_20_worlds`; the BD-0205.2 e2e listed; CV-7. | — |
| BD-0205.1 | frr-bf5.3.1 | 8 named tests with failure meanings; CV-7. | Test potency. |
| BD-0205.2 | frr-bf5.3.2 | 9 named tests and a new `e2e/m2_task_billing_audit.sh` (9 steps; scorecard predicate matched 1, missed 1, unmatched 2, recall 1/2, precision 1/3, re-verified) with negative run `E2E_PLANT=duplicate_counts`. | The billing audit is user-visible through `eval.scorecard` but had no e2e. |
| BD-0206 | frr-bf5.4 | Child test counts stated (6, 10, 12, 8); BD-0206.4 e2e listed; CV-7. | — |
| BD-0206.1 / .2 / .3 | frr-bf5.4.1–.3 | 6 / 10 / 12 named tests; tier fixture (C$50,000; C$150,000.15) and GB-REG-1 arithmetic re-verified in .2 (5,913,453 = 0.405%; 2,660,250 = 0.25%; 1% of the entitlement 10,642,784.37); key references aligned to BD-0208.2. | Test potency; key consistency. |
| BD-0206.4 | frr-bf5.4.4 | 8 named tests incl. KILL-REG-1's strict threshold; new `e2e/m2_register_audit.sh` (8 steps incl. `frr regime audit`, `frr regime show`, a refused `frr econ cost`) with negative run `ignore_stay`. | The register audit is user-visible but had no e2e. |
| BD-0207 | frr-bf5.5 | `e2e/m2_public_products.sh` grows from 10 to 18 steps: `registered_uses` (8 gates at `uses/BD-0207/`), `ns3_prospect_lift_withheld`, `ns10_reconcile`, `tariff_quarantined_public`, `ca_interswitching`, `ca_c39_branch` (`frr regime branch`), `ca_mre`, `answer_fields_check`; validator tests 1–4; three negative runs (midpoint_fill → 17, held_scope_leak → 15, urcs_added → 9); CV-4, CV-8, CV-7. | NS-3/NS-10 and the Canadian regime paths were in scope but not exercised end to end. |
| BD-0208 | frr-bf5.6 | CV-9 key list for every WP-40 gate and kill; `it_all_keys_filed`; CV-1 layout; CV-7. | P1 of the first pass. |
| BD-0208.1 | frr-bf5.6.1 | Keys for GATE-ECON-10, -6, -5, -9 and KILL-ECON-3 (`m2-inputs`; judged in the M2 exit's CV-10 record); `_repeats.log`; 10 named tests; HYPOTHESIS for reading GATE-ECON-6 "after GATE-ECON-10". | CV-1/CV-9/CV-10. |
| BD-0208.2 | frr-bf5.6.2 | Keys for GATE-REG-1, GATE-REG-2 and KILL-REG-1 (CV-10); 7 named tests. | CV-1/CV-9/CV-10. |

## 3. Changes — WP-41

| Key | Tracker ID | What changed | Why |
|---|---|---|---|
| BD-0211 | frr-vs2.3 | `e2e/m2_interchange_month_fa.sh` restructured to 12 steps, run for US and CA in both review variants (reversal, completion): Cab steps `frr run until`, `frr ledger project`, `frr ledger certify` (clean exit 0; faulted exit 3; after review); fault plan, reviewer-decision fixture and journal checks as artifact steps (CV-8); negative run `settle_on_one_receipt` → step 5; validator tests 1–3; CV-4, CV-7, CV-11. | CV-8 step typing, both jurisdictions and both review variants, and a planted negative run. |
| BD-0212 | frr-vs2.4 | CV-9 key list; `it_all_keys_filed`; the BD-0268 edge recorded as already present (slice-notes defect 1 closed). | CV-1/CV-9. |
| BD-0212.1 | frr-vs2.4.1 | Keys for GATE-FA-1/-2 (`m2-weekly-certified`, `m2-p99-per-post`, `m2-sampled-scope`) and KILL-FA-1 (`m2-inputs-us`, `m2-inputs-ca`, judged in the M2 exit's CV-10 record); 8 named tests; ISO weeks as HYPOTHESIS. | CV-1/CV-9/CV-10. |
| BD-0212.2 | frr-vs2.4.2 | Keys for GATE-FA-4, -5, -6; 9 named tests; corrected an unverified claim (BD-0255 does not reuse GATE-FA-5 dispositions; GATE-FA-3 blocks on BD-0212 and stays separate). | CV-9; accuracy. |

**Comments (10), no description change:** frr-vs2.1 (names `it_primary_fallback_equivalence`; CV-7), frr-vs2.1.1 (FA subprocess exits 3/6/7 are FA's contract, not CV-3; failure meanings; CV-7), frr-vs2.1.2 (failure meanings; CV-7), frr-vs2.1.3 (measurement run is a plain child under CV-8; `t_econ_9_us/ca.json`), frr-vs2.2, frr-vs2.2.1 (fuel arithmetic checked), frr-vs2.2.2, frr-vs2.2.3 (CV-7 receipts tied to BD-0212's keys), frr-vs2.5 (CV-7; the upstream registry sits outside `gates/`), frr-vs2 (epic summary; defect 1 closed). These beads had no CV-1 violations.

## 4. Changes — WP-57

| Key | Tracker ID | What changed | Why |
|---|---|---|---|
| WP-57 | frr-ww9 | `docs/delivery/M4/` replaced by CV-1; keys named per gate (`m4-labelled-` prefix keeps BD-0202.1's `m2-` records distinct in the same folders); GATE-PLAN-3 instances marked synthetic (defect 9); KILL-PLAN-COLGEN routed to the M4 exit's CV-10 record; e2e owner BD-0247.3 (CV-11). | Pre-CV paths. |
| BD-0247 | frr-ww9.1 | Named parent test `it_labelled_ns4_case` (with and without GATE-CAP-4 evidence); the three decomposition mutants attributed to BD-0247.2; dependency purposes tagged; CV-7 close evidence; CV-11. | The e2e summary was attributed to the parent. |
| BD-0247.3 | frr-ww9.1.3 | CV-8: step 5 (Class I decomposition) is an artifact step over BD-0247.2's report, not a Cab step; `card.build` rendered `frr card build`; GATE-CAP-4 refusal per CV-6; CV-4 exits; negative run `rank_without_cap4` → step 3; validator test 4 (forged summary); failure meanings; bead field BD-0247.3 (CV-11); CV-7. | Solver run was a Cab step; summary named the parent. |
| BD-0248 | frr-ww9.2 | CV-1 layout, CV-9 key list for GATE-CAP-1…4, GATE-PLAN-3 and KILL-PLAN-COLGEN; CV-10 judgment path; `it_all_keys_filed` (also checks the `m2-` records are untouched); M4 exit uses at `uses/M4-exit/`; CV-7. | Pre-CV paths. |
| BD-0248.1 | frr-ww9.2.1 | CV-1 records with `m4-labelled-` keys; GATE-CAP-4 owner row verbatim with one row per ranked corridor (HYPOTHESIS); 7 named tests; CV-7. | CV-1/CV-9. |
| BD-0248.2 | frr-ww9.2.2 | GATE-PLAN-3 keys `blocking-instances-gap`, `locomotive-instances-gap` (per-instance verdicts, HYPOTHESIS); KILL-PLAN-COLGEN `m4-inputs` with the M4 exit's CV-10 judgment; defect 9 reading (synthetic instances); 7 named tests. | CV-1/CV-9/CV-10. |

**Comments (2):** frr-ww9.1.1 (CV-7 receipt carrying the R006 registration digest and the GATE-CAP-4 parts BD-0248.1 cites; G-CAP-8 refusal per CV-6), frr-ww9.1.2 (CV-7 per-instance receipt that BD-0248.2 and BD-0247.3 step 5 read; solver run never a Cab step).

## 5. Changes — WP-61

| Key | Tracker ID | What changed | Why |
|---|---|---|---|
| WP-61 | frr-58b | Scope adds the e2e and CV-1 GATE-FA-3 records with keys; bead map adds BD-0313.3; plan references add the §23 Cab verbs row (line 13350, checked). | Pre-CV path; no e2e. |
| BD-0255 | frr-58b.1 | `docs/delivery/M5/GATE-FA-3.md` replaced by CV-1 records under five keys (`landed-mxn-pin`, `weekly-certified`, `p99-per-post`, `acc-17-candidate-arm`, `sampled-scope`); a not-landed case files keys 2–5 as a `NotRun` event with verdict Fail; KILL-FA-2 lift as a dated event citing BD-0275's retained record; consumer uses named; 8 named tests (was 3) incl. `landed_reads_latest_row`, `us_ca_unaffected`, `undeclared_key_rejected`; cites BD-0313.3's receipt; CV-7. | P1; the not-landed path and the lift had no record form. |
| BD-0313 | frr-58b.3 | Adds child BD-0313.3; named parent test `it_mx_episode_candidate_pin`; checklist item for the e2e; dependency purposes tagged; CV-7. | No end-to-end run of the Mexican certification path. |
| **BD-0313.3 (new)** | **frr-58b.3.3** | `e2e/m5_mxn_certification.sh`, 10 steps: `pin_check`, `frr world new`, `frr run until`, `frr ledger project`, `frr ledger certify` at the candidate pin, `FxReceipt` check, `MissingRate` refused (exit 3), legacy pin refused (exit 3), US on the prior pin (PO-FA-6), disposable-book replay; negative run `silent_convert` → step 6; validator tests 1–3; CV-4, CV-6, CV-8, CV-11, CV-7. Labels `kind:test,seed:polish,childof:BD-0313,wp:WP-61,ms:M5`. | The plan's FA-RAIL-ACC-17 arms and PO-FA-6 are user-visible through `ledger.certify` and had only unit tests. |

**Comments (5):** frr-58b.2 (`it_one_book_per_entity`; CV-7), frr-58b.2.1, frr-58b.2.2, frr-58b.3.1, frr-58b.3.2 (failure meanings for every listed test, the e2e steps that exercise them, CV-7 receipt paths).

## 6. Edges

| Dependent | Dependency | Purpose | Why |
|---|---|---|---|
| frr-58b.3.3 (BD-0313.3) | frr-58b.3.1 (BD-0313.1) | build | The e2e runs native MXN posting and the pin selector. |
| frr-58b.3.3 (BD-0313.3) | frr-58b.3.2 (BD-0313.2) | build | The e2e checks `FxReceipt`s and the `MissingRate` refusal. |

`br dep cycles`: none. `check_tracker.py`: 1053 issues, 0 errors, 0 warnings (includes the §44.4 rule 34 closure check). No BD-0048/BD-0049 edges (CV-5). BD-0255 reaches BD-0313.3 through its existing edge to BD-0313, which closes only after its children.

## 7. Proposals (not applied; outside the polish brief or needing a ruling)

- **P-B1 — Seed `acceptance_criteria` fields now lag their descriptions** (the brief forbids editing them): BD-0200.5 says 10 steps (now 13); BD-0202.1/.2/.3, BD-0208.1/.2, BD-0212.1/.2 and BD-0248.1/.2 name `docs/delivery/Mn/` paths (now CV-1); BDX-0029 names lower-case `kill-dec-1`. The operator should re-sync these fields.
- **P-B2 — Erratum for the §22.15 economics-fallback owner row:** reconcile it with §40.1 and slice-notes defect 4, under which the fallback is filed as a disposition, never `FallbackExercised`; BD-0202.3 follows §40.1.
- **P-B3 — BDX-0008's codes 168 and 256** exist only in comment CX-x3-82; move them into BDX-0010's list or the bead text.
- **P-B4 — No proposed codes** for the latent-arrival refusal (BD-0200.5), G-DEC-4, G-DEC-8, the GATE-CAP-4 external-ranking refusal (BD-0247.3), `MissingRate` and the ACC-17 legacy-pin refusal (BD-0313.3); all use CV-6 wording. BDX-0010 should list them.
- **P-B5 — BDX-0028 folder casing** (outside scope) still uses lower case against the CV-1 ruling.
- **P-B6 — KILL-REG-1 has no executor for its consequence:** BD-0208.2 files inputs and the M2 exit judges it, but no bead carries out the fallback if it fires.
- **P-B7 — HYPOTHESIS readings that need a ruling:** GATE-ECON-6 "after GATE-ECON-10"; GATE-PLAN-3 verdicts per instance; GATE-CAP-4 one row per ranked corridor; ISO weeks for the GATE-FA-1/-3 weekly count; `card.build`'s scope argument as the ranking request (BD-0247.3).
- **P-B8 — CV-5 operator batch:** add BD-0049 edges for the scripts added or reassigned this pass: BD-0283.2, BD-0205.2, BD-0206.4, BD-0313.3 (and confirm BD-0200.5, BD-0207, BD-0211, BD-0247.3).
- **P-B9 — Round 2:** fold the failure meanings now in comments (WP-41 build/test beads; BD-0312, BD-0312.1/.2, BD-0313.1/.2) into their descriptions.
- **P-B10 — Carried forward from the first pass (P3):** the T-ECON-9 M1 spike and FD-FA-RAIL-3…16 tracking, carried forward unchanged.

## 8. Totals

- Descriptions revised: 59 distinct issues (WP-39 24, WP-40 22, WP-41 4, WP-57 6, WP-61 3); seven of them were revised twice for CV-10/CV-11.
- Children created: 1 (BD-0313.3 = frr-58b.3.3).
- Edges added: 2 (both `build`).
- Comments added: 17 (WP-41 10, WP-57 2, WP-61 5).
- Reviewed with no change: BDX-0008, BDX-0009.
- Round size: 78 in-scope issues reviewed (79 with the new child); 77 touched. Remaining work is small: P-B1 field re-sync, P-B8 edge batch, P-B9 folding.
