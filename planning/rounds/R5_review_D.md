# Review round 5, slice D: §21 Yard Check, §22 Tariff, §23 Paymaster, §24 Train Order, §25 AFE, §26 Rule Book

| # | Title | Kind | Impact | Plan lines affected |
|---:|---|---|---|---|
| 1 | Freeze the card and AFE before constructing effect drafts | architecture | high | 10931–10934, 10981–10985, 11184, 11248, 11253, 11414, 11423–11427 |
| 2 | Test capital liquidity at each executable cash checkpoint | correctness | high | 11383–11384, 11496–11502 |
| 3 | Bind identification proofs to the full model and a checked likelihood threshold | correctness | high | 8846–8854, 8935–8940, 8950–8957 |
| 4 | Give two-book settlement a recovery path when both sides partially post | architecture | high | 10616, 10650, 10660–10661 |
| 5 | Give the M1 cash statement two independent accounting checks | test | high | 10900 |
| 6 | Verify and orient the capital solver bound before reporting a gap | correctness | high | 11400–11401, 11504 |
| 7 | Require a movement-specific basis for regulated U.S. fuel surcharges | domain | high | 9708–9709, 10086, 11991 |
| 8 | Model Mexico’s concession duty on its own revenue and payment clocks | domain | high | 10235, 10695, 12056, 12269 |
| 9 | Make Canada’s branch grain-rate comparison executable | domain | medium | 12003, 12007 |
| 10 | File FA transport capability by path and binary | test | high | 10554, 10608, 10615, 10898 |
| 11 | Give tariff arithmetic and observed user benefit separate dispositions | consistency | medium | 9987, 9991, 10117 |
| 12 | Use Gauge’s single fixed or sequential prospective decision | consistency | medium | 9168–9175 |

I read the full assigned range, checked the relevant producers and consumers, and compared the proposals with the binding rulings, round-four dispositions, and carryover. The revisions require no reversal of a binding ruling. The table uses assembled-plan line numbers. The hunks quote the round-four text and use offsets in the owning drafts. They are independent proposals against the original baseline. The workspace was read-only, so the patches and proposed fixtures remain unexecuted.

## 1. Freeze the card and AFE before constructing effect drafts

The draft and the card currently require each other at construction. §24 puts `EffectDraftRef`s inside the card whose digest forms `DecisionCardRef`. §29 requires that card reference inside the digest-addressed `EffectDraft`. The AFE has the same problem if the effect binds the AFE revision and the AFE revision includes the effect handle. Building a placeholder and filling it later would either change the object the human reviewed or leave the digest’s coverage implicit. There is also a crate boundary to respect. §35.2 allows `frr-authz` to read `frr-core` and `frr-claim`, while §24 currently defines its input reference on the study side. [Effect draft](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round4.md:13869) · [Dependency DAG](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round4.md:15800)

Freeze decision and AFE content first. Have Interlocking publish a checked association after it constructs the draft. Cab still displays the linked drafts, and §29 still binds approvals to its exact draft bytes. The association must resolve the precise revision and alternative. A lookup by logical card or AFE ID alone would reintroduce substitution after a revision. BD-0200 and BD-0283 can exercise creation order and reject a draft attached to a different revision of the same card.

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -1549,1 +1549,1 @@
-   - Its effects are `EffectDraftRef`s to objects that only `frr-authz` can construct (PO-DEC-7).
+   - After the card is frozen, Interlocking constructs any `EffectDraftRef`s. Cab resolves them through Interlocking's checked association with the frozen card and alternative (PO-DEC-7).
@@ -1597,2 +1597,2 @@
-    pub effect_drafts: Vec<EffectDraftRef>,              // opaque handles; constructible only by frr-authz (§29)
-    // there is deliberately no authorization, approval or "execute" field (PO-DEC-7)
+    // The card digest covers the decision body, including alternatives, evidence, terms and sign-off requirements.
+    // Draft handles, approval and execution dispositions are carried by §29 and projected alongside the body (ID-20).
@@ -1600,2 +1600,2 @@
-// r4 (CO3-12 (7), type lint): both were named but undefined. DecisionCardRef is what §29 and D8 cite.
-pub struct DecisionCardRef { pub id: DecisionId, pub digest: Blake3 /* the PO-DEC-2 card digest */ }
+// `DecisionCardRef` and its `DecisionId` key live in frr-core::key. Train Order owns the body, codec and minting rule.
+pub struct DecisionCardRef { pub id: DecisionId, pub digest: Blake3 /* PO-DEC-2 digest of the frozen body */ }
@@ -1800,1 +1800,1 @@
-| Out | §29 Interlocking | Effect-draft requests; §29 constructs `EffectDraftRef`s and owns clearance. Review bundles cite the card by `DecisionCardRef` (D8 §29.7) |
+| Out | §29 Interlocking | A frozen `DecisionCardRef`, selected alternative and effect-draft request, with the frozen `CapitalProjectRef` when applicable. §29 constructs the draft, binds those references and the canonical payload, and supplies the checked association for Cab to render. Clearance and the authoritative draft digest remain §29's (ID-20) |
@@ -1864,1 +1864,1 @@
-| PO-DEC-2 (was mining PO-HELM-2) | The card digest is a pure function of (anchor, inputs, seeds, code) | Replay test |
+| PO-DEC-2 (was mining PO-HELM-2) | The frozen card digest is a pure function of (anchor, inputs, seeds, code), available before effect preparation | Replay before and after constructing a draft. Preparing or retrying a draft must leave the card digest unchanged. Substitute another card revision, alternative or AFE revision in the returned association and require refusal |
@@ -2030,1 +2030,1 @@
-    pub card: DecisionCardRef, pub effect: EffectDraftRef /* §29 constructs it */,
+    // The linked card, alternative and effect draft are available through §29's association with this frozen AFE revision.
@@ -2040,1 +2040,2 @@
-- **Selected program.** `SelectedProgram` is the only input to authorization. Each AFE is minted from it, one per (candidate, stage), with `AfeId` = H(program digest, candidate, stage), so a replay mints the same IDs. A forced bundle is authorized together (`AfeRecord.bundle`), and every record cites the program's `StageGateRecourse`.
+- **Selected program.** `SelectedProgram` supplies the AFE candidates for authorization. Each AFE is minted from it, one per (candidate, stage), with `AfeId` = H(program digest, candidate, stage), so a replay mints the same IDs. A forced bundle is authorized together (`AfeRecord.bundle`), and every record cites the program's `StageGateRecourse`.
+- **Binding order.** Freeze the selected program and AFE content, then build the card against those frozen inputs. Interlocking binds the card, alternative and exact AFE revision in its draft. Prepare retries recover the same checked association. A change to a covered revision, alternative or payload requires a new draft and §29 disposition.
```

## 2. Test capital liquidity at each executable cash checkpoint

Round four correctly makes the joint portfolio correction carry cash as well as value. The remaining coefficient, `(ScenarioId, CivilDate, Money)`, lets an implementation net all cash on a date before checking the floor. An illustrative railroad with 100 opening cash and a floor of 20 could pay 90 before receiving 40 that afternoon. It closes at 50 but falls to 10 when the contractor must be paid. The same loss of ordering can make a draw available before its conditions have been met.

Use one ordered cash path for both the MIP and independent replay, with netting only inside an evidenced atomic settlement. This remains a prefix-sum constraint over the registered event boundaries. It adds no time-step simulation and avoids a second, incompatible liquidity model. BD-0201 can extend its existing late-grant case by putting both movements on the same civil date and varying only the execution order.

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -1999,2 +1999,3 @@
-pub struct ColumnCoefficients { pub value: Vec<(ScenarioId, Money)>, pub cash: Vec<(ScenarioId, CivilDate, Money)>,
+pub struct ColumnCoefficients { pub value: Vec<(ScenarioId, Money)>, pub cash: Vec<(ScenarioId, CashCheckpoint, Money)>,
                                 pub resources: Vec<(ScenarioId, ResourceRef, Qty)>, pub requirements: Vec<(ScenarioId, PremiseRef)> }
+pub struct CashCheckpoint { pub at: Tick, pub sequence: u32, pub basis: Blake3 } // order by (at, sequence); basis pins the event or atomic batch
@@ -2112,7 +2113,9 @@
 - **DESIGN · Affordability receipt.** A scalar scenario NPV and an annual budget cannot show liquidity. A late grant can make year-end cash positive while the first contractor payment breaks the floor. The receipt therefore carries:
   - firm and currency, opening cash and committed but unpaid uses;
-  - dated inflows and outflows at contractual and binding event dates, using §23.4.1 `PaymentTerms` (milestone schedules, grant receipt dates);
-  - financing draws;
-  - the minimum cash and its date for each applicable scenario.
+  - dated inflows and outflows with their ordered `CashCheckpoint`s, pinned to the §32.4 calendar and §23.4.1 `PaymentTerms`; a grant becomes available when the scenario credits the receipt, subject to its conditions;
+  - financing draws when available under the facility terms, with their own checkpoints;
+  - the minimum available cash and its checkpoint for each applicable scenario.
 
-  The whole-program replay checks `liquidity_floor` at each due date, and the annual budget on its declared commitment or spend basis. Grants enter cash on their eligible receipt dates. The receipt preserves the first violating leaf and due date and the next feasible stage choice. A re-solve that exhausts its budget keeps a validated feasible incumbent.
+  The MIP and the independent whole-program replay enforce `liquidity_floor` on the same ordered prefixes of the complete cash path, with the common baseline added once. Net only within an evidenced atomic batch. Where only a date is known and the ordering could change feasibility, require the floor to hold under all admissible orderings or record unresolved affordability. The annual budget still uses its declared commitment or spend basis.
+  The receipt preserves the first violating leaf and checkpoint and the next feasible stage choice. A re-solve that exhausts its budget keeps a validated feasible incumbent.
+  **PO-CAP-3 control (BD-0201).** Opening cash 100, floor 20, a debit of 90 before a credit of 40 on the same civil date. The first checkpoint fails at 10 even though the day closes at 50. Evidencing the reverse order passes. Removing evidence of the order cannot qualify the original path.
```

## 3. Bind identification proofs to the full model and a checked likelihood threshold

A `RecordCellRef` identifies evidence. It cannot distinguish the normalized upper and lower sides of a rounding interval, a physical bound, an equality direction, or a constraint introduced by a branch. Checking Farkas arithmetic against the wrong row set proves the wrong proposition. Likewise, verifying every leaf’s certificate proves little if a branch of the root domain is missing from the tree. These are new potency cases beyond round four’s forged multiplier and missing certificate.

The profile threshold has a related directionality problem. If a solver returns a feasible incumbent with log likelihood −1, the true maximum is 0, and the allowed drop is 0.5 nat, taking the incumbent as the maximum incorrectly admits that incumbent as a compatibility witness. Checked lower and upper bounds on the maximum provide different evidence. The lower bound gives a safe outer set to search for extrema. The upper bound lets a checked state establish membership. The exact linear and finite fixtures already assigned to BD-0153 and BD-0157 can prove the contract without expanding M1’s solver scope. Across forms, retain per-form ranges and take the worst cross-form separation for the resolution test. Two narrow, separated ranges do not support one narrow answer.

```diff
--- a/planning/drafts/D4_testtrack_yardcheck.md
+++ b/planning/drafts/D4_testtrack_yardcheck.md
@@ -1115,9 +1115,9 @@
-**DESIGN** · Certificates (r4; R3 fresh-eyes §1.1 #6). The solver that finds a bound or an infeasibility is not trusted. A
-`ProvenEmpty` receipt and a `BoundBasis::Certified` enclosure each have one validated constructor, which runs the
-`frr-recon::ident` checker on the certificate before the receipt exists, and the receipt records the checker version. The
-checker is a separate code path from the producing solver. It verifies Farkas multipliers in exact rational arithmetic
-against the slice's rows widened by their rounding intervals and tolerance, replays a finite enumeration against its digest,
-or checks every branch-and-bound leaf's witness. Replay re-runs the checker. A certificate that fails or cannot be checked
-leaves the form `Unresolved`, never empty. The solver stack that `ident` calls (profile likelihood, constrained
-optimization) needs D9 §35.2's admission of `fsci-opt` to `frr-recon` behind its offline solver boundary, which I6 adds
-(BD-0153); because every empty form and certified bound is re-checked, no result rests on solver trust.
+**DESIGN** · Certificates (BD-0153). The validated constructors for `ProvenEmpty` and `BoundBasis::Certified` bind the checker
+version and digest of the canonical problem: model and domain, fit cut, rounding and tolerance, normalized hard rows,
+discrete alternatives and any profile-threshold enclosure. An exact Farkas multiplier indexes a canonical inequality,
+including its side and any branch constraint, rather than a bare `RecordCellRef`. Check the sign, cancellation and contradiction
+against those rational rows. For enumeration check that the enumerated domain is complete. For branch and bound verify that
+the children cover each parent and that every terminal branch has the required checked bound or exclusion. Replay re-runs the
+checker independently of the solver, which remains behind §35.2's offline solver boundary. An uncheckable proof leaves
+the form `Unresolved` with any separately checked bounds. BD-0157 also substitutes a valid proof for a different domain
+and omits a feasible branch from a tree with individually valid leaves. Both certificates must be refused.
@@ -1204,6 +1204,9 @@
 **TARGET** · Default tolerances (drafter-chosen; OPEN-YC-8 freezes the registered values before preregistration).
 Compatibility keeps hard rows within their rounding intervals and log-likelihood within ε_L = 0.5 nat of the profile
 maximum, the value Fieldbook uses (D3 §13.7). A functional's resolution is its registered decision-threshold gap when it
 feeds a decision. Otherwise it is the reporting resolution of the requested product: one printed unit for a parity cell,
 one class for a density class, and 10% of the value for a continuous extensive quantity on positive support. A whitened
 singular value below 10⁻⁸ of the largest nominates a near-null direction for step 2's verification.
+**DESIGN** · If the checked profile maximum is in [L, U], use ℓ ≥ L − ε_L as an outer compatibility constraint and
+require a hard-feasible witness with checked ℓ ≥ U − ε_L for membership. Exact enumeration may make L = U.
+BD-0157 plants a profile incumbent at −1 against a true maximum of 0, with ε_L = 0.5. The incumbent cannot certify membership.
@@ -1219,8 +1222,8 @@
 3. **DESIGN** · Check a feasible state against all admitted observation operators before certifying identification or a
    decision (`CompatibilityReceipt::Feasible`). Carry a proof for each excluded empty form (`ProvenEmpty`). An unresolved
    form (a timeout with no feasible incumbent) remains in the certification scope, with any checked outer bound. If every
    form is incompatible, return `Unresolved` with a scoped conflict InvestigationCase. Preserve per-form ranges and compute
-   paired decision differences and requirement checks on the same states. Label any enclosing display interval (its
-   interior can hold values no admissible form attains). Return a reversal witness and a supported aggregate or range when
-   the ranking varies, and refuse a point recommendation at that resolution. (Was: "Union the feasible ranges over
-   admissible forms…"; an empty compatible set made "every feasible state agrees" vacuously true; r2.)
+   paired decision differences and requirement checks on the same states. Test resolution across all forms still in scope:
+   use the largest checked upper endpoint minus the smallest checked lower endpoint, or the registered categorical equivalent.
+   An open side can prevent certification. An enclosing display interval may include unattainable values. If ordering varies,
+   return the reversal witness and supported aggregate or range. Two exact point forms separated by more than tolerance
+   must refuse a point answer even though each form has zero internal width.
```

The certificate sketch needs a matching field change so the algorithm is representable.

```diff
--- a/planning/drafts/D4_testtrack_yardcheck.md
+++ b/planning/drafts/D4_testtrack_yardcheck.md
@@ -978,1 +978,1 @@
-    pub slices: Vec<ContentHash>,          // the ObservationSlices and tolerances it refutes, by hash
+    pub problem: ContentHash,             // the complete canonical problem, as defined by the Certificates rule
@@ -983,1 +983,1 @@
-    Farkas { multipliers: Vec<(RecordCellRef, i128, core::num::NonZeroU128)> }, // exact rational per row; linear or enclosed rows
+    Farkas { multipliers: Vec<(u32, i128, core::num::NonZeroU128)> }, // exact rational per indexed canonical inequality at this proof node
```

## 4. Give two-book settlement a recovery path when both sides partially post

The plan specifies multipart manifests and allows one-at-a-time publication, but `CompensationRequired { committed: u8, ... }` and step 4 describe a whole committed side and a failed opposite side. A valid trace is A1 committed, A2 refused, B1 committed, B2 ambiguous. Neither side is complete. Reversing one book leaves an unmatched posting in the other. Starting either manifest over can post an original twice.

Keep the existing saga and make its partial state actionable at the same granularity as its receipts. Review waits for definitive dispositions of all potentially published parts. Completion or void then checks every part in both books. This is the case that the existing single-side interruption does not cover. It belongs in FA-RAIL-ACC-18, with BD-0210 running the fault and BD-0211 carrying one end-to-end lineage through it.

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -1232,1 +1232,1 @@
-| FA-RAIL-ACC-18 (new) | Multipart and ambiguous outcomes: kill after FA commit before the receipt is read; retry through the fallback transport; interrupt a multipart side; race a retry against compensation; deliver a delayed receipt after the deadline | No duplicate or lost part; the slot stays `Indeterminate` until verified; recovery preserves every published part (PO-FA-2, -3, -5; GATE-FA-6) |
+| FA-RAIL-ACC-18 (new) | Multipart and ambiguous outcomes: kill after FA commit before receipt; retry through fallback; interrupt a multipart side; race retry against compensation; deliver a delayed receipt. Also publish A1 and B1, refuse A2 and leave B2 in flight at the deadline | Preserve every published part and issue no certificate while any outcome is indeterminate. Exercise reviewed completion without republishing A1 or B1, and reviewed void with neutralization of every published part, including B2 if its receipt arrives late (PO-FA-2, -3, -5; GATE-FA-6) |
@@ -1266,1 +1266,1 @@
-    CompensationRequired { committed: u8, failure: SideFailure /* Refused{refusal} | Unavailable | Indeterminate */ },
+    CompensationRequired { failed: Vec<PreparedPartRef> }, // publication facts come from both sides' PartOutcome rows
@@ -1276,2 +1276,2 @@
-4. **DESIGN · Compensate only under review.** On a deadline breach, open a work item. If one side commits and the other is refused or unavailable, the pair enters `CompensationRequired`. The bridge prepares a compensation plan (a `Reversal` in the committed book, or a corrected re-post of the failed side at `g+1`). A reversal or corrected re-post is admitted only after the opposite submission has a definitive disposition and the reviewer has the current receipt set; that disposition is verified again at execution, so the bridge can never reverse a real payable while the other side is still committing. A human reviews the plan with the evidence triple, and replacement and reversal receipts are bound to the original pair. Nothing is reversed automatically.
-5. **DESIGN · Certify a terminal disposition** (G-FA-4). A settled pair has the complete verified receipt set for both side manifests. A void has verified neutralization of every published part and a definitive disposition of every remaining part; it is reported with its own lineage and can never certify a settlement. A sampled-episode certificate that contains any pair in neither state reports it as unresolved and fails PO-FA-5.
+4. **DESIGN · Compensate only under review.** A deadline opens a work item. Fence or drain submissions for both manifests before compensation, then verify every potentially published part. Any remaining ambiguity keeps the pair `Indeterminate`. An incomplete, definitively resolved pair enters `CompensationRequired`, including when both sides partially published. A human reviews the complete receipt set and evidence triple. The plan either completes missing logical parts against the same agreement and digest, with approved replacement lineage where needed, or reverses every published part in both books. Recheck the receipt set and its fence at execution. Every completion or reversal receipt binds its original part, and the bridge never reverses automatically.
+5. **DESIGN · Certify a terminal disposition** (G-FA-4). `Settled` requires a complete verified receipt set covering both agreed manifests, with any reviewed replacements linked to the original parts and the same agreed gross obligations and net. Changed economic terms require a distinct §22.9 statement. `Voided` requires verified neutralization of every published part and a definitive disposition of every remaining part; its lineage cannot certify a settlement. Any other state fails PO-FA-5 for a sampled-episode certificate.
```

## 5. Give the M1 cash statement two independent accounting checks

The gate requires *every* monthly line to match the cash-only view. The cash-only view contains `CashMoved`. A write-off, an offset, or application of last month’s unapplied cash can change the open-item result without adding any cash event. The source of opening cash is also unspecified at this gate. A test built by projecting twice could pass with the same missing opening amount or duplicated transfer in both results. [Truth economic events](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round4.md:10359) · [Opening and closing identities](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round4.md:10458)

Keep one deliverable with two independent reductions. Check movement and cash conservation from the opening state and `CashMoved`. Check applications, unapplied funds and leg balances against the complete truth event stream. For example, start with 100 cash, earn 60, collect 40 and apply 30 in month A. Apply the remaining 10 and write off the outstanding 20 in month B. Cash closes at 140 in both months. The open leg closes at 30 then zero, and unapplied cash closes at 10 then zero. BD-0148 can check those numbers without FA, and BD-0175 can require the same checks on the integrated run.

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -1516,1 +1516,1 @@
-| GATE-FA-7 (new, B8 §4.1) | Shortline-1 management cash reporting from the projection, reconciled to truth cash exactly. **Defined (validation round 1).** The output is the `Management`-basis monthly cash statement per firm. Its lines are opening cash, cash receipts and cash payments by posting family (§23.4.3), unapplied transfers, and closing cash, plus the open-item roll-forward. Every line and every month must equal the truth stream's cash-only view to the cent, on every Shortline-1 episode of the registered M1 suite. The episode count is registered with the suite before any result is seen (§40.1). **Fail:** no M1 exit | M1 |
+| GATE-FA-7 (new, B8 §4.1) | Shortline-1 `Management`-basis monthly cash statement and open-item roll-forward per firm and currency. Pin the committed scenario opening state and book calendar. Compare opening, receipts, payments and closing to an independent fold of `CashMoved`, counting each transfer once. Check the posting-family split against the §23.4.3 source and application links, with amounts unapplied at month end shown explicitly. Independently check unapplied transfers and leg roll-forwards against openings, `Recognized`, `CashApplied` and `NonCashResolution` (§23.4.1), without moving the original cash date. Require exact cents for every line and month in the preregistered M1 suite (§40.1). BD-0148 exercises partial and late applications and a write-off without a new transfer. BD-0175 checks the same identities on the integrated run. **Fail:** no M1 exit | M1 |
```

## 6. Verify and orient the capital solver bound before reporting a gap

The local `fsci-opt` API documents `mip_dual_bound` as an `f64` **lower** bound on a minimization objective, subject to feasibility tolerances. It uses nonfinite sentinels and can return no incumbent. AFE’s type requires incumbent money and describes its optional bound using that field directly. If the model minimizes `−K-EV`, a lower bound of −120 gives an upper bound of 120 on value. A feasible value of 100 therefore leaves a gap of 20. Treating −120 as a value bound, or rounding a raw floating result inward, can falsely certify a ranking. [fsci-opt `MilpResult`, checked at `60b91bf1a`](/Users/jemanuel/projects/frankenscipy/crates/fsci-opt/src/lib.rs:1396)

Keep the solver result as diagnostic evidence and carry an independently checked value bound only when available. In the small cases, enumeration already supplies the oracle. At scale a checked relaxation can suffice. This is distinct from the adopted round-four fix for omitted contexts. A certificate about the supplied columns still needs a separate disposition for what their model left out.

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -2016,2 +2016,3 @@
-pub struct SolverBound { pub status: u8 /* fsci-opt MilpResult.status 0–4 (§25.7 FACT) */, pub incumbent: Money,
-                         pub bound: Option<Money> /* mip_dual_bound: the encoded problem only */ }
+pub struct SolverBound { pub status: u8 /* raw status */, pub model: Blake3 /* encoded model and objective transform */,
+                         pub incumbent: Option<Money> /* independently replayed feasible value */,
+                         pub upper_value: Option<(Money, Blake3)> /* checked upper bound in K-EV units and proof digest */ }
@@ -2120,1 +2121,1 @@
-- **TARGET · Scale.** Count portfolio, linking and recourse binaries together against the 200-binary target. `fsci-opt` MILP has dense rows and no presolve (E043); measure it on the registered program before using this target as a capacity promise. Report the checked feasible incumbent, the solver status and the verified finite bound for the supplied model when available. **FACT** (code read-only): `fsci-opt`'s `MilpResult` exposes `status` (0 optimal within the requested gap, 1 node or iteration limit, 2 infeasible, 3 unbounded, 4 numerical failure) and `mip_dual_bound`, a global bound on the supplied problem (`frankenscipy/crates/fsci-opt/src/lib.rs:1394`). Those fields do not measure missing columns or surrogate error. The greedy-plus-Lagrangian fallback can report a gap only with a valid bound on that same problem. Omitted columns, recourse approximation and interaction error are labeled separately. Nothing in v1 needs Class I-scale MIP without decomposition (E043).
+- **TARGET · Scale.** Count portfolio, linking and recourse binaries together against the 200-binary target. `fsci-opt` MILP has dense rows and no presolve (E043). Measure the registered program before making a capacity claim. **FACT** (`fsci-opt/src/lib.rs`, `MilpResult`): `mip_dual_bound` is a floating lower bound on the supplied minimization objective, with nonfinite sentinels. Status 0 is optimal within requested tolerances, 1 a limit, 2 infeasible, 3 unbounded, and 4 unresolved numerical failure. **DESIGN:** retain raw status and diagnostics. Independently replay a feasible incumbent and check any bound by exact enumeration or conservative validated relaxation of the same encoded problem, including in the greedy-plus-Lagrangian fallback. Undo any objective scaling and offset, negate a lower bound on `−K-EV` and round the resulting upper bound outward to minor units. An unchecked or nonfinite solver scalar supplies no money bound. Report the gap only with both a replayed incumbent and a finite checked upper bound. Track omitted columns, recourse approximation and interaction error separately. BD-0201 checks an illustrative −120 bound against a feasible value of 100, a run without an incumbent and an inward-rounding mutant. Nothing in v1 needs Class I-scale MIP without decomposition (E043).
```

## 7. Require a movement-specific basis for regulated U.S. fuel surcharges

Under the present G-ECON-5, a new surcharge can clear the two checks by using a flat amount per car and a fuel-excluded escalator, even if the amount comes from a commercial classification with no connection to fuel consumed on the movement. The STB’s disposition of EP 661 (Sub-No. 2) expressly recounts a third condition from the original decision: for regulated traffic the program must use movement attributes that directly affect fuel consumption. The STB discusses the diesel index separately as a way to measure a change in fuel costs. It cannot establish the movement basis on its own. This adds a concrete predicate while retaining OPEN-REG-5’s review of the original decision and contract scope. [STB, 84 FR 46602, official edition](https://www.govinfo.gov/content/pkg/FR-2019-09-04/pdf/2019-19053.pdf)

Tariff already carries the priced movement, governing instrument, units and index vintage. Add a cite to the qualifying input or derivation on the authority receipt and reuse the existing surcharge guard. The low-cost fixture is a pair against the same escalator and index: an evidenced mileage-based program and a per-car program with a missing derivation. The second can still yield a published-tariff workpaper under §22.10.

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -324,2 +324,2 @@
 pub struct FscProgram { pub index: IndexSeriesRef, pub lag: Weeks, pub strike: Money, pub step: Money,
-                        pub basis: FscBasis /* PerMile | PerUnit | PctOfLinehaul */ }   // PctOfLinehaul refused where scoped EP 661 applicability holds (G-ECON-5)
+                        pub basis: FscBasis /* PerMile | PerUnit | PctOfLinehaul */ } // §26.5 supplies the scoped EP 661 predicates G-ECON-5 enforces
@@ -702,1 +702,1 @@
-| G-ECON-5 (was B5 G-MONEY-5) | Scoped EP 661 applicability holds, plus a base-rate percentage surcharge or a duplicate fuel component on the same traffic | Refuse with the cited predicate; unresolved applicability yields an evidence request |
+| G-ECON-5 (was B5 G-MONEY-5) | Scoped EP 661 applicability holds and the proposal uses a base-rate percentage, duplicates the fuel component on the same traffic, or lacks an evidenced fuel-related movement basis (§26.5) | Refuse the applicable defect with its cited predicate. Unresolved applicability or movement basis yields the missing premise. Exercise the existing two refusals and fuel-excluded escalator control, plus an evidenced mileage basis and a per-unit program with no fuel-related movement derivation |
@@ -2607,1 +2607,1 @@
-- **Fuel surcharges (FACT, EV-022; 72 FR 45384).** Percentage-of-base-rate surcharges and double-dipping are prohibited where EP 661 applies; the ruling "is applicable only to regulated traffic", and traffic exempted under §10502 is unregulated. Contract traffic is outside Part A under §10709(c)(1); whether the decision says so explicitly is part of OPEN-REG-5. Enforcement is G-ECON-5 (was B5 G-MONEY-5) on the scoped applicability receipt.
+- **Fuel surcharges (FACT, EV-022; 72 FR 45384; STB EP 661 (Sub-No. 2), 84 FR 46602).** Where EP 661 applies, the Board prohibits percentage-of-base-rate surcharges and double-dipping and requires a program basis tied to movement attributes that directly affect fuel consumed, such as mileage. The diesel index addresses the change in fuel cost. Traffic exempted under §10502 is unregulated for this ruling. Contract traffic is outside Part A under §10709(c)(1); the original decision's wording about contract traffic stays OPEN-REG-5. **DESIGN:** the scoped receipt pins the evidenced movement basis separately from the index and escalator. G-ECON-5 enforces all three predicates on that receipt.
```

## 8. Model Mexico’s concession duty on its own revenue and payment clocks

OPEN-REG-6 currently leaves even the rates open. Article 232-B supplies a usable dated statutory baseline. The SAT compilation and the published enactment both give 0.5% of covered gross revenue in concession years 1–15 and 1.25% from year 16, with definitive bimonthly payments on the law’s stated calendar. They exclude the same assets from the duties under articles 232 and 232-A. A KCSM filing records the rate transition on June 24, 2012 for that concession. The filing supports a historical case at that title’s scope. The title, revenue perimeter and applicable fiscal versions still determine individual obligations. [SAT compilation, art. 232-B](https://wwwmat.sat.gob.mx/cs/Satellite?blobcol=urldata&blobkey=id&blobtable=MungoBlobs&blobwhere=1461176332284&ssbinary=true) · [Diario Oficial enactment](https://sidof.segob.gob.mx/notas/docFuente/4907228) · [KCSM historical filing](https://www.sec.gov/Archives/edgar/data/1055294/000105529412000014/kcsm-63012x10q.htm)

Use the existing `Statutory { RegulatoryFee }` path, pin the applicable period and keep statutory payment dates visible in AFE. A cheap synthetic fixture uses MXN 100,000 of eligible revenue on each side of the concession anniversary within one bimonthly period. The amounts are 500 and 1,250, with one MXN 1,750 obligation on the prescribed payment schedule. This advances decision economics without requiring an MXN book. The exact current title, later fiscal changes and actual revenue classification still need admission before a real payable can be produced.

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -851,1 +851,1 @@
-| §26 determinations and tax rows | Rule Book engines (MRE payout §26.6) and the registered tax rows of the scenario | `Statutory` | None |
+| §26 determinations and tax rows | Rule Book engines (MRE payout and scoped Mexican rail concession duty, §26.6) and registered scenario tax rows | `Statutory`; for concession duty use `RegulatoryFee` with the operative legal basis, payee, holder/title and bimonthly obligation identity, and the applicable payment schedule | Missing material revenue, title or payment premises yield a scoped `PricingGap` |
@@ -1311,1 +1311,1 @@
-| 15 | Mexico concession, duty, PTU, remeasurement | C (MX) | Duty and PTU accruals (rates OPEN-REG-6) | Accrue/Adjusting | **FD-FA-RAIL-1 (MXN)** |
+| 15 | Mexico concession, duty, PTU, remeasurement | C (MX) | Duty accrual and dated obligation from §26.6; PTU treatment and remaining title-specific premises under OPEN-REG-6 | Accrue/Adjusting | **FD-FA-RAIL-1 (MXN)** for certification |
@@ -2672,1 +2672,3 @@
-  - Concession duty, PTU profit sharing and instrument-specific implementation evidence are OPEN-REG-6 (was B5 OPEN-5). The question of which body acts as the competition authority is closed: it is the CNA (§26.4; round 2). Passenger use of freight concession corridors is a regime path: ATTRAPI's 2026–2030 program calls for more than 3,000 km of passenger lines, and federal policy contemplates passenger operations on freight concession corridors (DR:214).
+  - **Concession duty (FACT, Ley Federal de Derechos art. 232-B, dated SAT consolidation and DOF 1996-12-30 enactment).** Covered gross revenues bear 0.5% in years 1–15 of the concession and 1.25% from year 16. Definitive payments are bimonthly, within the first ten calendar days of March, May, July, September, November and the following January. The same covered assets are excluded from the duties in arts. 232 and 232-A. Register the applicable statute and fiscal version in §26.3.
+  - **DESIGN.** Resolve the holder, operative title and anniversary, covered revenue lines, currency and payment calendar before emitting the bimonthly obligation to §23. Where a period crosses the rate boundary, allocate receipts by their evidenced revenue basis on either side and apply each rate once. A BD-0203 synthetic workpaper on MXN 100,000 per side must produce MXN 500 and 1,250 and one MXN 1,750 obligation. The same-year flat-rate, duplicate asset duty and unsupported-title mutants fail. Economics and the synthetic cash schedule can run independently of GATE-FA-3.
+  - PTU profit sharing and instrument-specific implementation evidence are OPEN-REG-6 (was B5 OPEN-5). CNA is the competition authority (§26.4). Passenger use of freight concession corridors is a regime path: ATTRAPI's 2026–2030 program calls for more than 3,000 km of passenger lines, and federal policy contemplates passenger operations on freight concession corridors (DR:214).
@@ -2885,1 +2887,1 @@
-| OPEN-REG-6 (was B5 OPEN-5) | Mexican concession duty, PTU, operative tariffs and catalogs, and the final findings and implementation orders by route and product. Round 1's question of which body acts as "the authority empowered in matters of economic competition" is closed in round 2: the CNA (§26.4) | Rule Book with Roadbed and Tariff | Register the CNA succession and IEBC-003-2023 from the DOF. Verify finality, scope and effectivity in each actual instrument. Test a title right, a product outside its scope, a competition finding awaiting an order, and an effective tariff supersession | Dated public instrument evidence and bounded decision economics; MXN certification follows GATE-FA-3 |
+| OPEN-REG-6 (was B5 OPEN-5) | Concession duty's title, effective fiscal version, exact revenue perimeter and any period adjustments under the §26.6 art. 232-B baseline. PTU, operative tariffs and catalogs, and final findings and implementation orders by route and product remain open | Rule Book with Roadbed and Tariff | Verify the applicable title, fiscal text, calendar and covered revenues. Register the CNA succession and IEBC-003-2023 from the DOF and verify finality, scope and effectivity. Test a title right, a product outside its scope, a competition finding awaiting an order, and an effective tariff supersession | Dated public instrument evidence and bounded decision economics. Use the registered duty schedule on supported scope, with unresolved title or revenue premises visible. MXN certification follows GATE-FA-3 |
```

## 9. Make Canada’s branch grain-rate comparison executable

“Comparable rate at the nearest main-line point” leaves two consequential choices to the implementer. Section 149 uses the nearest main-line **grain delivery point measured in a straight line**. The tariff comparison then requires the same grain type and substantially similar conditions and haul distance. Straight-line proximity chooses the reference point. Similar haul distance is a separate test of the rate. A network shortest-path query or the next main-line point with an conveniently available tariff could qualify a rate on the wrong basis. [Canada Transportation Act, s.149](https://laws-lois.justice.gc.ca/eng/acts/C-10.4/section-149.html?txthl=prescribed+railway+company+shall&wbdisable=true)

Rule Book should supply one scoped predicate receipt and Tariff should consume it, as it already does for other Canadian predicates. Put the fixture in BD-0203’s Canadian arm. Keep the existing crop-year MRE calculation and its tests separate from this rate comparison.

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -2619,1 +2619,1 @@
-    - **s.149** a prescribed company publishes single-car rates from every delivery point, and a branch-line single-car rate may exceed the comparable rate at the nearest main-line point by no more than 3%.
+    - **s.149** requires single-car grain rates from each grain delivery point. The 3% comparison uses published single-car rates from the company's nearest main-line grain delivery point, measured in a straight line from the branch delivery point, for the same grain type under substantially similar conditions and for a substantially similar haul distance.
@@ -2623,1 +2623,2 @@
-    - **Rate predicate.** Tariff evaluates the applicable s.149 single-car rate and publication predicates independently of MRE (§22.8). A payout model cannot establish that a rate is lawful.
+    - **Rate predicate.** Rule Book resolves the nearest main-line grain delivery point at the service date, then checks the applicable published comparator rates by grain, conditions and haul distance. The receipt pins the delivery points, geometry, tariff versions and comparable terms. Missing geometry or unresolved comparability gives a typed gap. Tariff evaluates this receipt independently of MRE (§22.8).
+    - **BD-0203 control.** At the same branch point, make one grain delivery point nearer in a straight line and a different one nearer by track. The straight-line reference governs. With a single matched synthetic rate of CAD 100, CAD 103 passes the comparison and CAD 103.01 fails. Remove the matched grain rate at the required reference point and require an unresolved result.
```

## 10. File FA transport capability by path and binary

The publication contract expressly allows per-part recovery when atomic batching has not been admitted. GATE-FA-5 can be implemented as an all-green batch gate because it says `01…18 pass`, including whether the intended external-subledger batch is admitted. Case 17 also expects MXN refusal before the feature lands without identifying the test pin after it lands. A new pin could appear to regress because it now correctly accepts an MXN conformance transaction.

Keep all 18 cases. Record the outcome by exact binary, transport, member shape and unit capability. An unsupported batch is a useful result only when the suite proves it has no committed effects and the intended per-part path passes recovery. A partial atomic commit or ambiguous refusal is a conformance failure for that path. This preserves B8’s independent jurisdiction gates and gives BD-0212 a decidable pass rule. It also respects what the local FA code establishes. Its settlement request and allocations are present in source, while preservation on the specific rail subprocess path still needs a run. [FA settlement request and allocation, checked at `a9b50b3e`](/Users/jemanuel/projects/franken_accounting/crates/fa/src/settlement_group.rs:39)

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -1170,1 +1170,1 @@
-- **DESIGN · Publication.** Use an atomic same-book `PostBatch` where GATE-FA-5 proves the pinned path supports the intended members. Otherwise persist each part's disposition and expose the slot as incomplete until every expected receipt verifies. Keep one live generation per logical slot; an accepted partial generation blocks a replacement `Original`.
+- **DESIGN · Publication.** Use an atomic same-book `PostBatch` only for the binary, transport and member shape whose GATE-FA-5 receipt proves atomic conformance. Use the independently admitted per-part transport when applicable, persisting each disposition and exposing incomplete slots until every expected receipt verifies. An ambiguous batch first needs verified disposition of its submitted members under §23.5.3. Keep one live generation per logical slot. An accepted partial generation blocks a replacement `Original`.
@@ -1231,1 +1231,1 @@
-| FA-RAIL-ACC-17 | An MXN-denominated summary before FD-FA-RAIL-1 | Refused by FA; the bridge never converts it silently |
+| FA-RAIL-ACC-17 | An MXN-denominated summary against the legacy pin lacking its registered unit, plus the same native-unit fixture on a candidate pin with MXN | Legacy pin: refusal with no postings. Candidate pin with MXN: verify exact native units and replay on the local disposable book, then require GATE-FA-3 for jurisdiction qualification. Neither path silently converts the amount |
@@ -1514,1 +1514,1 @@
-| GATE-FA-5 (mining INT-FA-001 pattern) | FA-RAIL-ACC-01…18 pass at the pinned FA rev, including whether `PostBatch` admits the intended external-subledger members. **Pass:** posting may proceed, subject to the separate authority and deployment gates. **Fail:** posting stays closed, and the scoped analytical projection is retained | Before any real-book posting; certification lane from M2 |
+| GATE-FA-5 (mining INT-FA-001 pattern) | File the FA-RAIL-ACC-01…18 dispositions by pinned binary, transport, member shape and unit support. Required cases for the used path pass, including replay and FA-RAIL-ACC-18. For the intended external-subledger `PostBatch` shape, admit atomic mode on a verified full commit and atomic fault control. An explicit unsupported outcome with verified no write can admit an independently passing per-part path. Ambiguous or partial atomic outcomes fail atomic conformance and require recovery against the frozen manifest. Apply FA-RAIL-ACC-17's bank of unit-specific controls and keep GATE-FA-3 separate. **Pass:** only evidenced paths proceed, subject to authority and deployment gates. **Fail:** withhold the affected posting path and retain the scoped analytical projection | Before any real-book posting; certification lane from M2 |
```

## 11. Give tariff arithmetic and observed user benefit separate dispositions

§22.10 makes engine fixtures a dependency of a reproducible itemization. The single GATE-ECON-5 row also requires a changed decision in every piloted user class. With a binary receipt, a missing panel or a finding of no changed decisions could suppress mathematically correct public workpapers. The converse is equally undesirable. A user changing a routing choice does not prove the engine selected the correct tariff.

Use two dispositions on the existing gate. This preserves the existing ≥30-example criterion and user-decision criterion and gives Cab the precise qualification each output needs. There is no new gate. BD-0208 can file both fields, and the existing M3 program test can continue to use overall product qualification.

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -603,1 +603,1 @@
-  - an itemized computation needs its `ChargeAuthorityReceipt` and the applicable GATE-ECON-5 engine fixtures;
+  - an itemized computation needs its `ChargeAuthorityReceipt` and a passing GATE-ECON-5 engine disposition for the applicable instrument family;
@@ -607,1 +607,1 @@
-- Gate on decision evidence: GATE-ECON-5. A named user class (a short-line pricing manager, a shipper's logistics buyer) uses it on registered decisions, and the record counts how often the output changed a quote, a routing choice or a dispute. Engine correctness alone does not pass this gate.
+- Gate on decision evidence: the GATE-ECON-5 user-class disposition. Named users (for example short-line pricing managers or shippers' logistics buyers) use it on registered decisions, and the record counts changes to quotes, routing choices or disputes. A pending or failed user-class disposition leaves a correctly computed workpaper available at its evidenced scope.
@@ -733,1 +733,1 @@
-| GATE-ECON-5 (new) | Tariff intelligence: engine reproduces ≥ 30 registered published-tariff examples to the cent across more than one carrier, and returns the correct typed refusal on registered ambiguous cases (competing instruments, missing notice evidence, private terms); the decision record shows the output changed at least one registered quote, routing or dispute decision per user class piloted | M2 |
+| GATE-ECON-5 (new) | Tariff intelligence, two dispositions on one receipt. **Engine:** ≥ 30 registered published-tariff examples reproduced to the cent across more than one carrier, with correct typed refusals for competing instruments, missing notice and private terms. Report exercised and admitted instrument families. **User class:** the decision record shows at least one changed registered quote, routing or dispute decision per piloted class, with the evaluated denominator. Record a missing panel or class as pending. A workpaper needs its applicable engine disposition. Product qualification for the M3 review needs both, with the user claim scoped to the passing classes. Fixture: an engine pass with zero observed user changes still publishes the workpaper and leaves user benefit unqualified | M2 |
```

## 12. Use Gauge’s single fixed or sequential prospective decision

Round four corrected the Yard Check gate row to say that GATE-EPI-6 applies only to sequential designs. The algorithm paragraph still instructs implementers to consume the inference receipt “under GATE-EPI-6.” That can make BD-0190 reject a valid fixed design or cause Yard Check to run additional, unregistered inference. §10.5 already owns the paired CRPS contrast, coverage interval, missingness treatment and disposition for each method. Refer to that same receipt in the algorithm and keep all of Yard Check’s reporting denominators. [Gauge’s prospective decision rule](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round4.md:2161) · [Yard Check gate](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round4.md:9367)

```diff
--- a/planning/drafts/D4_testtrack_yardcheck.md
+++ b/planning/drafts/D4_testtrack_yardcheck.md
@@ -1437,8 +1437,6 @@
-**DESIGN** · Dependence-adjusted precision (MF-11; was "Dependence-adjusted count"). Twenty-six weeks is an enrollment
-target, not a confirmation. Before the blind run, freeze the inference procedure and consume the §10.4–10.5 inference
-receipt under GATE-EPI-6 (the single admission test in §10.5); §21 does not run a parallel sample-size rule. Compute
-information on the registered statistic and grouping: paired loss differences for comparator skill, coverage indicators
-for coverage. Report calendar weeks, groups and precision, with the dependence-adjusted count that precision implies
-(MF-11's term), separately for each claim. A yard panel adds diagnostic power
-but does not multiply independent replication. Unsupported dependence or inadequate precision yields descriptive scores
-and a pending confirmation receipt with its actual denominator.
+**DESIGN** · Dependence-adjusted precision (MF-11). Twenty-six weeks is the enrollment target. Freeze the inference
+procedure before the blind run and consume §10.5's scoped admission receipt. A sequential design additionally needs
+GATE-EPI-6. A fixed design uses its preregistered evaluation point and dependence justification. Report calendar weeks,
+groups, precision and implied dependence-adjusted counts separately for paired CRPS loss differences and coverage hits.
+Group same-release yards under the inference contract. Unsupported dependence or inadequate precision yields descriptive
+scores and a pending confirmation receipt with its actual denominator.
```