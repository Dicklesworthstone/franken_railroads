# Polish round 2, scope M5-M6-MP-a (actor `polish-r2-M5-M6-MP-a`)

Scope: the 66 issues labelled `ms:M5`, `ms:M6` or `ms:MP` and `wp:WP-67` (the WP-67 deep-review expansions), none untouched by round 1. Work went into the hand-off audit (`_round2_focus.md` step 3) and into sense and optimality.

Every mutation carried `--lock-timeout 30000 --no-auto-flush --actor polish-r2-M5-M6-MP-a`. After every batch, `br dep cycles` reported none and `check_tracker.py --from-db` reported 0 errors and 0 warnings. The issue count rose from 1058 to 1062 during the session because other scopes created children.

Every WP-67 expansion keeps its gate and kill criteria in full. No gate, kill, trigger, consequence or plan-acceptance text was removed or weakened. All edits are substitutions or additions, and the patch helper refused any text that shrank below 90%. No plan-seed title or acceptance field was touched.

## Counts

| Item | Count |
|---|---|
| Descriptions revised | **41 issues** (45 description updates over 6 batches). The "before" sha of each equals the round-1 snapshot `snapshots/s3_polish_r1.jsonl`, so no other actor changed them first |
| Acceptance fields corrected | **1**, BD-0394.2 (a child field, under OR1-22) |
| Children created | **0** |
| Edges added | **4**: 3 `contract`, 1 `qualification` |
| Comments added | **1** (`[polish r2]` on BD-0394.2) |
| Labels, status, deletes, `dep remove`, sync | none |

## Round size

**Medium.**
- The 41 descriptions went from 342,723 to 363,933 characters (+21,210, ×1.06).
- The volume is small, but the fixes are substantive hand-off corrections:
  - consumer signatures named types that no producer declares (`PlanRevision`, `ScenarioIndex`, `QualificationRequest`);
  - a type declared twice (`RiskTreatment`);
  - a package edge that the plan forbids (`interchange` → `fa-bridge`);
  - a second emitter for a refusal (RC-852);
  - use files in the wrong consumer folder;
  - four missing edges.
- There were no structural changes and no new children.

## Changes

The shas are the first 12 hex digits of the sha256 of the description, before → after. Where an issue changed in more than one batch, the final sha is in the last row for that issue.

### Batch 1: reliability products and the capacity witness (L-expansions-b items; hand-off audit)

| Key | ID | sha | Change | Why |
|---|---|---|---|---|
| BD-0385.3 | frr-oma.4.3 | 596a4fe51220 → 816d06302c9a | **Step 3 rewritten** (L-expansions-b item): the overload case now expects exit 7. The emitter is BD-0404.2's `capacity_witness` on the belief view, with a 4xx refusal in CV-6 wording, distinct from 273. BD-0386 tests the refusal but does not emit it. Steps 2–7 renumbered: step 4 is `frr card build` (exit 3, 273), steps 5–6 are refused with 166, and step 7 with 273. New Cab-verbs bullet: `frr decide propose` (`decide.propose`) and `frr card build` (`card.build`); routing the offer through `card.build` is HYPOTHESIS. New unit test 8, `overload_refusal_is_plan_check_4xx_not_273`. Summary changed from `bead: BD-0385` to `bead: BD-0385.3` (CV-11). A BD-0404.2 dependency note was added. Acceptance checklist now reads 1–8, and the risks were extended | Step 3 had a 273/exit-3 expectation for a plan-check overload. §16.6 "Two views" puts belief-view plan-check refusals in RC-4xx, exit 7 (CV-3), and 273 is the offer-without-witness code that applies one step later |
| BD-0385 | frr-oma.4 | 18a26385e3d7 → ce011db4cf12 | Test map updated (BD-0385.1 has 9 tests, BD-0385.3 has 8). BD-0339 [contract] added as owner of `RiskTreatment`, `PortfolioRule`, `cvar` and `mean_excess_premium` in `frr-econ::risk`. BD-0140.2's C3 estimator noted. Ownership note after the type block | Hand-off audit: `RiskTreatment` and `PortfolioRule` were declared both here and in BD-0339 (M1) |
| BD-0385.1 | frr-oma.4.1 | b02b4cd544ee → 12df1160b70d | `RiskTreatment` and `PortfolioRule` marked as imported from BD-0339, not declared. New signature `acquire_witness(p, body: &OperatingPlanBody, plan: &PlanVersionRef, set: ScenarioSetDigest, scenarios: &[(ScenarioId, CheckInput)])`, with the parameter list marked HYPOTHESIS. Design bullet "One risk enum". Test 9 `risk_treatment_imported_not_redeclared`. Acceptance checklist and receipt now read 1–9 | The old `PlanRevision` and `ScenarioIndex` matched no producer. The producers are BD-0095.2 (`OperatingPlanBody`, `PlanVersionRef { plan, version, digest }`), BD-0096.1 (`CheckInput`, `View`) and `frr-core::key` (`ScenarioId`, `ScenarioSetDigest`) |
| BD-0385.2 | frr-oma.4.2 | 125a5de9ea3e → dbaa8b329351 | C3 comes from BD-0140.2 as `DecisionCost { level: C3NetworkMarginal, method: C3Method::… }`. The risk functions are BD-0339's `cvar(alpha, losses_on_scenarios, weighting) -> Result<Money, RiskRefusal>` and `mean_excess_premium`. Dependencies updated | Exact producer names |
| BD-0404 | frr-oma.23 | b622e22b616d → a0f4338b7c9c | Signatures `compile_reservation(product: ReliabilityProductRef, reservation: &CapacityReservationView, plan: &PlanVersionRef)` and `capacity_witness(body, plan: &PlanVersionRef, set: ScenarioSetDigest, scenarios: &[(ScenarioId, CheckInput)], view: View, reservations)`. The witness binds `PlanVersionRef.digest` and `ScenarioSetDigest` | Same mismatch: `PlanRevision` and `ScenarioIndex` |
| BD-0404.1 | frr-oma.23.1 | bd5217c32f78 → 0772d9ce5fdb | Uses `PlanVersionRef`. The mismatch check compares `reservation.plan` with `plan.digest` | Same |
| BD-0404.2 | frr-oma.23.2 | c84314131a54 → e6c5a9d219d7 | `capacity_witness` signature as in BD-0404. Named as the emitter of the 4xx overload refusal on the belief view | Same, plus one emitter for the overload refusal |

### Batch 2: CV-11, the six-move reading, missing producers and verb names

| Key | ID | sha | Change | Why |
|---|---|---|---|---|
| BD-0355.2 | frr-oma.2.2 | f014e5fdbc2d → ff6ca770f206 | Summary changed from `bead: BD-0355` to `bead: BD-0355.2` | CV-11 (L-expansions-b item) |
| BD-0403.1 | frr-oma.22.1 | 33b587ad9e97 → a6cb24dcd4c3 | Summary changed to `bead: BD-0403.1`, denominator 9. The rerun reading is marked HYPOTHESIS | CV-11; see proposal P-2 |
| BD-0403.2 | frr-oma.22.2 | 59f6d5365bc3 → 4389dcc06056 | Summary changed to `bead: BD-0403.2`, denominator 5 + 3F. The rerun reading is marked HYPOTHESIS | CV-11 |
| BD-0394.2 | frr-oma.13.2 | 5e554a844e14 → 23ce8b32ed06 | "Sixth move's form" changed to move 4, and verbs normalized to `frr card build` (`card.build`). **Acceptance field corrected** (361 → 613 chars): the old text added "(plus a reliability-product move)". The new text lists the six moves, with the delivery-window `ReliabilityProduct` as the form of move 4 (2⁶ = 64 subsets, no separate move). Comment added | L-expansions-b item: align with BD-0394's six-move reading. The old acceptance contradicted the description and the parent (OR1-22). BD-0394, BD-0394.1, BD-0394.3 and BD-0395 were re-checked and are consistent |
| BD-0393.1 | frr-oma.12.1 | ab5c86bf6c91 → 322d63c72fb3 | New dependency on BD-0375.1 [contract]: the KILL-DEC-2 panel protocol is reused unchanged | Missing edge (added) |
| BD-0393.2 | frr-oma.12.2 | e2b67986b9f7 → 188335eddd78 | `<date>` changed to `<YYYY-MM-DD>`. Atlas-half key `atlas-half`. New dependency on BD-0375.2 [qualification] | CV-1; missing edge (added) |
| BD-0402.1 | frr-oma.21.1 | f27423b5c03e → 8bee8c07c7e4 | New dependency on BD-0355.1 [contract]. New test 10 `interfaces_bind_admitted_adapters_only`; the unadmitted-adapter refusal uses CV-6 wording. Acceptance checklist and receipt now read 1–10 | Missing producer: the custody interfaces bind only admitted adapters |
| BD-0402 | frr-oma.21 | cc69810b666d → e21199a9a9ad | Test map updated to 10. Prerequisite note and BD-0355.1 producer line added | Parent follows the child |
| BD-0397.2 | frr-oma.16.2 | 0af09944028d → 612b55010152 | The study verb is stated to be registered by no bead (BD-0383's designer is an offline `frr-fatigue` module). Proposed to BD-0014's registry beside OR1-C04 | A verb with no registrant; P-3 |
| BD-0399.3 | frr-oma.18.3 | af8eaefc4e63 → 2867f62f2f94 | The TF-E proposal verb is likewise stated to be registered by no bead. Step 7 is now `frr world show`, exit 7, RC-840 | A step that named no registered verb |
| BD-0396.1 | frr-oma.15.1 | 0577ed88eef8 → 8c2b15495ac0 | Step 9 is now `frr world show`, RC-840, exit 7. Verb renderings normalized | A step that named no verb |
| BD-0391.1 | frr-oma.10.1 | 7039429d2557 → 429cfe70561c | Steps 4–8 gain explicit `--only model-class / optimization-budget / execution / other-actors / joint`. Verb renderings normalized | Steps that named no argument shape |
| BD-0388.1 | frr-oma.7.1 | af74c2b7c9de → 809b215145fa | 11 renderings changed from `frr x.y` to `frr x y`. Note added: "Registry names are `run.batch`, `run.until` and `decide.propose`…" | §31.3: the registry name is `cluster.verb`, and the CLI renders it as `frr cluster verb` |
| BD-0390.2 | frr-oma.9.2 | d71b7fd412fa → 32ec53749afd | 7 renderings normalized | §31.3 |
| BD-0392 | frr-oma.11 | 9249376f891b → 9ce27c2afd64 | 1 rendering normalized | §31.3 |
| BD-0392.1 | frr-oma.11.1 | 3b72884a7aa9 → 9cdc9301e419 | 1 rendering normalized | §31.3 |
| BD-0392.2 | frr-oma.11.2 | 2d5cd6b89955 → b13a0aee3ce2 | 8 renderings normalized | §31.3 |
| BD-0400.2 | frr-oma.19.2 | 97f94136d3a9 → 5403753a0044 | 8 renderings normalized | §31.3 |
| BD-0401.1 | frr-oma.20.1 | cb88832cb599 → 4c10bd6b9be4 | 4 renderings normalized | §31.3 |
| BD-0402.2 | frr-oma.21.2 | 1dadc30ce362 → 7d1cb30e98c8 | 5 renderings normalized | §31.3 |

After this batch no `frr x.y` rendering is left in scope. Every CV-11 `bead:` field in scope (15) names its own key.

### Batch 3: the industrial books adapter and the FA bridge (hand-off audit)

| Key | ID | sha | Change | Why |
|---|---|---|---|---|
| BD-0354.3 | frr-oma.1.3 | 0d820225a8be → f93dfbce8e84 | The "pending intents" are BD-0147.1's `TruthEconomicEvent`s. Design-detail mapping (HYPOTHESIS): per firm, `CashMoved { transfer, signed_amount, counterparty, settlement }` and `CashApplied { allocation: SettlementAllocation { …, fx } }`; `Recognized` comes only from the term's priced fact; no 14th `TypedEvent` variant (PO-FA-10). FA routing moved to the trusted composition, which uses BD-0147.3's `summarize`/`PostingManifest` and BD-0209.1's signed intent outbox; the adapter only tags each batch with `FirmScope.book`. Test 4 concretized (mine −50,000, railroad +50,000, no `Recognized`). Test 7 renamed `fa_book_routing_is_a_tag_not_an_edge`: the events are byte-equal and `check-deps` shows no `interchange` → `fa-bridge` edge. Dependencies and risks extended | "Routes through `frr-fa-bridge`" contradicted "no new package edge" (§34.5) and §35.2's grant of `interchange` → `ledger` only. "Pending intent" is not a ledger type |
| BD-0354.4 | frr-oma.1.4 | 997309bcadbe → 4d4bed5b20a6 | New `check-deps` rule: no `frr-interchange` → `frr-fa-bridge` edge. New test 10 `check_deps_planted_fa_bridge_edge_fails`. Acceptance checklist now reads "all three planted edges" and 1–10 | Enforces the batch-3 placement |
| BD-0354 | frr-oma.1 | 9c263ab45531 → 8fc938864dac | Two sub-bullets under the plan's books-side sentence, which is kept verbatim: the composition routes, and the intents are `CashMoved`/`CashApplied` (HYPOTHESIS). Test total 35 → 36. Tariff review path aligned with BD-0354.4 (the `.md` path is the earlier HYPOTHESIS). BD-0147 dependency line names the exact producers | Parent follows the children; the receipt path disagreed with BD-0354.4 |

### Batch 4: RC-852 ownership, leftover slice-note pointers, epic summary

| Key | ID | sha | Change | Why |
|---|---|---|---|---|
| BD-0400.1 | frr-oma.19.1 | 7103ad3fc7cf → c635c77cdec6 | "Who owns what" paragraph: BD-0225.4 (M3) owns the RC-852 check site and runs it on an empty pool from M3. This child builds the M5 inputs (the exposure set, lineage closure, the `held_out` match, the draw-guard binding and retirement) and plugs them into that site. There is one emitter. `check_roster` now takes BD-0135.3's `CampaignRequest` and `RequestCommitRef`. `MechanismRoster` is marked HYPOTHESIS. RC-841's source is cited (BD-0225's 8xx table). Dependencies through BD-0226 listed | The old text said "no plan task bead builds it", but BD-0225.4 already refuses RC-852. `QualificationRequest` matched no producer |
| BD-0400 | frr-oma.19 | 09d79fba9b21 → 29be39ad26cb | Child list and "Producer gap (partial)" rewritten to match; the `_slice_notes.md` pointer removed | Same; focus step 1 bans slice-note pointers |
| WP-67 | frr-oma | 00030c291909 → ce038998c951 | RC-852 lines reworded (BD-0225.4 owns the site). New "Hand-offs fixed in polish round 2" list | Epic summary follows the children |
| BD-0390.1 | frr-oma.9.1 | 3117abc75d02 → b96d9cc227ba | "Recorded in the slice notes" replaced by a self-contained statement | No slice-note pointers |
| BD-0401 | frr-oma.20 | 123b8f99edff → 7db4529c4dd9 | `_slice_notes.md` pointer replaced: the gate owner confirms the reading at campaign registration. HYPOTHESIS kept | Same |
| BD-0403 | frr-oma.22 | e36a3fa9b0af → 88b85cb28d52 | `_slice_notes.md` pointer replaced: the kill owner confirms the reading at the M6 review. HYPOTHESIS kept | Same |
| BD-0403.2 | frr-oma.22.2 | 4389dcc06056 → de1edd1b4999 | Same replacement | Same |

### Batch 5: use files (CV-1, CV-10)

| Key | ID | sha | Change | Why |
|---|---|---|---|---|
| BD-0356 | frr-oma.3 | 155bbeeb0fcf → 9eeb18e3ca76 | `uses/BD-0256/GATE-SUITE-10.md` changed to `uses/M5-exit/GATE-SUITE-10.md` (plus `KILL-SUITE-3.md`) | BD-0256 writes `uses/M5-exit/…` (CV-10) and names these two producer lines as needing correction |
| BD-0387 | frr-oma.6 | 795490cded3d → baeb3da8a670 | `uses/BD-0256/GATE-ECON-11.md` changed to `uses/M5-exit/GATE-ECON-11.md` (plus `KILL-ECON-4.md`) | Same |
| BD-0393.2 | frr-oma.12.2 | 188335eddd78 → e99d7edd7a4b | Close evidence gains `uses/BD-0393/GATE-KERN-10.md` with its `GateUseDecision`; an absent record is registered with its cause | BD-0389 says BD-0393 writes it, but no BD-0393 bead did |
| BD-0393 | frr-oma.12 | 42e1992000e3 → 77b0ab7802d2 | Close evidence lists BD-0393.2's use | Parent follows the child |
| BD-0403.3 | frr-oma.22.3 | 8f169faaf7b9 → bd24bc17ccd4 | Close evidence gains `uses/BD-0403/GATE-PLAN-6.md` and `uses/BD-0403/GATE-MAT-5.md` | BD-0398 says BD-0403 writes the GATE-MAT-5 use; the kill judgment reads both records |
| BD-0403 | frr-oma.22 | 88b85cb28d52 → 74a1ac35f94a | Close evidence lists BD-0403.3's uses | Parent follows the child |
| BD-0396 | frr-oma.15 | bbd460069efc → 0bf790b2c115 | Close evidence names its two consumer uses (BD-0403.3, BD-0256) | Producer side of the same registration |

All other gate record keys in scope were checked against their filers and readers: the ten M5 gates and the seven M5 kills in BD-0256's list, and KILL-PLAN-SUIT and KILL-MAT-6 in BD-0263. All agree.

### Batch 6: names with no producer

| Key | ID | sha | Change | Why |
|---|---|---|---|---|
| BD-0390.1 | frr-oma.9.1 | b96d9cc227ba → 69f3d3214184 | `InterventionRegistry` (its digest must equal `basis.intervention_graph`) and `DeliveredFactSet` are defined and marked HYPOTHESIS, and added to the risk list | No other bead declares or uses either name |

## Edges added

All four were checked before adding: acyclic under br semantics, in milestone order, and rule-34-clean (`check_tracker.py --from-db` stayed clean).

| From → to | IDs | Purpose | Milestones | Why (metadata) |
|---|---|---|---|---|
| BD-0385.1 → BD-0339 | frr-oma.4.1 → frr-om2.12 | contract | M5 → M1 | BD-0385.1 imports `RiskTreatment` and `PortfolioRule`, which BD-0339 declares once at M1 in `frr-econ::risk`; BD-0385.2 calls its `cvar` and `mean_excess_premium`. The only earlier path ran through the M3 exit review |
| BD-0393.1 → BD-0375.1 | frr-oma.12.1 → frr-idd.6.1 | contract | M5 → M4 | BD-0393.1 reuses BD-0375.1's KILL-DEC-2 panel protocol unchanged (scoring rule, pre-registration fields, placebo rule, `NotRun` for an unavailable panel); no path tied the two halves |
| BD-0393.2 → BD-0375.2 | frr-oma.12.2 → frr-idd.6.2 | qualification | M5 → M4 | BD-0393.2 cites the filed KILL-DEC-2 atlas-half record beside the explanation-half record and refuses a supersedes link to it, so that record must exist first |
| BD-0402.1 → BD-0355.1 | frr-oma.21.1 → frr-oma.2.1 | contract | M6 → M5 | `gen:mine-rail/v1` custody interfaces bind only adapters admitted by BD-0354.4 on BD-0355.1's PO-SUITE-2 receipts; BD-0402.2's mass-identity mutant leans on BD-0355.1's mass law |

No BD-0048 or BD-0049 edge was added (CV-5). No BD-0049 edge is missing in scope.

## Children created

None. The WP-67 granularity is sound. Each child has one deliverable and its own receipts, and the gate filers (BD-0356, BD-0387, BD-0388.3, BD-0391.2, BD-0393.2, BD-0395, BD-0396.2, BD-0401.3, BD-0403.3) are separate from the evidence builders.

## Checked and found sound (no change)

- **CV-9 check keys and CV-1 gate paths**: every in-scope record key is declared and agrees with its readers. Receipt-path cross-references: 0 mismatches.
- **Comment rulings already folded into descriptions**: CX-x3-60…63, CX-x3-74…77 and CX-x2-27. No round-1 operator ruling names an in-scope key.
- **Names that match their producers**:
  - BD-0388's names against BD-0378 and BD-0379;
  - BD-0390.1 against BDX-0012 (`AttributionBasis`, `AttributionConvention`, `InteractionTreatment`);
  - BD-0392.1 against BD-0382 (`InterventionBody::Mechanism { wait: WaitRef, patch: MechanismPatch }`);
  - BD-0399.2's `ExecutionManifest.held_out` (BD-0135.3);
  - BD-0397.2's `StudySelection.selected_at` (BD-0383).
- **BD-0388.2**: its robust-preview cost model (K = 32, K runs per law, one run per support point) matches BD-0378.
- **BD-0394 family**: consistent with the six-move reading after batch 2.

## Proposals (outside scope, or needing the operator)

- **P-1 CV-11 in WP-66 children (cross-scope; the WP-66 round-2 scopes).** L-expansions-b listed 12 children, and only BD-0355.2 and BD-0385.3 are in this scope.
  - BD-0378.2, BD-0379.3, BD-0381.3, BD-0382.3, BD-0383.3 and BD-0384.2 still give the parent in their summary `bead:` field.
  - BD-0370.3, BD-0372.3, BD-0374.3 and BD-0376.2 have no `bead:` field at all.

  Each should name itself.
- **P-2 CV-11 rerun ruling.** BD-0403.1 and BD-0403.2 rerun scripts whose original owner is another bead. I applied the reading "the summary names the child that runs the script in this campaign" and labelled it HYPOTHESIS. The operator should confirm it or rule otherwise in CONVENTIONS.md.
- **P-3 BD-0014 verb registry (beside OR1-C04 and OR1-21; HYPOTHESIS names).** Four verbs need registering:
  - the study-selection verb (BD-0383, BD-0397.2);
  - the TF-E proposal verb (BD-0384, BD-0399.3);
  - routing the ContractOffer card through `card.build` (BD-0385.3);
  - the campaign-close verb that BD-0401.1's two campaigns need (OR1-C04).
- **P-4 Refusal codes to register (BDX-0010 and BD-0014; CV-6).**
  - The 4xx reservation-overload refusal (emitter BD-0404.2, tested by BD-0386, user path BD-0385.3 step 3).
  - BD-0404's compile refusals.
  - BD-0400.1's `held_out` mismatch.
  - BD-0402.1's unadmitted-adapter refusal.
  - BD-0390.1's prefix and registry mismatch.
- **P-5 BD-0402 → BD-0356 [qualification].** KILL-SUITE-3's consequence ("no joint-decision product") conflicts with BD-0402's joint-investment demonstration if the kill fires. An edge would make BD-0402 wait for the disposition. It is acyclic and in milestone order (M6 → M5), but whether to gate on it is an operator call, so I did not add it.
- **P-6 Producer-side follow-ups.**
  - BD-0147.1's owner should confirm the `Settled` → `CashMoved`/`CashApplied` mapping (BD-0354.3, HYPOTHESIS).
  - BD-0225.4's RC-852 site could name BD-0400.1's `check_roster` as its M5 filler.
  - BD-0256 line 75 ("the two producer lines are a correction for the WP-67 beads") can be dropped now that BD-0356 and BD-0387 are fixed.
- **P-7 Plan erratum, §34.5.** "Pending intents to `frr-ledger` … through `frr-fa-bridge`" conflicts with the same section's "no new package edge" and with §35.2. Proposed wording: "the trusted composition routes a firm's ledger postings to `frr-fa-bridge` when `FirmScope.book` is `Some`".
- **P-8 Remaining `frr x.y` renderings outside scope.** BD-0165 has 4 and BD-0200.5 has 1. They should be rendered `frr cluster verb` (§31.3).
- **P-9 OR1-C07.** Whatever argument shapes OR1-C07 pins for `frr run batch` and `frr decide propose` should be carried into BD-0388.1's steps.
- **P-10 Incidental hand-off paths.** Some producers are reached only through BD-0242's subtree:
  - BD-0355.2 → BD-0341;
  - BD-0385.2 → BD-0140;
  - BD-0354.3 → BD-0147.3 and BD-0209.1.

  Feasibility holds, but a direct `contract` edge would survive a re-scope of BD-0242. Operator's choice.

## Disclosures

- **Scratch** (small, session scratchpad only, written only with Write and Edit) is in `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-railroads/111f2fd7-1af3-4a38-8bbd-563bd176667e/scratchpad/r2a/`:
  - `q.py`, a read-only query helper;
  - `patch.py`, which pipes descriptions to `br update --description-file -`;
  - `spec1.json` to `spec6.json`.

  `patch.py` was edited twice:
  - a negative lookbehind, so that "No edge to BD-0048 is needed" no longer tripped its BD-0048 guard;
  - the 13-heading check now applies only to `BD-*` keys, because the WP-67 epic uses the epic template.
- **One Bash call piped an empty heredoc to `python3 -I -`.** It wrote no file and changed nothing.
- **The first attempt to add the three batch-2 edges failed.** zsh passed the flags variable as one argument, br refused, and nothing changed. The edges were then added with the flags written out.
- **No helper agents, no web access, no deletes, no status changes, no sync.**
