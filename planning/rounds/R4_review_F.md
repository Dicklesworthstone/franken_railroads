# Review round 4, slice F: Part V (substrate), Part VI (verification, gate register, risks, open questions), Part VII (milestones, work packages, seed beads) and Appendices A–K

| # | Title | Kind | Impact | Plan lines affected |
|---:|---|---|---|---|
| 1 | Schedule the first real qualification campaign | correctness | high | 15879, 15953, 16681–16695, 16848, 17289, 17304, 17339, 17353 |
| 2 | Give the month-9 and month-12 decisions executable paths | consistency | high | 15894, 15929, 16654, 16847, 16927, 17281, 17314, 17317 |
| 3 | Verify the relationship between receipts before combining them | architecture | high | 15678–15683, 15707–15726, 15749 |
| 4 | Carry admission limits across world slices, retries, and recovery | architecture | high | 14640–14672, 14675–14682, 14770, 17132 |
| 5 | Give projected coordinates a source representation and admission path | architecture | high | 14519–14554, 14594, 17063, 18600–18639 |
| 6 | Make cross-border FX selection reproducible at the evidence cut | feature | high | 14359–14390, 14592, 18585–18588, 18715–18717 |
| 7 | Resolve local clocks by dated place and use | domain | high | 14451–14463, 14593, 15538, 17063, 17167 |
| 8 | Make seeding the Beads graph resumable and verifiable | ergonomics | medium | 16934–16936, 16964–16971 |
| 9 | Prevent catalog coverage from being read as admission | correctness | medium | 17637, 18598, 18744–18750 |
| 10 | Close decision aliases only when all their obligations are resolved | consistency | medium | 16294–16295, 16488–16489 |
| 11 | Make the Canadian glossary distinguish clearances and work protection | domain | medium | 17477, 17595–17596, 18725 |

The review uses the assembled round-3 plan as the diff base. Destination drafts are named below. Revisions 5–7 share BD-0016, so their fixture requirements should be combined there. The proposed thresholds and fixture parameters are design choices unless marked FACT. The changes preserve the binding milestone, authority, and evidence decisions.

I checked the scheduling changes in revisions 1, 2, and 7 against the parsed round-3 graph. With the three proposed new beads and the dependency changes below, it has **276 beads and 553 edges**, remains acyclic, and retains BD-0241, BD-0254, BD-0255, and BD-0263 as its only leaves. The optional branches remain outside the main-ladder exit ancestry. That was a structural check on the proposed edges. The implementation and acceptance checks below are proposals.

## 1. Schedule the first real qualification campaign

**Analysis.** WP-47 currently ends at BD-0227. Its predecessors implement the engine, test it, and register the regional task. Its named gates exercise the qualification machinery and establish campaign readiness. No bead runs a frozen candidate and baseline through an official confirmation campaign. Nevertheless, the M3 demo promises a qualified Dispatcher result, and arm (c) of GATE-PROGRAM-M3 depends on one. An implementer could close every scheduled arena bead while leaving that arm with no possible producer. The ambiguity also encourages treating a planted-gain result from GATE-ARENA-1 as evidence that a company policy qualified. The owner specifications distinguish these artifacts in §28.8, §28.15, and §30.12.

**Revision.** Give the actual Shortline-1 campaign one producer downstream of readiness. Keep TASK-REGIONAL-E2E registration in M3 and its promotion on the later scope already stated in BD-0267. Bind the official run to the frozen task, candidate, baseline, sizing receipt, and provider disposition. Use the existing owner-local heuristic candidate when the intended provider or artifact is unavailable and that heuristic meets the registered readiness requirements. Report the evaluated candidate's identity and actual disposition. This gives the M3 reviewer a result even when the experiment is inconclusive, and it gives the owner an honest answer about which architecture and policy earned further investment. The cheapest potency test supplies a green readiness battery and a promoted planted-gain fixture while withholding the actual company receipt. Arm (c) must remain unmet.

**Destination:** D10a §40 and D10b §§43–45.

```diff
--- a/planning/rounds/PLAN_round3.md
+++ b/planning/rounds/PLAN_round3.md
@@ -15879,1 +15879,1 @@
-| GATE-ARENA-2 (new, C-B3-03) | §28 | M1 (fixtures); before the first campaign (families) | BD-0139 | INT | **Held for the owner (CO3-13):** Pass: Terminal basis admitted · Fail: No ranking on EV for the family |
+| GATE-ARENA-2 (new, C-B3-03) | §28 | M1 (fixtures); before the first campaign (families) | BD-0139, BD-0227 | INT | **Held for the owner (CO3-13):** Pass: Terminal basis admitted · Fail: No ranking on EV for the family |
@@ -15953,1 +15953,1 @@
-| GATE-PROGRAM-M3 (added by integrator; mining §34 program gate; BET-3, BET-6, BET-8) | §2 (with §43; §43.8 bullet, owner prose) | M3 exit | — | DEC + KA | owner text (§43.8; round 3: the register-only text moved there) |
+| GATE-PROGRAM-M3 (added by integrator; mining §34 program gate; BET-3, BET-6, BET-8) | §43.8 (consumes §2 bets) | M3 exit | BD-0242 | DEC + KA | owner text (§43.8; round 3: the register-only text moved there) |
@@ -16681,1 +16681,1 @@
-  - **Qualification arena campaigns** (`frr-arena`; WP-47): sealed synthetic-topology clusters, α-spending across adaptive retries (GATE-ARENA-1), the full ARH battery and the foil audit before any campaign (GATE-GYM-4), and TASK-REGIONAL-E2E (§27; BD-0267).
+  - **Qualification arena campaigns** (`frr-arena`; WP-47): sealed synthetic-topology clusters, α-spending across adaptive retries (GATE-ARENA-1), and the full ARH battery and foil audit before any campaign (GATE-GYM-4). BD-0227 files readiness. BD-0276 commits, runs and closes the first Shortline-1 company campaign under §28.8, or files its pre-draw refusal with the sizing or admission evidence. BD-0267 registers TASK-REGIONAL-E2E for its separate campaign scope.
@@ -16690,1 +16690,1 @@
-  - **Condition.** At least one of: (a) GATE-ECON-5 or GATE-ECON-6 passed with a dated external decision change recorded by the decision owner; (b) GATE-DEC-2 passed on its retrospective panel task; (c) a candidate earned a `qualified` receipt in a registered company task after GATE-ARENA-1 passed.
+  - **Condition.** At least one of: (a) GATE-ECON-5 or GATE-ECON-6 passed with a dated external decision change recorded by the decision owner; (b) GATE-DEC-2 passed on its retrospective panel task; (c) an eligible, signed `Promoted` receipt from an actual registered company-task campaign, first produced by BD-0276 after readiness passed. The evaluator verifies the candidate, baseline, task, campaign commitment and promotion scope. Machinery fixtures and an unpromoted campaign leave arm (c) unmet.
@@ -16695,1 +16695,1 @@
-- **Demo.** A qualified receipt for the Dispatcher on sealed short-line clusters, promoted at α_i (D8:1682). A two-railroad interline month settles in two FA books. A congested maintenance program is ranked with its joint paired-replay receipt.
+- **Demo.** Show the Shortline-1 campaign's scoped disposition at its assigned α_i, with the actual candidate identity, eligible cluster denominator and authorized failure reason where applicable. Show the Dispatcher promotion only if that artifact earned it (D8:1682). A two-railroad interline month settles in two FA books. A congested maintenance program is ranked with its joint paired-replay receipt.
@@ -16848,1 +16848,1 @@
-| WP-47 | Qualification campaigns and program gate | α-spending, full ARH battery, foil audit, TASK-REGIONAL-E2E (BD-0267), the program-gate record | (extends `frr-arena`, `frr-gym`) | M3 | WP-25, WP-38, WP-46 | GATE-ARENA-1, -3, GATE-GYM-4, -5 | L |
+| WP-47 | Qualification campaigns | α-spending, full ARH battery, foil audit, TASK-REGIONAL-E2E registration (BD-0267), and the Shortline-1 company campaign disposition (BD-0276, input to WP-54) | (extends `frr-arena`, `frr-gym`) | M3 | WP-25, WP-38, WP-46 | GATE-ARENA-1, -2 (family part), -3, GATE-GYM-4, -5 | L |
@@ -17289,1 +17289,1 @@
-| BD-0227 | gate: GATE-ARENA-1, GATE-ARENA-3, GATE-GYM-4, GATE-GYM-5 (scheduled allocation); the program-gate record per BET | WP-47 | gate | P0 | 0226, 0267 | KILL-AGENT-LLMOPS and KILL-ECON-3 judged |
+| BD-0227 | gate: GATE-ARENA-1, GATE-ARENA-2 (family part), GATE-ARENA-3, GATE-GYM-4 and GATE-GYM-5 (scheduled allocation) | WP-47 | gate | P0 | 0226, 0267 | File machinery, terminal family, foil, sizing and allocation dispositions under their owning predicates. The actual Shortline-1 candidate and F-02 supply the discovery inputs for its readiness check. Recompute sizing if the admitted candidate, baseline, family or budget changes. Keep any unavailable candidate route explicit. BD-0276 consumes eligible readiness receipts before drawing |
@@ -17304,1 +17304,1 @@
-| BD-0242 | gate: M3 exit review and the program-gate record | WP-54 | gate | P0 | 0227, 0229, 0232, 0233, 0236, 0238 | §43.8 evaluated; KILL-AUTH-SHADOW checked at 2028-05-31 (ID-49 default); BD-0241 status recorded |
+| BD-0242 | gate: M3 exit review and GATE-PROGRAM-M3 | WP-54 | gate | P0 | 0229, 0232, 0233, 0236, 0238, 0276 | Evaluate §43.8 from the actual program-gate arms. The per-BET record includes KILL-AGENT-LLMOPS, KILL-ECON-3 and the dated KILL-AUTH-SHADOW check (2028-05-31, ID-49); BD-0241 status is recorded. A planted green readiness record and a promoted gain fixture without a company receipt leave arm (c) unmet |
@@ -17353,2 +17353,6 @@
 
+Round 4 campaign execution bead (M3):
+
+| Bead | Title | WP | Type | P | Depends on | Acceptance |
+|---|---|---|---|---|---|---|
+| BD-0276 | Execute and close the first Shortline-1 company qualification campaign | WP-47 | task | P0 | 0227 | Use the frozen Dispatcher artifact if its exact task, lane, candidate-baseline pair and budget pass readiness. Otherwise use the separately sized and admitted owner-local `SL1-M1-CAND@1` when ready, or file the scoped pre-draw refusal. Commit the §28.8 program and level before derivation, run each enrolled cluster with its paired F-02 case, preserve every disposition, and file the evaluator receipt and authorized summary. Verify retry uses the original commitment. Only a signed promotion of the actual candidate can supply §43.8 arm (c) |
+
 ### 45.7 Graph facts
```

## 2. Give the month-9 and month-12 decisions executable paths

**Analysis.** §21.9 calls for a month-9 public product-dependency disposition and a later private reconciliation check under GATE-YC-PARTNER. §40 lists only BD-0252, which cannot start without a partner. BD-0224 reports the month-9 decision at M2 exit, after its August checkpoint. The MXN issue is sharper. KILL-FA-2 is due at month 12, but the only listed filer, BD-0255, waits on BD-0249, the M4 exit. The current milestone-order rule sees both assignments as legal because it checks predecessor ordering within coarse windows. The graph can be green while a timed requirement has no runnable producer.

**Revision.** Schedule both dated dispositions off the existing ledger, with no prerequisite that could force them past the date. They use evidence eligible at the cutoff and explicitly report missing or incomplete work. BD-0224 consumes the filed dispositions. The M-P scorer still runs the first frozen-method evaluation on the untouched partner region, and the M5 branch still evaluates certification against its then-current pin. A later MXN success may open certification at that cut. The month-12 result remains part of the history. This implements §21 and §23 without changing ID-54 or requiring new upstream work.

**Destination:** D10a §40 and D10b §§43–45.

```diff
--- a/planning/rounds/PLAN_round3.md
+++ b/planning/rounds/PLAN_round3.md
@@ -15894,1 +15894,1 @@
-| GATE-YC-PARTNER (was B4 GATE-B4-PARTNER) | §21 | Month-9 disposition; partner scoring on M-P admission | BD-0252 | INT + REC | **Held for the owner (CO3-10):** Pass: Products listed as partner-dependent or not · Fail: Early signal for KILL-AUTH-SHADOW (40.3.6) |
+| GATE-YC-PARTNER (was B4 GATE-B4-PARTNER) | §21 | Month-9 public product-dependency disposition; first sealed regional scoring after M-P data admission | BD-0274 (INT), BD-0252 (REC) | INT + REC | **Held for the owner (CO3-10):** Pass: Products listed as partner-dependent or not · Fail: Early signal for KILL-AUTH-SHADOW (40.3.6) |
@@ -15929,1 +15929,1 @@
-| KILL-FA-2 (was B5 KILL-FA-1, MXN half) | §23 | Month 12 (end of M2) | BD-0255 | INT | owner row |
+| KILL-FA-2 (was B5 KILL-FA-1, MXN half) | §23 | Month 12 (end of M2) | BD-0275 | INT | owner row |
@@ -16654,1 +16654,1 @@
-- **Deliverables, parallel lanes.** The first Rail Mill pack completes all four steps by the end of M2 (GATE-MAT-2 TARGET). It stays off the critical path: M2 exit does not wait for it (KILL-MAT-2; NS-8). The partner branch M-P may open (§43.11). GATE-YC-PARTNER takes its month-9 decision (D4:944).
+- **Deliverables, parallel lanes.** The first Rail Mill pack completes all four steps by the end of M2 (GATE-MAT-2 TARGET). It stays off the critical path: M2 exit does not wait for it (KILL-MAT-2; NS-8). The partner branch M-P may open (§43.11). The main ladder files the public GATE-YC-PARTNER disposition at month 9 (BD-0274) and evaluates KILL-FA-2 at month 12 (BD-0275). These dated records consume evidence eligible at their cutoff and keep a missing-evidence disposition.
@@ -16847,1 +16847,1 @@
-| WP-46 | M2 exit review | File the M2 gate records, including GATE-KERN-9; record GATE-YC-PARTNER's month-9 decision | — | M2 | WP-34, M2 checkpoints of WP-36…WP-44 and WP-52 (for WP-43 and WP-52, BD-0218 and BD-0223) | M2 exit (§43.7) | S |
+| WP-46 | M2 exit review and dated dispositions | File the M2 gate records, including GATE-KERN-9; file the month-9 GATE-YC-PARTNER public disposition and the month-12 KILL-FA-2 decision on their own dates | — | M2 | WP-34, M2 checkpoints of WP-36…WP-44 and WP-52 (for WP-43 and WP-52, BD-0218 and BD-0223) | M2 exit (§43.7); GATE-YC-PARTNER (public part), KILL-FA-2 | S |
@@ -16927,1 +16927,1 @@
-| 13 | **Milestone order (round 3):** no bead in an earlier §45 table (Week 0 and M0, M1, M2, M3 and later) depends on a bead in a later one. Beads in the round-2 and round-3 addition tables count at their stated milestone | §45 tables | BD-0002 depending on BD-0263 | r3 R13 | PASS |
+| 13 | **Milestone and checkpoint order:** no bead in an earlier §45 window depends on a later one. Use the stated milestone for addition-table beads. Each named calendar checkpoint has an explicitly dated filer, with no required ancestor whose registered earliest availability falls after that cutoff. Distinguish the dated disposition from later reevaluation or claim admission | §43.2; §40.3; §45 tables | BD-0002 depending on BD-0263; the month-12 MXN disposition assigned to a filer that depends on M4 exit | r3 R13 plus dated-filer check | Round 3: PASS on table order; dated-filer check proposed |
@@ -17281,1 +17281,3 @@
-| BD-0224 | gate: M2 exit review | WP-46 | gate | P0 | 0176, 0190, 0193, 0198, 0202, 0208, 0212, 0215, 0218, 0221, 0223, 0266 | Every M2 gate of §43.7 filed; the GATE-YC-PARTNER month-9 decision recorded |
+| BD-0274 | gate: GATE-YC-PARTNER, public month-9 check | WP-46 | gate | P0 | 0005 | File by 2027-08-31 using §21.7's public identifiability, scoped loss and T-YC-12 evidence available at that cutoff. Keep a per-product disposition. Where a required measurement is unavailable, file its missing-evidence cause and preserve the current scoped posture. This statutory-free project checkpoint also runs with no partner |
+| BD-0275 | gate: KILL-FA-2, month-12 MXN check | WP-46 | gate | P0 | 0005 | File by 2027-11-30 against the eligible pinned FA capability evidence at that cutoff. If MXN support remains unavailable, record the kill and the analytical MXN fallback. Carry that dated record forward when BD-0255 later reassesses certification |
+| BD-0224 | gate: M2 exit review | WP-46 | gate | P0 | 0176, 0190, 0193, 0198, 0202, 0208, 0212, 0215, 0218, 0221, 0223, 0266, 0274, 0275 | Every M2 gate of §43.7 filed; cite the two dated dispositions and their original cutoffs. Record any later evidence with its own date |
@@ -17314,1 +17314,1 @@
-| BD-0252 | gate: GATE-SEC-1 (pre-ingress), then witnessed partner dialect admission (GATE-SRC-INTEROP) and GATE-YC-PARTNER scoring | WP-59 | gate | P1 | 0251 | GATE-SEC-1 is filed from BD-0251 before any partner bytes enter and recorded distinctly from dialect admission. Only then: admit the authorized witnessed sample in the private lane, file GATE-SRC-INTEROP, and reserve the steward's regional holdout before any fit; GATE-YC-PARTNER scoring is filed after the sealed evaluation |
+| BD-0252 | gate: GATE-SEC-1 (pre-ingress), then witnessed GATE-SRC-INTEROP and first GATE-YC-PARTNER regional scoring | WP-59 | gate | P1 | 0251 | Require GATE-SEC-1 pass on the actual deployment before admitting the authorized witnessed sample. File the separate dialect receipt. Reserve the steward's regional holdout before features, exploratory fit or calibration. Freeze the evaluation method, score the untouched holdout once under §21.7, and keep the scoped REC disposition in the Private lane. This check can run on authorized historical operating records before live shadow. BD-0253 still checks §29.8's own R1-to-R2 admission |
@@ -17317,1 +17317,1 @@
-| BD-0255 | gate: GATE-FA-3 when FD-FA-RAIL-1 lands, otherwise the KILL-FA-2 record | WP-61 | gate | P1 | 0212, 0229, 0249 | Mexican episodes certified, or the gap recorded |
+| BD-0255 | gate: GATE-FA-3 when FD-FA-RAIL-1 lands | WP-61 | gate | P1 | 0212, 0229, 0249 | Mexican episodes certified on the eligible pin, or the current certification gap recorded. Cite BD-0275's month-12 KILL-FA-2 record from the M2 ledger and retain its original disposition |
```

## 3. Verify the relationship between receipts before combining them

**Analysis.** Round 3 gave each receipt a check kind, an evaluated subject, and an execution reference. An all-of still needs a rule for how those subjects relate. For example, a valid world-side Shortline-1 receipt from one run and a valid company receipt from another can share the same fixture family, candidate, binary, and stated scope. Both satisfy receipt-local checks. Together they fail §43.6's same-run requirement. The opposite problem appears in split checks such as GATE-REG-3, where distinct verifier executions can be entirely appropriate. Requiring identical execution IDs everywhere would break those legitimate combinations.

**Revision.** Make the join part of the registered consumer use. Choose equality of a named immutable run or subject, an explicit typed linkage, or independently eligible arms where the owner intends independence. Persist a decision witness naming the receipts and the join it resolved. This is additional to round 3's single-receipt build and scope checks. It makes composition reproducible while leaving Gauge's claim kinds intact. It also makes `doctor` diagnose the actual problem, such as a company receipt from a different run, instead of asking the agent to rerun a passing measurement.

**Destination:** D10a §40. The new fixture belongs to BD-0050 in D10b.

```diff
--- a/planning/rounds/PLAN_round3.md
+++ b/planning/rounds/PLAN_round3.md
@@ -15678,6 +15678,8 @@
 4. **One check kind per measurement (MF-1).** Each measurement carries one check kind (§40.2). A gate with several
-   measurements assigns each a stable check key and check kind under the existing gate ID, and its transition evaluates an
-   explicit all-of or any-of over eligible receipts. A combined transition conveys permission for the named consumer only;
-   each evidence claim keeps the scope and kind of its own receipt. A gate never merges a known-answer result with a parity
-   or holdout result into one verdict. This applies to every multi-kind row in §40.3, for example a row that pairs posting
-   speed with certification, tariff parity with an external decision, or a partner disposition with later partner scoring.
+   measurements assigns each a stable check key and kind under the existing gate ID. The consumer evaluates its registered
+   all-of or any-of over eligible receipts and their declared relationship. Register one of: equality on a named immutable
+   subject or run field of the verified evaluation manifests, a verified typed linkage between their subjects, or independent
+   arms. Shortline-1's world-side and company checks require the same integrated run (§43.6); §213.237, PTC and HOS checks
+   use their distinct registered rule-machine scopes. Posting speed and certification, tariff parity and a dated external
+   decision, and the two GATE-YC-PARTNER stages each declare their relationship at the consumer. The combined decision
+   grants permission for that consumer. Each evidence claim retains the scope and kind of its own receipt.
@@ -15726,2 +15728,11 @@
 }
+/// Immutable decision for one registered gate use, in the same custody as the evidence.
+pub struct GateUseDecision {
+    pub use_spec: Digest,             // consumer, trigger, scope selector, expression and receipt relationship
+    pub request_subject: Digest,      // subject operated on by this particular consumer
+    pub selected: Vec<CheckReceiptRef>,
+    pub linkage: Option<EvidenceArtifactRef>,
+    pub verdict: Verdict,
+}
 pub enum CheckKind { KnownAnswer, Parity, Holdout, Prospective, Reconciliation, Performance, Integrity, DecisionEvidence }
@@ -15749,1 +15760,7 @@
 A receipt whose execution manifest cannot be verified yields no `ResolvedCheck`, and the claim stays unopened (rule 1).
+
+**DESIGN.** Evaluate the join on verified manifest fields before recording `GateUseDecision`. A missing manifest field
+or an unmatched declared relationship leaves that use unmet. File the exact receipt references even when a newer receipt
+would also be eligible. `doctor` names the unsatisfied check or relationship using an authorized projection. BD-0050
+feeds two individually passing Shortline-1 receipts with matching broad scope and different run roots; the combined use
+must fail. The same-run control passes, as does a registered conjunction whose valid inputs intentionally run separately.
```

## 4. Carry admission limits across world slices, retries, and recovery

**Analysis.** §33 supplies both a per-world event ceiling and a per-call `event_limit`, yet the resume input carries only a snapshot reference. A fresh implementer can reset the per-world budget on every yield, or charge only committed events and recover repeatedly from a crash without accounting for work since the checkpoint. The result still satisfies a per-slice test. This matters for agent-controlled long episodes and parameter sweeps, where routine yields, reconnects, and worker replacement are normal.

The pinned asupersync code provides the retirement primitive the plan expects. `spawn_blocking_drained` keeps ownership through closure retirement, while a published return value belongs to the handle's caller. Ballast therefore owns the logical run account and the charge for a result moved into its retained-results buffer. I checked `src/cx/cx.rs:5939–5964` at the local `v0.7.0` tag, peeled to commit `d6364ac476b51b5dea9abeb10d7897d96ac8fba3`.

**Revision.** Persist a bounded slice grant before dispatch and settle it once against a fenced generation. Charge crash-ambiguous work conservatively, with a disclosed consequence of potentially exhausting an interrupted run earlier. Preserve verified checkpoints and offer a fresh admission for separately budgeted continuation. A fixture with repeated short slices catches the reset; crash and stale-generation fixtures catch double spending and stale result adoption. Persist once per admitted slice or slice group with the same reservation semantics. There is no need for an admission database write per simulated event.

**Destination:** D9 §33 and D10b §45.

```diff
--- a/planning/rounds/PLAN_round3.md
+++ b/planning/rounds/PLAN_round3.md
@@ -14648,5 +14648,14 @@
 pub struct WorldWork {
     address: WorldAddr,
     input_root: Digest,
     resume: Option<SnapshotRef>, // owned by §15
+    grant: WorldSliceGrant,       // Ballast admission, stripped before invoking Train Sheet
+}
+pub struct WorldSliceGrant {
+    run: Digest,                  // logical run, bound to principal, compartment, world and input root
+    generation: u64,              // fenced, increasing slice number within the run
+    resume: Option<SnapshotRef>,  // only this checkpoint may spend the grant
+    reserved_events: u64,         // upper bound on event attempts for the slice
 }
@@ -14671,1 +14680,1 @@
-    Failed { code: RefusalCode },
+    Failed { code: RefusalCode, events: Option<u64> }, // attempted count if verified; otherwise charge the grant
@@ -14682,1 +14691,2 @@
 6. **DESIGN.** `frr-tui` watches immutable, authorized summary projections scoped by principal, lane and anchor. Coalescing may skip intermediate display updates. A client that detects a gap resynchronizes by the current cursor or requests the durable event view. A watch subscription has no route to propose or execute an effect.
+7. **DESIGN.** A yield, reconnect or supervised retry spends the same logical run's remaining allowance. Before dispatch, durably reserve the slice against the remaining event cap and check the fixed run expiry. The shell gives Train Sheet the lesser of the slice quantum and reserved events. On retirement, atomically settle the reservation against verified attempts, publish the next checkpoint or terminal disposition, and fence the old slice generation. An indeterminate slice consumes its reservation in full before recovery can continue from a verified checkpoint. An exact retry retrieves the disposition. A caller-supplied checkpoint or a stale slice return cannot spend a second grant. A process monotonic clock enforces the local remaining wall allowance. On recovery with an unprovable remainder, end that admission and retain its checkpoint for separately budgeted continuation. Hold working bytes until retirement and transfer result bytes atomically to the retained-result account before releasing the worker-side charge.
@@ -14770,1 +14780,1 @@
-| PO-RT-1 | Admitted work stays charged through drain, with no worker, queue or retained-result overrun. | Saturate each bound in turn. Cancel a queued job and a running job. Plant early permit release and an inline fallback. |
+| PO-RT-1 | Admitted work stays charged through drain and across slices, with no event, worker, queue or retained-result overrun. | Saturate each bound in turn. Cancel a queued job and a running job. With an illustrative event cap of 5 and slice quantum of 2, the run can spend at most 2 + 2 + 1 attempts, including after reconnect. Crash after the second grant, replay that request and return a stale-generation result. Exercise expiry recovery and buffer charging after worker retirement. Plant a per-slice cap reset, premature permit release and an inline fallback. |
@@ -17132,1 +17142,1 @@
-| BD-0080 | Sweeps behind bounded admission with cancel-to-drain | WP-09 | task | P0 | 0043 | A saturating sweep does not starve interactive steps |
+| BD-0080 | Sweeps behind bounded admission with cancel-to-drain | WP-09 | task | P0 | 0043 | A saturating sweep preserves interactive capacity. PO-RT-1's slice-continuation, abandoned-grant, stale-result and result-buffer fixtures run through the admitted job path before BD-0081 supplies the native workload for BD-0168 |
```

Bind the new PO-RT-1 cases to the existing BD-0046/0081 proof suite when splitting the implementation. BD-0080 supplies the concrete sweep path, and BD-0168 remains the producer for the actual daemon saturation receipt.

## 5. Give projected coordinates a source representation and admission path

**Analysis.** `GeoPoint` is an angular E7 representation. App. J already records that the Mexican RFN fixture uses metre-based Lambert conformal conic and that the North Carolina reference uses State Plane in US survey feet. A frame tag alone cannot turn either projected representation into longitude and latitude or define the units of its raw values. A joined pair can also agree horizontally while one file's Z ordinates have unknown vertical semantics. That can produce a plausible position with an unjustified grade entering Timetable.

**Revision.** Retain projected values in staging with the source CRS definition, order, unit, provenance, and any explicit epoch. Use an admitted inverse projection and frame transformation before constructing `GeoPoint`. Check independent forward control points as well as round trips. A forward and inverse pair with the same mistaken projection can round-trip and still be wrong. Stage the exact RFN schema from App. J and use the INEGI Lambert parameters as a manufactured control. This adds a usable path for the actual source without requiring a new runtime GIS dependency or elevation claim. [INEGI coordinate-system specifications](https://gaia.inegi.org.mx/mdm6/docs/geoelectorales/Metodolog%C3%ADa_de_Estad%C3%ADsticas_Censales_a_escalas_Geoelectorales.pdf), [INEGI EPSG:6372 reference](https://www.inegi.org.mx/contenidos/productos/prod_serv/contenidos/espanol/bvinegi/productos/nueva_estruc/889463923299.pdf)

**Destination:** D9 §32 and D10b §45. D3 §11 and Appendix J supply the existing source dialects.

```diff
--- a/planning/rounds/PLAN_round3.md
+++ b/planning/rounds/PLAN_round3.md
@@ -14525,2 +14525,12 @@
 }
+pub struct ProjectedSourcePoint {
+    raw_object: Digest,
+    ordinate_locator: String,          // feature and vertex locator in the immutable source object
+    crs_definition: Digest,            // exact source CRS declaration, including projected axes and units
+    coordinate_epoch: Option<CoordinateEpoch>,
+}
+pub struct HorizontalTransformReceipt {
+    source_crs: Digest,
+    admission: TransformId,
+    normalized: GeoPoint,
+}
 pub struct Height {
@@ -14551,1 +14561,3 @@
-- **DESIGN.** These are accepted frame *tags*. A specific source declares its realization, coordinate epoch where relevant, axis order, units and support. ITRF2008 is in scope for Mexican sources that declare it. Country alone supplies no datum. Preserve unknown frame values in staging and refuse quantitative joins until supported.
+- **DESIGN.** `GeoPoint` contains angular longitude and latitude only. Stage projected ordinates through `ProjectedSourcePoint` and decode them using the source CRS, axis order and units. Preserve the original bytes, realization, coordinate epoch where declared and source support. Apply the registered inverse projection and frame operation for that exact source declaration before quantizing the admitted result to E7. The transform admission's area, controls and error budget include the output quantization. An unknown source frame, projection or required epoch stays staged and quantitative joins refuse until supported.
+- **FACT.** App. J's pinned SRC-MX-001 declaration uses `Mexico_ITRF2008_LCC` in metres. INEGI gives the Lambert parameters, including 2,500,000 m false easting and 0 m false northing, with origin at 12° N, 102° W. SRC-US-014 illustrates a different projected unit, US survey feet. Preserve the declaration from each observed source release and record any interpretation of its authority identifier as such. [INEGI coordinate-system specifications](https://gaia.inegi.org.mx/mdm6/docs/geoelectorales/Metodolog%C3%ADa_de_Estad%C3%ADsticas_Censales_a_escalas_Geoelectorales.pdf)
+- **DESIGN.** A Z ordinate without admitted vertical reference evidence stays in the source object. A qualifying horizontal transformation can support an admitted geometry slice while the corresponding grade remains unresolved.
@@ -14594,1 +14606,1 @@
-| PO-NET-20 | Transform and milepost lookups preserve uncertainty, support and versioned identity. | Counterexample with near-parallel tracks, repeated posts at an equation and mismatched vertical datums. Verify independent controls before accepting a tight grade. |
+| PO-NET-20 | Transform and milepost lookups preserve uncertainty, support and versioned identity. | Counterexample with near-parallel tracks, repeated posts at an equation and mismatched vertical datums. Use independent controls before accepting a tight grade. For the registered Mexican Lambert definition, the manufactured projection origin maps from easting 2,500,000 m and northing 0 m to 102° W and 12° N in the declared geographic frame before any frame conversion. A second independently anchored non-origin point is required for admission. Plant a geographic-tag-only decode, axis swap, metre/US-survey-foot substitution and datum inference from a Z ordinate. The accepted horizontal control leaves grade unresolved when vertical evidence is absent. |
@@ -17063,1 +17075,1 @@
-| BD-0016 | test: quantity, money and boundary fixtures on both ISAs | WP-03 | test | P0 | 0012 | Proves PO-DET-1, PO-DET-2, PO-DET-5 |
+| BD-0016 | test: quantity, money and boundary fixtures on both ISAs | WP-03 | test | P0 | 0012 | Proves PO-DET-1, PO-DET-2, PO-DET-5. Run §32.5's projected-coordinate origin and independent non-origin controls and the axis, unit and Z-reference mutations on the core contract. BD-0078 exercises PO-NET-20 on the admitted Roadbed path and BD-0223 reruns the milepost part |
```

## 6. Make cross-border FX selection reproducible at the evidence cut

**Analysis.** §32.3 gets the exact arithmetic and native-currency preservation right, but `FxRate.observation_date` is the only date in the rate sketch. A model can apply a later observation, the wrong published column, or a period average to an obligation and still calculate the result exactly. Appendix J has no verified leads for the public data needed to test this path.

Bank of Canada publishes indicative daily averages for USD and MXN quoted in CAD per foreign unit, with separately published monthly averages. Its terms describe attribution and use conditions, and its API documentation says appearance in the API can lag publication. Banco de México displays distinct FIX determination, official publication, and payment columns for its stated class of USD obligations payable in Mexico. Those are observed source semantics. Selecting a particular rate to satisfy a rail contract or accounting purpose still belongs to §22/§23 and, where applicable, §26. [Bank of Canada daily rates](https://www.bankofcanada.ca/rates/exchange/daily-exchange-rates/), [monthly rates](https://www.bankofcanada.ca/rates/exchange/monthly-exchange-rates/), [Valet documentation](https://www.bankofcanada.ca/valet/docs), [Bank of Canada terms](https://www.bankofcanada.ca/terms/), [Banco de México exchange-rate table](https://www.banxico.org.mx/tipcamb/tipCamMIAction.do?idioma=sp)

**Revision.** Separate the pure conversion from a Paymaster-owned selection receipt. The selection proves the date or window, exact purpose, admissible evidence cut, and construction of any cross-rate. Add the two free leads as candidates, with their use and redistribution review left to Waybill. An illustrative fixture with 1.35 CAD/USD and 0.075 CAD/MXN yields 18 MXN/USD, so USD 10 translates to MXN 180. Withhold one leg until after the cut and the result must become unavailable. Supply three different values in the determination, publication, and payment columns to expose a same-date wrong-column lookup. The same test helps keep simulated price comparisons, certified books, and cash settlement legible to agents.

**Destination:** D9 §32 and D3 Appendix J. BD-0016 consumes the controlled fixtures. The live selection evidence comes through the existing Paymaster and Gauge interfaces.

```diff
--- a/planning/rounds/PLAN_round3.md
+++ b/planning/rounds/PLAN_round3.md
@@ -14366,4 +14366,5 @@
     observation_date: CivilDate,
     rate_kind: FxRateKind,
     evidence: ClaimRef, // opaque reference defined in frr-core; Gauge resolves it under §8
     conversion_law: ConversionLawId,
+    selection: Digest,  // Paymaster selection witness, verified by the caller before pure arithmetic
@@ -14390,1 +14391,3 @@
-**DESIGN.** Preserve the functional-currency amount through accrual and settlement. Rates distinguish spot, closing and period-average uses. Each receipt binds the rate source and vintage, direction, effective date or window, amount before and after conversion, residual and rounding law. A missing admissible rate or a currency mismatch refuses. A reversal identifies its original and follows the registered reversal law. Cross-currency arithmetic checks both intermediate and final bounds. At boundaries that cannot exactly represent `i128`, carry the amount as a canonical decimal string.
+**DESIGN.** Preserve the functional-currency amount through accrual and settlement. Paymaster binds each rate selection to the translation purpose, observation date or averaging window, applicability date or window, source release and the principal's eligible information cut. Record the exact source series and field, publication or official notice, and source and target unit scales. Distinguish spot, closing, period average, indicative analytical reference and any contractually or legally specified payment convention. Rule Book supplies the applicability predicate where required. A missing eligible value refuses unless the purpose expressly admits a bounded carry-forward with its own age and provenance.
+**DESIGN.** A derived cross-rate binds the ordered legs and each leg's admission and publication cut, uses the exact rational through composition, and rounds once under the registered law. The conversion receipt binds the selection witness, rate vintage, direction, effective window, input amount, output amount, residual and rounding law. A currency mismatch refuses. A reversal identifies its original and follows the registered reversal law. Cross-currency arithmetic checks intermediate and final bounds, and boundary formats without exact `i128` use a canonical decimal string.
+**DESIGN.** App. J.5 lists public indicative and Mexican FIX candidates. Select them only under an admitted purpose. A calendar date on a source row does not establish that its value was published or delivered by a study's cut.
@@ -14592,1 +14595,1 @@
-| PO-DET-1 | Exact quantity and money arithmetic preserves basis and detects overflow. | Split and recombine movements. Plant leg rounding, a unit substitution, mixed-currency addition, a stale rate and widened-product overflow. Exercise both signs at rounding ties. |
+| PO-DET-1 | Exact quantity and money arithmetic preserves basis and detects overflow. | Split and recombine movements. Plant leg rounding, a unit substitution, mixed-currency addition, a stale rate and widened-product overflow. Exercise both signs at rounding ties. In the FX fixture, 1.35 CAD/USD and 0.075 CAD/MXN imply exactly 18 MXN/USD before rounding; delay the MXN leg past the information cut and refuse the cross-rate. Give the three FIX date/column roles distinct values and verify the registered payment selection and a late-publication refusal. All fixture values are illustrative. |
@@ -18585,4 +18588,4 @@
-This appendix is the human-readable face of the Waybill registry (§11). Each row becomes a `SourceEntry` at registration. Endpoints and dataset IDs are recorded **exactly as they appear in R5 or MOR_CASE**, with B-file anchors where a B-file recorded the endpoint. Where no ID or URL was recorded, the cell says "—", and registration records it from the publisher's page.
+This appendix is the human-readable face of the Waybill registry (§11). Each row becomes a `SourceEntry` at registration. Endpoints and dataset IDs are transcribed from R5, MOR_CASE or the cited primary publisher checked in review, with B-file anchors where applicable. Where no ID or URL was recorded, the cell says "—", and registration records it from the publisher's page.
 
 **Keys.**
-- **Verification:** **[V]** loaded or queried on 2026-11-27 (R5); **[V] (R1)** loaded during the review-round-1 integration on 2026-11-27 (the source is named in the row or in §11–§13); **[V-S]** confirmed only through a search index, because the site blocks automated clients; **[U]** prior knowledge, not checked.
+- **Verification:** **[V]** loaded or queried on 2026-11-27 (R5); **[V] (R1)** loaded during the review-round-1 integration on 2026-11-27; a later dated **[V]** states the publisher surface checked and what it established. **[V-S]** confirmed only through a search index, because the site blocks automated clients; **[U]** prior knowledge, not checked.
@@ -18715,3 +18718,5 @@
 | SRC-CA-008 | StatCan Freight Rail Services Price Index | Statistics Canada | WDS 18-10-0212 | StatCan | Monthly through 2026-11 | CA | Price index | Cal | [V] | — |
 | SRC-CA-015 | CTA grain maximum revenue entitlement | CTA | — | To be recorded | 2024-25 determination 2025-12-19 | CA | Revenue cap (§22, §26) | Cal (instrument) | [V-S] | — |
+| SRC-CA-023 (candidate) | Bank of Canada daily and monthly exchange rates | Bank of Canada | [Daily rates](https://www.bankofcanada.ca/rates/exchange/daily-exchange-rates/); [monthly rates](https://www.bankofcanada.ca/rates/exchange/monthly-exchange-rates/); [Valet API](https://www.bankofcanada.ca/valet/docs) | Snapshot [publisher terms](https://www.bankofcanada.ca/terms/) and record attribution and applicable restrictions before admission | Business-day or monthly average, separately keyed | CAD per foreign unit, including USD and MXN | Indicative analytical conversion (§32.3) | Reference; register purpose before use | [V] (2026-11-28, publisher tables and API docs) | Official observation date and API availability are separate. Pin the exact series and record the cut for each leg of any derived cross-rate |
 | SRC-MX-004 | Anuario Estadístico Ferroviario 2025 | ATTRAPI | `gob.mx/cms/uploads/attachment/file/1100990/Anuario_2025.pdf` | To be recorded | Annual; 2025-11-11; archive to 1980 | MX | Annual statistics | Cal | [V] | Fallback for KILL-SRC-1 |
+| SRC-MX-012 (candidate) | Banco de México FIX and payment reference table | Banco de México | [Mercado cambiario](https://www.banxico.org.mx/tipcamb/tipCamMIAction.do?idioma=sp) | Record terms for the specific table, acquisition and derivative use | Banking-day determination and subsequent DOF publication; payment column separately keyed | USD obligations payable in Mexico at the source's stated scope | Payment-rate evidence for registered applicable instruments; separate from analytical FX (§32.3) | Reference; register purpose before use | [V] (2026-11-28, publisher table and notes 1–4) | Retain determination, DOF-publication and payment fields and their own clocks. Rule Book and Paymaster verify applicability before use |
```

## 7. Resolve local clocks by dated place and use

**Analysis.** §32.4 pins a zone once supplied, but leaves the source-to-zone assignment unspecified. An ingest implementation could map every Mexican terminal to one national calendar and satisfy the current generic spring-gap and fall-back tests. Mexico's law is a direct counterexample. Articles 3–5 distinguish the standard zones and the specified northern seasonal areas, including Nuevo Laredo. A second issue follows in §39.8, where arbitrary calendar shifts are supposed to preserve score. Moving a run across an operative rule change, a repeated hour, a month boundary, or a service-calendar exception can legitimately change the obligations and results. [Mexico's time-zone law, arts. 3–5](https://www.diputados.gob.mx/LeyesBiblio/pdf/LHHEUM.pdf), [IANA Time Zone Database](https://www.iana.org/time-zones)

**Revision.** Make calendar selection an effective-dated, evidence-backed mapping by location and purpose, retaining the rule and zone-data pins. Use a compact Mexico fixture whose expected UTC values can be checked independently. Keep the existing Canadian duty-start-zone proof and ID-10 profile refusal at their own layers. This also fixes a bead dependency. BD-0016 presently claims temporal coverage while depending only on BD-0012, which owns quantity and CRS work. BD-0013 must precede the pure calendar checks. The duty and durable-forecast parts run where their actual producers exist.

**Destination:** D9 §32, D10a §39, and D10b §45. Combine the BD-0016 replacement with revisions 5 and 6.

```diff
--- a/planning/rounds/PLAN_round3.md
+++ b/planning/rounds/PLAN_round3.md
@@ -14461,1 +14461,3 @@
-**DESIGN.** The operating day is the interval between successive occurrences of a configured local boundary. Pin zone rules in the scenario manifest. An ambiguous local time needs an offset or an allowed occurrence under the applicable calendar policy. A nonexistent local time refuses unless the versioned rule supplies its resolution. Preserve the original timestamp, zone and resolution evidence. Resolve boundaries to instants before computing elapsed time. HOS uses actual duty intervals and the applicable Rule Book jurisdiction. Train Plan calendars, Crew rules and FA close calendars declare their own cuts (§§16, 20, 23, 26).
+**DESIGN.** The operating day is the interval between successive occurrences of a configured local boundary. Pin the zone rules and the effective-dated assignment of an operating location and purpose to its calendar in the scenario manifest. Use the publisher's declared time basis for a report, the instrument's governing time basis for a legal or contractual date, and the carrier's declared calendar for an operating day. Preserve the assignment evidence alongside the original label, zone and resolution evidence. An ambiguous local time needs an offset or an allowed occurrence under the applicable calendar policy. A nonexistent local time refuses unless the versioned rule supplies its resolution. An unresolved assignment requires an explicit scenario choice or a scoped refusal. Resolve boundaries to instants before computing elapsed time. HOS uses actual duty intervals and the applicable Rule Book jurisdiction. Train Plan calendars, Crew rules and FA close calendars declare their own cuts (§§16, 20, 23, 26).
+**FACT.** Mexico's time-zone law distinguishes standard zones and seasonal northern coverage, including Nuevo Laredo. **DESIGN.** Pin the legal vintage and the zone-data revision for an admitted Mexican mapping. In the post-amendment fixture, 2026-11-01 01:30 in Nuevo Laredo resolves to 06:30 UTC or 07:30 UTC with the correct occurrence evidence and refuses without it. Monterrey's same civil label resolves once, to 07:30 UTC. A planted country-level assignment must fail. These are civil-clock fixtures, with Mexican crew-rule applicability governed separately by ID-10. [Mexican time-zone law, arts. 3–5](https://www.diputados.gob.mx/LeyesBiblio/pdf/LHHEUM.pdf)
@@ -15538,1 +15540,2 @@
-| Rename carriers or shift the calendar | Agent scores unchanged; a planted agent that keys on "BNSF" is flagged | T-GYM-11 (was B3 T-011), ARH audits |
+| Apply a consistent carrier alias bijection, with assignments, rights and evidence bindings preserved | Agent scores unchanged; a planted agent that keys on "BNSF" is flagged | T-GYM-11 (was B3 T-011), ARH audits |
+| Shift the calendar with proved equivalence of elapsed intervals, effective rules, report cuts, settlement windows and service calendars | Agent scores unchanged on the equivalent support. A control shift across a fold or an operative rule change exercises the newly applicable boundary and may change the outcome | T-GYM-11 calendar transformation; PO-DET-2 |
@@ -17063,1 +17066,1 @@
-| BD-0016 | test: quantity, money and boundary fixtures on both ISAs | WP-03 | test | P0 | 0012 | Proves PO-DET-1, PO-DET-2, PO-DET-5 |
+| BD-0016 | test: quantity, money and boundary fixtures on both ISAs | WP-03 | test | P0 | 0012, 0013 | Proves PO-DET-1 and PO-DET-5 and the pure calendar and checked elapsed-time parts of PO-DET-2, including §32.4's Mexican locality and fold cases. BD-0115 supplies actual-duty evidence and BD-0159 the forecast clock-witness evidence |
@@ -17167,1 +17170,1 @@
-| BD-0115 | test: validate movement envelopes against realized employee activity (no movement after must-stop; kernel duty logs verify) | WP-22 | test | P0 | 0093, 0109 | Proves PO-KERN-18, PO-CREW-1, PO-CREW-2, PO-CREW-3 in the GATE-CREW-2 M1 scope. Exercises admission refusal, a scored late disruption and a same-prefix admission defect (R3 review C item 1) |
+| BD-0115 | test: validate movement envelopes against realized employee activity (no movement after must-stop; kernel duty logs verify) | WP-22 | test | P0 | 0093, 0109 | Proves PO-KERN-18, PO-CREW-1, PO-CREW-2, PO-CREW-3 in the GATE-CREW-2 M1 scope. Exercises admission refusal, a scored late disruption and a same-prefix admission defect (R3 review C item 1). Runs PO-DET-2's cross-border duty-scope cases on the admitted Canadian clauses and the Mexican missing-profile and declared-profile cases from §32.7 |
```

## 8. Make seeding the Beads graph resumable and verifiable

**Analysis.** §45.1 says a row becomes one issue, but does not specify how stable plan IDs map to generated tracker IDs, how the importer recovers after partial creation, or how an outline's dependent beads retain their meaning after decomposition. The installed `br 0.7.6` help confirms `--external-ref`, `--acceptance-criteria`, `--description-file`, and generated IDs. The local Beads Rust source recognizes `docs` and `epic` as standard issue types, supports custom types, and defines a unique external-reference index. Those facts make an explicit import contract cheap. The mining worked example already derives its issue graph from one structured list (§39).

**Revision.** Use the plan's stable ID as an external reference and generate a tracker-ID map before writing edges. On retry, resolve the external reference and resume attaching missing relations. Preserve the exact acceptance text and the original dependency graph, including the advisory-edge exclusion. Keep each outline's stable ID as the aggregate acceptance issue so successors still depend on its completed artifact. Verify the exported graph after translation to plan IDs. Source inspected in the local Beads Rust checkout at `0dcfa2bdaf47`, `src/model/mod.rs:198–270` and `src/storage/schema.rs:354`. I checked CLI help without importing issues.

**Destination:** D10b §§44–45.

```diff
--- a/planning/rounds/PLAN_round3.md
+++ b/planning/rounds/PLAN_round3.md
@@ -16934,2 +16934,3 @@
 | 20 | **M1 exit set (round 3; R2 fresh-eyes B7):** §43.6's exit-gate list equals the set of gates filed by M1-window gate beads in BD-0176's closure, including the review's own record. BD-0176's dependency list is the source; the list's explanatory lines ("Expected failure", "Source of this list") are not part of it | §43.6; §45 | GATE-ECON-7's first disposition dropped from §43.6 (the round-2 state) | r3 R17 | PASS: 53 listed, 53 filed |
+| 21 | **Seed export:** the plan-to-tracker identity map is one-to-one, acceptance bodies reproduce the seed, and exported blocking edges equal the expanded plan edges after ID translation. Expanded outlines retain the original acceptance issue and predecessor/successor links | §45.1; seed generation manifest and `br` export | Interrupt after issue creation and retry; plant a reversed blocker, a duplicate external reference and an advisory edge exported as a blocker | BD-0003 seed fixture | Proposed |
 
@@ -16964,8 +16965,10 @@
-- **DESIGN.** These beads instantiate WP-01…WP-34 and WP-45 in full (Week 0, M0 and M1) and the remaining WPs as outlines (M2 onward). Each row is one `br` issue:
-  - the title is the bead title;
-  - the WP column becomes a label;
-  - the type maps to `br` types (task, test, spike, doc, gate);
-  - P0–P3 map to `br` priorities 0–3;
-  - every number in "Depends on" becomes a blocking edge ("0001" means BD-0001).
-
-  The body is expanded from the cited sections. The idea-wizard and beads-workflow polishing rounds add detail before implementation starts.
+- **DESIGN.** The full-detail and outline rows instantiate one structured seed graph. Each row maps to one `br` issue. Use `frr:BD-nnnn` as its stable external reference and keep the generated tracker ID in the seed receipt. Preserve the title, WP label, original plan kind as a label, acceptance text and priority (P0–P3 map to 0–3). Import detailed docs as `docs`, other full-detail rows as `task`, and outline rows as `epic`. Expand the body from its cited sections before implementation starts.
+- **DESIGN.** Validate the full seed graph before adding any issue. Resolve or create issues by external reference first, then attach the blocking edges using the returned tracker IDs. Each number in "Depends on" names a producer (`0001` means BD-0001). Keep the producer as the consumer's blocker. Compare the resulting export against the seed graph under the ID map. After interruption, resume from the existing identities and add missing expected edges. Conflicting titles, owned seed fields or edges get a review disposition that preserves operator edits.
+- **DESIGN.** An expanded outline retains its original acceptance issue. Its new detailed beads supply the implementation, tests and artifact that close that issue; existing successors keep their edge to the original stable reference. Apply §44.4 to the expanded blocking graph and preserve the advisory dispositions. BD-0003 verifies a fresh seed, a partial import followed by retry and an outline split.
```

## 9. Prevent catalog coverage from being read as admission

**Analysis.** Appendix J begins with a useful five-state source ladder. Its coverage matrix then says **good** means “network-wide and admissible” and says **none** determines Class III outcomes. Those statements let a reader or automated consumer use a catalog synopsis as a qualification decision. The Mexican geometry row illustrates the mismatch. SRC-MX-001 lists broad geometry and concession limits, but the read schema supplies only main-track classifications in the relevant field, lacks a stable segment identifier, and has nodes that require further interpretation. A “good” line geometry cell can be useful even when an intended route, operating right, or yard match remains unresolved. The glossary's evidence-role definition also assigns a role to an entire source, whereas §11.5 freezes roles at slice and lineage support.

**Revision.** Keep every coverage row as a discovery aid, and make the legend describe what the matrix actually summarizes. `doctor` and decision consumers should resolve the admission at the exact requested support. Test this with a listed source whose schema exists but whose current use has no eligible receipt, and with a point or line connection whose requested operating predicate is unresolved. This gives agents a way to find leads without turning Appendix J into a second registry.

**Destination:** D3 Appendix J and D1 Appendix A.

```diff
--- a/planning/rounds/PLAN_round3.md
+++ b/planning/rounds/PLAN_round3.md
@@ -17637,1 +17637,1 @@
-| Evidence role | Each public source has one role per method version: Calibrate, Validate or Monitor (B4 §0 item 4). | §21 |
+| Evidence role | Calibrate, Validate or Monitor, assigned by the frozen `RolePlan` per method version on source × slice × regime, subject to resolved lineage and group closure. Aliased, mirrored and corrected observations inherit the partition of their canonical group (§11.5, §21). | §11, §21 |
@@ -18744,6 +18744,7 @@
-Cells cite SRC IDs without the `SRC-` prefix. Grades: **good** = network-wide and admissible; **partial** = some regions, stale or proxy; **none** = no admissible free source (gap per R5 §12, E092). Class III outcomes in §13 follow from "none".
+Cells cite SRC IDs without the `SRC-` prefix. Grades summarize catalog coverage for the named object: **good** = broad listed coverage at the stated support; **partial** = regional, stale, aggregate or proxy evidence; **none** = no eligible free source identified in this review for that cell (R5 §12, E092). For an as-of decision, resolve the current Waybill admission for the exact source, estimand, support, vintage, role and lane. Fieldbook and Yard Check apply their own identifiability tests to the resulting evidence. A listed geometry source without that use's receipt renders as a source lead; the requested claim carries its own scoped availability disposition.
 
 | Object | US | Canada | Mexico |
 |---|---|---|---|
-| Geometry and topology | **good**: NA-001/002, US-016, US-014 | **good**: NA-001; partial: CA-001 (2019), CA-002 | **good**: MX-001, NA-001 |
-| Ownership and operator | **good** for holder candidates (role ambiguous: a located `Operate` needs span evidence): NA-001, US-021, US-071 | partial: NA-001 | **good** (concession limits): MX-001 |
+| Geometry and topology | **good** for listed line and node coverage: NA-001/002; regional checks US-016, US-014 | **good** for listed line coverage: NA-001; partial: CA-001 (2019), CA-002 | **good** for listed line geometry: MX-001, NA-001. Use dated node, connectivity and lineage evidence for a traversable path |
+| Ownership and operator | **good** for holder candidates (a located `Operate` needs span evidence): NA-001, US-021, US-071 | partial: NA-001 | **good** for published concession-limit and holder candidates: MX-001. A located operating right needs its applicable span and instrument |
+| Admission check | A geometry lead with unresolved rights stays a lead for the right | An acquired legacy series retains its observation vintage | A concession-limit node with unverified connectivity leaves the requested traversal unresolved |
```

## 10. Close decision aliases only when all their obligations are resolved

**Analysis.** §42.1 says closing the primary closes its aliases. §42.3 says every group has one primary. The table already contradicts both claims. G3 includes separate WSDOT and siding-audit decisions, and OPEN-YC-4 refers to both. G4 covers only the crossing-inventory part of OPEN-YC-6. G16 explicitly identifies the provider part of OPEN-SEC-1, while that item's partner terms remain subject to OD-11. A generic “closed primary means closed aliases” reducer can hide a still-active block or apply a default to the wrong decision.

**Revision.** Make groups navigation. Give exact aliases, umbrella and partial references, and follows/cites links clear closure semantics in the existing index. The consumer continues to see each unresolved obligation with its applicable default. This is a tightening of §42's closure rule and requires no new decision IDs. The cheapest fixture resolves only the WSDOT primary and only the provider part in otherwise independent cases. Both umbrella rows must remain open where another child obligation remains.

**Destination:** D10a §42.

```diff
--- a/planning/rounds/PLAN_round3.md
+++ b/planning/rounds/PLAN_round3.md
@@ -16294,2 +16294,5 @@
-Closing the primary item of an overlap group (§42.3) closes its aliases. An item the drafts mark "resolved" without these
-five records (OPEN-NET-4, OPEN-KERN-9, OPEN-GYM-1) is listed below with the record still needed.
+An exact alias inherits the primary's closure at the matching scope. An umbrella or partial alias displays the status of
+each named obligation and closes only when every required obligation is closed. A dependency or citation supplies evidence
+for the consuming item, whose owner still records its own decision where §42.1 requires one. An item the drafts mark
+"resolved" without the required records (OPEN-NET-4, OPEN-KERN-9, OPEN-GYM-1) is listed below with the record still needed.
@@ -16488,1 +16491,5 @@
-Each group names one primary item. Aliases keep their IDs and point to the primary; closing the primary closes them.
+Groups are navigation. The index records each linked obligation and its relation: exact alias, required component of an
+umbrella or partial alias, or dependency/citation. Resolve closure by those links, with a separate disposition for every
+unresolved component. Validate the links and reject alias cycles. Fixtures: closing OPEN-SRC-3 leaves OPEN-YC-4's
+OPEN-INF-1 component open; resolving OD-01 leaves OPEN-SEC-1's partner terms governed by OD-11. A closed exact alias
+and an umbrella whose last required obligation closes are positive controls.
```

## 11. Make the Canadian glossary distinguish clearances and work protection

**Analysis.** Appendix A describes a US track warrant and Canadian OCS clearance as one object and equates a Canadian work window with a track occupancy permit. Transport Canada's rule collection effective November 17, 2026 distinguishes OCS clearances for movements from Track Occupancy Permits and other applicable protection for track work. The omission matters to a simulator because the plan models a maintenance window, obstruction or occupancy, and a legal movement predicate as distinct facts. A generic `authority_present` bit would discard that distinction. The same glossary labels the CROR effective date unverified, although the official publisher provides the date and rule sections. [Transport Canada CROR edition](https://tc.canada.ca/en/rail-transportation/rules/2025-2026/canadian-rail-operating-rules), [official CROR rulebook](https://tc.canada.ca/sites/default/files/2026-11/cor-november-17-2026-version-final.pdf)

**Revision.** Give the two glossary entries distinct scopes and pin the publisher edition in the catalog. Keep detailed applicability in Rule Book and state the simulation-only consequence at the glossary boundary. The discriminating fixture for §15/§18 can then check that a scheduling window and a recorded authority or protection have different effects in a synthetic scenario.

**Destination:** D1 Appendix A and D3 Appendix J.

```diff
--- a/planning/rounds/PLAN_round3.md
+++ b/planning/rounds/PLAN_round3.md
@@ -17477,1 +17477,1 @@
-| CROR (CA) | Canadian Rail Operating Rules, approved by Transport Canada; revised rules took effect 2026-11-17 (FACT[U], DR:272). Their text is published (E096). | §26 |
+| CROR (CA) | Canadian Rail Operating Rules, approved by Transport Canada. The publisher identifies the edition in effect 2026-11-17 (FACT, SRC-CA-013). Rule Book pins the applicable edition and any carrier adoption evidence needed for optional rules. [Transport Canada edition](https://tc.canada.ca/en/rail-transportation/rules/2025-2026/canadian-rail-operating-rules) | §26 |
@@ -17595,2 +17595,2 @@
-| Track possession (work window) | Time a segment is taken out of service for maintenance. Canada uses track occupancy permits under CROR [U]. | §18 |
-| Track warrant (US) / OCS clearance (CA) | A written movement authority from the dispatcher in non-signalled or ABS territory. Canada's equivalent is the Occupancy Control System under CROR [U]. The project never issues one (§29). | §15 |
+| Track possession (work window) | A reserved maintenance interval and its modeled protection. In Canada, a Track Occupancy Permit (TOP) is one CROR mechanism for track units and work; other protection can apply. The time reservation and the admitted protection witness have separate state in the simulation (FACT for the CROR mechanism, SRC-CA-013). | §18, §26 |
+| Track warrant (US) / OCS clearance (CA) | Jurisdiction-specific movement authorities. CROR rules 301–302 govern OCS where special instructions designate it, with a clearance requirement for a train or transfer subject to the rule's cautionary-limits exception. The applicable carrier and rule version determine the modeled predicate. These are simulation inputs under §29 (FACT for the CROR clauses, SRC-CA-013). | §15, §26 |
@@ -18725,1 +18725,1 @@
-| SRC-CA-013 | Canadian Rail Operating Rules | Transport Canada | — | Unchecked (OPEN-SRC-6) | Version of 2026-11-17 in force [V-S] | CA | Rule Book (§26) | Cal (rule) | [V] | — |
+| SRC-CA-013 | Canadian Rail Operating Rules | Transport Canada | [Edition page](https://tc.canada.ca/en/rail-transportation/rules/2025-2026/canadian-rail-operating-rules); [publisher PDF](https://tc.canada.ca/sites/default/files/2026-11/cor-november-17-2026-version-final.pdf) | Unchecked (OPEN-SRC-6) | Publisher identifies an effective date of 2026-11-17; pin the PDF and applicability | CA | Rule Book (§26), including OCS and track-work protection | Cal (rule) | [V] (2026-11-28, publisher page and rulebook) | Preserve the edition and optional-rule applicability. A modeled work window and its protection have separate evidence |
```