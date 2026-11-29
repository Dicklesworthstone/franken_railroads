# Round 6 integration log: I5 (Part IV, D8)

- **Files edited:**
  - `planning/drafts/D8_partIV_gym_agent.md`, edited in place with the Edit tool only (§27–§31 and the drafter notes).
  - Rows CO6-I5-1…9 were appended to the end of `planning/rounds/R6_carryover.md`.
  - No other file was changed, and no file was deleted.
- **Inputs:**
  - `R6_review_E.md`, items 1–9 (defects-only steady-state round).
  - `R5_carryover.md`: CO5-I1-5, CO5-I2-6, CO5-I3-5 (a)–(e), CO5-I4-8 (a)–(d), CO5-I6-4 (a)–(c).
  - `R6_carryover.md`, two rows targeting I5, both raised mid-task by the coordinator:
    - CO6-I1-8 (optional, from I1);
    - CO6-I3-12 (from I3).
    - I checked the file again before finishing, and no other row targets I5.
  - `VALIDATION_round5.md`: Part IV has 46 of 46 sections labelled, and three "reconcil" lines (see Validation items).
- **Binding context consulted:**
  - PLAN_SPINE, B8, MOR_FOLD_IN (MF-2) and INTEGRATION_DECISIONS (ID-7, ID-10, ID-16, ID-40, ID-42, ID-57).
  - My R5 log.
  - Read-only sources:
    - D2 §6.3 and §8.6;
    - D3 §11 (`RefusalBasis`);
    - D4 §14.3–§14.4;
    - D5 §15.7, §15.8, §15.18, §16.4, §16.7, §16.9, §20.3, §20.5 and §20.6;
    - D7 §23.4.1, §24.3, §25.3, §25.10 and §26.9;
    - D9 §32.2, §33.3, §35.1 and §35.2;
    - D10a App. B.6;
    - D10b §44.4 and §45 (the bead rows cited below).
- **Size (whole file, against the round-6 starting copy of D8):**
  - Words went from 66,976 to 68,827, which is +1,851 (+2.76%). Lines went from 3,081 to 3,121.
  - Outside the drafter notes, growth is +1,779 words (+2.73%).
  - By kind: Rust blocks +374, tables +592, prose +813, drafter notes +72.
  - By section: §27 +598, §28 +545, §29 +217, §30 +151, §31 +340.
  - Of this, +78 is CO6-I3-12, applied after the rest.
  - This is not near zero. The review's own diffs net +980 words (+1,908, −928), measured from its diff blocks.
  - My integration of items 1–9 nets about +1,450, for two reasons:
    - I kept text those diffs deleted, as a loss of rigor. That covers:
      - GATE-ARENA-1's battery, controls and ledger mutants (the review's hunk was −75);
      - §31.9's r4 history and client rule;
      - `c_e`'s round-1 and per-diem text (−29);
      - §29.4's round-3 and r5 history.
    - Item 1 updated the owner columns of four types tables.
  - The R5 carry-over rows and CO6-I1-8 add about +250, CO6-I3-12 adds +78, and the drafter notes +72.
  - I tightened every insertion twice. What remains is new definitions and rules that no existing line could replace:
    - two receipt records (item 6);
    - the `car.itinerary/1` row (item 3);
    - the sandbox authority rule (item 4);
    - two §31.9 recovery bullets (item 8);
    - RC-722 (CO5-I3-5 (c)).
  - Removed text offsets some of it: the duplicate `ActuationOutcome`, `Rational` and `TickInterval` definitions, and the old `Receipt.summary` field.

## Integrity checks after editing

- **Headings:** 95 headings outside code fences, identical to the starting copy. None was added, removed or renamed.
- **Code fences:** 54 fence lines, balanced.
- **Tables:** every row has its header's column count, including the new `car.itinerary/1` DP row, the §28.11 out row, the `PairedRunRef` types row and the rewritten Crew timekeeping row.
- **IDs:**
  - No ID present in the starting copy or the PLAN_round5 Part IV slice is missing.
  - There are two new IDs:
    - DP kind `car.itinerary/1`;
    - **RC-722**, in the 7xx private-actuation family. It was never used or retired anywhere in the plan; 722 appears only as the unrelated R-1 Schedule 722.
  - IDs reworded in place, keeping their numbers: T-GYM-2, GATE-GYM-6, KILL-GYM-DESK, GATE-ARENA-1 (the adversary sentence), GATE-AGENT-2, and §28.8 step 6.
  - Other IDs new to D8 are existing IDs that are now cited: BD-0122, BD-0136, BD-0138, BD-0217, BD-0226, BD-0295, BD-0318, GATE-PLAN-4, WP-63, and the carry-over IDs CO5-I2-6, CO5-I3-5, CO5-I4-8, CO5-I6-4, CO6-I1-8 and CO6-I3-12.
- **Labels:** every new paragraph carries DESIGN, either as "(DESIGN; r6 …)" or inside an existing DESIGN block. No new FACT was introduced.
- **ID-40:** D8 still has 14 lines containing "reconcil", the same count as before. Every one is case (b), bookkeeping or receipt-based recovery. No new use was added.
- **Lint:**
  - Command: `i6_rules_r3.py … D10b … --plan D1…D10b --own D8`.
  - Result: **PASS**. The R15 type lint is D8 0/79 (0 undefined non-opaque names; 79 opaque). The R16 deny-list has 0 hits in D8. The final run reports 321 beads and 697 bead edges, against 320 and 694 earlier in the round. The difference comes from another owner's concurrent D10b edit; D8 adds no bead.

## Review items (R6_review_E)

| Review | # | Decision | What changed (D8 section) | Reason |
|---|---|---|---|---|
| E | 1 | Wholeheartedly | **§27.8 ownership paragraph:** the shared scalars and wire values move to `frr-core`:<br>• `DeskId`, `DpKey`, `WorldGeneration`, `BeliefRev`, `AccessClass`, `SchemaId`, `FieldPath`, `IdemKey`, `TokenBudget`, `Signature`, `SigAlg`, and the `CardRef` address;<br>• in `frr-core::refusal`: `Refusal`, `Repair`, `ProposalPatch`, `RetryClass`, `RcFamily`, `ExitCode`, `RuleRef`, `RepairRef`, `Anchor` and `RefusalBasis`.<br>Meaning stays in the section that sketches each type. BD-0122 compiles authz against core and claim alone; BD-0135 and BD-0235 check the closures, including through `frr-verbs`.<br>**One-line pointers** in the §27.8 types header, the §29.6 `frr-authz` header and the §31.12 `frr-verbs` header.<br>**Owner columns** of the §27.8, §28.7, §29.6 and §31.12 types tables updated (`SchemaId`, `Refusal`/`RcCode`/`Anchor`, `CardRef`, `IdemKey`, `Signature`, `RuleRef`/`RepairRef`, `RefusalBasis`). | A real DAG defect: `authz` and `verbs` named Gym, Belief, Arena and Cab types.<br>**Two deviations.** (a) I added `TokenBudget`. The review missed it: `Refusal` and the verbs envelope carry it, and it was sketched in Cab. (b) I put the list once, in §27.8's existing ownership paragraph, instead of a second copy in the §29.6 header. A second copy would drift. |
| E | 2 | Wholeheartedly | **§28.7 `Receipt`:** `summary: QualificationSummary` is replaced by the signed fields `decision`, `index`, `alpha_i` (assigned level) and `alpha_spent` (cumulative family spend at commit). A signing comment: sign the canonical body minus the signature, persist it, then derive the summary; BD-0226 checks the hash against independently encoded bytes and rejects a changed signed field.<br>**`QualificationSummary.hash`** is "of the canonical signed Receipt".<br>**§28.8 step 5:** "the family's cumulative level spent … derived after signing". | A real circular hash: the summary's hash named the receipt that contained it. Taken as given. |
| E | 3 | Wholeheartedly | **§27.4:** the Car row lists `car.itinerary/1`, "itinerary on delivery" and §16 dated itineraries.<br>**New DP row `car.itinerary/1`:**<br>• trigger: first authorized delivery of a car release or missed booked connection, keyed by car, shipment and source occurrence;<br>• payload: `TripPlanIssue` (D5 §15.8) or `none { reason: NoItinerary }` (§16.7), a disposition only;<br>• default: §16.7's earliest-feasible search, checked by `frr-plan::check`. It commits as `ActionBody::TripPlan` at `InfraChange` (D5 §15.8) in sim and is a draft in real modes (OD-02). The active itinerary and promise stay until a checked replacement applies. The mini defaults it.<br>**§27.7:** the car-event row carries the release and miss fields and raises the DP, with generator "§16.7–§16.8 car-cycle and miss witnesses".<br>**§27.10:** the Car-orders stage carries the GATE-PLAN-4 witness (a delayed miss gets no early replacement and exactly one checked replacement; the promise stays).<br>**§30.4:** points to the default. | A real registration gap: §16.7, §15.8 and §30.4 required a Car action that no DP admitted.<br>**Deviations.** I folded the trigger into the existing car-event channel row instead of adding a separate "Car itinerary triggers" channel row, because it is the same channel, lag and recipient. I also moved the default into the DP row and kept the Car desk's default column to `DH-car-nearest-empty@1`.<br>The `InfraChange` phase was verified at D5:728 (`TripPlan(TripPlanIssue) // … InfraChange phase`) and adopted. |
| E | 4 | Somewhat | **§29.4 "Which rung":** "for that desk, company and target (… target r6)". The rest of the bullet is kept.<br>**§29.8:** "A rung is held per (desk, company, artifact digest, target)". New paragraph **Sandbox rung records (DESIGN; r6)**:<br>• the registered sandbox operator files records scoped to one Test Track instance, from sandbox exercises and synthetic DoA and sign-off evidence (named tests may seed prerequisites);<br>• admission verifies them under the sandbox identity and custody profile, and the matrix, ceiling, pin, delegation, caps and monitors still govern;<br>• a record binds instance, company, desk, artifact and rung and confers sandbox authority only; a real target needs the table's record and both §29.9 switches;<br>• BD-0258: a delegated sandbox session under the default real ceiling completes the scoped release; a copied record, or a real target with the ceiling raised, is refused before reservation. | I agree with the defect: WP-51 and WP-63 could not open a delegated sandbox session without partner promotion.<br>I disagree with the placement. The review rewrote the §29.4 "Which rung" bullet, which dropped its round-3 and r5 history and the "never refused for holding a higher rung" rule, and it put the rung-record rule in §29.4. Rung records belong to §29.8's ladder, so the rule went there, and §29.4 got the one-word target scope. |
| E | 5 | Somewhat | **§30.11:** new paragraph **M2 exact-oracle arm (DESIGN; r6; BD-0197 → BD-0198)**:<br>• a registered mini profile (digest recorded) in which Commercial, Car and Crew choose only from D4 §14.4's menus and every other DP kind runs its default;<br>• the three arms run on a fresh `gen:shortline-mini/v1` roster committed before intake;<br>• each replay must match an enumerated leaf;<br>• it is an M2 result about the profile, and GATE-AGENT-1 keeps the architecture.<br>**GATE-AGENT-2 row:** a ratio of paired sums `Σ(V_Dispatcher − V_F02) / Σ(V_F03 − V_F02)` over every address, with Pass ≥ 0.5, Fail and Inconclusive rules, and "the receipt names the mini profile". | A real gap: full Dispatcher can choose outside every mini leaf.<br>**Deviations.** I condensed the paragraph. In the gate row I kept the r4 sentence "The oracle's denominator rests on §27.10's exactness-of-branch-reuse rule", which the review's row reduced to a bare citation. The review's "a band price outside the menu … fails that check" is covered by "each replay must match an enumerated leaf". |
| E | 6 | Somewhat | **§28.7:** after `TerminalValue`, two new records, `TerminalReferenceReceipt` and `TerminalValueReceipt`:<br>• the paired run, value spec and perimeter;<br>• the D7 §25.10 basis types;<br>• the arms with their artifact digests;<br>• the `EV_H` bounds;<br>• optional paired amounts (ΔEV, ΔTV*, Δoperating).<br>Comments: they are frr-core value records whose home §35.1 registers; the reference resolver accepts only the reference schema, so a proxy cannot qualify a proxy; each arm digest binds the action or policy actually evaluated; `value_spec` pins currency, discount, successor and tail.<br>**§28.7 types table:** a new `PairedRunRef`/`FlowPerimeterRef` row.<br>**§28.11:** a new out row to §24 and §25: BD-0136's receipts from the evaluator or, on a belief-fork run witness, the §24 belief-study driver; BD-0138's refusals.<br>**§28.4 `c_e`:** `CashApplied` is listed among the variants. At each valuation cut Arena takes §23.4.1's open-leg and unapplied-transfer state; an application adds no cash; a partly applied leg is carried net. BD-0138 adds the partial-application check. | A real defect: D7 required two receipt refs that resolved to nothing, and D8 had misstated D7's `TruthEconomicEvent` variants.<br>**Somewhat**, for two reasons. (a) The review's "§35.2 houses" is wrong: §35.2 is the DAG, and §35.1 registers homes. I wrote §35.1, which leaves the home pending I6. (b) Whether `TerminalValue`'s nested closure (`TerminalMethod`, `TerminalSpec`) must also sit in frr-core is not settled (hand-off CO6-I5-2).<br>I kept the existing `c_e` text (the round-1 rename and the per-diem rule) and replaced only the variant list and the carry rule, instead of the review's full rewrite. |
| E | 7 | Somewhat | **§28.8 step 6** is now "Close the campaign, then retire":<br>• a completed request stays behind the live-family wall until the campaign closes (INV-QUAL-02);<br>• only then are clusters retired and case results or keys released, a key only when it cannot derive any active or future confirmation world (§14.4);<br>• a successor rotation uses fresh lineage and inherits the preserved ledger;<br>• BD-0226 tries a discovery read in an open campaign, then checks access after retirement and the continuing index.<br>**GATE-ARENA-1:** the scripted adversary `adv-reselect/1` ranks once on a discovery snapshot frozen before the campaign, cycles, and reads only the ranking and released summaries. A "was" note added. "Reading a completed request's confirmation cases before campaign retirement fails the wall check (r6)."<br>**§28.12 item 5:** "test-only reused-cluster adaptive control". | I agree with the defect: the gate adversary read clusters that INV-QUAL-02 seals.<br>I rejected the review's compression of the GATE-ARENA-1 row. It dropped:<br>• the 2,000 × 500 framing;<br>• the 1,000-campaign power battery;<br>• the named controls (`1 − (1 − α)^500`, asymmetric failures, the constant-level and reset-to-first mutants);<br>• the ledger-mutant list.<br>That is a loss of rigor. I edited only the adversary sentence and added the wall check. |
| E | 8 | Wholeheartedly | **§31.9 `restart`:** a commitment completes recovery; a replacement of the same mutation under a new key needs the definitive no-mutation disposition (with a "was" note).<br>**"Across sessions":** a key-only lookup completes recovery only once the original scope is selected.<br>**New bullet, Definitive disposition:** the status separates an existing disposition, an unresolved lookup and `FinalNoMutation { witness }`. Only the original durable writer supplies the witness, from a recorded zero-mutation rejection or from a fenced and drained old scope (§33.3) whose journal proves no mutation. A missing row, incomplete retention, reduced disclosure or `InProgress` stays unresolved.<br>**New bullet, Lost-reply race (BD-0167, repeated at M2):** pause before reservation, then expire the session; it stays unresolved until fence and drain; after that a replacement is admitted and the late original cannot commit; a committed and lost reply is recovered with one mutation.<br>**§31.12:** `DurableDisposition::FinalNoMutation { witness: Digest }`, the `op.status` Unresolved answer, and the `RetryDisposition` comment. | A real safety defect: a fresh key after an unresolved status could double-mutate. I condensed the text and kept the r4 "was" history and the "never mutates" rule, which the review's rewrite of "Across sessions" dropped. |
| E | 9 | Wholeheartedly | **§27.14 T-GYM-2** has three bullets:<br>• frozen fixtures with a feasible reference schedule, one checker and scorer, and the joint optimum by enumeration or checked bound;<br>• `loss = (EV_joint − EV_desk)/(EV_joint − EV_reference)` with a denominator above its uncertainty; missing support or an unchecked optimum is `Inconclusive`; a checked infeasible desk solution beside a feasible joint one is a failure;<br>• ≤ 5% ordinary loss, a > 10% planted potency control (else inconclusive), and BD-0217's cash-constant invariance.<br>**GATE-GYM-6:** Pass, Fail and Inconclusive rules.<br>**KILL-GYM-DESK:** trigger "a verified decomposition failure on an ordinary fixture with passing potency"; fallback "record the loss or the infeasibility witness". | A real defect: the loss had no denominator, so a shared cash offset flipped the verdict. I verified the review's example (a gap of 4 is 4% of 100, but undefined or sign-flipped when a −100 offset sets the joint value to 0). Taken as given, slightly condensed. |

Counts: 5 wholeheartedly (items 1, 2, 3, 8, 9), 4 somewhat (items 4, 5, 6, 7), 0 disagree. Every "somewhat" accepts the defect and differs only in placement or in keeping text the review's diff would have lost.

## Validation items

- **VALIDATION_round5 "reconcil" lines in Part IV.** All three comply with ID-40 case (b), so nothing changed:
  - L15109, now D8:1803, the `Connector::query` comment "reconcile by key (§29.7 step 7)": receipt-based recovery.
  - L15966, now D8:2664, the 3xx row's RC-314 "release outcome indeterminate: reconcile by key, never retry": receipt-based recovery.
  - L15975, now D8:2673, Retry class: "a reconcile by the original connector key resolves" an unknown send.
- **Labels:** Part IV has 46/46 labelled sections and no unlabelled section. The new paragraphs are labelled DESIGN.
- **MF/ID sweep of the touched text:**
  - MF-2: the new `car.itinerary/1` trigger is an authorized delivery, never truth; the CO6-I1-8 cursor rule holds.
  - ID-7 and ID-42: RC-722 sits in the 7xx family, and the registry stays in §31.
  - ID-10: unchanged.
  - ID-16 and ID-30: the RC-722 adoption is proposed to D5's table, as was done for 721.
  - ID-57: the itinerary producer is in `frr-plan-solve` and the checker in `frr-plan`.
  - No violation found.

## R5 carry-over

| Row | Status | What (D8 section) | Reason |
|---|---|---|---|
| CO5-I1-5 (a) | Already applied | §29.1 (D8:1523) states the label once, citing D1 §0.4 item 2 (r5) | Confirmed; no change |
| CO5-I1-5 (b) | Already applied | §29.7 step 6 (D8:1937) compares the current-use `dependency_heads` (D2 §8.2; r5, CO5-I1-5) | Confirmed; no change |
| CO5-I1-5 (c) | Already applied | `ActorObject` (§27.8, D8:534); `PrincipalRef`, `AccessScope`, `Attestation`, `PermissionRevision` and `type OwnerRef = RoleRef` (§29.6, D8:1901–1912); `DeliveryCursor` as the MF-2 position (§27.8) | Confirmed; no change |
| CO5-I2-6 | Applied | **§28.3 operational reducer:** §14's card holds the intensity law only (`HazardSourceCard`: `bins`, `q`, `exposure_unit`), and the kernel supplies `ExposureIncrement`s.<br>**Admission range:** Arena commits D4 §14.3's `ComparisonRangeReceipt` with its bindings; a receipt for another window or coverage rule is refused; an overrun or incomplete exposure invalidates the measurement.<br>**§28.12 item 2 (T-GYM-9):** one card, two horizon proofs; the shorter window's receipt is refused on the longer one; an overrun invalidates the measurement | As specified |
| CO5-I3-5 (a) | Applied | §27.8: D8's crate-private `ActuationOutcome` duplicate is removed and replaced by a pointer to D5's (`ActuationOutcome`, `PendingEffect`, `AppliedPart`, each `PrivateReason` with one RC-7xx code). The §27.8 types-table §15 row lists `ActuationOutcome` and `PrivateReason` | "Use D5's". **Citation correction:** the row says D5 §15.4.4, but the definitions are at D5 §15.8 (D5:743–758). D8 cites §15.8 |
| CO5-I3-5 (b) | Applied | §27.4 paragraph after the DP table: `Hold { NoEligibleConsist }` is `frr_crew::roster::eligible`'s `RosterRefusal` projected over the whole board (D5 §20.6) | As specified |
| CO5-I3-5 (c) | Applied | **§27.8 DispatcherView comment:** `movement_duty` compiles the request's DutyProposal on delivered timekeeping (`frr_crew::check::movement`); None is missing support, never an RC-402 refusal.<br>**Crew-reservation conflict cause:** new **RC-722** in §31.7 for a crew call not reserved on truth (duplicate member, overlapping commitment, unavailable craft; D5 §20.3), cited in §27.4 | D5 §20.3 asks for "a distinct conflict cause where Cab serializes one (I5 hand-off)". RC-721 remains protected rest only |
| CO5-I3-5 (d) | Applied (mostly already) | §27.7 customs row: the sim column now names `CustomsHold` state and BD-0318, which opens and closes each hold | The r5 row already read D5 §16.9's events; only the hold state was missing |
| CO5-I3-5 (e) | Applied, with one part already done | **`ExposureIncrement` intake:** the §28.3 reducer now names D5 §15.18's `ExposureIncrement` and `ExposureOccurrence`. Applied this round.<br>**RC-407 repair-only cars:** already in the `rule.car_serviceability` row | No change needed for RC-407 |
| CO5-I4-8 (a) | Applied | §29.6 `EffectDraft` gains `card: DecisionCardRef, alternative: AltId` and `afe: Option<AfeId>`, with a comment that the draft is §29's association. The types row adds `AltId` and `AfeId` | D7 removed the effect fields from the card and `AfeRecord`; §29 now carries the association |
| CO5-I4-8 (b) | Applied | §27.7 customs row: the issuing `CustomsAuthority` (D7 §26.9, a `frr-core` value); `UsCbp` and `UsCensus` stay HYPOTHESIS until a CFR chapter read | As specified; no new FACT |
| CO5-I4-8 (c) | Applied | §28.3 `rule.*` brake text: initial and en-route branches with citations:<br>• US: 49 CFR §§232.205, 232.207, 232.209, 232.211 and 232.213;<br>• Canada: TC Part II §§12.9 and 13.1–13.2;<br>• Mexico: NOM-005-ARTF-2023 §§2.5–2.10.<br>"D7 §26.9's brake-test row registers each branch and its exceptions" | The citations are copied from D7 §26.9's row (its 2026-11-28 read); I did not re-read them |
| CO5-I4-8 (d) | Not applicable | — | D7's rename of its `AccessClass` to `DisclosureAccess` needs no D8 change; D8's `AccessClass` is the belief wall class |
| CO5-I6-4 (a) | Applied | §27.8: the `TickInterval` and `Rational` definitions are removed; the header says both are D9 §32.2's. The §31.12 `TickInterval` row cites D9 §32.2 | Removes duplicate definitions |
| CO5-I6-4 (b) | Applied | §27.7 customs row: `CustomsAuthority` is a `frr-core` value; BD-0295 delivers at the scenario lag; BD-0318 opens and closes each hold | As specified |
| CO5-I6-4 (c) | Already applied | D10b §44.4's producer map (desks → BD-0126; doa and verify_receipt → BD-0234; gym::task → BD-0126; arena foils and requests → BD-0135) matches D8 | Confirmed; no change |

## R6 carry-over addressed to I5

### I3 hand-offs

| Row | Status | What (D8 section) | Reason |
|---|---|---|---|
| CO6-I3-12 | Applied | **§27.7 Crew timekeeping row:**<br>• what arrives now includes the crew contacts delivered to that recipient (D5 §20.5 `DeliveredTimekeeping.contacts`);<br>• a report for duty opens duty only for its originating call's action (D5 §20.3), so a superseded or duplicate report writes no journal fact and delivers nothing;<br>• report clock "contacts on the same report clock";<br>• sim generator "the kernel's crew activity journal: duty intervals and `ActivityEvent::Contacted` facts".<br>**§27.4 `crew.call/1` inputs:** "Delivered timekeeping (intervals and contacts, r6)".<br>**§27.4 `yard.pull/1`:** the trigger is the outbound occurrence's boarding cutoff, and the inputs carry its dated per-block boarding cutoffs (D5 §16.4 `boarding_cutoffs`).<br>**§27.7 car-event row:** a missed booked connection is "not ready before the committed `BoardingClosed`" (D5 §17.5).<br>**§30.4 trip-plan inputs:** "dated boarding cutoffs" | Applied as the coordinator asked: D8's actor-side projections now match D5's three r6 changes.<br>• **Contacts:** checked at D5:2940 and :2991, and §20.5 item 6.<br>• **`ReportForDuty { employee, action }`:** checked at D5:2694 and :2970. `ActivityRecord` carries no action ID (D5:2869), so the timekeeping report is not keyed by action; only the truth-side opening is. D5 says "the actor receives ordinary call or hold reports on their own clocks", which is unchanged.<br>• **Boarding cutoff and `BoardingClosed`:** checked at D5:1677, :1692, :2275 and :2409–2410.<br>RC-721 and RC-402 are unchanged. No §27.8 type lists the contents of delivered timekeeping, so §27.8 needed no edit |

### Other rows

| Row | Status | What | Reason |
|---|---|---|---|
| CO6-I1-8 (optional) | Applied | §27.8 `DeliveryCursor` comment: an actor cut carries it only for `VisibilityBasis::Cursor`, never for a non-simulation `Dated` cut (D2 §6.3; r6, CO6-I1-8) | Verified at D2:50 and D2:104. I did not copy the row's reason ("frr-core cannot name frr-gym types") into D8: r6 now places `WorldGeneration` and `BeliefRev` in frr-core (item 1), so that reason no longer holds. See CO6-I5-8 |

### Late hand-offs

| Row | Status | What (D8 section) | Reason |
|---|---|---|---|
| CO6-I1-9 (I1's reply to CO6-I5-8) | Applied | The §27.8 `DeliveryCursor` comment (D8:492–493) now reads `generation: Option<WorldGeneration>` where simulated and `revision: BeliefRev` of this principal ("D2 typed both, frr-core; r6, CO6-I1-9"). The old wording was "`Option<u64>` carrying a WorldGeneration … `u64` carrying this principal's BeliefRev". The CO6-I1-8 sentence stays: an actor cut carries the cursor only for `VisibilityBasis::Cursor`, never for a non-simulation `Dated` cut | Verified at D2:656–660. CO6-I1-9 supersedes CO6-I1-8's u64-carrier point, which D8 never adopted. The frr-core registration of both types remains CO6-I5-1 (I6). Afterwards D8 has 68,829 words (+2.77%), headings 95/95, fences balanced, no ID lost, and the `--own D8` lint gives PASS with D8 0/79 |
| Coordinator cross-check: `ObligationRef` meaning | Applied | **§28.7 types table:** `ObligationRef` is "a reference to an open D7 §26 Rule Book `Obligation` (provision, `ObligationDue`, response)". Its home is `frr-core::key` (D9 §35.1, r6) and its meaning is the §26 Rule Book. A "was" note keeps the old wording ("an open obligation in the §23 stream (its `EconomicLegRef`)").<br>**§28.7 `TerminalValue.residual_obligations`:** a new comment, "§26 regulatory; economic ones stay §23 open legs (§28.4 c_e)" | The old row was a misreading carried over from earlier rounds. Every other use is regulatory:<br>• D8:441 `RegulatoryObligationViolated(ObligationRef)`;<br>• D6 §18.5 `ObligationSet` and `ProgramBasis::Obligation`;<br>• D5 `BrakeReadiness`;<br>• D7:3076 `Obligation { provision, due: ObligationDue, response, … }` (§26.9).<br>§28.4's residual-obligation record also carries economic liabilities (contracts, debt, closure costs). The `c_e` bullet already carries those as §23.4.1 open legs at each valuation cut. I named that path in the comment instead of adding an `EconomicLegRef` field: `TerminalValue` is now `frr-core`, and `EconomicLegRef` has no `frr-core` home (it does not appear in D9), so the field would add a reverse edge. I6 is fixing the matching D9:803 citation. Afterwards D8 has 68,885 words (+2.85%), headings 95/95, fences balanced, no ID lost, and the `--own D8` lint gives PASS with D8 0/79 |

### I6 hand-offs

| Row | Status | What (D8 section) | Reason |
|---|---|---|---|
| CO6-I6-2 (I6's reply to CO6-I5-2) | Confirmed and aligned | **§28.7 receipt comment:** the receipts are declared in frr-core with `TerminalValue`, `TerminalMethod` and §25.10's basis types (D9 §35.1; r6, CO6-I6-2). `TerminalSpec` and `DecisionErrorBound` stay in `frr-gym::task`, cited by `value_spec`. The old wording was "§35.1 registers the home".<br>**`TerminalMethod` comment:** "frr-core (r6, CO6-I6-2)".<br>**§28.7 types table:** the `PairedRunRef`/`FlowPerimeterRef` row adds `TerminalValueReceiptRef` and `TerminalReferenceReceiptRef`, with owner `frr-core::key` digests (D9 §35.1). The `ObligationRef` owner is `frr-core::key`, with its meaning still §23 Paymaster. That meaning was later corrected to the §26 Rule Book (see Late hand-offs) | Verified at D9:797–806.<br>• No reverse edge: `TerminalMethod` is fieldless, and `TerminalValue` names only `Money`, `Ratio`, `TerminalMethod` and `ObligationRef`.<br>• The receipts' `ArtifactDigest` is already a `frr-core` digest (§27.8 table).<br>• D8 does not name `HandoverPolicyRef` or `DisposalMarketRef`, so no edit was needed for them.<br>• This closes the open home question noted under items 6 and CO6-I5-2.<br>Afterwards D8 has 68,859 words (+2.81%), headings 95/95, fences balanced, no ID lost, and the `--own D8` lint gives PASS with D8 0/79 |

## Proposed changes to binding decisions

None. No item reverses MF, ID, B8 or a spine principle.
- Item 1 applies ID-7 and ID-42 (one refusal registry in `frr-core::refusal`) and D9 §35.2's DAG.
- RC-722 follows ID-16 and ID-42's 7xx family. Like RC-721, it is proposed to D5's table.

## Hand-offs to other owners

Each is appended to `R6_carryover.md` as CO6-I5-n.

- **I6 (D9):**
  - **CO6-I5-1:** §35.1 registers the new frr-core homes from D8 §27.8 (r6, review E item 1):
    - `DeskId`, `DpKey`, `WorldGeneration`, `BeliefRev`, `AccessClass`, `SchemaId`, `FieldPath`, `IdemKey`, `TokenBudget`, `Signature`, `SigAlg` and the `CardRef` content address;
    - `AltId` in `::key` (beside the existing `DecisionCardRef` and `AfeId`), because §29.6 `EffectDraft.alternative` names it;
    - in `::refusal`: `Refusal`, `Repair`, `ProposalPatch`, `RetryClass`, `RcFamily`, `ExitCode`, `RcCode`, `RuleRef`, `RepairRef`, `Anchor` and `RefusalBasis`.
    - The §35.1 note "fields name §27.8 `WorldGeneration` and `BeliefRev`" becomes frr-core's own types.
  - **CO6-I5-2:** §35.1 and §35.2 house `TerminalReferenceReceipt` and `TerminalValueReceipt` (D8 §28.7) with `PairedRunRef`, `FlowPerimeterRef` and D7 §25.10's basis types. State whether `TerminalValue` and its `TerminalMethod`/`TerminalSpec` closure also sit in frr-core, or which lower pure crate holds them, so AFE and Train Order need no arena edge.
  - **CO6-I5-3:** §33.3 step 5: only the original writer issues `DurableDisposition::FinalNoMutation { witness }`, from a recorded zero-mutation rejection or after it fences and drains the old scope and its retained journal proves no mutation for the exact request. Otherwise `op.status` answers Unresolved, and a late original after the fence cannot commit (D8 §31.9, §31.12).
- **I6 (D10a, D10b):**
  - **CO6-I5-4:** App. B.6 adds a row for **RC-722**, as for RC-721 (D10a:1368): a crew call not reserved on truth, D5 §20.3's conflict cause, in the 7xx private family. The D10a:1641 line ("App. B.6 registers RC-406 and RC-721 (I5)") adds RC-722.
  - **CO6-I5-5:** bead acceptance in §45:
    - BD-0122 compiles `frr-authz` against core and claim alone;
    - BD-0135 and BD-0235 check consumer closures, including through `frr-verbs`;
    - BD-0126 adds the `car.itinerary/1` DP and its default;
    - BD-0175's GATE-PLAN-4 witness adds the delayed miss report;
    - BD-0136 emits both terminal receipts;
    - BD-0138 adds the proxy-as-reference refusal, the receipt bound to another run or basis, and the partial `CashApplied` check;
    - BD-0167 adds the lost-reply race;
    - BD-0197 and BD-0198 add the mini profile and the ratio of paired sums;
    - BD-0217 and BD-0218 add the loss formula, the cash-constant invariance and Inconclusive;
    - BD-0226 adds the receipt hash check, the open-campaign wall read and the rotation;
    - BD-0225 and BD-0227 add the `adv-reselect/1` adversary;
    - BD-0258 adds the sandbox rung records.
- **I3 (D5):**
  - **CO6-I5-6:**
    - (a) `PrivateReason` gains a crew-reservation-conflict variant (for example `CrewCallConflict`) mapped to RC-722, plus a §15.8 table row. That closes §20.3's "distinct conflict cause (I5 hand-off)".
    - (b) The §16.7 M1 witness adds the delayed miss report: no replacement before delivery, exactly one checked replacement after it, original promise kept.
    - (c) Optional: §15.8's `TripPlan` comment names D8 §27.4 `car.itinerary/1` as its DP.
    - (d) For information: CO5-I3-5 (a) cited §15.4.4 for `ActuationOutcome`, which is at §15.8.
- **I4 (D7):**
  - **CO6-I5-7:**
    - (a) §25.10 (D7:2457) says §35.2 places the receipt schema. It should say D8 §28.7 defines `TerminalReferenceReceipt` and `TerminalValueReceipt`, with the home registered in §35.1.
    - (b) The D7:157 opaque list resolves the two receipt Refs to those records; `PairedRunRef` and `FlowPerimeterRef` are frr-core digests (D8 §28.7 types table).
    - (c) `AltId` is declared in `frr-core::key` (CO6-I5-1).
- **I1 (D2):**
  - **CO6-I5-8 (optional):** r6 places `WorldGeneration` and `BeliefRev` in frr-core (D8 §27.8), so D2 §8.6's `DeliveryCursor.generation` and `.revision` may now be typed. This revisits CO5-I5-5 (a), which was closed for the reason that no longer holds. Keeping the `u64` carriers is also acceptable.
- **I2 (D3, D4):**
  - **CO6-I5-9:**
    - (a) `RefusalBasis` is declared in `frr-core::refusal` with §11's variants. Its fields `LegalCiteRef`, `SnapshotId` and `PolicyRevision` need frr-core homes or digest references (with I6, §35.1).
    - (b) Optional: D4 §14.4's mini default rule may list `car.itinerary/1` among the defaulted kinds; the existing "every other kind defaults" rule already covers it.

## Verification record and unverified facts

- **Verified against the drafts (read-only):**
  - D5 type locations:
    - `TripPlanIssue` and `ActuationOutcome` are at §15.8 (D5:739, :743);
    - `NoItinerary` is at §16.4;
    - `movement_duty` is at §15.7;
    - `ExposureIncrement` is at §15.18;
    - `CustomsHold` is at §16.9;
    - `RosterRefusal` is at §20.6;
    - the crew-call reservation and its conflict cause are at §20.3 (D5:2689).
  - D7: §23.4.1's `TruthEconomicEvent` has four variants including `CashApplied`; §24.3 and §25.10 name the two receipt refs; D7:157 lists them as Roundhouse types.
  - D9:
    - §35.1 already houses `DecisionCardRef`, `AfeId` and `CustomsAuthority` in `frr-core::key`, and `Pin`, `PrincipalKind` and `ProviderLaneId`;
    - §33.3 step 5 is the fence and reservation rule;
    - §32.2 defines `Rational` and `TickInterval`.
  - D2 §6.3 and §8.6: the `Dated` cut has no cursor.
  - D10a App. B.6: RC-721's row; RC-722 is unused.
- **Review arithmetic (item 9):** a 4-point gap is 4% of a joint value of 100. With a shared −100 offset, the joint value is 0 and the ratio is undefined. With a feasible reference, the normalized loss is the same under both.
- **Review fact verified and adopted:** item 3's `InfraChange` phase for `TripPlan` (D5:728).
- **Review diff sizes:** measured from `R6_review_E.md`'s diff blocks. Net +980 words: item 1 +104, item 2 +71, item 3 +162, item 4 +112, item 5 +127, item 6 +176, item 7 −21, item 8 +99, item 9 +150.
- **Still HYPOTHESIS:** the `UsCbp` and `UsCensus` authority names, pending a CFR chapter read (unchanged from r5).
- **Not re-read:** the brake-test citations in §28.3. They are copied from D7 §26.9's 2026-11-28 read.
- **Pending another owner:** the frr-core home of the terminal receipts and their `TerminalValue` closure (CO6-I5-2). Now resolved by CO6-I6-2 (see I6 hand-offs).
- **No web access was needed.** No new external fact was introduced, and nothing was downloaded.

## Structural-versus-polish estimate and steady state

- **Structural: about 80% of the changed text.**
  - Every review item fixed a real defect:
    - item 1: a DAG violation through `authz` and `verbs`;
    - item 2: a self-referential signed hash;
    - item 3: an unregistered Car action;
    - item 4: no sandbox authority;
    - item 5: an oracle gate on the wrong action space;
    - item 6: unresolvable receipt refs and a misstated cash variant;
    - item 7: an adversary reading sealed clusters;
    - item 8: a double-mutation path in recovery;
    - item 9: an undefined loss.
  - Also structural: RC-722 (CO5-I3-5 (c)) and the removal of three duplicate type definitions.
- **Polish: about 20%.** Citations and owner columns (CO5-I4-8 (b)/(c), CO5-I6-4 (b), CO5-I3-5 (d)/(e)), "was" notes, the CO6-I1-8 cursor note, the CO6-I3-12 projection alignment, and drafter notes.
- **Steady-state verdict: near steady, not yet steady.**
  - §27 and §31 are steady after this round's registration and recovery fixes.
  - §29 and §30 are steady. Their items were scope edges (sandbox target, mini profile) inside settled mechanisms.
  - §28 is near steady. The receipt home and type-ownership questions remain open with I6 (CO6-I5-1, -2).
  - No doctrine, architecture or gate threshold changed, and growth fell from +6.9% (r5) to +2.6%.
  - Every item this round was a cross-document seam (DAG homes, D5 and D7 types, bead fixtures), not an internal D8 design gap.
  - Round 7 should be polish only for D8, once I6 lands the §35.1 homes and the bead acceptance.

## Round 6b (fresh-eyes sweep)

- **Inputs:**
  - `R6_validation_fresh_eyes.md` §5, defects 7 and 10;
  - the shared contract `R6b_contract.md`, which pre-assigns BD-0326 and gives the TASK-BILLING-AUDIT field list.
- **Edits:** D8 only, with the Edit tool, each marked "r6b (R6 fresh-eyes #n)". Every change replaces text or adds the smallest needed row.

| Defect | Decision | What changed (D8 section) | Reason |
|---|---|---|---|
| 7: TASK-BILLING-AUDIT is a name, not a task | Wholeheartedly | **§27.4:** the Commercial desk lists `commercial.bill_audit/1` (cadence "per billing cycle"). A new DP row:<br>• trigger: authorized delivery of a billing cycle's issued bills;<br>• brief: each billed `ChargeComponentRef` with its `ChargeLine` basis and authority receipt, plus delivered car events and shipper messages;<br>• action: `flags: [flag(charge_component: ChargeComponentRef, reason)]`, with the reason one of D7 §22.8's eight classes;<br>• default: flag nothing.<br>**§27.7 Booked accounts row:** issued bills are delivered to Commercial each billing cycle (§22.9 billing fold; partner records under OD-11).<br>**§28.9 TASK-BILLING-AUDIT row:**<br>• ≥ 20 fresh sealed `gen:shortline/v1` worlds with a registered leak overlay over §22.9's priced components in the eight classes;<br>• plants recorded evaluator-side as (`ChargeComponentRef`, class), and each kept only if §22's engine detects it from evidence delivered to Commercial;<br>• matching on `charge_id` and `line` (and `revision` where billed) plus the class; an omission is named by the component its occurrence derives (D7's `ChargeId` = H(shipment, obligation, occurrence));<br>• each plant matches at most one flag, and per-world matched, missed and unmatched counts are reported;<br>• the scored subject is the agent, frozen by digest before the worlds are drawn, against the flag-nothing default.<br>BD-0205 compiles the task | The task had no desk, DP, action, generator, matching rule or subject.<br>**Checks:**<br>• the components and `ChargeComponentRef { charge_id, line, revision }` are at D7:178 and :1083;<br>• `ChargeId` is H(shipment, obligation, occurrence) at D7:661, so an omitted line can be named;<br>• the eight classes are D7:447's list;<br>• D8 had no channel for issued bills, so I extended the existing Booked accounts row rather than adding one.<br>**Agent as subject:** this follows D7:447 ("an agent must find them") and GATE-ECON-9's Pass ("the task is admitted"). §22's engine is used only to check that each plant is detectable, never as a scored subject.<br>**GATE-ECON-9's numbers live in D7** (D7:902; D10a:577 names §22.15 as the owner row), so recall and precision are handed off (CO6-I5-10). D8 defines only the matching rule and the counts |
| 10: EC-2's demotion half has no inputs | Wholeheartedly | **§29.6:**<br>• `StandingDelegation.t_detect: Duration`, the declared 95th-percentile detection time, registered before GATE-AUTH-3's runs;<br>• the `monitors` comment points to §29.8;<br>• `MonitorSpec` gains `window: Option<Duration>` (None means since grant);<br>• `DelegationState` gains `Expired`: `Suspended` follows a monitor trip until an officer renews at a new epoch, and `Expired` means past `expires_at`. Neither releases (RC-310).<br>**§29.8, new Monitors paragraph (values TARGET, registered with the campaign):** each monitor's statistic, window and threshold:<br>• `mon.drift/1`: an e-process against the `CalibratedTwin`, since grant, e ≥ 100;<br>• `mon.override/1`: 24 h, > 5%;<br>• `mon.refusal/1`: 1 h, > 10%;<br>• `mon.complaint/1`: 7 days, ≥ 3;<br>• `mon.feed/1`: input age beyond `max_age` of 15 min.<br>A trip sets `Suspended` before the next release.<br>**§29.9:** `frr-release` accepts a third command, `monitor.observe`, which carries delivered monitor inputs with their evidence digests and cursors; `frr-release` computes the statistics itself.<br>**§29.4 truth table:** delegation states {none, live, suspended, revoked, expired}, giving 1,440 × 120 = 172,800 vectors (was 138,240). The count is updated in §29.4, §29.13 item 1, GB-AUTH-2's equation and PO-AUTH-6, and a named vector is added (`Suspended` or `Expired` → RC-310).<br>**§31.7:** RC-310 reads "revoked, suspended, expired or stale epoch".<br>**GATE-AUTH-2:** planted trips of each monitor, including a withheld input; BD-0326 runs the campaign.<br>**GATE-AUTH-3:** a trip within `StandingDelegation.t_detect`; `t_detect` (3 days, TARGET, GB-AUTH-1) and the monitor values are fixed with BD-0326's campaign before its first run, and a change starts a new campaign | Each of the defect's failures is closed:<br>• "demote on a monitor trip" now has monitors and an input path;<br>• `t_detect` is declared;<br>• the enum and the truth table agree on five states;<br>• the expired vectors are typed;<br>• the threshold is fixed before the runs.<br>**`mon.feed/1` is fail-closed**, so a less-trusted `frrd` cannot keep a delegation live by withholding inputs.<br>**§30 needed no change.** It has no delegation or monitor text; the defect's §30 pointer has nothing to fix there.<br>**Left to other owners:** the §14 sandbox connector row is I2's (CO6-I5-12), and BD-0326 and BD-0259 are I6's (CO6-I5-11) |

- **New IDs (DESIGN):**
  - DP kind `commercial.bill_audit/1`;
  - monitor schemas `mon.drift/1`, `mon.override/1`, `mon.refusal/1`, `mon.complaint/1` and `mon.feed/1`;
  - the `frrd` → `frr-release` command `monitor.observe`;
  - the `DelegationState::Expired` variant.
  - None was used or retired before. No PO, GATE, KILL or RC ID was added; RC-310's meaning was widened in place.
- **Checks after r6b:**
  - D8 has 69,479 words, +2,503 (+3.74%) against the round-6 start; r6b itself added +594.
  - Headings 95/95, 54 fence lines balanced, no table-width errors, no ID lost against the baseline or PLAN_round5.
  - The `--own D8` lint gives **PASS**, with R15 D8 0/79 and R16 0.
- **Hand-offs** (appended to `R6_carryover.md`):
  - CO6-I5-10 (I4): GATE-ECON-9's recall and precision, and the §22.15 pointer.
  - CO6-I5-11 (I6):
    - BD-0205, BD-0123 (172,800), BD-0326 and BD-0259;
    - RC-310's text in App. B.6;
    - a note that CO6-I4-9 (b) quotes the superseded `ObligationRef` wording.
  - CO6-I5-12 (I2): the §14 sandbox connector's monitor inputs, and optionally the leak-overlay card.
- **Not verified:** the monitor thresholds, windows, the e ≥ 100 level and `t_detect` = 3 days are TARGET values for registration, not measured facts. No external source was needed.
