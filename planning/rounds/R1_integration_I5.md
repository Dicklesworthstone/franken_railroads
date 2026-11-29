# R1 integration log: I5 (Part IV §27–§31)

- **Integrator:** I5, review round 1.
- **Review integrated:** `planning/rounds/R1_review_E.md` (15 items, Part IV §27–§31).
- **Only file edited:** `planning/drafts/D8_partIV_gym_agent.md`, edited in place.
- **Binding context read:** PLAN_SPINE, B8, MOR_FOLD_IN (MF-1…18) and INTEGRATION_DECISIONS (ID-1…49).
- **Cross-draft tables fixed:** D10a §40.6 and D10b App. H.2.3, every row that targets D8.

**Result**

| Decision | Count | Items |
|---|---|---|
| Wholeheartedly agree | 13 | E-1–E-9, E-11, E-12, E-14, E-15 |
| Somewhat agree | 2 | E-10, E-13 |
| Disagree | 0 | — |

**Binding decisions.** One proposed change to a binding default is recorded for the operator (§3). No other binding decision was reversed.

**Integrity checks, run after the last edit.**
- Headings: all 92 headings of PLAN_round0's Part IV are still in D8 and in the same order.
- IDs: every ID token in that slice is still present. This covers PO, GATE, KILL, OPEN, OD, A, GB, RC, ARH, F, FX, TASK, DH, AP, OB, EV, ADR, S, T, E, MF, ID, CF, C, DR, BD and WP.
- New IDs: no PO, GATE, KILL, OPEN, GB or A ID was added, and no retired ID was reused.
- Size: D8 grew from 2,027 to 2,306 lines.
- Wording sweep:
  - No bare B-file test IDs remain. Every one has the form "T-GYM-n (was B3 T-00n)" or "T-KERN-1 (was B2 T-001)".
  - No dedicated "36-core host" claim remains (ID-44).
  - Every "reconcile" left in D8 is ID-40 case (b) and is marked as such where it was ambiguous.

---

## 1. Review E: item-by-item decisions

All changes are in `planning/drafts/D8_partIV_gym_agent.md`. "Merged" means I kept original anchors, RC numbers or thresholds that the reviewer's diff dropped, so that no content was lost.

| Review | Item | Decision | What changed (D8 section) | Reason |
|---|---|---|---|---|
| E | 1. Actor boundary across every surface | Wholeheartedly agree | **Doctrine and keys**<br>- §27.1 doctrine now covers booked accounts, revisions, cursors, digests and closure (MF-2).<br>- §27.3: the actor sees an opaque submission ID, never the kernel `EventKey`.<br>- S-6: desk instance is `(world, company, desk)` with an ownership epoch.<br>**§27.6 rules**<br>- Rule 4 rewritten: private stop vs actor closure, pending state, closure contract, CF-02 ineligibility.<br>- New rule 6 "Actor identity and anchors (MF-2)".<br>- New rule 7 "Project before serialization".<br>- Twin-A/B now compares full actor transcripts.<br>- Potency: the 3 original mutations plus 4 directed fixtures; wall-clock is tested separately under §33.<br>**§27.7**<br>- Per-principal `delivered_at`.<br>- Walls: within-firm channels; shared reports never advance other principals' revisions.<br>**§27.8 types**<br>- `DeskOwnership{company, epoch}`.<br>- `WorldStep.terminated: Option<ActorClosure>` and the new `ActorClosure` struct.<br>- `BeliefTwin::rev(who)`.<br>**Elsewhere**<br>- §31.5 anchor notes.<br>- PO-GYM-8 and GATE-GYM-7. | The finding is correct: snapshot digests, global revisions, kernel keys and a terminal flag at the moment of the breach are each a truth leak. A `Treasury` desk with no company is a collision in a multi-firm world.<br>**Deviation.** I *appended* the reviewer's new rules as 6 and 7 instead of inserting them as 5 and 6. The existing cross-references to "§27.6 rule 4/5" therefore stay valid (anchors kept). |
| E | 2. Durable release across crashes, retries, revocation | Wholeheartedly agree | **§29.5** indeterminate-outcome bullet.<br>**§29.6 types**<br>- `HumanAuthorityToken` gains a destination and an issuer-nonce single-use comment.<br>- `ExposureLedger` rewritten: company writer, `CapRow`s, `SendIntent` state. `release` becomes `begin_send`; adds `confirm`, `cancel`, evidence-based `settle`, and per-row `revoke`.<br>**§29.7**<br>- Steps rewritten as 1–8 (matrix, credential, caveats, current preflight, reserve, authorize send, send and reconcile, revocation). The mining posting-slot automaton is cited.<br>- "Commitments outlive demotion" extended.<br>- New paragraph "What the cap bounds".<br>**§29.10**<br>- FACT on `replay_key()`/`add_caveat`.<br>- Token table: company/role/destination row; single use keyed by issuer and nonce.<br>- Money-caps row.<br>- LedgerRegion gains the send-intent journal.<br>- OB-RECONCILE.<br>**§29.11** invariants 1–2.<br>**Cards and POs:** GB-AUTH-1 note on outstanding vs cumulative caps; PO-AUTH-8 and PO-AUTH-9. | **Verified in asupersync 0.7.0 source (commit 9c64d5d):**<br>- `add_caveat` needs no root key and replaces the signature with `HMAC(sig, predicate)` (`macaroon.rs:765–783`).<br>- `replay_key()` hashes identifier ‖ signature (`:1471–1488`).<br>So an attenuated copy has a new `replay_key()`, and single use must key on the issuer's signed nonce. The mining automaton (plan L4348) was read and matches.<br>**Merged:** every step keeps its RC codes (RC-308/311/312/846, RC-304/310, RC-305, RC-401…405, RC-2xx, RC-608, RC-309), and each exit maps to the §31.7 code for its RC. |
| E | 3. Bind the matrix to typed operations | Wholeheartedly agree | **§29.4**<br>- Closed operation manifest.<br>- `SimApply` bullet.<br>- OD-03 enablement bullet (ID-15).<br>- `sim`/R0 row: EC-0 is A, EC-5 is × (the kernel grant selector is separate).<br>- Consumer-coverage bullet: independently authored named outcomes and planted mapping mutations.<br>- R3 crew-call vector follows ID-20.<br>**§29.5** Draft bullet.<br>**§29.6** `EffectDraft.operation` (class derived from it), the `AuthQuery` slot comment, `PolicyMatrix.operations`.<br>**POs:** PO-AUTH-6 and PO-AUTH-7 (ID-20).<br>**§30.9:** R3 AP-HUMAN bullet and the Days 1–30 note.<br>**§31.5:** `execution_authorized` bullet. | A missing enum variant cannot prove that a permitted payload has no movement semantics. The R3 crew-call vector contradicted binding ID-20. That contradiction is fixed everywhere it appeared (§29.4, §29.5, PO-AUTH-7, §30.9, §31.5). |
| E | 4. Qualification under adaptive retries | Wholeheartedly agree | **§28.7:** `CampaignRequest.decision_program`; `Receipt` binds both artifacts, TaskId, program, dispositions and signature.<br>**§28.8**<br>- Steps 1–6 rewritten. α = 0.05 is stated as a DESIGN default per ID-49.<br>- New paragraph "Why the sum is not enough on its own".<br>- D4-external bullet: CRN precision is empirical.<br>**§28.12** item 3 is now **T-GYM-10** "paired precision"; new item 5 is the adaptive-retry battery.<br>**POs and gates:** PO-ARENA-1; GATE-ARENA-1; GATE-ARENA-3. | The α-spending sum is right, but its guarantee needs conditional level control. Restarts, endpoint selection and dropped failures break that. The old "> 99%" reused-cluster control was underspecified.<br>**Checks:**<br>- 1 − 0.95^500 ≈ 1.<br>- ≤ 123 ≈ 2,000 × 0.05 + 2.4·√(2,000·0.05·0.95).<br>**Naming:** the reviewer's `T-ARENA-10` became **T-GYM-10**, the ID the binding ID-23 / App. B.5 crosswalk and D10a already use. The deterministic ρ = 1 replay check is kept. |
| E | 5. Transactional DP lifecycle | Wholeheartedly agree | **§27.3** EventKey text.<br>**§27.5**<br>- S-3: typed `SimDeadline`/`WallDeadline`, canonical boundary order, the default wins at the boundary, single close.<br>- S-6.<br>**§27.8**<br>- `DecisionPoint.answer_by: Deadline`, `owner_epoch`.<br>- `ProposalApi` doc: prepare-and-commit; a refused attempt leaves the DP open.<br>- `Accepted` is "prepared only".<br>**POs:** PO-GYM-12 (one close; refusals repairable; race and fault fixtures).<br>**§31.8:** idempotency-key row (scoped key; resolve before transient checks; wrapper) and preview/commit row (binding; durable commit; per-world disposition).<br>**§31.11:** the replay line is a wrapper.<br>**POs:** PO-CAB-6. | Preview must not mutate. "Refused" cannot be both a repairable attempt and a terminal DP state. Adding `replayed: true` to a receipt changes the receipt's bytes.<br>**Deviation (minor):** in the sample session the wrapper *nests* the original receipt bytes instead of adding a top-level field, which makes the byte-for-byte claim literally true. |
| E | 6. Jurisdiction-compiled requirements | Wholeheartedly agree | **§28.3**<br>- Atoms compiled from §26 rows, with handoffs, `Undetermined`, and the ID-10 refusal.<br>- Known-answer fixtures paragraph (US, CA, MX, a missing MX crew regime, an as-of change during a trip, planted US carry-over).<br>- `rule.*` row: jurisdiction-routed; "never on the alarm" and "232 [U]" kept.<br>- `rule.inspection` row.<br>- `legal.common_carrier` rewritten: §11101(a)–(c), the recipient-specific 20-day notice.<br>- New rows `legal.service.ca` (CTA §§113–114) and `legal.interconnection.mx` (LRSF art. 35, 60/30 days).<br>- FACT block.<br>- Acceptance integrity (PO-ARENA-4).<br>**§29.3** FACT block replaced with a primary-text block: §241.5, §§220.61, 218.123, Parts 240/242, §236.911(c), §236.1021, Part 271, CROR, LRSF art. 40, E-SIGN §7001(h).<br>**§30.9** Day 9 and Day 15.<br>**POs:** PO-ARENA-4. | US rules were being applied everywhere, and §11101(c) was treated as a timer for every quote.<br>**Primary text re-read** (see §5). I added two verified details the reviewer did not give: LRSF art. 35's 60-day negotiation window with the Agencia deciding within 30 days, and CTA §113(4) confidential contracts.<br>**Reading kept honest:** §236.911(c) also reaches office components that *affect the safety performance of* new train control. |
| E | 7. Successor cash and obligations at the horizon | Wholeheartedly agree | **§28.4**<br>- `c_e` is eligible realized cash events, with FACT `TruthCashEvent = Cash \| Accrual` (D7 §23.4.1).<br>- Perimeter, currency and FX.<br>- "Reconciled to the cash basis" becomes "expressed on the cash basis", plus the residual-obligation record.<br>- Net realizable proceeds.<br>- Tail: B3's `max(...)` form is recorded as rejected and kept for history; registered successor rule; steady-state tail only with evidence; bounds otherwise.<br>- One proxy admission rule (τ, same top choice, decision-preserving error band).<br>**§28.6** F-04 bullet: residual obligation and a planted late-due obligation.<br>**§28.7** `TerminalSpec::Proxy` and `TerminalValue` fields.<br>**§28.12** item 1 valuation fixtures.<br>**POs:** PO-ARENA-2. | Taking the larger of two estimates at the realized end state is a hindsight choice. Capitalizing one year turns a windfall into permanent income. An unfiltered sum double counts an accrual and its settlement (verified in D7). C-B3-03/ID-19 (continuation or proceeds) is kept, so this is not a reversal. |
| E | 8. Complete Shortline-1 transaction; genuine oracle | Wholeheartedly agree | **§27.10**<br>- Oracle bullet: independent enumeration is the optimum and the MIP is a challenger. FACT: `fsci-opt` MILP gap and node limits at `lib.rs:1680–1686`, bound tests at `:8574`.<br>- M1 exit: traced sentinel shipment, lineage potency before FA, scoped comparators, separate override counts, foil-audit sentence.<br>**§28.3** vacuity check.<br>**§28.4** gap-closure conditions; nonfinancial bullet (R009).<br>**§28.5** `nonfinancial` object.<br>**§28.6** ARH-05; foil RC-847 wording; F-01 explicit hold; cost tiers (WP-24/25, exact audit denominator).<br>**Gates:** GATE-GYM-4; GATE-GYM-SHORTLINE; GATE-AGENT-2 made conditional on the §28.4 gap-closure conditions. | "Eight stages exercised" could pass with eight unrelated counters. A solver result certifies its own encoding, not the kernel's objective. Under S-3, F-01 "never answer" was identical to F-02.<br>**Merged:** ARH-05 keeps "Booking revenue that never existed". |
| E | 9. Checked cross-desk plan cutover | Wholeheartedly agree | **§27.5** S-9 (active version, cutover).<br>**§30.4**<br>- Cycle steps 5–7: stage cutover, activate at one forward boundary, then the digest flows down ("digest flows down" kept).<br>- Mid-month re-plans: registered predicates plus coalescing.<br>- Potency fixture.<br>**POs:** PO-AGENT-5. | The §16 checker proves the new plan feasible, not the switch to it. The yard/crew/power race is real. |
| E | 10. Provider permission as a scoped admission decision | Somewhat agree | **§28.10**<br>- FACT block rewritten from the LICENSE text itself (lines 12–44), with MF-12's analytical points.<br>- Registry enforced at admission *and* at every outbound transfer, with scope fields per use.<br>- Blocked, missing or undecided use refused with RC-306 before disclosure.<br>- `internal-only` is defined narrowly.<br>- Publication filter kept as a second check.<br>- Local/permitted lanes stay available.<br>- Cheapest step recorded under OD-01.<br>**POs and gates:** PO-ARENA-7; GATE-ARENA-4 (M1 core, M2 MCP/annex).<br>**§31.7:** RC-306 meaning broadened. | **Agree:** the substance follows MF-12 (binding).<br>**Two reservations:**<br>(1) The reviewer's FACT text puts the licensor's personal name into the plan. Per the privacy instruction, D8 says "the project owner" and cites line numbers I re-read (the licensor is named at LICENSE line 27).<br>(2) Refusing `undecided` uses changes the operative OD-01 default (drafter note 7), so it goes to the operator as a proposed change (§3). |
| E | 11. What the partner pilot identifies | Wholeheartedly agree | **§29.8**<br>- R3→R4 row: ITT; a valid test for allocation, dependence and stopping; caps in both arms; detection-time distribution; MF-13 hazard evidence; claim scoped to *offering the workflow*.<br>- Pilot bullets rewritten (unit, assignment, interference, estimand, exposure).<br>- New hazard-evidence bullet (MF-13).<br>**§29.13** experiment 2: fleet reuse, a cap binding in one arm, receipts with distinct inputs.<br>**Gates:** GATE-AUTH-4. | Only one outcome is realized per unit, and humans override in both arms, so nothing is "paired". The offer experiment does not estimate standing release. |
| E | 12. Gymnasium training feedback vs observations | Wholeheartedly agree | **§27.12** annex rewritten: manifest, actor scope, privileged training scope, SMDP contract, parity. FACT with the Gymnasium URLs. EV-032, the H-001 view and `constant-gamma` kept.<br>**POs:** PO-GYM-11 (event-tick PV oracle; split at a cash event; simultaneous DP/termination/truncation).<br>**Gates:** GATE-CAB-2 (TUI; transcripts; training returns checked separately). | Reward returned by `step()` is an actor channel to any wrapper or recurrent policy. A constant γ makes the objective depend on how many DPs were raised. Gymnasium's terminated/truncated distinction decides whether to bootstrap (docs read). |
| E | 13. Dispatcher contribution under enforceable budgets | Somewhat agree | **§27.15** A-GYM-2 rewritten (1–10 µs HYPOTHESIS; 0.4–37 core-s per sim-year; ID-44 wording; MF-4 +67%; T-KERN-1).<br>**§27.17** GATE-GYM-5 (129.6 core-s/sim-year TARGET; scheduled allocation).<br>**§30.7**<br>- Budget DESIGN: reservation against desk *and* company budgets; settlement by operation identity.<br>- New Fallback and Scheduling paragraphs.<br>- The saving-with-scale sentence corrected.<br>**§30.10** `LlmBudget` comment.<br>**§30.11** DESIGN text; new "Plan + OR exceptions" ablation arm.<br>**§30.14** washout fixture: hand-traced; quiet control; cost and outcomes; falsifier; potency.<br>**Card:** GB-AGENT-1 retitled "reduces model calls per decision" (HYPOTHESIS), with the linear-growth correction and falsifier.<br>**POs, gates, kill:** PO-AGENT-1; GATE-AGENT-1 (three separate dispositions); KILL-AGENT-PLANEX (fires only on the architecture disposition). | **Agree** on budgets, the OR-only ablation, the quiet control (plan-only can legitimately win there) and the GB-AGENT-1 math: at a fixed positive e, cost is linear in N_DP.<br>**Where I differ:**<br>(1) The reviewer's falsifier dropped the numeric margin. I kept B3's 10% as the registered margin (TARGET), so the falsifier stays decidable. I also kept the "survives" criterion.<br>(2) The reviewer's `T-AGENT-4` became **T-GYM-4** (ID-23 / App. B.5 crosswalk). |
| E | 14. Cab recovery and navigation from the schema | Wholeheartedly agree | **§31.3** `run.cancel`.<br>**§31.5**<br>- Typed `next_actions` in the envelope example.<br>- New `next_actions` bullet.<br>- "No naked decision quantities": domain quantities carry Claims; protocol scalars get wire types and range checks.<br>**§31.7** refusal object with `basis` (MF-15) and bound repairs.<br>**§31.8** pagination row (authenticated cursor; typed recovery) and long-calls row.<br>**§31.9** `next_actions` as typed intents.<br>**§31.11** 06:55 (05:25 + 90 min); next_actions shown as renderings.<br>**§31.12** `NextAction`, `Refusal.basis`, `Repair` binding fields, `Envelope.replayed`, Page cursor comment.<br>**§31.14** T-GYM-6 harness and potency.<br>**Card:** GB-CAB-1 equation fixed (product of conditionals; 0.97² = 0.9409; 0.80² = 0.64).<br>**POs:** PO-CAB-8. | An agent that must parse shell strings is guessing. The old GB-CAB-1 used P(at least one recovery) when every recovery was required.<br>**Merged:** the pagination row keeps the deterministic order `(DpKey, ReportId)` and `--limit`. The refusal object keeps "ranked by the validator's estimate on the belief twin" and the `--apply-repair` example (now with a fresh key). |
| E | 15. Roundhouse dependency cycle; settled rulings | Wholeheartedly agree | **§27.8** Ownership (DESIGN) paragraph; `Env::spec`, `snapshot` and `Delivery` comments.<br>**§28.7** `TaskProgram`:<br>- owned by `frr-gym::task`;<br>- TaskId taken from the canonical semantic fields, with the cached id excluded from its own input;<br>- `rule_pack` and `closure` replace the embedded audit;<br>- `TaskAuditRecord` keyed separately.<br>**§31.4** `frrd` row: separate qualification service profile; "sweeps behind bounded admission (C-B2-04)" kept.<br>**Test IDs:** all re-keyed per ID-23.<br>**§31.7** adopts App. B.6 (ID-42).<br>**POs, gates, kill:**<br>- KILL-AUTH-SHADOW dated (ID-49).<br>- PO-CAB-11 (ID-17); `fastmcp_rust/Cargo.toml:44` verified as `asupersync = "=0.6.2"`.<br>- GATE-CAB-3 (RC-608/RC-610 pair). | A literal `arena → gym` plus `Env::spec → TaskProgram@arena` creates a reverse edge. An embedded audit plus a self-hash makes the task identity undefined.<br>**Merged:** the `frrd` row keeps C-B2-04. |

---

## 2. Known cross-draft defects fixed in D8

### 2.1 D10a §40.6, "Cross-draft consistency findings"

| Row | Finding | Fix in D8 |
|---|---|---|
| 7 | "36-core host" assumed (D8:512, :563) | A-GYM-2 and GATE-GYM-5 carry the ID-44 wording, core-seconds and the scheduled-allocation reporting rule. MF-4 +67% is added to A-GYM-2. |
| 14 | OD-01 text lacks rider specifics | §28.10 FACT: Restricted Parties by identity and relationship, express prior written permission, benchmark execution inside "use", rider unmodified on distribution, owner use and third-party reliance analysed separately. Registry and POs/gates follow. |
| 15 | OPEN-AUTH-2 scopes only Part 241 / §236.911 | OPEN-AUTH-2 rewritten: risk program (Part 271), display/data integration (§236.911(c), §236.1021), human roles, US/CA/MX floors (MF-13). Owner is Counsel plus the partner safety owner, with a pre-deployment record. §29.3 FACT backs it. |
| 17 | Kernel RC codes vs the Cab registry | §31.7 adopts App. B.6. It lists the adopted codes: 106, 131, 132, 210, 241, 522–524, 610. It adds a tombstone paragraph: RC-706 → RC-720, RC-521 → RC-730, D5's RC-608 → RC-610. The D5 text stays with its owner. |
| 18 | ID-16 vs D8 family names | §31.7 note: ID-42 settles it, D8 family names govern, §31 owns the table. |
| 20 | PO-ECON-10 duplicates PO-GYM-15 | PO-GYM-15 absorbs it ("was B5 PO-GYM-1", tombstoned per ID-25) and adds the B5 T-012a cross-firm perturbation with a planted leak. The D7 tombstone is D7's. |
| 24 | Spine M1 foil audits vs GATE-GYM-4 at M3 | GATE-GYM-4's "When" cell and §27.10 M1 exit state that GATE-ARENA-2's fixtures plus the F-01 vacuity fixture meet the spine's M1 item. |
| 27 | KILL-AUTH-SHADOW has no date | "By 2028-05-31, the M3 exit at month 18 (DESIGN default, ID-49; §43.12, OD-11, U05). Early signal: GATE-YC-PARTNER month-9 disposition." |
| 29 | Bare B-file test IDs | B3 T-001…T-011 → T-GYM-1…11 with "(was B3 T-0nn)" provenance throughout §27–§31. B2 T-001 → T-KERN-1 in A-GYM-2. |
| 33 | Tracing default | Not a D8 row (D5 §15, D9 §33). No change. |

### 2.2 D10b App. H.2.3, "Conflicts to fix"

| Row | Fix in D8 |
|---|---|
| 15 | GATE-GYM-5 restated per ID-44 (core-seconds TARGET 129.6/sim-year; scheduled allocation; never assume dedicated cores). |
| 16 | A-GYM-2 restated, with the ~67% policy-call overhead (MF-4). |
| 19 | T-GYM-1 (was B3 T-001) in §27.14, A-GYM-1, GB-GYM-1, GATE-GYM-CENSUS, §30.7, A-AGENT-2 and GB-AGENT-1. |
| 25 | OPEN-ARENA-5 decision rule and §28.9 release bullet: OD-01 settled, written permission where the rider requires it, rider unmodified. |
| 29 | GB-ARENA-1: MF-18 `n ≈ (1.96·s_Δ/h)²` (25/97/385 pairs) is the default sizing rule. The power formula is kept as the alternative. Falsifier → T-GYM-10. |
| 35 | Ruled by ID-42. §31.7 says so. The remaining edit (D5:471) belongs to D5. |
| 36 | R3 crew-call vector and every related statement follow ID-20: the Cab flag is false through R3, and a human release is evidenced by the signed AP-HUMAN receipt. |
| 43 | §27.3 EventKey includes `round` (ID-47; §15.4.2). |
| 44 | §28.4 states one proxy admission rule (τ + same top choice + decision-preserving error bound) as authoritative for §24/§25.10. The incremental terminal-dominance rule is marked as the one rule §24 applies. |
| 49 | KILL-AUTH-SHADOW 2028-05-31 (see 2.1 row 27). |
| 51 | §28.8 step 2: campaign α = 0.05, labelled DESIGN default (ID-49). PO-ARENA-1 cites it. |
| Near-conflict | The OPEN-AUTH-1 default "Not offered" vs MF-13. The default now reads "not offered *as a product*". Every partner pilot still carries its own traceable hazard evidence, which §29.8 adds as a pilot requirement. |

### 2.3 ID-48 assignments

- **R009 → §28.** §28.4 has a new "Nonfinancial effects next to cash" bullet:
  - service by class, missed locals and connections, crew relief exposure, reliability and hazard;
  - each with denominators, coverage, suppression and the paired delta;
  - welfare columns for multi-firm tasks;
  - no composite weight (OD-07, MF-14).

  The §28.5 verdict JSON gains a `nonfinancial` object, and OD-07's default cell points to it.
- **R008 / MF-15 → §31 registry.** The §31.7 refusal object and the §31.12 `Refusal` struct gain `basis`:
  - §11's typed `RefusalBasis` (legal, contractual, proprietary or policy) with a scoped reference;
  - OD-06 publication policy as its own `ProjectPolicy` basis;
  - §31 owns the field schema and §11 owns the content.

---

## 3. Proposed changes to binding decisions (for the operator)

**P-1. OD-01 operative default for `undecided` provider positions.**
- **Current.** B8 §6 fixes OD-01's default as "provider identity is a manifest field, results are segregated by lane, `licence_positions.toml` is checked at session start". D8 round 0 (drafter note 7) combined that with B3 into "`undecided` and `internal-only` lanes run but are never published".
- **Adopted, pending the operator's ruling.** A `blocked`, missing or `undecided` position for the *requested use* is refused with RC-306 before any data or software is exposed. The check runs at session admission *and* again at every outbound transfer. `internal-only` permits only a documented, cleared internal operation.
- **Evidence.** MF-12, which is binding: express prior written permission is required for Restricted Party use, and benchmark execution is inside the rider's "use". This agrees with the LICENSE text, lines 18–44, re-read 2026-11-27. "Run first, filter at publication" cannot enforce permission to run or to transmit.
- **Not changed.** B8's segregation and manifest field.
- **Operator options.**
  - (a) Confirm the tighter default.
  - (b) Restore "undecided runs unpublished" for lanes whose provider has no Restricted-Party relationship. The registry's relationship field supports this without other changes.

No other binding decision was reversed. In particular, these stand as the reviewer recommended:
- C-B3-03/ID-19 (continuation or proceeds);
- ID-20, ID-42, ID-44, ID-49;
- Shortline-1 at M1;
- "plan plus exceptions";
- the OD-02 and OD-03 defaults;
- FA outside training.

---

## 4. Unprompted MOR / ID fixes (no reviewer raised them)

| Rule | Fix |
|---|---|
| ID-13 | §28.4 now defines the NS-1 value target (paired `EV_10y` against the matched-budget F-02, counted only when every requirement gate passes). NS-2/3/9 stay illustrative TARGETs. |
| MF-9 | §28.9 admits the INFORMS flat-yard and blocking instances as known-answer and parity baselines for TASK-YARD and TASK-OPPLAN, where terms fit (§16/§17 own the instances). |
| MF-13 | Each of the following carries MF-13:<br>- §29.1 doctrine, which also covers MF-14: the default is labelled an owner default, and commercial standing delegation is a lawful owner option under E-SIGN;<br>- the §29.3 FACT and DESIGN (movement authority stays with qualified designated persons);<br>- the §29.8 pilot hazard evidence;<br>- OPEN-AUTH-1 and OPEN-AUTH-2. |
| MF-14 | - The nonfinancial columns (§2.3).<br>- The OD-07 default is labelled as B8 §6's default.<br>- The §29.1 "agents prepare, humans authorize" default label. |
| ID-40 | - §28.4: "reconciled to the cash basis" → "expressed on the cash basis".<br>- ARH-05, the §27.10 cash row and OB-RECONCILE are marked as case (b) bookkeeping.<br>- No "reconcile" remains outside cases (a)/(b). |
| ID-10 | §28.3: a Mexican crew assignment is refused when no duty rule is loaded; a synthetic regime stays labelled synthetic. |
| ID-15 | §29.4: OD-03 stays disabled, and enabling it requires the operation row, ceiling, exposure model and tests together. |
| ID-17 | PO-CAB-11: one asupersync package ID per linking binary; the `=0.6.2` MCP exception is recorded until §34 requalifies consumption. |

---

## 5. Companion edits owned by other integrators (not made; flagged)

**D5 (§15 Train Sheet)**
- D5:471 family list (H.2.3 row 35).
- §15.4.4 DP lifecycle sync (E-5).
- §15.8 closure protocol (E-1).

**D7**
- §23 K-EV input contract: eligible `Cash` events, with `Accrual` carried as obligations (E-7).
- §24 and §25.10 cite §28.4's single proxy rule (H.2.3 row 44).
- PO-ECON-10 tombstone (row 20).

**D3 §11 Waybill**
- The source-refusal `RefusalBasis` already exists. Confirm it matches §31.7's `basis` field (E-14, ID-48).

**§26 Rule Book**
- Versioned applicability rows that the §28.3 atoms compile from.
- Closure disclosure in the §26.9 compliance machine (E-1, E-6).

**D9**
- §33: wall-clock and contention side-channel tests (E-1), §33.3 (E-5).
- §34: GATE-SUITE-ONEASUP (ID-17).
- §35.2: dependency order `belief ← gym ← arena` and a separate qualification service profile (E-15).
- §35 work packages:
  - WP-24/25 (Gym trace interface → Arena M1 evaluation);
  - WP-47 (qualification);
  - WP-51 (release process: send-intent ledger);
  - WP-60 (R3 pilot design);
  - WP-63 (standing delegation: shared cap rows).
- §44.5.

**D10b**
- App. E.2 (Gymnasium annex), E.7 (α), E.12 (terminal value).
- BD-0126, BD-0128, BD-0131, BD-0137, BD-0215.

**D10a**
- App. B.6 and §40 are already aligned with ID-42 and ID-23. Their D8 line numbers in §40.6 are now stale and should be regenerated.

---

## 6. Verification record and what could not be verified

**Verified**
- **LICENSE text:** `~/projects/asupersync/LICENSE` lines 12–44, rider definitions and clauses, read directly. The licensor is the project owner (named in LICENSE line 27).
- **asupersync 0.7.0** (commit 9c64d5d): `add_caveat` and `replay_key()` behaviour, read directly.
- **frankenscipy:** `fsci-opt/src/lib.rs:1680–1686` (MILP gap and node limits) and `:8574` (bound tests), read directly.
- **fastmcp_rust 0.14.0:** `Cargo.toml:44` has `asupersync = { version = "=0.6.2" }`, read directly.
- **Mining plan:** L4348 posting-slot automaton (prepare → commit; timeout → Indeterminate → reconcile by key), read directly.
- **D7 §23.4.1:** `TruthCashEvent` kind `Cash | Accrual`, read directly.
- **D5 RC meanings:** RC-131, 132, 241, 522, 523, 524, 610, plus D3's RC-106 and RC-210, read directly.
- **LRSF:** arts. 35 (interconnection; 60-day agreement window, Agencia decides within 30 days) and 40 (federal railway licence). Source: the Cámara de Diputados consolidated PDF, last reform DOF 14-11-2025, extracted with pdftotext.
- **Canada Transportation Act:** §§113–114 headings and structure, including §113(4) confidential contracts, from laws-lois.justice.gc.ca.
- **Gymnasium:** `Env.step` five-tuple and the terminated/truncated bootstrap semantics, from the official API and time-limit pages.
- **Arithmetic:** 129.6 = 36·3,600/1,000; 0.4–37 core-s per sim-year; (1.96·{2.5, 5, 10})² → 25/97/385; 0.97² = 0.9409; 0.8² = 0.64; 05:25 + 90 min = 06:55; 1 − 0.95^500 ≈ 1; ≤ 123 ≈ 100 + 2.4σ.

**Not fully verified (labelled or flagged in D8)**
1. **US rules** (49 CFR §§241.5, 220.61, 218.123, 236.911(c), 236.1021, 271.3; Parts 240/242; 49 U.S.C. §11101(a)–(c); 15 U.S.C. §7001(h)):
   - eCFR redirected automated fetches, so these were read on the Cornell LII mirror.
   - The reads went through a summarizing fetch tool with verbatim fragments.
   - D8's FACT blocks say so and require a re-read of the official pages before any external citation.
   - In particular, §11101(c)'s "within the previous 12 months" recipient condition was read at summary level.
2. **CROR:** the rule numbers (CTC 560–578, OCS 301–315, TOP 849–864) and the "version in effect 2026-11-17" come from Transport Canada's CROR page structure, not the rule text. The Duty and Rest Period Rules are identified by title only.
3. **Values that remain HYPOTHESIS or TARGET:**
   - 1–10 µs per event and B3's sim-years-per-hour range (A-GYM-2);
   - the 10% washout margin (TARGET, from B3);
   - Kendall τ ≥ 0.9, k = 3 and the ≤ 0.15× token ratio;
   - the 3% / 0.5% exception fractions;
   - washout and spillover buffer sizes for the pilot;
   - the $250,000 cap and $900 contribution (illustrative).
4. **MF-12's analytical points** (owner use vs third-party reliance; brief vs execution vs derivative artifact) are MF-12's reading, not text from the LICENSE. D8 attributes them to MF-12.
