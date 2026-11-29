# Round 5 integration log: I5 (Part IV, D8)

- **Files edited:**
  - `planning/drafts/D8_partIV_gym_agent.md`, edited in place with the Edit tool only (§27–§31 and the drafter notes).
  - Rows CO5-I5-1…9 were appended to the end of `planning/rounds/R5_carryover.md`.
  - No other file was changed, and no file was deleted.
- **Inputs:**
  - `R5_review_E.md`, items 1–10.
  - `R4_carryover.md`: CO4-I1-2, CO4-I4-2 (a)–(e), CO4-I2-6 (the D8 part), CO4-I6-2 and CO4-I6-3.
  - `R3_validation_fresh_eyes.md`: Cab #6, #8 (the rename part), #11, #12 and #13, and Flow C #20.
  - `R4_validation_fresh_eyes.md` §3, Flow D: #6, plus a read of the flow for any other D8 break. Both came from the coordinator mid-task.
  - `R5_carryover.md` CO5-I1-5, also from the coordinator mid-task.
  - `VALIDATION_round4.md`. It has no D8 residual: no IDs were lost, no unlabelled sections, and the "reconcil" lines are covered under ID-40 below.
- **Binding context consulted:**
  - PLAN_SPINE, B8, MOR_FOLD_IN (MF-2, MF-13, MF-14) and INTEGRATION_DECISIONS (ID-10, ID-16, ID-20, ID-40, ID-49, ID-50).
  - My R4 log.
  - Read-only sources:
    - D2 §6.4, §8.2, §8.6 and §9.3;
    - D4 §14.3–§14.4;
    - D5 §15.8, §16.9 (I3's r5 border types), §20.3 and §20.6;
    - D7 §22.8.1, §24.3, §25.3 and §25.7;
    - D9 §32.2–§32.6, §35.1 and §36.2;
    - D1 §0.4 item 2;
    - the robotics plan, App. I.8 (requirement language).
- **Size (body outside the drafter notes, measured against the PLAN_round4 Part IV slice):**
  - Words went from 60,759 to 64,923 (+6.9%; last round was +11.6%). Lines went from 2,746 to 2,917.
  - By kind: Rust blocks +2,663 words, tables −408 words, prose +1,905 words.
  - About a quarter of the net growth is the type-lint conversion (CO4-I6-3). It added definitions, and each block replaced a table, so the tables shrank.
  - The rest is the review's protocol fixes: connector attempts, the policy root, the repair reference, crew completeness and the spending fixture.
  - Text was replaced wherever possible: crew rows, Repairs, the refusal sample, §30.7, §30.14, §28.12 item 5, the annex reward, the null control, and §27.8, §28.7, §29.6 and §31.12.

## Integrity checks after editing

- **Headings:** there are 93 real headings outside code fences, identical to the PLAN_round4 Part IV slice. None was added, removed or renamed. The §31.9 heading is unchanged after the `frr doctor` rename.
- **Code fences:** 54 fence lines, balanced.
- **Tables:** every table row has its header's column count. This includes the new §27.7 customs row and the reduced types tables.
- **IDs:**
  - No ID in the PLAN_round4 slice is missing.
  - No PO, GATE, KILL, OPEN, GB, A, T or RC ID was added or retired. PO-AGENT-1, PO-AGENT-2, GATE-AGENT-1 and GATE-ARENA-1 were reworded in place, keeping their IDs.
  - The IDs new to the slice are all existing IDs that are now cited:
    - BD-0197, BD-0198, BD-0258, BD-0273 and G-CAP-10, checked in D10b and D7;
    - the carry-over row IDs;
    - RC-106, 131, 524 and 604, which appear only in the older drafter notes.
- **ID-40:** every "reconcil" line is case (b) bookkeeping, as in round 4:
  - receipt-based recovery or reconcile-by-key;
  - truth cash to FA;
  - the management close;
  - D7's `econ.reconcile` verb name.
  This round adds no new "reconcil" use.
- **MF/ID compliance:**
  - ID-20: no authority on cards; the `AfeRecord.signoffs` roles carry no authority.
  - ID-49: α_i = α/[i(i+1)] is unchanged, and the item 6 fixture uses it.
  - MF-2: per-principal delivery. The `org.budget` projection is role-scoped, and the customs channel is role-scoped.
  - ID-10: Mexican crew limits are still scenario data.
  - MF-14: the OD-10 label is cited, not restated.
  No violation was found.
- **Type lint (CO4-I6-3; I6's R15 rule, reproduced, then confirmed with `i6_rules_r3.py --own D8`):**
  - **Before:** 110 non-opaque and 76 opaque.
  - **After:** 3 non-opaque and 76 opaque.
  - The 3 remaining are `TruthView`, `PendingEffect` and `AppliedPart`. These are D5 §15 kernel types, used only in the crate-private `ActuationValidator` (CO5-I5-1).
  - Every opaque name is named in a D8 types table, or in the §30.10 sentence, with its owning section. The new `RepairRef` is named in §31.12.
  - No used name is "defined" only through an enum variant. `Anchor`, which counted as defined only through D3's `NetObjectId::Anchor`, now has its own struct (§31.12). `SendIntent` is a struct as well as an `ExposureState` variant.

## Review items (R5_review_E)

| Review | # | Decision | What changed (D8 section) | Reason |
|---|---|---|---|---|
| E | 1 | Wholeheartedly | §27.4 `crew.call/1`: `Call(CrewCallAction)` or `Hold { reason: NoEligibleConsist }`; the first complete eligible crew in board turn order, with per-member role, qualification, availability, call lead, rest and duty through final release. `crew.hos_risk/1`: a no-eligible-crew trigger, and the first reachable relief point meeting both crews' §20 deadlines, including the outgoing crew's remaining work; otherwise hold or escalate. Paragraph after the DP table: a Hold is a DP disposition only (no §29 draft), and F-02, the candidate and the oracle evaluate one §20 roster predicate. §27.10 M1 candidate Crew bullet: complete rosters, at most two per crew DP and frozen in §14.4 before BD-0273; the BD-0170 leaf and branch check; a known-answer board. §29.3 FACT block: SOR/2026-141 and -142 (s. 24, s. 3(4), s. 6), with a DESIGN fixture. §31.11 sample: `--crew E-2,C-1` and the patch `["E-4","C-1"]` | A real defect: the first two rested *employees* need not form a legal crew. The Canadian facts were verified on the Canada Gazette pages (see Verification). I reworded the diff's "only the complete engineer/conductor roster is a call" so it does not imply a two-person rule outside §20's dated crew-size rows. US §218.123 was already FACT in §29.3 |
| E | 2 | Wholeheartedly | §28.7: `ArtifactManifest.policy_root` and a new `PolicyEntry` covering build, entrypoint, inference configuration, checkpoint, remote provider and revision, and fallback. §28.8 step 4: the evaluator verifies the loaded set before either arm starts; an unverifiable remote revision is `Weak`, and a verifiable mismatch fails execution identity. §29.4 "Which rung": a launch check. PO-AGENT-1/2 rewritten | A real defect: the artifact digest did not bind the policy actually loaded. The fixtures are BD-0196's mutations |
| E | 3 | Wholeheartedly | §30.7 DESIGN paragraph: role allotments plus in-transit amounts fit the company total; reserve against the delivered role allotment and charge the company ledger; the coordinator reallocates only by registered `org.memo` budget deliveries (`MemoBody::BudgetTransfer`); `org.budget` shows only the requesting role's projection; charges settle by attempt identity in the admission period. The §30.8 coordinator row and the `LlmBudget` comment were aligned | A real MF-2 leak: the company-wide budget view crossed desk information boundaries. All prior budget mechanics are kept |
| E | 4 | Wholeheartedly | §29.6 `Connector::send(…, attempt, …)`. `SendIntent.attempts`. `SendOutcome::Retryable { through_attempt, evidence }`, with the definitive `NotApplied` and an `Unknown` that covers a negative lookup without definitive evidence. `ExposureLedger::resume_send` and `close_unapplied`. §29.7 step 7 has a "Further attempts" sub-paragraph and the BD-0235/BD-0258 fixture | A real defect: no writer transition existed for a further attempt once the reservation was committed |
| E | 5 | Wholeheartedly | §29.7 step 4 "Safety semantics": the roster is generated from the operation registry (`OperationRow.roster`); each predicate appears once and passes; a missing, duplicate or mismatched record is RC-525 before reservation, nonce use or send. `ActorCheckRecord.predicates` comment. The car-serviceability fixture gains a release-side case | A real defect: the hard-coded "RC-401…406" omitted RC-407 |
| E | 6 | Wholeheartedly | §28.12 item 5 was rewritten with every control kept. A new paragraph, **Spending potency**, covers the a⁴ bound, an exact-null fixture with an independent evaluator, 1 − Π(1 − α_i), a constant-level control, and request 2 at p = 0.01. The GATE-ARENA-1 Controls sentence references it | Arithmetic verified: with support width 2 the threshold gives P ≤ a⁴, and 500·0.05⁴ = 0.003125; α_1 = 0.025 and α_2 ≈ 0.00833 separate at p = 0.01. Deviation from the diff: I kept the constant-level control and its rationale, which the diff dropped |
| E | 7 | Somewhat | §30.14: the three bullets were replaced (Architecture under disposition (a); Cost and outcomes; It is wrong, with a frozen currency margin, "10% of a positive scale", `Inconclusive`, and BD-0197/0198 fixtures). GATE-AGENT-1 (a)/(b)/(c) now point to §30.14 | I agree with one executable comparison rule. I kept the KILL text and every prior criterion instead of the diff's shorter form. The margin is DESIGN |
| E | 8 | Wholeheartedly | §27.10 Null control: if the candidate is unavailable, the F-02 null and the oracle results are filed as partial evidence, the comparison is `NotRun`, and GATE-GYM-SHORTLINE stays unsatisfied until BD-0172's run exists. Exit measures: the full committed roster with exact, bounded and unresolved counts; at least one precommitted address; §28.4 applies separately; two failing fixtures | A real ambiguity: "reports the null control … only" read as a smaller exit contract |
| E | 9 | Wholeheartedly | §31.7: the refusal object gains `ref`. The Repairs bullet now uses an opaque authenticated `RepairRef` bound to the refusal, principal, generation, DP, owner epoch, proposal digest and brief revision. `--apply-repair <ref>` (wire `repair_ref`) takes a fresh key; RC-608 is returned for a stale brief; non-proposal recovery goes through `next_actions`; there is a BD-0167/M2 parity fixture. The §31.11 sample uses `ref` and `{schema, replace}` plus a `decide.preview` alternative. §31.12: `Repair.reference`, `ProposalPatch { schema, replace }`, and a `RepairRef` row. §31.4 RC-313 "repair" becomes a `next_actions` intent | Real ambiguity, also R3 fresh-eyes Cab #6. I kept "a valid next action rendered from its typed intent (§31.9)" and "revalidates the original scope", which the diff dropped. I made the sample crew complete, for consistency with item 1 |
| E | 10 | Wholeheartedly | §27.12 annex reward: each visible occurrence is scored once at its first authorized delivery against the plan version attached to the commitment (S-9); terms fold between step cursors; same-ms boundaries are split by `DeliveryCursor`; a refused step gives zero reward and keeps the cursor; duplicates and corrections add nothing; unscored counts are explicit; there is a BD-0214 fixture | A real defect: duplicates and reports after a plan cutover were scored ambiguously |

Counts: 9 wholeheartedly, 1 somewhat (item 7), 0 disagree.

## Validation items

- **R4 fresh-eyes §3 #6 (coordinator item 1): a customs observation channel.**
  - There is a new §27.7 row, "Customs and border holds".
  - It reports filing receipt, the `CustomsHold` opening at a `BorderCrossingId` per jurisdiction, each `CustomsDisposition` (`Held`, `Referred`, `Released`, `EligibleOnward`, plus superseding ones) and the hold's close, each with authority, jurisdiction and shipment revision.
  - A filing or fiscal document is evidence, never a release, and `expected_end` arrives labelled `Estimated`.
  - The report clock is the declared customs lag. The desks are Car, Commercial and OpPlan, plus Yard where the car sits.
  - The sim source is the §16.9 border handler's `ExoEvent::Border` events under §26's predicates, with WP-37's `BorderScript` at M2. The real source is partner or broker records through §38.3.
  - I used the names I3 settled in D5 §16.9 this round. I did not re-add the cut "Customs exception desk", because the fix asked for a channel and the existing desks own the decisions.
- **R4 fresh-eyes §3 Flow D (coordinator item 2): any other D8 break.** None beyond #6. Hop 1's missing bead belongs to §45, and the crew-at-crossing gaps belong to §20 (I3).
- **R3 fresh-eyes Cab #6:** repairs are addressed by reference (item 9).
- **R3 fresh-eyes Cab #8 (the rename part):**
  - `frr repair plan` / `frr repair apply <digest>` became `frr doctor plan` / `frr doctor apply <digest>` in §31.3 (meta verbs), §31.9 (doctor bullet) and the PO-CAB-3 row, each with a "was" note.
  - "Repair" now names only a proposal repair. The §31.9 heading is unchanged.
- **R3 fresh-eyes Cab #11:** a new `claim` cluster with `claim.get <ref>`. It resolves a `ClaimRef` from a refusal's `refs`, a repair's `est_effect` or an envelope to its Claim under the caller's current-use check, or returns a scoped refusal. The cluster limit of 7 or fewer holds.
- **R3 fresh-eyes Cab #12:**
  - `Verb.job: JobRule { Inline | Job { retry_after_ms } }` fixes inline-versus-job per registry row, never by load.
  - The §31.8 Long calls row states this, and `run.status` carries a `retry_after` hint.
- **R3 fresh-eyes Cab #13 (§31.8 Idempotency keys row):**
  - The generated client mints a random 128-bit key per `Fresh` intent, or when `--key` is omitted, and journals it under `request_ref` before sending.
  - A caller key is printable and at most 128 bytes.
  - `frrd` never mints a key; a keyless envelope is malformed (exit 2).
  - Retention is the session's life and at least 24 h (TARGET).
- **R3 fresh-eyes Flow C #20:**
  - The `EffectDraft.card` comment now cites "D7 §24.3".
  - The §29.6 table row cites D7 §24.3's `DecisionCardRef { id: DecisionId, digest }`.
- **VALIDATION_round4:** no D8 residual.

## R4 carry-over

- **CO4-I1-2 (closed):**
  - §27.8 confirms `DeliveryCursor` (D2 §8.6) as the MF-2 delivery position, with `generation` carrying a `WorldGeneration` and `revision` this principal's `BeliefRev`, and §27.12 uses it.
  - §27.8 defines `ActorObject`, the target of `ActorObjectRef`: a principal- and contract-scoped alias of one D4 §14.3 `ScenarioObject`, with the alias map sealed.
  - §29.6 defines `PrincipalRef`, `AccessScope`, `Attestation` and `PermissionRevision`, the objects of the `…Ref` digests, plus `type OwnerRef = RoleRef`.
  - The §27.8 typed-id row states that `PrincipalId` is a §31.4 registry id.
- **CO4-I4-2 (a)–(e) (closed):**
  - (a) The `capital.cycle/gate` row cites `SelectedProgram`, `StageGateRecourse`, `AfeRecord.bundle` and G-CAP-10.
  - (b) and (e) cover AFE exposure:
    - ℓ = `AfeRecord.authorized` + `AfeExposure.cancellation`, with the floor at `AfeExposure.committed`;
    - signers plus `signoffs`, using D7 §24.3 `SignoffRequirement` roles only (ID-20);
    - `AffordabilityReceiptRef` content is owned by D7 §25.7, and the reference is an opaque `frr-core::key` digest per D9 §35.1.
  - (c) Exposure trust cites D7 §22.8.1's ℓ_floor and the `QuoteAcceptance` transfer.
  - (d) The §31.3 owner-proposed row cites D7 §22.11, §23.12, §24.9 and §26.10.
- **CO4-I2-6, D8 part (closed):**
  - The branch-reuse hand-off sentence was replaced by a back-pointer to D4 §14.4 "Memoization" and "Cache potency (BD-0170)".
  - §28.3's operational reducer points to D4 §14.3 `HazardSourceCard`.
  - `ExecutionManifest.seed_policy` cites §14.4 "Seeds, sealing and rotation" step 3.
- **CO4-I6-2 (closed):** F-10 and OPEN-ARENA-1 now carry "(was B3 AN-006)", PO-AUTH-4 carries "(was B3 PO-INT-04)", and GATE-ARENA-1 carries "(was B3 GATE-QUAL-RR-01)", the last now on one line.
- **CO4-I6-3 (type lint):**
  - Every former one-line table type owned by D8 now has a Rust definition (struct, enum or `type` alias), with its description kept as a comment. This covers §27.8, §28.7, §29.6, §30.10 and §31.12.
  - The tables are reduced to opaque and other-owned names, each with its owner.
  - Retired names: `TickDelta` (every use was a nonnegative span, so it became `DurationMs`), `UtcTimestamp` (now `UtcMillis`) and `Layer` (now D2's `RailLayer`).
  - Counts: 110 → 3 non-opaque, 76 → 76 opaque.
- **CO5-I1-5 (from I1, received mid-task; closed):**
  - (a) §29.1 cites §0.4 item 2 for the OD-10/MF-14 label.
  - (b) §29.7 step 6's send-boundary recheck includes the current-use dependency heads the preflight's Claim checks consumed (D2 §8.2 `CurrentUseView.dependency_heads`), and `PreflightProof.heads` says so.
  - (c) is closed by CO4-I1-2 above.
  - `PermissionRevision.licence_positions` now names both §11's licence positions and §28.10's provider positions, matching D2 §8.2.

## Proposed changes to binding decisions

None. No item reverses MF, ID, B8 or a spine principle.

## Hand-offs to other owners

Each is appended to `R5_carryover.md` as CO5-I5-n.

- **I3 (D5):**
  - **CO5-I5-1:** define `TruthView`, `PendingEffect` and `AppliedPart` in §15. They are the last 3 non-opaque names in D8's type lint.
  - **CO5-I5-2:** in §20, define one roster predicate (a complete crew by role, qualification, availability, call lead, rest and projected duty to final release) that F-02, the candidate and the oracle call. Add an s. 6 non-exercise witness (the date duties were last performed per position) and the Canadian certification kinds for SOR/2026-141 positions (s. 2(1)).
- **I4 (D7):** **CO5-I5-3:** add §26 effective rows for SOR/2026-141 and -142:
  - in force 2028-07-01 (s. 24);
  - the s. 3(4) carry-forward to the third anniversary of issue;
  - s. 6 renewal after at least 12 months away;
  - SOR/87-150 repealed on that day.
  Also confirm that the CBSA and US customs rows that D8 §27.7's customs channel cites carry the issuing-authority names.
- **I2 (D4):** **CO5-I5-4:** in §14.4, freeze the mini's two crew choices per DP as complete eligible rosters (including F-02's and the candidate's) before BD-0273 files the instance. BD-0170 checks roster membership and branch count.
- **I1 (D2):** **CO5-I5-5:**
  - Optionally type D2 §8.6 `DeliveryCursor.generation` and `revision` as `WorldGeneration` and `BeliefRev`.
  - Update the §8.6 index rows: §27.8 now defines `ActorObject`, and §29.6 defines `PrincipalRef`, `AccessScope`, `Attestation`, `PermissionRevision` and `OwnerRef`.
- **I6 (D10b beads):** **CO5-I5-6:** add or extend these bead scopes:
  - BD-0196: policy_root mutations, a near-exhaustion twin, and a late receipt across month-end;
  - BD-0235 and BD-0258: further-attempt recovery and `Retryable` versus `NotApplied`;
  - BD-0226 and BD-0227: the spending-potency fixture;
  - BD-0197 and BD-0198: zero-token and negative-EV fixtures;
  - BD-0175: `NotRun`, and the mini minimum of one precommitted exact address;
  - BD-0167 and the M2 parity run: repair references;
  - BD-0214: the annex reward fold;
  - the sandbox release-side RC-407/RC-525 case.
- **I6 (D9):**
  - **CO5-I5-7:**
    - §32.6 `RankedRepair` gains a `reference: RepairRef`, matching D8's `Repair`.
    - §35.1 records `AffordabilityReceiptRef` as a `frr-core::key` digest whose content D7 §25.7 owns. This closes D9's "waits for I5" note.
  - **CO5-I5-8:**
    - Decide whether `Rational` and `TickInterval` (defined in D8 §27.8 for the lint) move into §32. If they do, D8 will cite them.
    - Map `EvalCap` in §33.
    - Note `type RcCode = RefusalCode`.
- **I6 (D10b §45, WP-37):** **CO5-I5-9:** the customs channel's M2 source is WP-37's `BorderScript` adapter. Its bead should deliver to the §27.7 channel, so an actor sees hold and release on the channel clock (BD-0192's witness).

## Verification record and unverified facts

- **Verified 2026-11-28, item 1:**
  - SOR/2026-141 (Railway Personnel Training and Qualifications Regulations), Canada Gazette Part II Vol. 160 No. 13, 2026-07-01:
    - s. 24: in force on the second anniversary of publication;
    - s. 3(4): the deemed-issued carry-forward to the third anniversary of issue;
    - s. 6: no resumption after at least 12 months without the duties until renewed under s. 5;
    - s. 2(1): positions, including remote control locomotive operator and rail traffic controller.
  - SOR/2026-142 (DORS/2026-142), French page: repeals the Railway Employee Qualification Standards Regulations, in force with the new Regulations or on registration if later.
  - Both pages were fetched with a plain tool User-Agent (`curl/…`), HTTP 200, with no refusal or workaround. Copies (small) are at `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-railroads/111f2fd7-1af3-4a38-8bbd-563bd176667e/scratchpad/web_r5/`.
- **Verified arithmetic, item 6:** a⁴ = 6.25×10⁻⁶ at a = 0.05, and ×500 = 0.003125. α_1 = 0.025 and α_2 = 0.05/6.
- **Not adopted as new FACT:**
  - The review's US §218.123 link: §29.3 already states §218.123 as FACT from the round-4 read.
  - The review's Mexico LRSF art. 40 link: already FACT in §29.3. The DOF amendment note was not re-read.
- **DESIGN or TARGET, not verified:**
  - the 24 h key-retention TARGET and the 128-bit key size;
  - the §30.14 frozen currency margin and the 10% scale;
  - the PolicyEntry field set;
  - the customs report lag.

## Structural-versus-polish estimate and steady state

- **Structural:** about 75% of the changed text.
  - The review fixed real defects:
    - item 1: invalid crews;
    - item 2: an unbound policy;
    - item 3: a budget leak across desks;
    - item 4: no writer transition for further attempts;
    - item 5: a missing predicate;
    - item 6: a spending level the regression could not detect;
    - item 9: ambiguous repair identity;
    - item 10: double-counted reward.
  - Also structural:
    - the customs channel;
    - the dependency-head recheck;
    - the lint definitions, which give D8's type names real definitions.
- **Polish:** about 25%: renames, "was" notes, citations, back-pointers (CO4-I2-6, CO4-I4-2, CO4-I6-2, Flow C #20, CO5-I1-5 (a)) and comment alignment.
- **Steady-state verdict:** §29 and §31 stay steady, and §27 becomes steady now that the customs channel has landed. §28 and §30 are near steady. Round 5's defects are edge cases inside settled mechanisms: attempts, roster completeness, budget scope and repair identity. No doctrine or architecture changed, and growth fell from 11.6% to 6.9%.
- **What remains:** cross-owner type ownership (CO5-I5-1, -7, -8) and bead scopes. Part IV should reach steady state next round, with that round mostly polish.
