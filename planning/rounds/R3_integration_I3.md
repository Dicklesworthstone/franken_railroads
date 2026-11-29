# Round 3 integration log: I3 (§15–§20)

Integrator I3, 2026-11-28. Review integrated: `planning/rounds/R3_review_C.md` (slice C, items 1–14).

**Files edited.** I edited these two files in place with the Edit tool, and no others:
- `planning/drafts/D5_trainsheet_tripplan_hump_crew.md` (§§15–17, §20);
- `planning/drafts/D6_sectiongang_railmill.md` (§§18–19).

**Nothing was lost.** No section and no file was deleted. Where a change replaces round-2 wording, a one-line "Was (round N): …" note sits next to the new text.

**Left for I6.** Hunks that target §40 or §§44–45 belong to the delivery integrator I6 and were not applied: BD rows, BD dependency edges, WP cells, the GATE register, the E.13 appendix row and the §41/§42 OPEN register. They are listed in §9.

**Binding context read:**
- PLAN_SPINE (§8 crate map), B8, MOR_FOLD_IN (MF-1…MF-18) and INTEGRATION_DECISIONS (ID-1…ID-57);
- my R2 log (`R2_integration_I3.md`);
- `VALIDATION_round2.md` and `R2_validation_fresh_eyes.md` (§1.1, §1.4, §3, §4.1, §4.2, §5, §6);
- `R2_carryover.md` and `R3_carryover.md`.

**Read-only references:**
- D7: §22.3, §22.8.1, §22.9, §23.4.1, §26.3, §26.9;
- D8: §27.3, §27.4, §29, §31.7;
- D9: §35.2, §36.3;
- D10a: §41 (OPEN-CREW-2 row).

**Counts: 11 wholeheartedly agree, 3 somewhat agree, 0 disagree.**

**HOS function name (for the coordinator).** The actor-visible HOS check that produces RC-402 is **`frr_crew::check::call`**.
- Its signature is `check::call(view: &DeliveredTimekeeping, call: &CrewCallAction, r, ex) -> Result<DutyDeadlines, HosRefusal>`.
- `frr_crew::check::movement` is its sibling for dispatch proposals. Both are in D5 §20.5 item 4 and the §15.8 validation bullet.
- RC-406 is produced by `frr_crew::check::regime_loaded`.
- D8 §31.7 row 402 currently says "§20's actor-visible HOS check (§20.5 item 4)" without the name. I5 should add `frr_crew::check::call` there.

## 1. Review items in scope

| Review | Item | Decision | What changed (file, section) | Reason |
|---|---|---|---|---|
| C | 1. Wire M1 gates to the fixtures they require | Wholeheartedly agree (D5 share) | **D5:** §15.5 schema compilation witness split into two stages: BD-0095 compiles keys, service vocabulary and plan schema with a test `ReplayOracle` plus the ID-57 rule; BD-0117 compiles the real yard step, crew journal, maintenance reducer and replay adapter, and must reject a planted leaf-to-kernel import and a second `EventKey`. §15.4.4 FX-KERN-9: at M1 the planted violation is a declared synthetic inspection breach. §15.19 T-KERN-14: M1 scope is US and synthetic; Canadian cases run under GATE-CREW-4 after BD-0233. §20.12 GATE-CREW-1: PO-CREW-9 company-run pay reconciliation, filed by BD-0175. GATE-CREW-2: US and synthetic M1 cases; a Mexican assignment without a loaded profile is refused with RC-406. §17.4 PO-YARD-2 "Where it runs". | Each change fixes a real proxy edge. The BD rows (0101, 0113–0115, 0117, 0119–0121, 0132, 0175), §40 and the §§44–45 cells are I6's and were not touched (§9). |
| C | 2. Separate actor acceptance from private event scheduling | Wholeheartedly agree | **D5:** §15.4.4 DESIGN: actor acceptance runs on the actor clock in Roundhouse (CF-02); private scheduling is the kernel's. The `submit` doc comment says trusted adapter only; a stale private boundary is `KernelFault::StaleBoundary` (RC-522); the batch is preflighted; per-action-ID idempotency. Held effects get no key (`ActuationTicket.key: None`). §15.8 adds `AcceptedAction.id` (stable across retry and restore), `EffectTime`, and `ActuationOutcome::TimedOut { requested, at }`. RC-604 covers `AtTick` at or before the actor clock at proposal. FX-KERN-9 extension; PO-KERN-15. | Validating staleness against the kernel frontier leaked private progress. A lost reply could give one action two dispositions. |
| C | 3. Hold single-track direction until the last claim clears | Wholeheartedly agree | **D5:** §15.6 `TrafficSegment.direction_lock: Option<SegmentDirectionClaims>` with `holders: BTreeSet<GrantId>`. §15.7 grant check 4 (free, or matches every live claim; the grant adds its own `GrantId`); reservation-atomicity row; new fixture **FX-KERN-10** (two holders of one direction plus an opposing request); PO-KERN-20 extended; T-KERN-12. | A single-holder lock lets the first release reopen the segment while a second same-direction train still occupies it. |
| C | 4. Check resource continuity and reconcile the future run calendar at cutover | Wholeheartedly agree | **D5:** §16.6 dated resource witness, amended so each resource carries a `ResourceChain` of `ChainLink`s with positioning endpoints, checked independently (`ContinuityFailure`). §16.7 cutover check binds the union of surviving commitments and proposed occurrences, plus one disposition for each affected old occurrence; PO-PLAN-1/8 fixture extended; PO-PLAN-1 and PO-PLAN-8 rows (BD-0113 carries the integrated fixture, I6). | Nonoverlapping jobs can still be infeasible across a gap. The frontier orders events but does not decide whether a queued old occurrence still has authority. Wording: the text says "cutover check" and "disposition", not "reconcile", because ID-40 allows "reconcile" only for ledger bookkeeping and partner records. |
| C | 5. Give yard steps explicit reservation and completion inputs | Wholeheartedly agree | **D5:** §17.4 `YardInputs` (`car`, `train_consist(run: ServiceRun)`, `receiving_grant(train, track) -> Option<GrantId>`); `step(state, input, at: EventKey, ev, out)`; named `JobToken { job, revision, step }` on every delayed completion (including `SubcutBatch.token`); `YardFault::UnissuedToken`, with `StaleJob` retired (a superseded completion is a private disposition). §15.3 table: `UnitId`, `SegId`, `GrantId` and `RailroadId` move to `frr-core::key` with checked construction under a lint; `ServiceRun` (with `PlanId`, `ServiceSymbol`, `ServiceDate`) and `AssignmentRef` move to `frr-core::service`. §16.4 re-exports `ServiceRun`; §17.6 uses `AssignmentRef`. §15.5 leaf adapter comment. | The yard leaf named plan and crew types. Its test could not stub the reservation it was meant to check. The Rust fact was verified in the local Rust Reference: `pub(in path)` must name an ancestor module, so a lint is required. |
| C | 6. Preserve complete open duty facts and apply the correct monthly scope | Somewhat agree | **D5:** §20.5 `OpenActivity { facts: ActivityRecord, opened_by }`; separate dispositions for raw quantities, cap, exception, reportability and discharge. §20.4 `CountSet { …, scope: CountScope }` with `PerEmployeeCarrier` / `PerEmployeeAllCarriers`; US-A1, US-C3 and US-D rewritten; `HosException.ended_by`. PO-CREW-4. | Adopted, with citations corrected after reading 77 FR 12408. The 276 h scope is §IV.D (per railroad); cross-carrier service counts only for the 48/72 h rest (§IV.B.8); "the count resets immediately" is §V.C.3. The review cited "§§IV.B, IV.C and V.C". §21103(d) and §228.19 were read; the uscode.house.gov link returned 404, so LII was used. |
| C | 7. Implement Mexico's verified inspection cadence | Wholeheartedly agree | **D6:** §18.5 Mexico block rewritten as FACT from the full SIDOF text of NOM-003-ARTF-2023 (DOF 2024-05-24). It covers scope §1.2, Table 9, §4 visual coverage and traversal, §4.1.1 automated, and §4.2 special, with a DESIGN and a fixture. HYPOTHESIS: the tonnage unit behind MTB. OPEN-MOW-3 narrowed. | The review's facts check out against the definitive text. Two refinements from the source: the §4 traversal exception joins its two conditions with "y" (both must hold), and the §4.1.1 automated system measures crosstie rail-seat deterioration (kept as its own evidence input beside geometry). |
| C | 8. Make the US continuous-testing annual report executable | Wholeheartedly agree | **D6:** §18.5 §213.240 FACT header (govinfo 2025 and 2024): (c) designation, (g) annual report, §213.237 clock. Continuous-test DESIGN; annual-report FACT/DESIGN as its own due event 45 days after each calendar year; PO-MOW-1 fixture extension. | Verified on govinfo, and independently by I1 (CO-9 / CO3-8). This reverses my R2 position, which left the annual report out because the text I read then did not show it (§4). |
| C | 9. Preserve latent failure thresholds across degradation steps | Wholeheartedly agree | **D6:** §18.4 `LatentThreshold` and the latent-threshold DESIGN (draws once per component life, carried across steps); the `DegradationLaw` draws comment; PO-ASSET-2 split-interval fixture. | Redrawing a threshold at every step makes the failure law depend on the step size. |
| C | 10. Account for interrupted work that consumes resources without completing scope | Wholeheartedly agree | **D6:** §18.6 DESIGN "work attempts are usage facts": each attempt has its own usage identity, priced through CF-06. PO-MOW-4 two-attempt fixture; GATE-MOW-3 covers zero-completion attempt usage. | Labour and material spent on an interrupted attempt otherwise vanish from Paymaster. |
| C | 11. Prove yard car-time with exact finite-window accounting | Wholeheartedly agree | **D5:** §15.15 TA-6 (exact clipped car-time); steady window `[t₀, t₁)` with eligibility; new paragraph "Exact car-time and the eligibility of Little's law" with a verified hand check (175 car-hours exact versus 7 from λW, about 96 % missed). §17.13 PO-YARD-3. | Equal endpoint inventories do not bound the error. The hand check was recomputed. |
| C | 12. Project EP 724 dwell using the carrier's filed method | Wholeheartedly agree | **D5:** §17.8 terminal-dwell row: raw `VisitDwell` and a carrier-method projection. New "EP 724 dwell projection" FACT/DESIGN, fixture and sources. OPEN-YARD-2 reframed. | Verified against Union Pacific's EP 724 methodology (last update 2022-03-01; begin and end events, exclusions, effective 2019-12-02) and CPKC's (2025-05-28; ten largest US terminals; processed dwell only). |
| C | 13. Bind all four Rail Mill receipts to the same compiled artifact | Somewhat agree | **D6:** §19.4 `PackDeliverySubject { pack, rows, consumer, use_case }`, with `PackDelivery.subject`. FACT paragraph from a read-only source check of frankensim `b21249bd88`. DESIGN amended: verify the pinned bytes; same-subject receipts; pack-swap mutation. PO-MAT-1 extended. | Adopted with one correction. The upstream function is `NormalizedPack::from_bytes_verified` (`crates/fs-matdb/src/pack.rs:713–718`), not `MaterialPack::…`. `matdb-catalog --pack` recompiles during discovery (`xtask/src/matdb_pack/catalog.rs:393–407`), as the review says. Binaries were not run. |
| C | 14. Publish a measured T0 validity box with an actual gate producer | Wholeheartedly agree (D5 share) | **D5:** §15.14 `ValidityBox { rho_ranges_milli: Vec<(u16,u16)>, …, agreement: AgreementReceiptRef }` and a "measured box" DESIGN. §15.15 TA-2. §15.19 T-KERN-3 (frozen macro regime battery; edge and untested-regime queries). §15.22 GATE-KERN-6, with the TA-2 and TA-3 receipts kept distinct and the scoped ρ ≤ 0.6 fallback. | A single `rho_max_milli = 800` admitted ρ = 0.8 with no evidence at that load. The BD-0183/0184 text and the §40 mirror are I6's. |

## 2. Proposed changes to binding decisions (for the operator)

None. No adopted item reverses a PLAN_SPINE, B8, MF or ID ruling. ID-40 is respected: the only new "reconcile" wording is ledger bookkeeping under ID-40(b).

These are additions for the crate map, not reversals (D9 §35.2 should confirm them):
- **`frr-core::key` additions.** `UnitId`, `SegId`, `GrantId` and `RailroadId` (from §15.6). D7's commercial keys: `InterchangeId`, `HandoffLineageId`, `HandoffAttemptId`, `ShipmentId` and `ShipperSiteId`, which replaces D5's `CustomerId`.
- **`frr-core::service` additions.** `ServiceRun`, `PlanId`, `ServiceSymbol`, `ServiceDate`, `AssignmentRef`, `HandoffState` and `HandoffRefusal`.
- **New `crew → regime` edge.** `HosClause.rows: Vec<LawVersionId>` needs it, because `LawVersionId` lives in `frr-regime`. `frr-mow` already has the same edge.
- **`frr-crew` module layout.** `hos` (shared factual schema), `plan`, `check` and `verify`. `verify` imports neither `plan` nor `check`.
- **Edge to check.** `ServicePromise.recipient: PartyId` makes `frr-plan::schema` read `frr-net`'s party key (D7 §22.3 places `PartyId` with §12.5 Roadbed). D9 should confirm the edge or move the key.
- **`CrewCallAction`.** D8 §27.4 owns the schema. The Rust type is declared in `frr-crew`, so `frr-kernel`'s `ActionBody` reaches it through the existing kernel → crew edge.

## 3. Could not verify

- **eCFR.** The eCFR pages for 49 CFR §228.19 and §213.240 redirected to an automated-access block. I did not work around it; I read the official annual CFR on govinfo (2025 edition) instead.
- **NOM-003-ARTF-2023.** I could not establish the tonnage unit behind "MTB"; §2.57 says only "Millones de toneladas brutas", so it is labelled HYPOTHESIS. Whether the standard binds on the 180th day or the day after is a counting convention, so fixtures pin the App. J date (2024-11-20).
- **FRA 77 FR 12408.** I verified §§V.C.1, V.C.2 and V.C.4 only as far as "FRA discretion". The worked numbers come from §§IV.B.8, IV.D and V.C.3.
- **frankensim.** I did not build or run `matdb-catalog` or the pack tools. The FACT is a source read at commit `b21249bd88`.
- **STB EP 724 methodology-change listing.** Not re-read this round. Only the UP and CPKC method documents were read.
- **4,096-interval quantile tables (J11).** Their resolution adequacy in the tails is HYPOTHESIS, gated by `QuantizerId` and D9 §36.3.
- **US HOS calendar time zone.** FRA is silent on it, so `CalendarZone::Unresolved(OpenRef)` is kept under OPEN-CREW-1.
- **Access refusals.** None needed a workaround. No spoofed headers were used, no archives or large files were downloaded, and no subagents were started.

## 4. Validation items (`VALIDATION_round2.md` residuals)

| Item | Fix |
|---|---|
| MULTI-DEF: KILL-PHYS-GYM in §18 and §19 | **D6** §19.11: the cross-reference row's first cell now reads "See KILL-PHYS-GYM in §18.11 (cross-reference only; not a registration)". The §18.11 row says it is the single registration and that the residual is closed, and its round-0 wording became a "Was (round 0)" note. |
| "reconcil*", PO-MOW-4 | **D6** §18.11: "reconcile the detailed and summary ledgers through CF-06 (ledger bookkeeping, ID-40(b))". |
| "reconcil*", GATE-MOW-3 | **D6** §18.11: "… to Paymaster's summary replay (bookkeeping between ledgers, ID-40(b))". |
| Other "reconcil*" uses in D5 and D6 | **D6** §18.7 CF-06 (Paymaster "reconciles summaries to the detailed event stream") and **D5** PO-CREW-9 and GATE-CREW-1 (pay quantities against duty intervals) are both ID-40(b) cases that the ruling names. No change needed. |

## 5. R2 carry-over

| Row | Resolution |
|---|---|
| **CO-8** (D5 `UsageEvent::Fuel` site) | **D5** §15.18: `Fuel { loco, train, ml, pad, site: FuelSite, during }` with `pub enum FuelSite { Yard(YardId), Terminal(TerminalId), OnLine(UnitId) }`. The site is the kernel's own position record, never a lookup. The kernel splits a burn at every site change. The quantity-only `Refuel { loco, pad, ml, at }` (D7 §23.4.1) is emitted too. The §23 row of the §15.18 interface table now says a `PricingGap` remains only for a site that the pinned cost-centre rule does not map. **For I4:** D7 §23.4.1 still says "D5's `UsageEvent::Fuel` still has no site". |
| **CO-9** (§213.240(g) annual report) | **D6** §18.5 cites "49 CFR 213.240(g), govinfo 2025 edition". I read it on 2026-11-28, and I1 read it independently. The requirement is FACT and has its own due event 45 days after each calendar year. This is consistent with D7 §26.9, and it reverses my R2 "not found, not adopted". |

## 6. R3 carry-over

| Row | Resolution |
|---|---|
| **CO3-5** (Hump keeps the interswitching inventory and work) | **D5** §17.4 FACT/DESIGN bullet "Canadian interswitching", from SOR/88-41 ss. 2–6 (Justice Laws, current to 2026-11-12, read 2026-11-28). Hump keeps the cars, the interchange-track inventory and the yard work for an interswitched movement, including the s. 5 empty delivery. Tariff selects the charge, and Rule Book supplies the applicability receipt. The s. 6 zero charge for empties never removes the empty leg's activity. |
| **CO3-6** (passenger HOS effective date) | **D5** §20.4 Canadian bullet "Passenger": Parts A, B (except s.5) and C took effect **2024-11-25**; s.5 on 2022-11-25; Part D on 2021-11-25. The §20.2 source row gained the same date. Re-read on the Transport Canada page (modified 2026-04-29). I1 can now cut the glossary rows down to pointers. |
| **CO3-8** (= CO-9) | Resolved as CO-9 above (D6 §18.5). |

## 7. Validation items (R2 fresh-eyes)

Source: `R2_validation_fresh_eyes.md`. Every entry below is in D5 unless it says otherwise. Bead, §40 and §§41–45 parts are passed to I6 (§9).

| Item | Disposition |
|---|---|
| §1.1 #2 (two fork boundaries) and fix 7 | §15.4.5 now has one placement rule: `NextRound` → `(t, r+1, Exogenous, …)`; `AtTick(t′ > t)` → `(t′, 0, …)`; `AtTick(t′ ≤ t)` → RC-610 `ForkRefusal::InjectionBeforeFrontier`. Nothing is moved silently. This agrees with App. E.1. |
| §1.1 #3 (no "explicit key"; `AtTick(frontier.t)`) | `Intervention` carries no key; `AtTick(frontier.t)` is refused, and `NextRound` is the way to inject at the frontier's own tick. FX-KERN-2 extension. |
| §1.1 #4 (undefined types) | §15.11 defines `InjectAt`, `InterventionBody` (with `fn target()`) and `ForkRefusal` (RC-610, RC-603 and RC-604 variants). A refusal applies to the whole call. |
| §1.1 #5 (branch encoding) | §15.4.5 key fields: `origin` is one `Intervention` pseudo-entity per fork call, minted from the snapshot's `SerialCounters` and shared by sibling branches; `target`; `oseq` from 0 in `InterventionId` order. The §15.4.2 `EventKey` comment and the §15.4.5 lead bullet no longer say `Intervention(branch)`. |
| §1.1 #6 (unnumbered stale boundary; `EffectTime` code) | A stale boundary is RC-522 `KernelFault::StaleBoundary` (keys referenced to a superseded frontier are a backward insertion). An `AtTick` at or before the actor clock is RC-604 at proposal; a tick that elapses before actuation gives `TimedOut` (not a refusal). |
| §1.1 #1, #7, #8 | Bead edges and §40 (I6). |
| §1.4 #1 (stale BD-0092 acceptance) and fix 6 | §20.5 item 8 is the BD-0092 acceptance text: per-employee, activity-specific deadlines with clause witnesses, not the one-deadline rule. I6 mirrors it in §45; the E.13 rewrite is I6's. |
| §1.4 #2 (`Deadline` undefined and colliding) | Renamed `DutyDeadlines`, with `EmployeeDeadlines`, `StartDecision` and `ClauseDeadline`. `plan::deadline(log, r, ex, at) -> DutyDeadlines`. §15.9 updated. |
| §1.4 #3 (GATE-CREW-1 needs PO-CREW-9) | §20.12 GATE-CREW-1 is filed by BD-0175 with the company run. |
| §1.4 #4 ("agree" undefined) | §20.5 item 7 defines it: on the same factual prefix, cut at the same `EventKey`, under the same rule basis, (a) margins are equal, (b) the guard's deadline is at or before `first_violating` under the same clause, and (c) both give the same earliest binding deadline and clause. A same-prefix disagreement is RC-524. PO-CREW-8 cites it. |
| §1.4 #5 (no module for the shared schema) | `frr-crew::hos` holds the factual schema and the pinned rule data. `plan`, `check` and `verify` each import `hos`; `check` also uses `plan`; `verify` imports neither (§15.3 crew row, §20.5). The bead dependencies (BD-0013, the schema bead) are I6's. |
| §1.4 #6 (undefined types) | §20.4 and §20.5 define `Variants`, `CountSet`, `CountScope`, `SeventhDayRule`, `CalendarRule`, `CalendarZone`, `CrewSelector`, `HosViolation`, `ReportableInstance`, `OpenActivity` and `TransportPurpose`. |
| §1.4 #7 (Canadian cases at M1) | §15.19 T-KERN-14 and §20.4: the Canadian cases run under GATE-CREW-4 once BD-0233 admits the CA rows. M1 covers US and synthetic cases. |
| §1.4 #8 (`::check` has no specification) | §20.5 `mod check { call, movement, plan, regime_loaded }`, with `DeliveredTimekeeping`, `HosRefusal`, `HosRepair` and `CrewRepair`. §16.6 crew row uses `check::plan` and `check::regime_loaded`. The producing bead is I6's. |
| §1.4 #9 (two compliance models) | §20.4 `HosClause { id, rule, rows: Vec<LawVersionId>, status }`. §20.5 `verify::HosMachine` implements D7 §26.9's `ComplianceMachine`. |
| Flow A #2 (no shipment or car-order link) | §16.4 `CarOrder { id, site: ShipperSiteId, shipment: ShipmentId /* minted by Tariff */, … }`. |
| Flow A #3 (`TripPlan` has no path into the kernel) | §15.8 `ActionBody::TripPlan(TripPlanIssue { car, trip, replaces })`; §15.18 `UsageEvent::TripPlanAttached { car, trip, revision, shipment, at }`; §15.18 §16 row. Trip plans stay out of `OperatingPlanBody`, so the plan digest and CheckReceipt are unchanged. The BD-0097/BD-0169 order is I6's (Flow A #4). |
| Flow A #5 (four shipper names) | `CustomerId` → `ShipperSiteId` everywhere in D5: `Placement`, `Release`, `CarOrder`, `PlacementNotice`, `Placed`, `Spot`, `Pull`, `CarMove::ToCustomer` and `IndustryStop`. `ServicePromise.recipient: PartyId`. The demurrage payer is resolved by Tariff (D7 §22.3). |
| Flow A #6 (three carrier names) | `RailroadId` is in `frr-core::key` (§15.3); D7 retired `CarrierId` (I4). |
| Flow A #7 (two handoff machines) | §16.9 is the only machine. `HandoffState { Offered, Acknowledged, Delivered, Received, Refused, Expired }` and `HandoffRefusal { ReceivingCapacity, Eligibility, Embargo, BorderHold { expected_end } }` cover D7's round-2 states. §17.4 adds `InterchangeAcknowledged`, `InterchangeRefused` and `InterchangeExpired`. |
| Flow A #8 (handoff key dropped) | Every interchange `YardEvent` carries `attempt: HandoffAttemptId`. `CustodyTransfer { …, interchange, lineage, attempt }`. The keys are defined in `frr-core::key`. |
| Flow A #9 (custody trigger unreadable by the kernel) | §16.9 `CustodyTrigger { interchange, rule_version, on }` is frozen data in `frr-plan::schema`, applied once per car and `HandoffLineageId`. |
| Flow A #10 (car-hire keys and units) | No D5 change was needed. The kernel's `CarCustody` already carries exact `Tick` bounds and mm. Any rounding to hours is D7's versioned conversion (I4 handled it). |
| Flow A #16 (money in a kernel dependency; `BoundKind` twice) | §16.4 `PlanCertificate.objective` comment: an opaque integer in the plan's objective unit, never `Money`, and never read by the kernel. `BoundKind` is now unique, because D7 renamed its own to `LocalBoundKind`. |
| Flow A #1, #4, #11–#15 | I4 (§§22–23) and I6 (beads, §40). |
| Flow B #1 (where the 4xx check runs) | D5 places the check at proposal, in Roundhouse's ProposalValidator via `check::call`. Re-running 4xx checks at release preflight in `frr-release` is §29's question (I5). |
| Flow B #2 (no named RC-402 producer) and fix 4 | `frr_crew::check::call` and `check::movement` (§20.5 item 4, §15.8). "Was B3 FRR-REF-402" is kept as a note. |
| Flow B #3 (−120 mapped two ways) | The §15.8 table labels both rows by information set: RC-402 is the prediction on delivered timekeeping; RC-720 is the outcome on actual duty. |
| Flow B #4 (RC-720 has two meanings) | RC-720 is only the must-stop guard (`PrivateReason::CrewDeadline`). RC-721 (`CrewCallUndeliverable`) covers a call during required rest or the quiet period (D8 §31.7). |
| Flow B #12 (crew-call body undefined) | `ActionBody::CrewCall(CrewCallAction { job, employees, on_duty_at, relief_of })` (§15.8; D8 §27.4 schema). |
| Flow B #13 (two call-lead sources) | §20.3: `CallRule.lead` is the only call-lead source; S-7 is the office delay only. |
| Flow B #14 (ID-10 refusal has no code) | §20.4 Mexico "Code and trigger": RC-406, checked by `check::regime_loaded` at proposal, in real-mode `frrd` and at kernel actuation as a defence. RC-131 applies at load. |
| Flow B #15, #16 (GATE-CREW-4 and OPEN-CREW-2 drift) | The D5 owner rows are current (§20.12 GATE-CREW-4; §20.13 OPEN-CREW-2, narrowed). The stale copies are in §40 and in D10a §41 row OPEN-CREW-2 ("All CA clauses `Opaque`"), so they go to I6 and the register owner. |
| Flow B #17 (was the LFT read?) | D5 records the LFT as read on 2026-11-27. D7 §26 still says "registered but not yet read" (I4). |
| Flow B #18 (stale IDs) | "OPEN-AUTH-3 (was OPEN-B3-05)" in §20.1 and the cross-section line; `FRR-REF-402` appears only inside "was" notes. |
| Flow B #21 ("Release" names four things) | §15.4.2: comment under `Phase`: `Phase::Release` returns track units and resources and is unrelated to HOS final release, frr-authz's `Release` and the frr-release process. |
| Flow B #5–#11, #19, #20 | §§27–31 (I5). |
| J10 (verifier independence has no "why") | §20.1 bullet "Why the verifier is independent". §20.5 step 4 and the §15.9 note now point to it instead of retelling it. |
| J11 (counter RNG and 4,097-point tables have no "why") | §15.10 DESIGN paragraph: why counter-based and keyed (no carried state, random access, order independence, checkable draw addresses, D0); why integer quantile tables; why 4,097 points (a 12-bit index plus a 20-bit fraction, about 32 KiB, `QuantizerId` §36.3). Tail adequacy is HYPOTHESIS. |
| Bloat B3 (round history in normative text) | Compressed to one-line "Was (round N)" notes in §15.9 step 4, §16.4 (the superseded fallback), §20.5 step 3, the §18.11 KILL-PHYS-GYM row, and D5 drafter notes 1 and 4. The history is kept, only shortened. |
| Bloat B4 (ID-52/ID-57 retold) | §16.4 "History" is D5's single ID-57 retelling; elsewhere the text says "ID-57". ID-52 is cited, not retold (§20.4 US-C1; drafter note 1). |
| Bloat B5 (HOS limits restated) | §20.4 stays the owner. Drafter note 1 is now a pointer. The glossary, §26 and E.13 copies are other owners'. |

## 8. I5 companion edits (D8 round 3)

| # | Request | Done in D5 |
|---|---|---|
| 1 | A crew-call variant of `ActionBody` carrying `CrewCallAction` | §15.8 `ActionBody::CrewCall(CrewCallAction)`. `CrewCallAction { job: AssignmentRef, employees: SmallVec<[EmployeeRef; 3]>, on_duty_at: Tick, relief_of: Option<EntityKey> }`: D8 §27.4 owns the schema, and the Rust type is declared in `frr-crew`. `ActionBody` is closed: `Movement`, `Hold`, `CrewCall`, `YardPlan`, `CarDesk`, `TripPlan`, `PlanActivation` and `Possession`. |
| 2 | Kernel code table: RC-402 is the prediction (−120 split), RC-720 is the must-stop guard only, RC-721 is added | §15.8 refusal table: RC-402 relabelled (prediction half, produced by `frr_crew::check`); RC-720 is the truth half on a granted movement; RC-721 is new ("crew call undeliverable on truth"); `PrivateReason::CrewCallUndeliverable /* RC-721 */`. The §15.23 OPEN-KERN-9 row and the drafter-notes code list now include RC-721 and RC-406. |
| 3 | §20.4 ID-10 sentence cites RC-406 | §20.4 Mexico "Code and trigger" (RC-406; `check::regime_loaded`; the three check points; RC-131 at load). A new §15.8 RC-406 row; §20.12 GATE-CREW-2; §20.5 cross-border fixture (MX RC-406 at M1). |
| 4 | Name the actor-visible HOS function in §20.5 item 4 to match D8 §31.7 | **`frr_crew::check::call`**, with `frr_crew::check::movement` for dispatch proposals. It was "B3 FRR-REF-402". D8 row 402 should cite the name. |
| 5 | Optional: `CallRule.lead` is the only call-lead source | §20.3 bullet "One call-lead source"; §20.5 item 6 (lead from `CallRule.lead`; RC-721 at delivery). |

## 9. Cross-section sync notes

**I6 (delivery; §40, §§44–45, appendices).**
- **R3 item 1.** BD-0101 ← 0047, 0082; BD-0113, -0114, -0115, -0119, -0120 and -0121 as the review gives them; BD-0117 ← 0103, which also gets the integrated-composition sentence moved out of BD-0095; BD-0132 ← 0113; BD-0175 adds GATE-CREW-1 and ← 0114. WP-10 → WP-19, and §45.1 records `BD-0101 ← BD-0047`. The WP-20, WP-22 and WP-32 gate cells file GATE-CREW-1 in WP-32. BD-0104 names partial proofs of PO-MOW-3 and PO-ASSET-3.
- **R3 item 14.** BD-0183 and BD-0184 text, and GATE-KERN-6 mirrored in §40.
- **R3 item 4.** The PO-PLAN-8 cutover-disposition fixture goes in BD-0113; the disposition goes in §30.4.
- **Fresh-eyes.** §20.5 items 7–8 give the acceptance text for BD-0092, BD-0093 and BD-0094. E.13 must drop the one-deadline guard. BD-0095 is the early stage and BD-0117 the integrated stage. BD-0101 and BD-0111 use `YardInputs`. BD-0093 needs `Tick` (BD-0013) and the `frr-crew::hos` schema bead. A bead must build and test `frr-crew::check`. The §40 copies of GATE-CREW-4 and OPEN-CREW-2 drift from D5. §1.1 #1, #7 and #8 are I6's too.

**I4 (D7).**
- §16.9 now has `Expired { at }` and `HandoffRefusal::BorderHold { expected_end }`. The D7 sentence "Two round-2 details have no state in §16.9 yet" can close: `CutoffMissed` → `Expired`.
- D7's `CustodyTriggerRef` should point to D5 §16.9 `CustodyTrigger`.
- `TripPlanAttached` carries `shipment`; `CarOrder` carries `site` and `shipment`.
- CO-8 is resolved (`site: FuelSite`), so D7 §23.4.1's "still has no site" is stale.
- D7 §26 still says the LFT is "not yet read", while D5 records it as read on 2026-11-27.
- D7 §26.9 and D6 §18.5 now cite the same govinfo text for §213.240(g).

**I5 (D8).**
- Row 402 should name `frr_crew::check::call`.
- RC-522 is also used for `KernelFault::StaleBoundary`, on the ground that a stale boundary is a backward insertion. I5 may widen the 522 label.
- RC-604 covers an `AtTick` at or before the actor clock at proposal, and the `ForkRefusal` duplicate or ill-typed intervention.
- RC-603 is `ForkRefusal::TruthForkWithoutCapability`.
- RC-131 applies at load for a Mexican scenario with no loaded profile.
- The `CrewCallAction` Rust type lives in `frr-crew`.

**D9 (§35.2).** The crate-map additions in §2.

**§21 Yard Check and §42.** The EP 724 carrier-method projection (§17.8) and OPEN-YARD-2 (reframed) should be read with the §21 calibration contract.

## 10. New IDs and names (checked unused across drafts)

- **New fixture ID:** FX-KERN-10 (it appears only in D5).
- **New PO, GATE, KILL, OPEN or RC IDs:** none. RC-406 and RC-721 are D8's and were adopted.
- **New type names, D5:** `SegmentDirectionClaims`, `EffectTime`, `ActuationTicket`, `TripPlanIssue`, `YardPlanAction`, `CarDeskAction`, `InjectAt`, `InterventionBody`, `ForkRefusal`, `FuelSite`, `ResourceChain`, `ChainLink`, `ContinuityFailure`, `CustodyTrigger`, `HandoffRefusal`, `JobToken`, `YardInputs`, `CalendarRule`, `CalendarZone`, `CountSet`, `CountScope`, `SeventhDayRule`, `CrewSelector`, `TransportPurpose`, `DutyDeadlines`, `EmployeeDeadlines`, `StartDecision`, `ClauseDeadline`, `DeliveredTimekeeping`, `HosRefusal`, `HosRepair`, `CrewRepair`, `HosMachine` and `OpenActivity`.
- **New type names, D6:** `LatentThreshold` and `PackDeliverySubject`.
- **Elsewhere:** `YardInputs` and `DeliveredTimekeeping` also appear in D10b, where they cite D5.

## 11. Sources read this round

- **FRA final interpretations**, 77 FR 12408 (govinfo HTML): §§I, IV.B.8, IV.D and V.C.1–V.C.4.
- **49 U.S.C. §21103(d)** (LII).
- **49 CFR §228.19** (govinfo, 2025 annual edition).
- **49 CFR §213.240** (govinfo, 2025 and 2024) and §213.237(a)/(d).
- **NOM-003-ARTF-2023**, definitive SIDOF text 5728410 (DOF 2024-05-24), read in full.
- **Transport Canada**, Duty and Rest Period Rules page (modified 2026-04-29).
- **Railway Interswitching Regulations**, SOR/88-41 (Justice Laws, current to 2026-11-12).
- **EP 724 methodologies** (STB-hosted PDFs; text extracted locally): Union Pacific (2022-03-01) and CPKC (2025-05-28).
- **Rust Reference**, "Visibility and privacy" (local toolchain docs, nightly-2026-09-21).
- **frankensim**, commit `b21249bd88` (read-only): `crates/fs-matdb/src/pack.rs` and `xtask/src/matdb_pack/catalog.rs`.

## 12. Scratch files (small; none deleted)

All under `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-railroads/111f2fd7-1af3-4a38-8bbd-563bd176667e/scratchpad/`:
- `i3r3_nom003/sidof_5728410.html` and `i3r3_nom003/sidof_5728410.txt`;
- `i3r3_scripts/html2txt.py`;
- `i3r3_ep724/up.txt` and `i3r3_ep724/cpkc.txt`.
