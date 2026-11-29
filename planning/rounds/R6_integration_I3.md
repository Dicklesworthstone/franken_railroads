# R6 integration log: I3 (D5 §§15–17, §20; D6 §§18–19)

Integrator I3, 2026-11-28. Review integrated: `planning/rounds/R6_review_C.md` (items 1–8; a defects-only steady-state check). Files edited, all with the Edit tool:
- `planning/drafts/D5_trainsheet_tripplan_hump_crew.md` (3,222 → 3,276 lines, including the CO6-I5-6 hand-off)
- `planning/drafts/D6_sectiongang_railmill.md` (1,124 → 1,131 lines)

Rows were appended to the end of `planning/rounds/R6_carryover.md` (CO6-I3-1…14).

Binding context checked: PLAN_SPINE, B8, MF-1…18 and ID-1…57. The rulings that mattered most:
- ID-57: solver-free `frr-plan`, with no planning-crate edge to `frr-kernel`;
- the §15.3 rule that shared value types live at the graph root;
- ID-10: Mexican crew duty is scenario data, otherwise RC-406;
- ID-40: reconcile wording;
- ID-46: `DrawKey`;
- CF-01, CF-02, CF-05 and CF-06.

No new PO, GATE, KILL, OPEN, FX or RC ID was minted, and no retired ID was reused. RC-722 is D8's code, adopted (CO6-I5-6). The new names are:
- types: `TonnageRatingRow`, `CrewContact`, `ContactInitiator`;
- the `PrivateReason::CrewCallConflict` variant (RC-722);
- event variants: `YardEvent::BoardingClosed` and `ActivityEvent::Contacted`;
- `NetEvent::RestrictionApplied` and `RestrictionCleared`, which replace `RestrictionChange`;
- fields: `StopPlan.boarding_cutoffs`, `RunOccurrence.boarding_cutoffs`, `TripLeg.board_at_stop`, `RunTimeTable.tonnage`, `DeliveredTimekeeping.contacts`, `ActivityJournalView.contacts`, `AnnualRateResult.designation` and `AnnualRateResult.designated_track_mm`;
- `UnitRestriction`'s identity and selector fields.

Every replaced text keeps a "was" note with an r6 tag.

**Counts.** 7 wholeheartedly agree, 1 somewhat agree, 0 disagree.

**Lint.** `i6_rules_r3.py`, run with all eleven drafts and `--own D5 D6`, returned **RESULT: PASS** with 0 errors and 22 notes:
- R15 type lint, undefined non-opaque names: D5 0 and D6 0 (opaque: D5 102, D6 71);
- R16 deny-list: 0 hits in every file;
- no note is new to D5 or D6. The R11 partial-proof notes for PO-ASSET-3 and PO-MICRO-5 predate this round.

After the CO6-I5-6 hand-off I re-ran the lint. It again returned **RESULT: PASS** with 0 errors, and R15 and R16 are unchanged for D5 and D6. There are now 25 notes. The three new notes all concern PO-EPI-3, which D2 and D10a own and other integrators edited concurrently: R10 for GATE-EPI-1 and GATE-REG-2, and R11 for PO-EPI-3. None concerns D5 or D6. After the CO6-I6-1 hand-off I re-ran it again. It returned **RESULT: PASS** with 0 errors and the same 25 notes, and R15 (D5 0/102, D6 0/71) and R16 (0 hits) are unchanged.

## 1. Review items

| Review | Item | Decision | What changed (file, section) | Reason |
|---|---|---|---|---|
| R6 C | 1 Reverse type imports | Wholeheartedly agree | **D5 §15.3:** the `DrawKey` row now also covers `StreamNamespace` and `RangeSpec` (`frr-core::rng`). New rows: `EventBudget` (`frr-core::time`) and `OwnerClass`/`WeekTime`/`LocalService`/`IndustryStop` (`frr-core::service`), both as the review gave them. I added a fourth row of the same defect class: `AdhesionClass`/`MicroVariant` (`frr-micro::table`; `TableKey` and `ProducerManifest` name them). **§15.5:** crate comments on those declarations; `IntervalMilli` moved to §16.4; `DClass` cite fixed (D9 §36.2, was "§34"); BD-0095 bullet says "with `frr-kernel` absent from its dependency closure". **§16.4:** `ReplayRequest.world`, `OperatingPlanBody.world`, `CheckReceipt.world` and `WorldMismatch` are now the `Blake3` digest, `ReplayReceipt.trace` is `Blake3`, `.determinism` is `Determinism`, and the supporting-declaration comment lists the three `frr-core::service` values. **§15.13:** `ProducerManifest.d_class: Determinism`. **§17.6:** `LocalService` and `IndustryStop` are declared in `frr-core::service` | Confirmed on the text. `frr-plan` named `WorldIdentity`, `EventBudget`, `TraceDigest`, `DClass`, `StreamNamespace`, `OwnerClass` and `IntervalMilli`, which were either kernel-private or unplaced. `frr-yard` used `frr-plan`'s `WeekTime` while `frr-plan` used `frr-yard`'s `LocalService`: a reverse edge in each direction under D9 §35.2. The micro pair is the same defect, so fixing only the reviewer's list would have left BD-0095 to invent a placement |
| R6 C | 2 Boarding cutoff producer and close event | Wholeheartedly agree | **D5 §16.4:** `StopPlan.boarding_cutoffs`, `RunOccurrence.boarding_cutoffs` and `TripLeg.board_at_stop`; the `TripLeg.cutoff` comment says it is copied from the row. **§16.6:** the dated execution witness binds `board_at_stop` and checks the cutoff against the expanded row. **§17.4:** `YardEvent::BoardingClosed` added, plus the pull-and-assemble bullet. **§17.5:** the connection-standards text now replaces "Pin the cutoff convention on the plan" (was-note kept), a new "Cutoff producer" bullet, and the fixture extended (substituted 10:00 cutoff refused; same-tick `BoardingClosed`) | Confirmed: no template or occurrence carried a cutoff, and Hump had no close event to observe. Wording choices: "rejects a missing or duplicate pickup cutoff and any cutoff later than the stop's departure" for the review's "closes after departure". BD-0096's role is "run expansion", which §16.6 already assigns to the checker |
| R6 C | 3 Queued report bound to its call | Wholeheartedly agree | **D5 §20.3:** the reservation bullet is replaced by the review's text, with BD-0115's old-versus-replacement restore case and a was-note. **§20.5:** `ReportForDuty { employee, action }` | Confirmed: `ReportForDuty { employee }` cannot tell call A's queued report from call B's when both reserve the same employee for the same job and tick |
| R6 C | 4 M1 tonnage rating | Wholeheartedly agree | **D5 §15.13:** `RunTimeTable.tonnage`, `TonnageRatingRow` and its basis comment; an "M1 tonnage producer" bullet with the 11 m/s control. **§15.15:** the decision-class row is split into an M1 T2a row and a T2b row outside the M1 support. **§16.6:** the tonnage row reads `TonnageRatingRow`s, and a travel-time row alone never admits a consist | Verified from D4 §14.4's cards: 2 × 2,000 kW / 11 m/s = 363.6 kN; resistance = 324,796 + 25,600 + 470·11 + 44·11² = 360,890 N; one locomotive gives 181.8 kN. At 11 m/s the effort is power-limited, because the 400 kN continuous limit does not bind. 2,760 t is D4's stated gross. 11 m/s is labelled DESIGN, a synthetic requirement and not an operating standard |
| R6 C | 5 Restriction identity and applicability | Wholeheartedly agree | **D5 §15.5:** `NetEvent::RestrictionApplied { row }` and `RestrictionCleared { source, revision }` replace `RestrictionChange { unit }`; the `UnitState.max_mm_s` comment says the cache is valid only for whole-unit, all-movement rows. **§15.6:** `UnitRestriction` gains source, revision, network version, `(UnitId, SpanRef)` slices and `applies_to`, with a was-note; the comment names D6's `SlowOrderId` and `MovementClassSet`. **§15.7 grant check 4:** "applicable to this movement on the traversed coverage", minimum cap, zero refuses passage. **§15.13:** the key bullet says the profile uses the same filtered slices, and the fixtures have distinct selectors and partial overlap. **§15.18:** the §18 row describes one row per `SlowOrder` revision. **D6 §18.6:** the DESIGN paragraph is replaced by the review's text with a was-note, and the `RestrictionCause` comment is updated | Confirmed: a unit bitset and a cap cannot apply or clear one of two overlapping orders with different selectors, or recover partial-span coverage. The fixture extension sits in D5 §15.13, where PO-MICRO-2's fixtures already live, and D6 cites it, so there is one source |
| R6 C | 6 §213.237 rate on designated length | Wholeheartedly agree | **D6 §18.5:** `AnnualRateResult` adds `designation` and `designated_track_mm`, with `tested_miles_milli` as a diagnostic and `rate_milli` display-only. Reducer step 4 is replaced (exact length, rational threshold before rounding, zero or unsupported denominator → insufficient evidence; was-note). New "PO-MOW-1 control (BD-0231)" sub-bullet with a FACT quote | **FACT verified:** 49 CFR §213.237(a), govinfo 2025 annual edition (saved copy re-read): "service failure rates per rail inspection segment", "0.1 service failure per year per mile of track for all Class 4 and 5 track". Arithmetic: 2/25 = 0.08 is not a miss; 2/15 ≈ 0.133 would wrongly open (d) |
| R6 C | 7 Realized crew contact for the verifier | Wholeheartedly agree | **D5 §20.5:** `DeliveredTimekeeping.contacts`, `ActivityEvent::Contacted(CrewContact)`, `CrewContact`, `ContactInitiator`, a fold-order comment with a was-note, and `ActivityJournalView.contacts`. Item 6 now records contact as that point fact and ties PO-CREW-5's callback and disruption controls (BD-0094) to identical interval records | Confirmed: item 6 asked for the fact but provided no event or prefix field, so the PO-CREW-8 verifier would have had to read guard-classified rest |
| R6 C | 8 Growth-life gate needs a life result | **Somewhat agree** | **D6 §18.11:** the GATE-ASSET-5 TARGET is replaced (nonempty frozen roster, ±30% per matched MGT life, empty or missing → unadmitted; was-note). **§19.8:** the T-ASSET paragraph is kept, plus a new "T-ASSET-4 life receipt (BD-0178)" DESIGN paragraph with a FACT block from ORD-88/13. **§19.11:** GATE-MAT-3 is rewritten to the review's dispositions | **Agree** with the gate, the life receipt, the 52.0 MGT reproduction candidate and the cycles-to-MGT mutant. **FACT verified** from ORD-88/13 (Orringer, Tang, Gordon, Jeong, Morris, Perlman, October 1988): the safe crack growth life is gross tonnage from a "detectable" 10% HA size to critical size; Table 29 gives 27.2 / 52.0 / 90.0 MGT (outside / nominal / inside); 52.0 MGT is the baseline; §6 says "calibrated to one field test data point". **Kept against the diff**, because the rules say not to lose rigor: (i) "Label a model with the report's fitted inputs running against its own outputs as reproduced", a general rule for all T-ASSET tests that the diff dropped; (ii) GATE-MAT-3's "Fail: ASSET gates cannot pass" and its r4 held-text provenance. Source access: the review's rosap link and the FRA copy returned HTTP 403 to a plain tool UA, which was not worked around. I read the UNT web-archive copy of the Volpe PDF instead (199 pp.) and cited both |

## 2. Proposed changes to binding decisions

None. Item 1 enforces ID-57 and the §15.3 root rule rather than changing them. Item 8 keeps GATE-ASSET-5's ±30% TARGET, and items 2–7 sit inside existing contracts.

## 3. Validation items (VALIDATION_round5.md)

- **IDs lost:** 0 overall, and none in §§15–20. This round removes no ID. `RestrictionChange` was an enum variant, not a registered ID.
- **MULTI-DEF candidates:** 0, none in §§15–20.
- **Sections over 20 lines with no evidence label:** none. The new text carries FACT, DESIGN or TARGET labels.
- **ID-40 "reconcil*" lines in my files.** I re-grepped after the edits. There are four: D5 PO-CREW-9 and GATE-CREW-1 (pay quantities against duty intervals), D6 §18.7's Paymaster paragraph, and GATE-MOW-3 (work events against Paymaster's summary replay, already tagged ID-40(b)). All four are case (b) bookkeeping, so nothing changed. No twin-versus-public "reconciliation" wording exists in D5 or D6.

## 4. R5 carry-over (rows owned by I3)

| Row | Status | Where, or why |
|---|---|---|
| CO5-I1-3 (a)–(d) | Already applied (confirmed) | (a) D6 §18.1 cites D1 §0.4 item 2. (b) D6 §18.3 `AssetVersion`. (c) D5 §15.4 uses D9's `Tick` newtype (was-note at §15.4). (d) D5 §17.8 OETA known-answer fixture (expected 2/3) |
| CO5-I5-1 | Already applied (confirmed) | D5 §15.8 defines `TruthView`, `PendingEffect` and `AppliedPart` (the actuation-lifecycle block) |
| CO5-I5-2 (a)–(c) | Already applied (confirmed) | D5 §20.6 `roster::eligible`, `LastPerformed` (SOR/2026-141 s.6) and the `CaRemoteControlLocomotiveOperator`/`CaRailTrafficController` cert kinds |
| CO5-I2-4 (a) | Applied | D5 §17.14 OPEN-YARD-4 now states OPEN-SRC-1's by-period default (D3 §11.13), with a was-note for r4–r5 |
| CO5-I2-4 (b) | Applied | D5 §16.9: "A border crossing is not an interchange" now cites D3 §12.5's `BorderCrossing` and `Interchange.crossing` as done |
| CO5-I2-4 (c) | Applied | D5 §15.18 §13 Fieldbook row: `InfraMember` as meso realizations; `MeetPoint`s as candidate paths, with the kernel minting units from their `SpanRef`s and checking meet feasibility on actual consists (D3 §13.10). §15.13 `ProducerManifest.profile` cites BD-0305's 3DEP `ProfileDigest` (D3 §12.7) |
| CO5-I2-4 (d) | Applied | D5 §20.4 Mexican instance: `gen:shortline-mx/v1`'s card (D4 §14.4, BD-0308) supplies the declared synthetic profile. Until then the family cannot seal for crew-scored tasks, and no result transfers |
| CO5-I4-7 (a) | Applied | D5 §16.9 Owners: the handler evaluates D7 §26.9 `CustomsPredicate`s (BD-0317). `BorderInput.issuer: CustomsAuthority`, which D9 §35.1 places in `frr-core` (was `PartyId`) |
| CO5-I4-7 (b) | Applied | D5 §20.4: "Rest start and end" cites §26.9's 08:00 reading row, "Business days" the business-calendar row (both by digest), and "Base clauses before extensions" the §26.9 clause rows, BD-0304 and BD-0287. `HosClause.rows` already cites §26.9 |
| CO5-I4-7 (c) | Applied | D5 §17.4 en-route FACT bullet: D7 §26.9's brake-test row (BD-0309), cited by `BrakeReadiness.obligations`, with the fixture run by BD-0111 |
| CO5-I4-7 (d) | Applied | D6 §18.5 Canadian DESIGN cites D7 §26.9's Subpart F clause rows and `ca.subpart_f.category` (BD-0284) |
| CO5-I4-7 (e) | Already applied (confirmed) | D5 §20.6's HYPOTHESIS default: no cross-border recognition is assumed, and a Rule Book row can admit one. No row is registered in D7, so nothing changes |
| CO5-I4-7 (f) | Applied | D5 §20.4: `Some(Ca)` (was `Some(CA)`) |
| CO5-I6-3 (a) | Applied | D5 §16.9 Owners cites BD-0318 (WP-37 extends `frr-kernel`) and BD-0295 |
| CO5-I6-3 (b) | Applied, plus hand-off | D5 §20.12 KILL-CREW-PAIRING names its runner: BD-0296/0297 for the board-rules arm, plus an M3 exact-oracle extension of the §20.9 harness. I6 adds that bead and the filer (CO6-I3-10) |
| CO5-I6-3 (c) | Applied | D6 §19.8: only §18.11's BET-7 trigger fires KILL-PHYS-GYM, and missing the TARGET's other conditions fails the TARGET without firing the kill. D10a §40.6 row 25 can close (CO6-I3-11) |
| CO5-I6-3 (d) | Applied | Same edit as CO5-I4-7 (f) |
| CO5-I6-3 (e) | Confirmed and cited | BD-0304's clause list is cited in D5 §20.4, BD-0175 is cited in the PO-CREW-6 row, and BD-0111 ← BD-0309 is cited in §17.4 |

## 5. I1 hand-offs (CO6-I1-5)

| Row | Status | Where |
|---|---|---|
| CO6-I1-5 | Applied | D5 §15.22 KILL-KERN-CONT now states D1 BET-9's census: a roster pinned before M4 refinement and one final disposition per entry (BD-0243). It fires if K > N/2, clears if K + U ≤ N/2, and is otherwise unresolved. BD-0244 files it beside its GATE-KERN-8 receipt. A T-KERN-9 latency measurement goes only through KILL-KERN-PDES, whose row is unchanged. A was-note is kept |

## 6. I2 hand-offs (CO6-I2-3)

| Row | Status | Where |
|---|---|---|
| CO6-I2-3 (a) | Applied | D5 §15.5's BD-0095 bullet: world construction decodes D4 §14.3's WP-15 sealed tables (`OperatingSetup.resources` and `.consists_and_schedule`) into `NetState`, the arenas and the initial queue, with BD-0111 first. Comments in §16.4 (`TrafficScenario.orders` → `CarOrder`), §17.3 (yard spec digest and initial yard occupation) and §20.3 (`CrewScenario.boards`/`.employees` → `Board`/`Employee`). Test Track names no kernel, plan or crew type. D5 never named `KernelInitialState`, so no rename was needed |
| CO6-I2-3 (b) | Applied | D5 §15.18's §14 Test Track row is now "in / out". Out: for integrated episodes the trusted composition projects committed §15 and §17 events into each operator card's input schema, binding arm and committed prefix (D4 §14.4 `AuthorizedTruthProjection`) |
| CO6-I2-3 (c) | Applied (optional) | D5 §20.9 T-CREW-1 and GATE-CREW-3 name `gen:two-district/v1`, and the arm is filed `NotRun` until the card is sealed |
| Coordinator note (Roadbed `ValidWindow`; right restrictions naming industries and O-D relation) | Applied as a minimal sync | D5 §16.6 Rights row: the check now includes the restriction's named industries or endpoint relation (D3 §12.5 `LocalServiceOnly`, `EndpointRelation`; §12.7 endpoint binding) and reads the permission interval as Gauge's `ValidWindow` with a basis per endpoint (D3 `ValidSpan`). §15.7's rights check already defers to the §12.7 witness and was not changed |

I also re-checked R6_carryover.md. The rows addressed to I3 are CO6-I1-5, CO6-I2-3, CO6-I5-6 and CO6-I6-1, and all four are applied (CO6-I5-6 in §6b, CO6-I6-1 in §6c).

## 6b. I5 hand-offs (CO6-I5-6)

Before adopting RC-722 and `car.itinerary/1`, I checked them in D8. RC-722 is registered in D8 §31.7's 7xx row ("crew call not reserved on truth: a duplicate member, an overlapping employee commitment or an unavailable required craft"). D8 §27.4 defines `car.itinerary/1`, which fires on the first authorized delivery of a car release or a missed booked connection.

| Row | Status | Where |
|---|---|---|
| CO6-I5-6 (a) | Applied | D5 §15.8 `PrivateReason` gains `CrewCallConflict` (RC-722). The comment now says D8 §31.7 registers RC-721 and RC-722, and the refusal table gains a private-actuation row for RC-722. §20.3's reservation bullet now ends in `NotApplied(CrewCallConflict)`, RC-722, with a was-note for "a distinct conflict cause where Cab serializes one". The enum stays fieldless, like its other variants |
| CO6-I5-6 (b) | Applied | D5 §16.7's M1 witness: when the miss report is delayed, no replacement is issued before its delivery, exactly one checked replacement applies after it, and the original promise is kept (GATE-PLAN-4). This is the same wording as D8 §27.4 and BD-0175 (CO6-I5-5 (c)) |
| CO6-I5-6 (c) | Applied (optional) | D5 §15.8 `ActionBody::TripPlan` comment names D8 §27.4 `car.itinerary/1` as its DP |
| CO6-I5-6 (d) | Noted, no edit | `ActuationOutcome` is defined in §15.8. D5's §15.4.4 citation is only for `HeldAtStop`'s truth stop, which is correct |

D5's header note and the "Round 6 IDs and fixtures" drafter note now record the hand-off. RC-722 is D8's code, adopted here, so D5 still mints no RC ID. No new CO6-I3 row is needed: CO6-I5-4 already sends the App. B.6 row for RC-722 to I6.

## 6c. I6 hand-offs (CO6-I6-1)

I checked D10b §44.5 (r6, R6 review F item 6) and BD-0216's row before editing. BD-0216 runs "in `frr-harness`'s evaluator composition, which injects the real kernel oracle into `decomp`".

| Row | Status | Where |
|---|---|---|
| CO6-I6-1 | Applied | D5 §15.5 "replay without a cycle": a trusted composition injects the `ReplayOracle`. For BD-0216's T-PLAN-1 run it is `frr-harness`'s evaluator composition, which D9 §35.2 lets link both pure packages. Any other trusted composition follows §35.2's dependency and custody rules. `frr-agent-ref` links only actor-facing contracts and scoped plan interfaces, so it is never one. Dispatcher receives a belief-scoped projection, and the oracle and its private trace stay in evaluator custody. D5 §16.4's ID-57 bullet now says the same in one sentence and points to §15.5. Both places keep a was-note for "`frr-macro`, `frr-gym` or `frr-agent-ref`" |
| Same defect class | Applied | The §16.4 `frr-plan::schema` comment said "the caller injects"; it now says "a trusted composition injects", with a was-note |

ID-57's package boundary is unchanged. D5's header note and the "Round 6 IDs and fixtures" drafter note record the hand-off. No new ID was minted, and no new CO6-I3 row is needed.

## 7. Hand-offs to other owners

These are the CO6-I3 rows appended to `R6_carryover.md`. I4 appended CO6-I4-1…8 while my edit was in flight. My rows therefore sit after CO6-I2-5 and before CO6-I4-1, not at the very end. I did not move them, because a move would mean deleting rows from a file where nothing is ever deleted. No I4 row targets D5 or D6.

- **I6, D9:** CO6-I3-1 places the new and moved types in §35.1, including the crate for D9 §36.2's `Determinism`.
- **I6, D10b:**
  - CO6-I3-2: BD-0095 compiles with `frr-kernel` outside its closure, using `Blake3` world and trace digests;
  - CO6-I3-3: the boarding cutoff chain across BD-0096, 0097, 0098, 0100, 0101, 0111 and 0175;
  - CO6-I3-4: BD-0115's queued-report restore case;
  - CO6-I3-5: BD-0085 `TonnageRatingRow` and its M1 control;
  - CO6-I3-6: restriction projection and fixtures (BD-0111, 0114, 0086);
  - CO6-I3-7: BD-0231's PO-MOW-1 25-mile control and BD-0284's exact denominator;
  - CO6-I3-8: `CrewContact` in BD-0092, 0093 and 0094;
  - CO6-I3-9: BD-0178's T-ASSET-4 life receipt and BD-0181's GATE-MAT-3 dispositions.
- **I6, D10a:**
  - CO6-I3-10: the KILL-CREW-PAIRING M3 runner and filer;
  - CO6-I3-11: §40.6 row 25 can close.
- **I5, D8:** CO6-I3-12, `DeliveredTimekeeping.contacts` on the crew desk.
- **I4, D7:** CO6-I3-13, confirmation only for the CO5-I4-7 citations and the §213.237 denominator.
- **I2, D4:** CO6-I3-14, for information: CO5-I2-4 and CO6-I2-3 are applied, with an optional §14.4 cross-reference for the tonnage control.

## 8. Could not verify

- **ORD-88/13 primary links.**
  - `https://rosap.ntl.bts.gov/view/dot/8796/dot_8796_DS1.pdf` and the FRA-hosted copy returned HTTP 403 to a plain tool User-Agent. I did not work around either, and spoofed no headers.
  - I read the UNT End-of-Term web-archive copy of the Volpe PDF (`webarchive.library.unt.edu/eot2008/20090510010542id_/…/crackpropagation.pdf`, 6.05 MB, 199 pp.) instead. Its title page, authors, Table 29, the §1 definition and §6 match the review's citation.
- **ORD-88/13 inputs and rights.** The 52.0 MGT case's inputs were not reconstructed, and no rights receipt was reviewed. The plan therefore records it as "the first reproduction candidate, subject to reconstructing the stated inputs and to its rights receipt", not as an admitted case. That it is a US-government work is not asserted.
- **11 m/s.** This is a DESIGN synthetic sustaining-speed requirement on Shortline-1 and no operating standard. Only the arithmetic is verified, from D4 §14.4's cards.
- **`Determinism`'s crate.** D9 §36.2 defines the type but no §35.1 row places it. D5 now names it from `frr-plan` and `frr-micro`, so I6 must place it at the root (CO6-I3-1). Until then this is an open placement, not a lint failure, because R15 counts the type as defined.

## 9. Structural versus polish, and steady-state verdict

About 80% of the change is structural. Each item supplies a field, event or record that the existing prose already required but the contract lacked:
- the root placements for the replay and local-service types;
- the dated boarding cutoff and its close event;
- the call identity on a queued report;
- the tonnage rating row;
- restriction identity and selector;
- the designated-length denominator;
- the contact point fact;
- the growth-life receipt.

About 20% is polish:
- "was" notes;
- crate comments;
- carry-over citations to §26.9, BD-0304, BD-0309, BD-0317, BD-0318 and D3 §12.5/§13.10;
- `Some(Ca)`;
- the OPEN-YARD-4 text sync;
- the §19.8 trigger pointer.

All eight defects were **interface closure** ("the prose says X, the type cannot carry X"), not design reversals. Each fix was local, minted no ID and changed no binding decision. That is the signature of a plan near steady state.

Steady-state verdict:
- **§15 Train Sheet: steady.** The kernel boundary now closes under ID-57 once I6 places the root types (CO6-I3-1).
- **§16 Trip Plan: steady.** The cutoff producer was the last undated input to the M1 checker.
- **§17 Hump: steady.**
- **§18 Section Gang: steady.**
- **§19 Rail Mill: steady in structure.** The growth-life gate now has its observable. What remains is data and rights work: reconstructing the ORD-88/13 inputs, and OPEN-MAT-7.
- **§20 Extra Board: steady for US and Canada.** Mexico stays OPEN by design (ID-10).

I expect round 7 to find polish only in §§15–20, unless the I6 bead text lags the CO6-I3 rows.

## Round 6b (fresh-eyes sweep)

Source: §5 of `planning/rounds/R6_validation_fresh_eyes.md`, with names and bead numbers taken from the shared R6b contract (`InfraSpec`, `BorderScript.release_profile: Option<RuleProfileRef>`, BD-0324). I3's items are defects 3, 4, 8 and 11. All four are local, and none is structural. Each fix replaces the faulty text, is marked "r6b (R6 fresh-eyes #n)" and keeps a was-note. No PO, GATE, KILL, OPEN, FX or RC ID was minted, and none was retired or reused.

| Defect | Verdict | Where and what |
|---|---|---|
| 3: OPEN-ASSET-1/-2 have no producer, and BD-0285's sensitivity check has no pass rule | Agree; applied | D6 §18.12: OPEN-ASSET-1 names BD-0285 as the producer of the cause-code audit, run on BD-0324's Form 54 interpretation. The audit writes a verified code-group list (guide version, sample size, agreement) and lists the unverified groups with their failure share. Its default adds that an empty list files T-ASSET-2 as `NotRun`, never as an empty ranking. OPEN-ASSET-2 names BD-0285 as the ledger's producer: presence, definition version and unit basis for each carrier-year and schedule read, with a schedule that has no interpreter marked missing. D6 §18.11 GATE-ASSET-2 states the pass rule, and §18.8's T-ASSET-8 bullet points to it. The rule computes the four corners of Nt/Q (unclassified quantity to replacement or to expansion, × N at the start or end). Pass needs every corner finite, a width of at most 1.25× (DESIGN, drafter-chosen) and the candidate life curve's mean inside. The candidate life curve is now named: the family's default empirical prior (BD-0102), cited by digest. Bead text goes to I6 (CO6-I3-15), including a proposed re-dating of the OPEN-ASSET-1/-2 register rows, whose producer sits at M3 |
| 4: the capital-candidate overlay has no producer | Agree; applied | D5 §15.11: `Construct.spec` cites D3 §12.5 `InfraSpec`, and `in_service` is its in-service date on the world clock. D5 §16.6 gains a "path oracle over a capital overlay" paragraph. The checker's route-level families (Rights, length, tonnage, locomotive route class, car span weight and clearance) run per flow and route scope on a pinned Roadbed projection, with or without one `InfraSpec` overlay, using the same code. The result binds the projection digest and the `InfraSpecRef`, and the overlay never writes Roadbed. D5 §15.18's §24/§25 row is updated in and out. Hand-offs: I6 (BD-0199; CO6-I3-17), I4 (D7 §25.5, §25.11; CO6-I3-18) and, optionally, I2 (D3 §12.10; CO6-I3-19) |
| 8: the US customs hold cannot close, because there is no release profile | Agree; applied (D5 part) | D5 §16.9: `BorderScript.release_profile: Option<RuleProfileRef>` follows the ID-10 pattern, as `RegimeScope` does for crew. `RuleProfileRef(pub Blake3)` is declared in the `frr-core::service` border block. D7 §26.9's US predicate resolves against the profile. With `None`, only the law-keyed rows apply, an `Unresolved` verdict keeps the hold open with its missing premise, and no release is ever defaulted. The Owners bullet says the same. The Mexican rows, the `lead` window and the BD-0317 known answer belong to I4 and I6. Hand-offs: I4 (cite, do not redefine; CO6-I3-18) and I6 (BD-0192, D9 §35.1; CO6-I3-17) |
| 11: `E_MAX`, the registry format and the static guard are underspecified | Agree; applied | D5 §15.4.6: `E_MAX` defaults to 2²⁰ events per tick (DESIGN, sized against A-KERN-1's 10⁶–10⁷ events per day), and any other value is a declared world parameter inside the world identity. The registry row is `{ from = EventKind, to = EventKind, variant }` over the ten top-level kinds, with one variant per nontrivial SCC. A new "registry against the handlers" bullet adds `Handler::SAME_TICK` (§15.5). CI derives the same-tick edges from it and fails on any difference in either direction, and the preflight raises RC-523 for an undeclared child. PO-KERN-6 adds the emptied-registry, missing-edge and undeclared-child cases. OPEN-KERN-11 now covers `E_MAX` and gives both defaults. Bead text goes to I6 (BD-0107, BD-0113; CO6-I3-16) |

Not changed, deliberately:
- D5 §15.13's T-ASSET-1 sentence (Schedule 750 against MOW opex and road capex). The Schedule 750 interpreter or its fallback is BD-0285's bead text, which I6 owns under the contract. The new OPEN-ASSET-2 ledger marks the schedule missing until a bead interprets it.
- D7's `CustomsPredicate.lead`, which is I4's.

Carry-over rows CO6-I3-15…19 are appended at the end of `R6_carryover.md`.

**Lint (round 6b).** `--own D5 D6` returned **RESULT: PASS** with 0 errors and 25 notes, the same set as before. R15 is D5 0/102 and D6 0/71, and R16 has 0 hits. The new `RuleProfileRef` is defined in D5, so it adds no undefined name. BD-0324, which D6 cites, is already in D10b at line 905.

**Structural versus polish.** All four fixes are local. About 70% supplies a missing producer or a decidable rule: the audit and ledger producer, the pass rule, the overlay input and the registry derivation. About 30% is citation and default text. The steady-state verdict is unchanged.
