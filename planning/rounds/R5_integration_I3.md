# R5 integration log: I3 (D5 §§15–17, §20; D6 §§18–19)

Integrator I3, 2026-11-28. Review integrated: `planning/rounds/R5_review_C.md` (items 1–12). Files edited, all with the Edit tool:
- `planning/drafts/D5_trainsheet_tripplan_hump_crew.md`
- `planning/drafts/D6_sectiongang_railmill.md`

Rows were also appended to the end of `planning/rounds/R5_carryover.md` (CO5-I3-1…6).

Binding context checked: PLAN_SPINE, B8, MF-1…18, ID-1…57. The rulings that mattered most were ID-57 (solver-free `frr-plan`), ID-40 (reconcile wording), ID-42 (RC families), ID-23 (re-keyed B-file tests), CF-01, CF-02, CF-05, CF-06 and CF-08.

No new PO, GATE, KILL, OPEN, FX or RC ID was minted, and no retired ID was reused. GATE-PLAN-2 is split into three separately filed parts under its existing ID. Two new card names were added: `gen:plan-parity-small/v1` (D5 §16.10) and `rule:hazmat-placement-synthetic/v1` (D5 §16.6).

**Counts.** 12 wholeheartedly agree, 0 somewhat agree, 0 disagree.

## 1. Review items

| Review | Item | Decision | What changed (file, section) | Reason |
|---|---|---|---|---|
| R5-C | 1 Full duty proposal through movement admission | Wholeheartedly | **D5 §15.7** grant check 3 (Crew) now needs a complete stopping and duty witness from `AuthorityView::movement_duty`. It compares each required employee's projected milestones, through permitted stop, securement or relief and final release, with that employee's limits. **D5 §20.5**: `check::movement` takes a `DutyProposal`, and the doc comment says why a shared prefix is not enough. | Two proposals with the same operating prefix but different securement splits can differ in legality. The r4 check could admit one on the other's evidence. |
| R5-C | 2 Reserve employees when a call commits | Wholeheartedly | **D5 §20.3**: the crew-call bullet now reserves the whole required crew atomically in the `Crew` phase. **PO-CREW-2** is amended to cover exclusive future reservations. **§20.6** routes the reservation through the one roster predicate (CO5-I5-2). | Checking only after duty begins lets two calls take the same employee. |
| R5-C | 3 En-route brake obligations in route feasibility | Wholeheartedly | **D5 §17.4**: a `BrakeReadiness` en-route coverage bullet (distance from each car's qualifying test, most restrictive car or block) and a FACT bullet: US §232.207/§232.213, NOM-005 §§2.6, 2.9 and 2.10, TC Part II §§13.1–13.2. | The regulations were read; the 1,000-mile and most-restrictive-car facts check. |
| R5-C | 4 One boarding cutoff for checker and yard | Wholeheartedly | **D5 §16.6** Connections row and **§17.5** connection-standards bullet share one pinned arrive-to-ready standard and a booked cutoff. | Two cutoffs let the checker and the yard disagree on the same car. |
| R5-C | 5 Executable continental battery | Wholeheartedly | **D5 §15.14**: the disruption battery gives exact targets with ordered, half-open phases. The schema replaces `{kind, region, start, duration, …}` (kept as a "was" note) and adds a `BorderCrossing` target variant. | Adopted as written, plus one addition: a border crossing is not an interchange (BD-0192, D1 glossary), so it needs its own target. |
| R5-C | 6 Checker's permitted HOS dependency | Wholeheartedly | **D5 PO-PLAN-2** (§16.14) names the imports `frr_crew::check::{plan, regime_loaded}` and their value types under §35.2. The tonnage tables enter as data by digest. | This states the edge BD-0096 already needs and keeps ID-57 intact. |
| R5-C | 7 Committed producer for interchange documentation | Wholeheartedly | **D5 §16.9**: an attempt-roster bullet and a 09:00/10:00/11:00 fixture. **§17.4** gains the `InterchangeDocumentation` event, and the yard event list is updated. | A documentary trigger with no committed producer could never fire under replay. |
| R5-C | 8 Canadian rail-flaw anchor and track category (D6) | Wholeheartedly | **D6 §18.5**: the review's three paragraphs (FACT, DESIGN, fixture) replace the r2 text, with a "was" note. I re-read the TC page on 2026-11-28 and quoted "three years after the inspection". I also added §2.3 (inactive track before use), the page's "Date modified: 2025-10-06" and the doubled "9.3" label. **PO-MOW-1** gains the r5 cases. | Verified on the TC page. The r2 text keyed the clock ambiguously and read the yard exclusion as an exemption from §9. |
| R5-C | 9 Canadian night-duty mitigation as an executable condition | Wholeheartedly | **D5 §20.4**: a FACT bullet (s.5 fitness for duty; s.7.2's > 10 h duty ending 00:01–06:00, with 5 h sleep in 24 h and 12 h in 48 h) and its clause shape. | The text was re-read from the TC Duty and Rest Period Rules. |
| R5-C | 10 US protected rest versus availability to report | Wholeheartedly | **D5 §20.4** US-E row rewritten (with a "was" note). **§20.5** item 6 separates call contact from report eligibility. **PO-CREW-5** amended. | 49 U.S.C. §21103(e) and 77 FR 12408 §§IV.C and V.A were read. The r4 row treated every rest end as a contact barrier. |
| R5-C | 11 Measure continental event rate and annual budget directly | Wholeheartedly | **D5 §15.17**: ≤ 1.1 µs/event and ≤ 40 core-min/sim-year are now two separate outcomes. **GATE-KERN-8** records the actual event count, workload digest, allocation and core time. | Checked: 365 × 6.5×10⁶ × 1.1 µs = 43.5 core-min, so meeting the per-event target does not guarantee the annual one. |
| R5-C | 12 Score coupon predictions on the measurement's support (D6) | Wholeheartedly | **D6 §19.6** step 3: the review's evaluation-support and tolerance bullets, with r4 "was" notes and the authored-data fixtures. Step 2 gains a FACT that da/dN is averaged over a fixed ΔK step (the step size is not stated). | Verified in the author copy (§2.2). A point prediction cannot be compared with an interval average. |

## 2. Proposed changes to binding decisions

None. No item reverses MF-1…18, ID-1…57 or a CF.
- Moving the legal Canadian HOS case from M1 to GATE-CREW-4 at M3 (fresh-eyes #4) is a change to an owner row, not to a binding decision. No spine or ID text puts Canadian law at M1. M1 keeps a synthetic CA-shaped regime that makes no legal claim.
- The D6 Paymaster row and `InterventionSource` keep CF-06's quantity-only rule.

## 3. Held blocks

None held this round. Every edit was applied in place. No R4 held text remained open for §15–§20.

## 4. Validation items

**VALIDATION_round4 and ID-40.** I re-checked every "reconcil*" in D5 and D6: PO-CREW-9, GATE-CREW-1, the D6 CF-06 paragraph, PO-MOW-4, GATE-MOW-3 and the r3 drafter note. All are ledger or pay bookkeeping under ID-40(b), and none was changed. No IDs were lost, and no unlabeled sections were added.

**R4 fresh-eyes items assigned to I3 (`R4_validation_fresh_eyes.md` §6 #2–#5 and #10):**
- **#2 Border crossing as typed state.** D5 §16.9 has one evidence-driven border-crossing and customs-hold model:
  - the `BorderCrossingId`, `BorderInput`, `BorderInputBody`, `CustomsDisposition`, `CustomsHold`, `CustomsHoldId` and `BorderScript` types in `frr-core::service` (§15.3 table);
  - `CustomsHeld` cites the hold, and the kernel border handler consumes the release;
  - `TrainEvent::BorderPassage` and `ExoEvent::Border` (§15 declarations).

  `InterchangeId` is the one interchange identity, and a through crossing without custody transfer is not an interchange. I2 has since applied the D3 side (`Interchange.id: InterchangeId`, `BorderCrossing` as its own facility).
- **#3 WP-18 contract.**
  - The `ReplayOracle` signature (D5 §16.4) and `check::plan` with `PlannedCrewAssignment` and `PlanCrewFinding` (§20.5).
  - PO-PLAN-2's wording (item 6 above).
  - The writers for `registries/plan_constraints.toml` (BD-0096) and for `frr-core::service`.
  - T2a tonnage is checked at M1 from frozen tables.
  - GATE-PLAN-2 is split into (i) M1 engines (BD-0099), (ii) decomposition solvers (WP-43) and (iii) external sets (M3).
  - The 200-instance `gen:plan-parity-small/v1`. Its parity oracle enumerates basic solutions, since enumerating every flow is infeasible.
  - The RC-405 synthetic hazmat rule, with drafter-chosen DESIGN values.
- **#4 Canadian HOS (D5 §20.3–§20.6).**
  - The ss.7.6–7.11 terms are pinned, including s.3.1's emergency definition and its exclusions. "Business day" is undefined in the Rules, so it is a pinned `BusinessCalendarRef` (DESIGN).
  - The clause shapes for the extension, night-duty and reporting clauses are added.
  - A crossing-crew model: one tour and journal, with the activity split at the committed border-node passage.
  - Canadian certificate kinds (with CO5-I5-2).
  - The BD-0115/PO-DET-2 M1 conflict is resolved: M1 runs a synthetic CA-shaped regime and the legal case moves to GATE-CREW-4 (M3).
  - OPEN-REG-8 is aligned to M3 against WP-50.
  - The BD-0287 branches belong to WP-50, split into a base-clause bead and an extension bead.
- **#5 GATE-CREW-3.** The row now names its runner and receipt (D5 §20.12). I6 has since added BD-0296 (runner) and BD-0297 (filer), and the row cites both.
- **#10 Pointer, tolerance and names.**
  - The D6 §19.6 "HYPOTHESIS below" pointer now points to the r4 "Was (r1)" note.
  - BD-0178 gets its own reproduction tolerance (TARGET, drafter-chosen): |log₁₀(pack/published fit)| ≤ max(log₁₀ 1.01, u) at five positions on the published fit's reference operator. This is distinct from the factor-of-two held-out tolerance.
  - Names: §16.4's checker record `Violation` → `PlanViolation`, and HOS findings are `HosViolation`. §26.9's compliance Step `Violation` is I4's to rename.
  - The kernel's `Restriction` → `UnitRestriction` (renamed by I3), because §12.5's rights `Restriction` keeps its name. I2 has defined that type (D3:970).
  - The kernel `WorkWindow` → `UnitWorkWindow`, because D6's `WorkWindow` is the one D7's `PossessionPlan` uses.

**Lint (I6 scripts r3 and r4, run from `drafts/`).**
- R15 type lint, non-opaque/opaque: D5 95/95 → **0/101**; D6 45/71 → **0/71**. The opaque count rose because the new declarations name Id/Ref keys whose owner sections already exist.
- R16 and R23 deny-lists: D5 0, D6 0.
- R18 (rule (c) runners): PASS once I6's BD-0296…0299 landed. GATE-MAT-3 no longer names T-ASSET-3 or T-ASSET-5.
- Both scripts: RESULT PASS.

## 5. R4 carry-over

| Row | Status |
|---|---|
| CO4-I1-1 (a) | **Handed to I1.** KILL-KERN-CONT is registered in D5 §15.22, so D1 BET-9's pointer should become §15 (CO5-I3-6). |
| CO4-I1-1 (b) | **Applied.** D6 §18.3 defines `AssetVersion` (an asset record revision with its installation, the SpanMapping version, `valid: ValidInterval` and `recorded_at: RecordTime`) and `AssetVersionRef { asset, revision, digest }`, the content hash of those canonical bytes, following §12.5's pattern. `ValidInterval = ValidWindow` (D2) and `RecordTime { ledger_position, anchor }` are added. |
| CO4-I1-1 (c), CO4-I6-6 (a) | **Applied.** D5 uses D9 §32.2's `Tick(i64)`, and the local alias is gone. |
| CO4-I4-1 (a) | **Applied.** D5 §15.18 adds `UsageEvent::WorkAttempt`, `WorkCompleted` and `Retirement`, and the D6 §18.7 Paymaster row names them. |
| CO4-I4-1 (b) | **Applied.** D6 §18.6 has an opening-register paragraph: one `PropertyUnit` row (`source: None`) per in-service installation, carrying the physical basis only. Cost and account come from Paymaster's seed policy, and a missing one is its pricing gap. |
| CO4-I4-1 (c) | **Applied.** `RealizedIntervention.source: InterventionSource` is either `Program(MowScheduleRef)` or `Afe { project: CapitalProjectRef, scope }`. The §18.7 AFE row consumes D7 §25.11's Out row. |
| CO4-I4-1 (d) | **Applied.** D6 §18.6 cites PO-ECON-13 (D7 §22). |
| CO4-I5-4 (a)–(c) | **Applied.** D5 §16.8 has the dated mechanical disposition (`InService`, `Held`, `RepairOnly`, `Unresolved`) with RC-407 and a separate custody identity. §15.18 supplies `ExposureIncrement`s with occurrence identities out to §28.3. RC-131's widened label is confirmed against §20.4's Mexican load case. |
| CO4-I2-6 (a), (b) | **Applied.** D5 §15.13 cites D4 §14.4's cards and the 11.08 m/s case. D6 §18.8 cites `gen:corridor-fallback/v1`. |
| CO4-I6-1 | **Applied.** D5 GATE-YARD-2 names its receipt and BD-0298. D6 GATE-ASSET-3 and -4 name T-ASSET-3 and -5, run by BD-0299 in BD-0241's closure. GATE-MAT-3 is rescoped to the numeric checks BD-0181 files at M2. |
| CO4-I6-2 | **Applied.** All D5 deny-list hits are now current IDs or sit inside "was" notes. R23 finds 0 in D5 and D6. |
| CO4-I6-3 | **Applied.** See §4: D5 0, D6 0 non-opaque. The supporting-declaration blocks are in D5 §15, §16, §17 and §20 and in D6 §18.4, §18.5, §18.6 and §19.5. `DriverAxis.unit` and `MaterialRow.original_unit` become `ReportUnit`. |
| CO4-I6-4 (a) | **Applied.** The D6 §19.8 trigger sentence points to §18.11's KILL-PHYS-GYM row as its single registration. |
| CO4-I6-4 (b) | **Applied.** D5 §15.13 reads "T-ASSET-1 (was B6 T-001)". |
| CO4-I6-6 (b) | **Applied.** D5 §15.19 T-KERN-11 adopts BD-0281's criterion (conserved boundary flows, and the same ordering of alternatives as a whole-region T1 run). |

## 6. I1 hand-offs (CO5-I1-3)

| Part | Status |
|---|---|
| (a) | **Applied.** D6 §18.1 cites D1 §0.4 item 2 for "owner default (OD-10, MF-14)". |
| (b) | **Applied.** `AssetVersion` and `AssetVersionRef` are in D6 §18.3, as in CO4-I1-1 (b) above. D2 §6.4's `SubjectRef::Asset(AssetVersionRef)` now resolves to them, so I1 can drop the "still open" note. |
| (c) | **Applied.** D5 uses D9 §32.2's `Tick`. |
| (d) | **Applied.** D5 §17.8 has the OETA known-answer fixture: a symmetric window gives 1/3, completed-only 2/2 and cross-border-admitted 3/4 (the cross-border shipment is delivered on time). Only the declared metric gives 2/3. |

## 7. I5 hand-offs (CO5-I5-1, CO5-I5-2)

| Row | Status |
|---|---|
| CO5-I5-1 | **Applied.** D5 §15 defines:<br>• `TruthView<'w> { world, at }`, the truth-side `AuthorityView` in `frr-kernel::legal`;<br>• `PendingEffect { action, ticket, key, phase }`, an accepted proposal queued after the frontier;<br>• `AppliedPart::Staffing { yard, filled_by_shift }`.<br>`ActuationOutcome` gains a terminal `Partial { applied, rest: PrivateReason }`. Only `YardPlan::Staffing` is multi-part; everything else applies whole or not at all. D8's own crate-private `ActuationOutcome` (with `RcCode`) is a second enum under the same name, and I5 maps it (CO5-I3-5). |
| CO5-I5-2 (a) | **Applied.** D5 §20.6 adds `frr_crew::roster::eligible(view, call, quals, regimes, exceptions, variants) -> Result<DutyDeadlines, RosterRefusal>`, the only eligibility test. F-02's `firstout`, the M1 candidate, the exact mini oracle and `check::call` all call it, and the kernel's `Crew`-phase reservation applies it on truth. `RosterRefusal` covers an incomplete crew, a duplicate role or member, unqualified, unavailable, reserved and HOS. `crew.call/1`'s `Hold { NoEligibleConsist }` is the actor projection of an all-refused board. The fixture: two conductors and no engineer is `IncompleteCrew`, and one employee in two roles is `DuplicateRole`. PO-CREW-6 is amended to require that path, with a differential test that catches a second eligibility path. |
| CO5-I5-2 (b) | **Applied.** `LastPerformed { employee, kind, at, evidence }` and `QualificationGap::NotExercised { last }` cover SOR/2026-141 s.6. The regulation prescribes no last-date record, so the witness is DESIGN. |
| CO5-I5-2 (c) | **Applied.** `CertKind` gains CaLocomotiveEngineer, CaConductor, CaTransferHostler, CaYardForeman (SOR/87-150 only), CaYardPerson, CaRemoteControlLocomotiveOperator and CaRailTrafficController. `Certification` carries `instrument: LawVersionId` and `carried_forward` (s.3(4)). The §20.6 FACT bullet covers ss.2(1), 2(2), 3(4), 6 and 24 and SOR/2026-142 s.1 (in force 2028-07-01), and cites §26 for the law rows. |

## 8. Hand-offs to other owners

Also appended to `R5_carryover.md` as CO5-I3-1…6 (I6: -1, -2; I4: -3, -4; I5: -5; I1: -6). I6 and I2 applied several items during this round; those are marked "seen applied" (D10b and D3 as read at 15:45).

**I6 (D10b §§44–45, D9):**
- Seen applied:
  - BD-0296/0297 (T-CREW-1 runner, GATE-CREW-3 filer);
  - BD-0298 (T-KERN-5);
  - BD-0299 (T-ASSET-3/5);
  - BD-0092 builds `check::plan`;
  - BD-0096's PO-PLAN-2 imports;
  - GATE-PLAN-2 parts (ii) BD-0218 and (iii) BD-0294;
  - the WP-37 `BorderScript` adapter;
  - the D9 §35.2 `frr-crew::roster` row.
- Open:
  - BD-0092 also builds `roster::eligible`, and `check::call` calls it.
  - BD-0115: the equal-endpoint counterexample, the reservation race and the synthetic CA-shaped regime at M1, with the legal Canadian case moved to BD-0233/GATE-CREW-4.
  - BD-0098/0099 name `gen:plan-parity-small/v1` and the basic-solution oracle.
  - The WP-16 → WP-18 edge.
  - BD-0178 is retitled as a reproduction receipt and cites D6 §19.6's own reproduction tolerance, not step 3's held-out tolerance.
  - BD-0231 gains the item 8 fixtures (new-rail anchor, Category 1 yard and Category 2 leads).
  - BD-0287 splits into base-clause and extension beads.
  - D9: the `UnitId` collision between `ReportUnit(UnitId)` and the kernel's authority `UnitId`.
  - D9 §36: PO-DET-2 and GATE-DET-INPUTS keep no Canadian legal case at M1.
  - The §35.2 type index takes the r5 renames (`UnitWorkWindow`, `PlanViolation`, `UnitRestriction`).

**I5 (D8):**
- Consumers of `AuthorityView::movement_duty`.
- The reservation-conflict cause.
- The §27.7 customs channel reads `CustomsHold` and its release on the channel clock.
- Map D8's crate-private `ActuationOutcome` onto D5's (including `Partial`), or rename it.
- `crew.call/1`'s `Hold` maps from `RosterRefusal`.
- RC-407 for repair-only cars.
- `ExposureIncrement` intake at §28.3.

**I4 (D7):**
- §26 rows:
  - §232.207/213 and NOM-005;
  - TC Part II §13 and Subpart F (§5.2 item 1 anchored to the inspection, §5.6, §9.1–9.3, §2.3; BD-0284);
  - TC Duty and Rest ss.5, 7.2–7.3 and 7.6–7.11, with a business-calendar row and the 08:00 interpretation row;
  - the base CA clause rows;
  - SOR/87-150, SOR/2026-141/142 and the recognition row.
- A `Jurisdiction` type.
- Rename the §26.9 Step's `Violation` to `ComplianceViolation`.
- The §22.9 mapping `BorderHold` → `CustomsHold`, and the customs release predicates.
- OPEN-REG-8 → M3.
- `classify_work` over the three work `UsageEvent` variants.
- The §23 `PropertyUnit` opening seed from D6 §18.6.
- The §25.11 In row names `InterventionSource::Afe`.

**I1 (D1, D2):**
- BET-9's pointer → D5 §15 (KILL-KERN-CONT, §15.22).
- D2 §6.4 cites D6 §18.3 `AssetVersion` as the object `AssetVersionRef` addresses.

**I2 (D3, D4):**
- Seen applied: `Interchange.id: InterchangeId`, `BorderCrossing` as its own facility, §12's own `Restriction`, and the stale §22 `CommitmentState` comment fixed (D3:997).
- Open: none.

## 9. Could not verify

- **ASTM E647 C(T) ΔK polynomial** (D6 §19.6). It stays HYPOTHESIS; the standard is not public. W = 40 mm and B = 10 mm are now FACT from Schotsman Table 2. The ΔK-step size, the notch and the reduction are not stated, so the held-out comparison stays unresolved until the requested metadata arrives (OPEN-MAT-7).
- **"Business day"** in the TC Duty and Rest Period Rules is undefined. The calendar is a pinned DESIGN input, not FACT.
- **SOR/2026-141 last-worked record.** The regulation prescribes none, so `LastPerformed` is DESIGN.
- **The values of the RC-405 synthetic hazmat rule and of `gen:plan-parity-small/v1`** are drafter-chosen, as are BD-0178's 1% reproduction tolerance and the §19.6 thresholds. These are design choices, not facts.
- **The secondary FACT[U] items** in the D5 drafter notes (CPKC dwell, the crew-rule status) were not re-read.

Sources read this round: the TC Subpart F page (2026-11-28); the TC Duty and Rest Period Rules ss.3.1 and 7.6–7.11; SOR/87-150 ss.2 and 5; SOR/2026-141 and SOR/2026-142 (Canada Gazette Part II, 2026-07-01); 49 CFR §232.207; NOM-005-ARTF-2023; TC Part II §13; 49 U.S.C. §21103(e); 77 FR 12408; and the Schotsman et al. author copy, held locally from round 2.

No site refused automated access, and no browser-style or spoofed headers were sent. No file was deleted. No large file or archive was downloaded. Scratch stayed small under the session scratchpad. No subagent was started.

## 10. Structural versus polish, and steady-state verdict

About 85% of the change is structural:
- new contracts and types: `movement_duty`, the crew reservation, `roster::eligible`, `BrakeReadiness` coverage, the border and customs model, `ReplayOracle`, `check::plan`, `TruthView`, `PendingEffect`, `AppliedPart`, `AssetVersion`, `InterventionSource`;
- the type closure of about 140 names (D5 95, D6 45 at the R4 count);
- executable fixtures (item 5's battery, the OETA, roster, Canadian rail-flaw and coupon-interval fixtures);
- the gate splits and runners.

About 15% is polish:
- "was" notes;
- the deny-list rewrites;
- pointer fixes (BET-9, KILL-PHYS-GYM, D1 §0.4);
- renames to remove name collisions.

Steady-state verdict:
- **§15 Train Sheet:** steady. The contracts are closed, the type lint is 0, and the remaining work is bead wording.
- **§16 Trip Plan:** steady now that the border and WP-18 contracts are in.
- **§17 Hump:** steady.
- **§18 Section Gang and §19 Rail Mill:** steady. §19.6's open part is data acquisition (OPEN-MAT-7), not plan structure.
- **§20 Extra Board:** US steady. Canada is structural moving to steady: the roster predicate, the certificate kinds and the SOR/2026-141 witness landed this round and still need I4's §26 rows and I6's bead split to line up.
