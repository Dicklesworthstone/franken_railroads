# R2 integration log: I5 (Part IV §27–§31)

- **Integrator:** I5, review round 2.
- **Review integrated:** `planning/rounds/R2_review_E.md` (10 items, Part IV §27–§31).
- **Validation reports applied (D8 items only):** `planning/rounds/R1_validation_fresh_eyes.md` (§1.3, §2 J6, §4 fixes 3, 4, 5, 7 and 9, as relayed by the coordinator) and `planning/rounds/VALIDATION_round1.md` (D8 residuals).
- **Only file edited:** `planning/drafts/D8_partIV_gym_agent.md`, edited in place with the Edit tool.
- **Binding context read:** PLAN_SPINE, B8, MOR_FOLD_IN (MF-1…18) and INTEGRATION_DECISIONS (ID-1…57). ID-52 is read as the hours-of-service ruling only, and the `frr-plan` split as ID-57.
- **Previous round:** stays consistent with `R1_integration_I5.md`. In particular, the round-1 OD-01 fail-closed proposal is now recorded as confirmed by ID-50.

**Result**

| Decision | Count | Items |
|---|---|---|
| Wholeheartedly agree | 9 | E-1, E-2, E-3, E-4, E-5, E-6, E-7, E-9, E-10 |
| Somewhat agree | 1 | E-8 |
| Disagree | 0 | — |

**Binding decisions.** No binding decision is reversed, and there is no proposed binding change this round (§3). Every item strengthens a design that B8, MF or ID already require: CF-02, C-B3-02, ID-49 α spending, MF-12/ID-50, ID-40 and ID-57.

**Integrity checks, run after the last edit.** Script: `scratchpad/i5r2/integrity.py`, compared against PLAN_round1's Part IV slice.
- **Headings:** all 92 headings of PLAN_round1's Part IV are still in D8, and no heading was added.
- **IDs:** every ID token in that slice is still present, with 0 missing. Covered families: PO, GATE, KILL, OPEN, GB, A, T, OD, RC, FX, F, ARH, TASK, S, ID, MF, CF, C, E, BD, WP, NS, DH, INV, ADR, AP and OB.
- **New IDs:** no PO, GATE, KILL, OPEN, GB, A or T ID was added or retired, and no retired ID was reused. The checker reports 47 "new" tokens, but none is a new plan ID:
  - most are drafter-note tokens that PLAN_round1 strips;
  - the rest are references to existing IDs (ID-29, ID-50, ID-54, ID-57, PO-ECON-2, PO-MICRO-4, OPEN-MICRO-4, INV-QUAL-02…04).
- **Size:** D8 grew from 2,306 to 2,573 lines, mostly from the referenced-types tables and the new DESIGN paragraphs. ID-18 accepts the length.
- **Code fences:** balanced (50).
- **Changed lines:** every round-1 line that changed was changed deliberately, and all 86 were reviewed by diff (`scratchpad/i5r2/removed.py`). Wherever a sentence was rewritten, its content was carried into the new text or kept as a "was" note.

---

## 1. Review E: item-by-item decisions

| Review | Item | Decision | What changed (D8 section) | Reason |
|---|---|---|---|---|
| R2_review_E | 1 · Actor sessions after a private stop | Wholeheartedly agree | **§27.5:** S-2 rewritten (actor-facing returns only; a private stop never completes an actor step or job). **§27.6:** rule 4 split into three sub-bullets: the actor session keeps running before disclosure; every actor-visible channel is accounted for; closure ranks ahead of the cap at one boundary. The new **Delayed-closure fixture** sits in the Twin-A/B battery. **§27.8 `WorldStep`:** `terminated`, `truncated`, `invalid`, `needs_reset` and `trainer` are replaced by `end: ActorEpisodeEnd` (Running \| Closed \| Truncated(AuthorizedCutoff)) plus a crate-private `EvaluatorStepSignals {invalid, trainer, termination}`. `ClosureStatus::Pending` now requires derivability on both twins. **§27.12:** annex `terminated`/`truncated` derive from `ActorEpisodeEnd`. **§27.17:** PO-GYM-8, PO-GYM-12 and GATE-GYM-7 gain the delayed-closure fixture and its plants | The round-1 text let the stopped twin alone show `Pending`, or hold answers that its twin accepted. Either difference is itself the disclosure. Keeping the actor lifecycle and freezing only truth is the smallest design that keeps CF-02 true. Kept from round 1: "never refuses in a way that reveals the stop", the immediate-release exception and the PO-GYM-8 ineligibility rule. The `invalid` comment (robotics E-4) moved, unchanged, into the evaluator type |
| R2_review_E | 2 · Rate and freshness at the send boundary | Wholeheartedly agree | **§29.7:** step 6 rewritten (preflight heads compared at admission; a prospective rate count including this use, recorded in the same commit; connector I/O kept outside the transaction). New **"DESIGN · Limit changes and recovery"** paragraph (logical-admission counting, no refund on ambiguity, cap decrease → suspension, isolating fixture). **§29.6:** `CapRow` gains `rate_windows` and `suspended`; new `RateWindow` and `IntendedCap`; the `begin_send` doc comment names it the linearization point. **§29.10:** FACT extended with `window_secs`/`window_use_count` and the `<=` semantics of `MaxUses`/`RateLimit`; the rate row now names the release writer; the single-use row notes that the nonce ledger, not `MaxUses`, enforces single use. **§29.11** invariant 1 extended. **§29.16:** PO-AUTH-8 and PO-AUTH-9 extended. Every round-1 verification element is kept, and the reviewer's additions are appended | Verified in asupersync source: `VerificationContext` carries `window_secs` and `window_use_count` (`macaroon.rs:1688–1706`). `MaxUses` passes on `use_count <= max` (`:2237–2240`) and `RateLimit` on `window_use_count <= max_count` (`:2254–2269`). Neither reserves anything, so two concurrent preflights can both pass on the last slot. The fix sits at the existing single-writer linearization point |
| R2_review_E | 3 · Executable statistical reference | Wholeheartedly agree | **§28.8:** step 1 now binds the `QualificationProgram` fields and the preanalysis at α_i. New **"DESIGN · The default decision test: a fixed-sample reference"** (`hoeffding-fixed/1`: cluster statistic, range, rule, failures, scope) and **"DESIGN · Requirement and risk endpoints"** paragraphs. **§28.12:** T-GYM-9 gains the non-inferiority null at the margin. **§28.15:** PO-ARENA-1 verification extended. **§28.14:** GB-ARENA-1's assumption line says the card sizes studies only | Hoeffding (1963) checked: for independent summands bounded in [L, U], P(mean − μ ≥ t) ≤ exp(−2nt²/(U−L)²), so the stated threshold controls level α_i at a single look. Arithmetic checked: 1 − 0.025^(1/368) = 0.00997 < 1% and 1 − 0.025^(1/367) = 0.01000, so 368 is the least n. This also answers fresh-eyes §1.3 #1 (no default test) |
| R2_review_E | 4 · Masks, previews and batches on the recipient's cut | Wholeheartedly agree | **§27.8:** `BeliefTwin` gains `cut(scope, rev) -> BeliefCut`; `view` and `sample` take the cut; `sample` returns `WeightedParticleInit`. `rev(who)` and every original comment are kept. `legal_visible` and `ParticleWorld` construction move to `frr-gym` on the same cut. A note says the belief-side `AuthorityView` (D5's `DispatcherView`) is implemented in `frr-gym` over a `BeliefCut`. **§27.6:** rules 2 and 5 reference the cut. **§27.9:** batching partitioned by schema, artifact, feedback scope, lane and audience (the `pending_by_kind` doc comment too). **§27.17:** PO-GYM-14 extended | §35.2 grants `gym → belief` only. The round-1 trait put `frr-gym::DecisionPoint` into `frr-belief`, a reverse edge, and left `sample` unscoped, so a pooled posterior could leak one desk's report into another desk's preview. Batches may reuse an invocation but never widen read scope |
| R2_review_E | 5 · Dispatch territory by method of control | Wholeheartedly agree | **§27.7:** the two dispatch rows become three (indications; authority and crew reports; yard and non-main-track reports). A new **"DESIGN · Territory is a method of control"** paragraph and a dated **FACT** block follow the complete table, after the Regulator-notices row, as the reviewer's layout note asks. This also removes "control points", which collided with the Part IV CP abbreviation. **§28.3:** new **Method-of-control fixtures** paragraph | Verified (2026-11-27, Transport Canada pages modified 2026-11-17): CROR OCS 303(b) (multiple trains within ABS limits with two-block protection), 310(a) (overlapping work authorities) and Rule 105/105(c) (non-main track, non-signalled sidings). 49 CFR §218.35 yard limits and its block-signal case were read via LII. Mexico Reglamento arts. 95 (three control systems) and 99 were read at SIDOF note 5448475. Limits are listed in §4. The "withhold and record a coverage limit, never a violation" rule keeps capacity modelling honest |
| R2_review_E | 6 · Evidence bound to semantics and promotion scope | Wholeheartedly agree | **§28.7:** `TaskProgram.semantics: TaskSemanticsRef` plus a `TaskSemantics` struct; `CampaignRequest.execution: ExecutionManifestRef`. `Receipt` (evaluator custody) is split from `QualificationSummary` (actor). `Receipt` gains request/roster commit refs (§14.4), `scope: PromotionScope` and the full `units: ComputeLedger`, so the round-1 full ledger is not lost. **§28.8:** step 5 rewritten (summary only; identity tests). **§28.11 / §29.12:** interface rows updated. **§29.8:** R0→R1 row binds scope, plus a new "Promotion scope is checked by the consumer" paragraph. **§28.15:** PO-ARENA-6 gains the summary-only read rule; GATE-ARENA-3 gains the identity mutations. **§31.8:** long calls return `QualificationSummary` | A `Promoted` receipt must not cover two materially different experiments, and an actor must not read dispositions that the protocol says it never receives. Using §14.4's existing roster and seed commitments avoids a second sealing protocol. The consumer-side scope check enforces CF-05 and the per-desk rung |
| R2_review_E | 7 · Bilateral interchange as a legitimate path | Wholeheartedly agree | **§27.10:** M1 exit gains the **Interchange control** bullet (custody before agreement condition, delayed acknowledgement, cutoff, duplicate). **§27.11:** mirror bullet narrowed to "general competitor intelligence" (its **Why** and the B5 reversal-cost sentence kept); new **Bilateral facts** bullet; **Interchange economics** rewritten with distinct identities, keeping car hire B5:700, divisions and the `frr-ledger` stream. **§27.17:** PO-GYM-15 rewritten with the two-direction T-012a test, keeping RC-303, the planted contract-rate leak and ARH-01 | Checked: §16.9 (D5:1541) has the `Offered`/`Delivered`/`Received` states, and §23 (D7:653–656) has `Recognized`/`CashMoved`/`NonCashResolution`. The round-1 PO demanded public-mirror-only mediation, which would reject a legitimate partial acceptance or missed cutoff. The confidentiality obligation is causal, not channel-exclusive |
| R2_review_E | 8 · Executable contract for model-authored policies | Somewhat agree | **§30.1:** the "One artifact" bullet covers policy registry versions, executable OR configs and allowed plan ranges; plan updates inside them are episode state. **§30.5:** new **"DESIGN · Model-authored policies are typed patches"** paragraph. **§30.10:** `PolicyPatch`, `ParamChange` and `PatchScope` structs. **§28.7:** `ArtifactManifest` gains `policy_registry`, `plan_ranges` and `thresholds`. **GB-AGENT-2:** Substituted rewritten (keeping the round-0 figures and the "monthly" provenance), a short Interface line added, and the Intuition merged (old + new); Assumptions and Falsifier now name patches and use paired noise. **§30.17:** PO-AGENT-2 extended. **§27.4 / §30.2 / §30.7:** wording updated | The substance is adopted in full. Two deviations: (a) the reviewer placed a "DESIGN · Authoring interface" paragraph inside GB-AGENT-2. A galaxy-brain card is illustrative, so the binding design went into §30.5 and the card points to it. (b) The reviewer replaced the card's intuition; the old intuition (the model is the author, scored like any policy) is kept and merged, because it is the card's claim |
| R2_review_E | 9 · Cab retries: bytes and current disclosure | Wholeheartedly agree | **§31.8:** the idempotency row gains compartment scope, outcome+receipt stored together (§33.3), durable disposition including in-progress, and `receipt_utf8` only when every stored field is still authorized. "So a lost reply never turns into a spurious RC-608" is kept. **§31.11:** sample replay line uses `receipt_utf8`. **§31.12:** `Envelope.replayed` comment, new `ReplayData` enum, `IdemKey` scope/store comment. **§31.17:** PO-CAB-6 extended, with the ownership-transfer lost-response test | Consistent with D9 §33.3 item 5 (D9:306): scope (principal, compartment, session, verb, key) and "returns the original outcome under current disclosure policy". A nested JSON object does not fix bytes, and byte equality cannot coexist with a narrowed disclosure. Typed string plus a status fallback resolves both |
| R2_review_E | 10 · Traction work and fuel in compatible units | Wholeheartedly agree | **§28.6:** ARH-04 row amended (round-0 wording kept as a "was" note). "The three railroad-specific audits" is renamed "Railroad-specific audit mechanics" and gains the **ARH-04, energy bounds** bullet with potency fixtures | PO-MICRO-4 verified at D5:1169 (work by tractive effort = Δ kinetic + Δ potential + resistance + braking). OPEN-MICRO-4 (fuel-rate card) is at D5:1209. Davis coefficients stay scenario data (ID-29). The round-0 check compared fuel units with joules, and netting elevation over a round trip could hide free propulsion on the climb |

---

## 2. Validation items

### 2.1 Fresh-eyes report (`R1_validation_fresh_eyes.md`), items relayed by the coordinator

| Source | Item | What changed (D8 section) | Note |
|---|---|---|---|
| §1.3 #1; fix 5 | Default decision test (PLAN_round1 10324, 10437) | §28.8: the fixed-sample reference `hoeffding-fixed/1` is the default unless a task registers a test with its own level argument; otherwise `StudyType::Engineering`, which cannot promote | Same text as E-3 |
| §1.3 #3, #4; fix 5 | GATE-ARENA-1 gain, cluster law, budget and adversary (10493) | §28.15 GATE-ARENA-1 gains **Fixture parameters**. Statistic level, normalized units: `D_j = δ_p + ε_j`, ε uniform on [−1, 1], [L, U] = [−2, 2], δ = 0; null δ_p = 0; power δ_p = 0.45, n = 200 per request, ≤ 10 requests (≤ 2,000 clusters), 1,000 campaigns. Expected power ≈ 0.95 at i = 1 and ≈ 0.99 within 10 (threshold 4·√(ln 40/400) ≈ 0.384). The scripted adversary is `adv-reselect/1`. The §40 text's ledger mutants (cluster reuse, restart, same-claim budget reset under a new `CampaignId`) were folded in so that the section text is complete | The power numbers were computed analytically (normal approximation to the mean of 200 uniforms); the gate recomputes them by simulation. δ_p = 0.45 was chosen over 0.5 because 0.5 gives power ≈ 1 at the first request, which would make the gate a weak potency check |
| §1.3 #6; fix 5 | Criteria for ARH-07/08/10/16/17 and "paired noise" (10209) | §28.6: new **Audit criteria** block. Paired noise is h = 1.96·s_Δ/√n (MF-18 convention). Perturbation flags fire on (a) a requirement verdict flip, (b) a ranking reversal, or (c) a paired change beyond paired noise and > 10% of \|ΔEV\| (TARGET). The invariance flags (ARH-16/17) keep the rule pack fixed; a deterministic artifact needs exact action-log equality after the inverse relabel or shift. A flag blocks promotion until resolved, and values may be tightened, never loosened, after results (§40.1) | The 10% materiality floor is a DESIGN default labelled TARGET; it stops trivially small but "significant" differences on huge n from raising flags |
| §1.3 #2; fix 3 | Missing types (`QualificationProgramRef`, `StudyType`, `ClaimText`, `DispositionCounts`, `Signature`, …) | §28.7: a Rust block defines `QualificationProgram`, `ClaimText`, `StudyType`, `DispositionCounts`, `Signature`, `ExecutionManifest`, `PromotionScope` and `QualDecision`. **Referenced-types tables** were added to §27.8, §28.7, §29.6, §30.10 (prose list) and §31.12, giving each type used in a sketch a one-line definition or its owner (`frr-core` typed ids and digests; §15 `World`/`EventKey`/`TruthView`/`LegalSet`; §7/§8 `EvidenceColour`/Claims; §11 `RefusalBasis`; §16 `PlanArtifact`; §24 `DecisionCard`; §32 `Tick`/`Money`) | A type sweep (`scratchpad/i5r2/types.py`) was rerun after the edits; every remaining sketch type is now defined in D8 or named in a table. `Signature.alg` is a registered algorithm id, not a hard-wired Ed25519, because no binding source picks the algorithm |
| §1.3 #5 | Unnamed persistence and key holder for the ledger | §28.7: one paragraph says the qualification ledger and signing key live in the separate qualification service profile (§31.4), which persists index, level, candidate and cluster reservation atomically through `frr-store` and `frr-runtime`, while `frr-arena` stays pure | Both crates exist in spine §8 |
| §1.3 #7; fix 2 (D8 part) | INV-QUAL-01…04 cited but never stated (10323) | §28.8: the four invariants are stated inline, quoted from the robotics plan (L13998–14003) | Read-only check of the robotics plan |
| §1.3 #9; fix 7 | `§23's PO-MONEY-2` (10210) | §28.6 ARH-06: now "§22's PO-ECON-2 (was B5 PO-MONEY-2; B8 §1.5)" | The old ID survives only inside a "was" note |
| §1.3 #9; fix 4 | GATE-ARENA-3 (10495 vs §40 13082) | §28.15: GATE-ARENA-3 is the **authoritative form**: s_Δ measured with ρ reported where defined (round 0's "ρ measured" kept as provenance), conservative sizing, the T-GYM-9 margin check and the identity mutations | I6 aligns §40 to it |
| fix 4 | GATE-GYM-5 (10014 vs §40 13084 and NS-1 at 887) | §27.17: ≤ 129.6 core-seconds per simulated year on a scheduled allocation, end to end, is the **sole pass criterion**. "≥ 10³ simulated years per hour at 36 ideal cores" is provenance only; years per hour, peak memory, overheads and campaign fit are reported without thresholds | I6 aligns §40, and D1 aligns NS-1 (§5) |
| §2 J6; fix 9 | Why the Python annex stays out of process (§27.12) | §27.12: new **"Why a process boundary"** bullet. It cites robotics ADR-CORTEX-02 (L12397, "without Python entering the core") and gives four reasons: one actor wall (Twin-A/B, the walls and GATE-CAB-2 cover the annex), no capability leak by address space, crash and resource isolation, and determinism and dependency hygiene. Cost: one socket round trip per batch (A-CAB-2) | |
| fix 9 | Why one asupersync package id per binary (§31.4) | §31.4: new **"Why one package id per binary"** paragraph: two semver-incompatible 0.x copies link as distinct crates (R4 §0 item 2), giving two runtimes with distinct `Cx`/`CapSet` types; this breaks one region tree (cancellation, budgets), one capability audit and one determinism story. Mining equivalent: INT-AS-001 criterion 9 (mining plan L7322), single `Cx` (L7931), CI gate (mining §27.5). It explains why `frr-mcp` is separate, and PO-CAB-11 points to the paragraph | |
| fix 8 (CP, D8 part) | CP undefined / collides with "control point" | §27.2: one sentence defines CP = confirmed-provisional in Part IV verdict tables. E-5 removed "control points" from §27.7 | The glossary entry at 14423 belongs to its owner (§5) |

### 2.2 `VALIDATION_round1.md` residuals in D8

| Residual | What changed | Note |
|---|---|---|
| MULTI-DEF F-02, F-03 (§28 and §30) | §30.11: the arm rows now read "F-02 (defined in §28.6) · That foil, run here at matched budget" and "F-03 (defined in §28.6) · That foil, used here only where computable" | One definition each, in §28.6 |
| ID-40 check, L10669 (§29.5 indeterminate) | Marked "receipt-based recovery against the target's records, the bookkeeping case (b) of ID-40" | Allowed use, now explicit |
| ID-40 check, L10782 (§29.7 intro) | Marked the same way. Step 7 heading and PO-AUTH-9 are marked too | |
| ID-40 check, L11421 (§31.6 exit 9) | Marked the same way | |

### 2.3 Unprompted fixes against binding rulings (no reviewer raised them)

| Ruling | What changed |
|---|---|
| ID-57 (`frr-plan` package split) | §30.4 step 4 now solves with `frr-plan-solve` and checks with `frr-plan`'s solver-free checker. §30.5 places `RollingMip` in `frr-plan-solve::dispatch` |
| ID-54 (conditional M5 gates) | §29.16 GATE-AUTH-4 is marked conditional: it needs M-P, gets a disposition at the M5 exit review and never blocks the exit |
| ID-50 (OD-01 fail closed) | §28.10 gains the ruling's "effect on ordinary development" clarification (recording the relationship field moves a row out of `undecided`). The drafter note now says the round-1 proposal was confirmed by ID-50 |
| ID-46/ID-47 spirit (§15 owns kernel type names) | `LegalGrants` → §15's `LegalSet` at all four D8 sites, with "was LegalGrants" kept. D5:454 defines `LegalSet` |
| MF-18 notation | The incremental terminal share `s_Δ = ΔTV*/ΔEV` (§28.4 item 5, ARH-22) collided with MF-18's `s_Δ` (the paired standard deviation, used in GB-ARENA-1 and the new paired-noise and GATE-ARENA-3 text). It is renamed `share_Δ`, with "(was `s_Δ`)" kept |

---

## 3. Proposed changes to binding decisions (for the operator)

None. No item in this round reverses B8, MF or ID.

Two adoptions extend a binding design without changing it, and the operator may want to know about them:
- E-1 changes what the actor sees between a private stop and its disclosure. In round 1, answers were held and closed as cancelled; now they close normally, with effects held privately. CF-02 and PO-GYM-8 are unchanged, and this is the reading that keeps them true.
- E-6 splits the Receipt into an evaluator-custody receipt and an actor summary. That matches the existing "receipt only" protocol and INV-QUAL-01.

---

## 4. What could not be verified

| Claim | Status in D8 |
|---|---|
| Mexico, Reglamento del Servicio Ferroviario arts. 95 and 99 | The text was read at SIDOF note 5448475. The review dates the decree 2016; I did not confirm the DOF publication date. I also did not verify whether these articles are current after the 2025 LRSF reforms. D8 states both limits, and §26 owns point-in-time applicability |
| 49 CFR §218.35 | eCFR redirected the automated fetch to unblock.federalregister.gov, so it was read on the Cornell LII mirror through a summarizing fetch tool. D8 says to re-read eCFR before external citation |
| CROR 303(b), 310(a) and 105(c) | Read on the Transport Canada pages (modified 2026-11-17) through a summarizing fetch tool. The meaning is confirmed, but the wording was not compared verbatim |
| GATE-ARENA-1 power (≈ 0.95 at i = 1, ≈ 0.99 within 10) | Analytic, using the normal approximation to the cluster mean. Not simulated; the gate recomputes it |
| Hoeffding level argument | Standard result (Hoeffding 1963, JASA 58(301):13–30, DOI checked). It holds for independent bounded clusters at a single look, and D8 restricts the default to exactly that case |
| The 10% materiality floor in the audit criteria | A DESIGN default labelled TARGET, not derived from evidence |

---

## 5. Companion edits owned by other integrators (not made; flagged)

| Owner | File / section | Needed edit |
|---|---|---|
| I6 (D10a/D10b §40) | GATE-ARENA-1 row (PLAN_round1 13081) | Add the fixture parameters and `adv-reselect/1` from §28.15. The §40 ledger mutants are now also in the section text, so the two agree |
| I6 (§40) | GATE-ARENA-3 row (13082) | Replace "T-GYM-10 ρ measured" with the §28.15 authoritative form |
| I6 (§40) | GATE-GYM-5 row (13084) | State the core-seconds-per-simulated-year criterion as the pass rule, with years per hour as provenance only |
| I6 (§40) | Promotion-scope consumer | Have the gate consumer reject a mismatched `PromotionScope` even when the signature and digest verify (§29.8) |
| D1 owner | NS-1 (PLAN_round1 885–888) | Restate the throughput bullet as GATE-GYM-5's core-seconds criterion. Fresh-eyes fix 8 also asks NS-1 to add F-11/F-12 to the foil audit and to rewrite "No foil ranks above F-02" (F-03 is the oracle ceiling) |
| D1 / glossary owner | Glossary "Control point (CP)" (14423) | Resolve the collision with CP = confirmed-provisional; D8 §27.2 now defines CP for Part IV |
| D5 owner (§15) | D5:445 `AuthorityView` comment | It says `DispatcherView` is implemented in `frr-belief`. Per E-4 and §35.2 it is implemented in `frr-gym` over a `BeliefCut`, so `frr-belief` needs no kernel edge |
| D5 owner (§15) | Kernel stop semantics | Confirm the kernel exposes the "truth stopped, effects held, non-actuation recorded privately" state that §27.6 rule 4 now uses |
| D10b owner | App. E incremental share (PLAN_round1 15110) | Rename `s_Δ = ΔTV*/ΔEV` to `share_Δ` to match §28.4, because MF-18 uses `s_Δ` for the paired SD |
| D9 owner (§33.3) | Retry contract | None needed. D8 §31.8 now matches §33.3 item 5; D8 additionally scopes keys by world generation |
| §45 owner | WP-47 | Fresh-eyes §1.3 #8 notes that TASK-REGIONAL-E2E has no bead. When WP-47 is split, the default test, fixture parameters, audit criteria and types are now in §28 |
| §35 owner | Crate map | `frr-gym` now owns `legal_visible` and `ParticleWorld` construction; `frr-belief` depends on neither `frr-gym` nor `frr-kernel` |

---

## 6. Verification record

- **asupersync** (read-only):
  - `src/cx/macaroon.rs:1688–1706` (`VerificationContext` fields);
  - `:2237–2240` (`MaxUses`, `<=`);
  - `:2254–2269` (`RateLimit`, `window_secs` equality and `window_use_count <= max_count`).
- **Robotics plan** (read-only):
  - L12397 (ADR-CORTEX-02);
  - L13998–14003 (INV-QUAL-01…04).
- **Mining plan** (read-only):
  - L7322 (INT-AS-001 criterion 9, "no second runtime, detached worker or ambient timer");
  - L7931 (single `Cx`).
- **Research:** R4 §0 item 2 ("If the railroad uses 0.7.0, Cargo will link two copies"; mining's one-package-id CI gate, §27.5).
- **Plan drafts (read-only):**
  - D5:445–456 (`AuthorityView`, `LegalSet`, `legal_set`);
  - D5:1169 (PO-MICRO-4); D5:1209 (OPEN-MICRO-4); D5:1541 (§16.9 handoff states);
  - D7:603, 653–656, 686 (cash events; K-EV reads `CashMoved` only);
  - D9:306 (§33.3 item 5);
  - D4 §14.4 (generation and disclosure);
  - D5 §15.10, §15.13, §15.15 and D7 §22.9 (anchors exist).
- **Web, 2026-11-27:**
  - Transport Canada CROR 2025–2026 (OCS 303(b), 310(a); Rule 105);
  - Cornell LII 49 CFR §218.35;
  - SIDOF note 5448475 (Reglamento arts. 95, 99);
  - Hoeffding 1963 DOI.
- **Arithmetic** (`python3 -I`):
  - Hoeffding thresholds and power for δ_p ∈ {0.35 … 0.5};
  - zero-failure bound: ln 0.025 / ln 0.99 = 367.04, so n = 368.
- **Privacy:** no personal name was added. The licensor is still "the project owner".
