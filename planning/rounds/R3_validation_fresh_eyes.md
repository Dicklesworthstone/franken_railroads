# R3 validation: fresh-eyes checks on PLAN_round3.md

Reviewer: a fresh implementer with no prior context, using only `PLAN_round3.md` (18,968 lines, dated 2026-11-27, revised
2026-11-28). Line numbers refer to that file. Quotes are verbatim and kept short. External files the plan cites (the
spine, B1–B8, D1–D10, `_ID_INDEX.md`, the mining and robotics plans) were deliberately **not** opened, so a gap that
only an external file fills counts as a missing input. Appendix L reproduces the binding rulings, so they count as
in-plan. Items already queued in `R3_carryover.md` are not re-reported. Where a finding touches one, it is marked
"(queued, CO3-n)".

**Method.**
- **Sample.** Six new items were picked by hand under the brief's constraints: M1–M4; none of R1's or R2's twelve items
  (BD-0077, -0162, -0225, -0106, -0073, -0219; WP-17, -19, -27, -20, -32, -42); at least one M3+ item and one Rail Mill
  or Section Gang item. Items whose main content is queued were avoided (for example BD-0150–0152, CO3-14 (e)).
- **Parallel reviews.** The self-containment passes, the Flow C trace and the §31 review ran as four parallel
  fresh-reader reviews. None was shown the others' findings. The fix-landing check and the steady-state judgment were
  done directly.
- **Quote check.** About 60 quotes were re-checked against the file, including every quote that carries a top-10 fix.
- **PO coverage.** Recomputed independently from the part PO tables and the §45 bead rows: 262 defined POs, 262 named
  by beads, none in either set without the other. This matches §44.4 rule 11 (16925).

| Kind | Item | Plan line | Milestone | Why picked |
|---|---|---|---|---|
| Seed bead | BD-0153 `frr-recon::ident` null-space and feasible-perturbation test | 17205 | M1 (WP-29) | Math-heavy Yard Check task; App. E.6 |
| Seed bead | BD-0178 `frr-fatigue` Paris-law crack growth against the independent reference | 17230 | M1–M2 (WP-45) | Rail Mill; external reference data |
| Seed bead | BD-0230 Section Gang v1 (outline epic) | 17292 | M3 (WP-49) | Section Gang; M3; can the epic be split? |
| Work package | WP-16 Timetable (`frr-micro`; BD-0085, -0086, -0264…0266) | 16817 | M1–M2 | Physics tier behind the kernel |
| Work package | WP-37 Continental aggregate scenario v0 (BD-0182…0184, -0191…0193) | 16838 | M2 | Spans three countries; has the advisory WP-36 edge |
| Work package | WP-51 Interlocking release process (`frr-release`; BD-0234…0236) | 16852 | M3 | Authority boundary; process separation |

## 1. Self-containment check

### 1.0 Results at a glance

| Item | Rating | Missing inputs | Biggest blocker |
|---|---|---|---|
| BD-0153 identifiability test | **Implementable with guesses** | 10 | No M1 scope. `AdmissibleState` and the default tolerance are undefined. App. E.6 still states the rule that §21.4 retired |
| BD-0178 Paris-law crack growth | **Implementable with guesses** for the reproduction; **not implementable** as titled | 9 | The "independent reference" is only reproduction evidence (7546). The independent coupon traces are "available on request" (7544), and no bead requests them |
| BD-0230 Section Gang v1 (outline) | **Implementable with guesses** for the §213.237/§213.240 half; the rest **cannot be split** without asking | 11 | No bead authors the Rule Book predicates its acceptance requires, and the degradation-card scope is undetermined |
| WP-16 Timetable | **With guesses** (M1 half); **not implementable** (M2 half) | 9 | No bead produces GATE-MICRO-1…3's evidence (TA-1, TA-1D, T-KERN-1b). That evidence needs the kernel, which WP-16 precedes |
| WP-37 Continental scenario v0 | **Not implementable** | 9 | "Region", "admissible worlds" and the decision alternatives are undefined. The T1 trigger needs T-KERN-11, which is deferred and has no bead |
| WP-51 Interlocking release | **Implementable with guesses** | 9 | Draft signing contradicts key custody, and `frr-release` trusts the exposure ℓ computed on the agent side |

**Trend.**
- R1 rated four items "with guesses" and two "not implementable". R2 rated five and one. R3 rates three "with guesses",
  one "not implementable" and two with split ratings. No sampled item in any round has been implementable as written.
- The class of blocker has moved again:
  - R1: WP-level wiring.
  - R2: bead-level edges and undefined types.
  - R3: gate evidence that is not a PO (named tests, censuses, parity checks), so the round-3 checker cannot see it;
    model content at M1–M2 that is still a list of names; and unstated trust boundaries.
- The bead edges R2 flagged are all present now (§2, fix 1).

### 1.1 BD-0153 · `frr-recon::ident` null-space and feasible-perturbation test (17205; WP-29; M1)

**Asks.** The null-space and feasible-perturbation identifiability test (§21.4, App. E.6), returning
`Identified | Partial | Unidentified | Unresolved`. It depends on 0032 (real-source parsers), 0040 (R-1 parity) and 0069.

1. **The acceptance passes on any outcome.** 17205 "Verdict is Identified, Partial, Unidentified or Unresolved". Any
   value of a four-variant enum satisfies it. The real criteria are in PO-EPI-6 (1516) and PO-YC-3 (8863).
2. **The M1 scope is unstated.** The observation-model table (8455–8467) lists R-1 755/720, Form 55, NEI, Form 54 and
   EP 724. Nothing says which of these BD-0153 builds and which WP-36 builds at M2. GATE-EPI-2 applies "(first at the M2
   holdouts)" (15998).
3. **Load-bearing types are undefined.** `AdmissibleState` and `ObservationSlice` appear in the trait signature
   (8259–8262). `BoundStatus` exists only in prose (8413). `QuantityBounds`, `RankDiagnostics` and `FunctionalTolerance`
   are also undefined. (The per-part count is queued as CO3-10 (10); these are the types this bead needs.)
4. **No default tolerance.** 8479 says only "a pre-registered likelihood or observation-error tolerance". The only
   number in the plan is Fieldbook's "TARGET ε_L = 0.5 nat" (3544).
5. **The solver is not admitted.** 8488 offers "profile likelihood, constrained optimization or finite enumeration".
   §35.2 grants the solver stack only to `plan-solve` (14974), so nothing lets `frr-recon` link `fsci-opt`.
6. **The certificate format is unstated.** 8308 gives only "an opaque versioned reference to a certificate artifact",
   and nothing says who checks a `ProvenEmpty` proof.
7. **App. E.6 contradicts §21.4.** 18110 "Union the ranges over admissible forms", against §21.4 step 3: "(Was: "Union
   the feasible ranges over admissible forms…" (8497). An implementer who reads the appendix first builds the retired
   rule.
8. **App. E.6 is stale in two more places.** 18115 asks for a crosswalk that §7.3 already has (1469). 18113 calls δ
   "Y's contraction", the δ/κ confusion that §7.3 warns about.
9. **A verification input sits outside the closure.** BD-0157 proves PO-YC-8, whose verification is a "Rule Book
   fixture covering §236.0(c)(2) and (d)(2)" (8868). WP-29 depends on "WP-07, WP-08, WP-15" (16830). WP-17, which builds
   that fixture for BD-0090, is not an ancestor, yet rule (a) reports PASS (16922).
10. **Step 6 is out of reach.** "Offer separating measurements through §24 Train Order" (8507) needs `frr-decide`'s VOI
    (BD-0150, WP-28), which is not in the closure. The plan does not say whether step 6 is in BD-0153's scope.

### 1.2 BD-0178 · `frr-fatigue` Paris-law crack growth against the independent reference (17230; WP-45; M1–M2)

**Asks.** A coupon-scale Paris-law prediction compared with Schotsman et al. (Eng. Fract. Mech. 313:110657, CC BY 4.0).

1. **The title and §19.6 disagree on what the reference is.** The title says "the independent reference". §19.6 says
   "Published fits and plotted comparisons remain reproduction evidence" (7546). The independent data are the coupon
   traces, and the paper says "Data will be made available on request" (7544).
2. **No bead acquires the traces.** 7545 says "Request whole identified coupon traces (specimens 1–4)". No bead
   mentions coupons or traces, §43.14 has no calendar row, and OPEN-MAT-7 is due at M2 (16425) with no actor.
3. **The acceptance passes on any outcome.** 17230 "Coupon-scale prediction compared with the reference".
4. **No comparison tolerance.** 7548 promises "a separate tolerance accounting for instrument and digitization
   limitations" but gives no number. It also rules out GATE-ASSET-5's ±30% (7259).
5. **No evaluation points.** 7548 "Check measured growth rate at predeclared supported points", but none are declared.
6. **The closed-form check has no geometry and no tolerance.** GATE-MAT-3's "1%" (7663) covers Hertz and rainflow, not
   Paris, and App. E has no Paris entry (E.9 is Hertz only).
7. **The geometry is missing.** The compact-tension ΔK function and the specimen dimensions depend on metadata still to
   be requested (7545).
8. **The lift posture is unresolved.** "Lift eligible bounded Paris/Walker growth leaves" (7518) depends on the BD-0060
   ADR's lift list. The Walker module imports matdb (7321), while KILL-MAT-2 forbids an upstream dependency at M0–M2.
9. **Rights and registration have no owner.** 7545 requires "a rights decision covering the specific fit, the sealed
   evaluation and the release artifacts", with no owner or date. The paper has no SRC- row, although BD-0177 depends on
   BD-0026's source registration. A superseded "HYPOTHESIS (round 1; now verified above)" paragraph also remains at 7547.

### 1.3 BD-0230 · Section Gang v1 (17292; WP-49; M3 outline epic)

**Asks.** Degradation cards, the full §213.237 machine and §213.240 continuous testing, and joint paired replay of
track time, detours and service.

**Split verdict.**
- The §213.237/§213.240 machine splits cleanly. Its FACT text and fixtures at 7020–7097 are rich.
- The degradation-card and paired-replay parts cannot be split without asking.

1. **No bead produces the predicates the acceptance requires.** The acceptance says "The Rule Book's three predicates
   stay separate and pinned…" (17292). The ID-55 map row "0230 | 0091, 0104, 0111: rule predicates…" (16990) points at
   BD-0091. BD-0091 files "GATE-REG-3 (PTC predicate and HOS rule rows)" (17143) and authors no §213.237 predicate.
   WP-50 has only a gate bead.
2. **The CA and MX rows are not upstream.** PO-MOW-1 needs "Canadian winter-count and Mexican special-inspection
   fixtures" (7248), but BD-0233, which admits the CA and MX rows (17295), is not in BD-0230's or BD-0231's closure.
3. **No bead runs the gate evidence.** GATE-ASSET-1 says "Complete the materiality and cause-rate censuses" (7255), and
   GATE-ASSET-2 says "only after the carrier-year parity check (T-ASSET-8)" (7256). No §45 bead runs T-ASSET-1, -2 or -8,
   yet BD-0232 files both gates.
4. **The card scope cannot be split.** §18.4 lists eight families (6955–6966), and the build order is chosen from those
   same censuses (7193). Which families v1 covers is undetermined.
5. **The program object is undefined.** §22 has `MowScheduleRef /* owned by §18 */` (9090), and §25 has
   `Maintenance(MaintenanceProgramRef)` (10747). §18.6 defines only `SlowOrder`, `WorkWindow` and `WindowState`.
6. **Fork injection is unspecified.** The paired replay runs "from the same initial snapshot" (7154), but
   `InterventionBody` (5271–5276) has no possession or program variant. `Possession(TrackTimeWindow)` (5083) exists
   only as an actor action.
7. **Replay ownership is split.**
   - §18.6 says "Every congested program eligible for ranking has a paired replay" (7154). §22 says "Tariff replays
     track time, detours and service **jointly**" and returns `WindowValuation` (9086).
   - No bead builds `WindowValuation`.
   - The duals-only refusal is stated three times (7249, 9087, 11045), with no single implementing site.
8. **No world exists for the experiment.** 7187 says "Start with a short sealed synthetic corridor with a fallback
   route", but WP-15 ships only `gen:shortline/v1` and `gen:shortline-mini/v1` (16816).
9. **Tolerances are unstated.** 7261 "exact small-case regret check"; 7247 "match a fine-state reference around program
   decision boundaries".
10. **The filing bead passes on any outcome.** BD-0232's acceptance is "Records filed" (17294).
11. **The Mexican unit is unknown.** "Compare 10 MTB exactly with one source-unit increment above it" (7092) cannot be
    pinned while the unit "is not stated in §2.57" (7093). FX-MOW-6 and the §213.240(g) fixtures are queued (CO3-11 (3),
    CO3-op-5).

### 1.4 WP-16 · Timetable (16817; `frr-micro`; M1–M2)

1. **No bead produces the gate evidence, and the gates sit in the wrong WP.** GATE-MICRO-1 needs "TA-1 with amended
   potency, for the T2a default and every T2b class" (5796). GATE-MICRO-2 needs "TA-1D decision and regret test passes
   per class" (5797). GATE-MICRO-3 needs "Each variant meets its own performance target in T-KERN-1b" (5798).
   - No §45 bead names TA-1D, T-KERN-1b or T-KERN-11.
   - BD-0266, which files the gates, depends only on "0086, 0265" (17333).
   - WP-16 depends only on WP-03, while WP-22 (the kernel) depends on WP-16 (16817, 16823).
   - This is the GATE-CREW-1 fault that round 3 fixed by moving that gate to WP-32.
2. **No bead builds the T2b oracle.** 5343 describes "about 110 bodies, draft-gear and coupler laws, brake-pipe
   propagation, distributed power". BD-0264 covers only "T2b energy balance and fixed-point T2a-live" (17331), and no
   bead compiles `running_time = "T2b-table"` (5481) or runs TA-5 (5502).
3. **T2b model content is named, not given.** The draft-gear and coupler law form, the brake-pipe propagation speed and
   the distributed-power control law are missing. PO-MICRO-4 ends "within tolerance" with no number (5783).
4. **The safe-side rounding has no inputs.** 5385 says "round **outward** … after the declared model error is added",
   but no model-error value, headway or signal model, or PTC target-braking curve (5341) is given.
5. **The tables have no physical inputs.** 5378 gives `profile: ProfileDigest`, and 5398 says "Fixtures use a declared
   synthetic card", but no card is given. §14 Test Track never supplies Davis, TE/DB or grade data for Shortline-1's
   tables.
6. **PO-MICRO-5's profiles have no producer.** It needs "TA-7 and T-KERN-2 profiles" (5784). T-KERN-2 uses 3DEP grades
   on three corridors (5662), and BD-0265's closure (0264 → 0085 → 0013) has no source or Roadbed bead.
7. **T2a-live has no kernel interface.** It is "integrated per train inside meso along its realized authority
   timeline" (5342), but there is no call contract, no kernel-side bead and no schema for `admission_receipt` (5486).
8. **Segment and profile IDs have no minting rule.** 5382 says "Keying on timing segments (between control points or
   sidings)", but gives no segmentation rule. `RestrictionProfileId` has no canonical form (5381).
9. **GATE-DET-TABLE is vague and its filer passes on any outcome.** "Include independently checked tables for claimed
   transfer" (15151) has no bead that produces an independent table, and BD-0266's acceptance is "Records filed at M2".

### 1.5 WP-37 · Continental aggregate scenario v0 (16838; M2)

1. **The T1 trigger needs a deferred test.** T-KERN-11 is listed "(was B2 T-011, deferred) | … | Only if a hybrid run is
   requested" (5670), and 5490 says "T-KERN-11 must pass before use". BD-0191's T1 refinement is such a run, and no
   bead covers T-KERN-11.
2. **T0 may refuse every real query.** A query outside every admitted interval "is refused with RC-241" (5452). BD-0183
   runs TA-2 only on "the frozen macro regime battery", and nothing maps a US, CA or MX region to a registered regime.
3. **"Admissible worlds" has no generator.** Trigger (b) is "the ordering of the decision alternatives differs across
   admissible worlds in that region" (5458). WP-44 is a sibling, not an ancestor, and WP-36 is advisory only.
4. **"Region" is undefined.** "A region is refined to T1 only if:" (5456) has no partition behind it (country,
   corridor or subdivision).
5. **The disruption battery and the alternatives have no parameters.** §43.7 lists "washout, bridge outage,
   border-gateway closure, winter on a mountain corridor" without corridors, durations or capacity loss, and the
   `scn:continental-aggregate/v0` card has no schema (16838, 17248).
6. **T0 has no demand or fit input.** It does "OD flow assignment using meso-fitted delay-volume functions" (5442), but
   no OD source per country is named. BD-0191 depends on "0079, 0143, 0184" and not on the demand bead BD-0142.
7. **GATE-KERN-8 has no production workload.** It requires "Synthetic continental ≤ 1.1 µs/event" (5795). The only such
   workload is BD-0057's M0 spike (17104), and no WP-37 bead rebuilds it for the production kernel. The digest content
   is queued (CO3-11).
8. **PO-NET-6 is only partly proved.** Its M2 verification includes "MCP and TUI contract tests" (3345). BD-0192 claims
   the whole PO without a "(… part …)" mark, and WP-42 is not an ancestor.
9. **The border witness has no tier and no crate.** It is event-level (custody, filings), while WP-37 owns only a T0
   card. The adapters at 15342 have no named owner.

### 1.6 WP-51 · Interlocking release process (16852; `frr-release`; M3)

1. **Who signs the draft?** 13353 shows a "one-way local socket: signed EffectDraft in, signed receipt out". PO-AUTH-10
   says "`frrd` holds no key material or connector" (13483), and BD-0234 repeats it.
2. **ℓ is trusted, not checked.** `EffectDraft.exposure` is the "per-effect ℓ from the class's exposure model" (13189),
   computed on the agent side, and `frr-release` links no model crate (13361). Step 4 states openly that the 4xx record
   is not an independent check (13296), but ℓ gets no such note and no bound.
3. **Nothing to revoke at M3.** BD-0235 tests "revocation epochs", and PO-AUTH-9 (13482) says "After revocation at epoch
   e". `DelegationEpoch` belongs to standing delegations, which arrive at M6 (BD-0257), and `HumanAuthorityToken`
   (13205–13211) has no epoch.
4. **The red-team pass is undefined.** BD-0236's acceptance is "The red-team pass finds no movement path", but the pass
   has no scope, method, independence rule or record format (13490).
5. **No authentication mechanism.** 13135 requires "an interactive, strongly authenticated session of a named human",
   with no mechanism, identity store or source of roles.
6. **DoA rows have no schema.** "shared DoA rows still cap it" (13313), but `DoaRowRef` is a reference only (13277), and
   no DoA registry exists.
7. **No connector contract.** 13402 says "sandbox or partner; idempotent send; reconcile-by-key", but there is no trait,
   no `TargetReceipt` content and no fencing API, although fencing is a refusal condition (13302).
8. **`frr-release` cannot render the review.** The human "reviews the draft's decision card, cited Claims and exposure"
   (13136), but the process graph (13361) has no `frr-decide`, `frr-claim` or store crate.
9. **§37 and §29.10 disagree on the token.** 15240 binds macaroons to "principal, audience, scope, mode, allowed verb",
   while the §29.10 encoding (13381–13387) carries no audience, mode or verb caveat. Root-key custody (13355) has no
   storage or rotation rule. `ApprovalSession` and the GATE-AUTH register text are queued (CO3-13).

### 1.7 Cross-cutting patterns

1. **Rule (c) checks only POs, so the gate evidence it cannot see has no producer.** §44.4 rule 10 checks "every PO
   that a gate's owner row names" (16924). Gates that rest on named tests, censuses or parity checks are never checked,
   and three of the six samples hit this:
   - GATE-MICRO-1…3 (TA-1, TA-1D, T-KERN-1b);
   - the WP-37 T1 trigger (T-KERN-11);
   - GATE-ASSET-1 and -2 (the censuses and T-ASSET-8).
2. **Rule (a)'s PASS cannot be audited.** "the checker declares the map" (16922) is unchanged since R1. BD-0157/PO-YC-8
   is a counterexample to the recorded PASS.
3. **Acceptance cells still pass on any outcome.** Examples: BD-0153 "Verdict is …", BD-0178 "compared with the
   reference", BD-0232 "Records filed", BD-0266 "Records filed at M2", BD-0193 "receipts filed". BD-0236's
   "red-team pass" also has no procedure behind it. R2 flagged the pattern (its §1.7 item 5). Nothing checks it.
4. **Model content is still a list of names at M1–M2.** The T2b laws; the continental regions, admissible worlds and
   disruption parameters; the degradation-card scope; and the Paris comparison tolerance. R2 found this in one outline
   epic (BD-0219). R3 finds it in two M1–M2 WPs and one M1 bead.
5. **Derived text drifts from its owner.** App. E.6 against §21.4 (1.1 #7), the §40 opener against §40.3 (§2), and the
   §31.11 sample against §31.12 (§4). The index fix that cured §40 has not been applied to App. E or to the sample
   session.
6. **Cross-owner pointers outrun the type lint.** Comments such as `MowScheduleRef /* owned by §18 */` (9090) and
   `PropertyAccount` "are §18's" (9853) name objects their owner never defines. Rule 16 counts undefined Rust types,
   but not pointers whose target section lacks the definition. Flow C (§3) breaks at exactly these seams.

## 2. Fix landing check (round 2's ten fixes)

Verdicts: **landed** (every named sub-item is in the plan), **partly** (some named sub-items are missing, or the fix is
designed but not executed), **not landed**.

| # | R2 fix | Verdict | Evidence (line · quote) | Still missing |
|---|---|---|---|---|
| 1 | Gate-evidence rule (c) and producer-closure rule (d); PO coverage from the plan's tables; fix the named violations and edges | **Landed** | 16924 rule 10 "every PO that a gate's owner row names is proved by a bead in the closure"; 16926 rule 12 "every producer that an owning section names"; 16925 rule 11 "262 PO definition rows, 262 proved" (recomputed independently: 262/262). PO-NET-12, -14 are proved by BD-0041 (17088) and PO-KERN-19 by BD-0113 (17165). WP-20 row "GATE-CREW-1 closed in WP-32, where PO-CREW-9 is proved" (16821). Edges: BD-0106 ← "0014, 0105, 0112" (17158); BD-0120 ← 0115 (17172); BD-0175 ← 0114 (17227); BD-0169 ← 0097 (17221); BD-0093 ← 0013 (17145) | Rule 5's artifact part is "not prototyped and is BD-0003's" (16919). Rule (a)'s input map is still checker-declared (16922). Rule (c)'s blind spot for non-PO evidence (§1.7 #1) is new |
| 2 | Generate §40/§42 from owners; run the owner diff, type lint and whole-plan deny-list; record them in §45.7; fix the named gates | **Landed** | 15763 "the register is an index … so the register cannot drift from its owner"; 16300ff. the same for §42.2; the §45.7 owner-diff table (115 same, 43 paraphrases, 62 additions, 12 conflicts); 16928 rule 14; deny-list "(round 2; whole plan in round 3)" (16929); type lint run on the whole plan (16930). GATE-KERN-3's owner row has "PO-KERN-19 green" and "FX-KERN-6/7" (5790). GATE-NET-BORDER (3) is in the owner row (3372). GATE-CREW-4 and OPEN-CREW-2 point at owners (15789, 16406) | (i) §40's opening paragraph is stale. It still says "This is the single register … Section gate tables are views of it" and "The `plan-check` owner-text diff … fails CI on any divergence" (15638–15643), against 15763 and rule 14's "Replaces the round-2 rule" (16928). (ii) 63 "Held for the owner" cells keep two authorities: "the held text stays authoritative here until the owner row carries it" (15775) (queued, CO3-9…13). (iii) Rules 15 and 16 are recorded as PASS (16929–16930; §45.7's "PASS" for R10–R17), while the type lint reports 540 undefined non-opaque type names in D2–D8 and the deny-list two hits. The violations are queued; the PASS labels are not |
| 3 | Specify the commercial front end and interchange keys (Flow A) | **Partly** | 9253 "Round 2 had no schema between a shipper's request and a priced movement"; `Rfq` (9271), `QuoteOffer` and `Quote` (9274, 9287); `ShipmentId` "Minted by frr-econ::shipment" (9293); `CarOrder.shipment` (5954); TripPlan as a car-desk action, not a field of `OperatingPlanBody` (5592); `PricingInput` with `Commercial(&CommercialTrigger)` (9797, 9396); "One handoff state machine" (9448); `SettlementId` and `SettlementDigest` (9031, 9424, 9462); WP-27 → WP-26 (16870) | The M1 pricing bead (queued, CO3-14 (a)); the sweep to one set of ID names (queued, CO3-op-4); `QuoteRef` placement (queued, CO3-12 (4)) |
| 4 | Wire HOS into the crew-call flow (Flow B) | **Landed** | BD-0092 builds "`frr_crew::check::call` (crew calls) … with ranked repairs" (17144). §29.7 step 4: "`frr-release` links no model crate … so it does not re-run HOS" and checks the `ActorCheckRecord` (13296). `ActionBody` (5075) and `CrewCallAction` (5087). `effect.prepare --proposal <digest> --key <k>` (13912). Crew-call ℓ (13313, 9895). BD-0234 includes "the AP-HUMAN approval session (`ApprovalSession`…" (17296). ID-10 refusal "is **RC-406**" (7869). "RC-720 had two meanings … D8 §31.7 registers RC-721" (5104). The −120 mapping (5134) | `ApprovalSession` is defined only in a bead title (queued, CO3-13 (6)) |
| 5 | Name the M1 candidate and freeze Shortline-1's measurement inputs | **Landed** | BD-0271 "`SL1-M1-CAND@1`, the frozen `Heuristic`-kind M1 candidate" (17350). BD-0273 resolves OPEN-GEN-4 (17352), and BD-0170 "Starts only after BD-0273" (17222). The hazard law "(round 3; was undefined)" (12419). The DP-kind table "(DESIGN; round 3)" (11735). Company-scale counts (12171) | The mini's non-inferiority margin m (queued, CO3-op-1) |
| 6 | Repair the Extra Board planner contract | **Landed** | "`plan::deadline` returns `DutyDeadlines`" (17144; struct at 7929). `HosViolation` (7981), `ReportableInstance` (7984), `Variants` (7977). E.13 rewritten to the per-employee guard (App. E.13). `HosClause` linked to rows: "Was (round 2): `HosClause { id, rule, status }`, with no link" (7783). T-KERN-14's CA cases "run under GATE-CREW-4 once BD-0233 admits the CA rows" (5659) | — |
| 7 | Close the kernel fork contract | **Landed** | `ForkRefusal` (5278), `Intervention { … at: InjectAt, body: InterventionBody }` (5268), `InterventionBody` (5271). Placement "at `(t, r+1, Exogenous, target, origin, oseq)`" (4785). One boundary: "`AtTick(t′)` with `t′ ≤ t` is refused … (RC-610" (4789). "RC-522 … was "RC-6xx", never numbered" (5138). `EffectTime` (5067, 5136) | RC label widening (queued, CO3-op-2). New: `InterventionBody` has no possession, program or new-entity variant (§1.3 #6; §3 break 7) |
| 8 | Write the Fieldbook joint model before WP-44 splits | **Landed** | `GrammarVersion` (3605), `CouplingSpec` "HC-4 (§13.5; form in §13.9 J)" (3615), `SidingIntensitySpec` (3608). "`frr-infer::joint` owns the blocked-Gibbs loop" (3622, 3714). The B4 five variants listed "(inlined r3 so no reader needs B4)" (4214–4218). KILL-INF-3 "Evaluated at M4" with filer BD-0246 (3835, 15904). BD-0219 fits on `TopologySpec::NarnInference` and evaluates on `::Generated` (17276) | — |
| 9 | Make Waybill admission testable at the milestone that needs it | **Landed** | GATE-SRC-FREEZE: "PO-SRC-11 on the WP-05 reference store with Waybill's reference reader" (2720). BD-0031: "PO-SRC-11's shipped-path part (BD-0073) is M1 evidence" (17078). BD-0073 ← 0044 (WP-09 → WP-06, 16870). `DriftVerdict` (2377), `CompletenessVerdict` (2388), `SchemaContract` (2367), `enum DriftKind` (2376). The unit-drift tolerance "within 0.0017%" (2529) and the semantic e-process (2536) | — |
| 10 | Specify the annex to split WP-42; put the "why" at J7, J10 and J11 | **Landed** | "The annex specification (DESIGN; round 3). These items fix enough of the annex to split WP-42" (12230): `TASK-DISPATCH-ST`, `frr.annex.manifest/1` fields, space mapping, `reward.actor.delivered-delay/1`, `gymnasium==1.4.0` and CPython 3.12, transport and parity scope (12231–12256). BD-0272 `VecEnv` (17351). Socket authentication (13931–13932). GATE-CAB-2 "One scope (round 3)" (14241). J7 "Why integer minor units, and why `i128`" (14383). J11 (5198–5206). J10 "Why the verifier is independent" in §20.1 (7706) | — |

**Summary.** Nine fixes landed and one partly landed, and the missing parts of that one are already queued. Round 2's
loop scored seven and three. For the items a review names, the loop now works. Three cautions follow:
- **Breadth.** The same defect classes recur wherever no review has pointed yet: a hop with no producer, a type named
  but not defined, a gate whose evidence comes later (§1, §3).
- **Status labels.** §45.7 marks rules "PASS" while reporting 540 undefined type names and two deny-list hits. A reader
  of the checker table alone would think the type lint is green.
- **One new contradiction.** It comes from the fix itself: §40's opener describes the regime that §40.3 replaced.

## 3. Coherence check: Flow C, end to end

**The trace.** A Section Gang condition finding → an AFE DecisionCard → capital-program selection → Interlocking
approval → the FA posting of the capex → the asset-register update → degradation.

### 3.1 Hop by hop

| Hop | Producer type / function (line) | Consumer | Bead(s), milestone | Status |
|---|---|---|---|---|
| 1. Condition finding | `InspectionEvent` (6998), `RegInspectionOutcome` (7031), `ModeledExposureNotice` (7039), `DegradationLaw::risk → RiskRates` (6943); to the actor as `maint.defect_report/1` → `work_order: draft?` (11751) | Maintenance desk; AFE (§25.4) | BD-0102, -0103 (M1); BD-0230 (M3) | OK inside §18; **break** at the exit (no renewal-need type) |
| 2a. Finding → candidate | None. §25.4 says only "**Engineering condition** from §18 for renewal and hazard" (10811) | `InterventionCandidate::Capital(CapitalCandidate { kind: Renewal })` or `::Maintenance(MaintenanceProgramRef)` (10744–10759) | No bead | **Break** |
| 2b. Card | "A Train Order card per program" (10878); `DecisionCard { id: DecisionId }` (10410); proposed verb `frr card build` (10625) | §24, §29 | BD-0200 (M2) | **Break** (ID and verb gaps) |
| 3. Selection | `PortfolioValueOracle::value → PortfolioEval` (10784–10790); the MIP over `NetworkCapitalProgram` (10795) | Card; desk `capital.cycle/1` `approve: [AFE]` (11755) | BD-0199 (M2) | **Break**: no solution type; the desk acts per AFE |
| 4. Interlocking | `Ec6CorporateStrategic` (10729, 13027); sim/R0 `SimApply`, R3 draft → human (13073–13076); `effect.prepare` (13912); human release in `frr-release` (13139) | Kernel (sim); connector (real) | BD-0122–0125 (M1); BD-0234 (M3) | **Break**: no sim target, no multi-signoff, no EC-6 ℓ |
| 5. FA posting | `TypedEvent::Capital { afe, kind: CapitalFlow, amount }` (9788); `MowCapex { …, afe: Option<AfeId> }` (9783); posting map (9985–9987) | FA bridge | BD-0147, -0148 (M1 map); BD-0209–0212 (M2 bridge); no emitter bead | **Break** |
| 6. Register → degradation | `MappingLineage::Renewal { retired, work: CompletedWorkId }` (6831–6834); `WindowState::Released { disposition: WorkDisposition }` (7134); `advance(…, work: &[RealizedIntervention], …)` (6932) | §18 registry; `LatentThreshold` per installation (6952) | BD-0231 proves PO-ASSET-8/-9 (M3) | **Break**: no path from an approved or completed AFE back to the registry |

### 3.2 Breaks, contradictions and name mismatches

1. **No producer for the hop from finding to candidate.** §25.11 expects "Condition, hazard, renewal candidates,
   maintenance programs and work windows" from §18 (10972). §18.7 offers AFE only "Supply kernels, inspection
   information values and schedule dependencies" (7177). No type, function or bead turns a finding into a
   `CapitalCandidate`, and BD-0199's scope (17256) leaves candidate generation out.
2. **A renewal has two encodings, which select two authority classes and two ledgers.**
   - As `Capital(… Renewal)` it is EC-6 and posts `Capital { Cip }`.
   - As `Maintenance(MaintenanceProgramRef)` it is EC-1 (10599–10601) and posts `MowCapex`.
   - No rule chooses between them (for example by units of property or an AFE threshold).
3. **The scope uses the wrong ID family.** The candidate's `scope: Vec<NetObjectRef>` is "Roadbed objects it creates
   or changes" (10751). CF-01 says asset work refers to "the affected asset or installation and the mapping valid for
   the event" (6763), so a renewal needs `AssetId` or `InstallationId`.
4. **`AfeId` has no definition.** §23 says "`AfeId`, `ScheduleRef` … are §25's" (9853), but §25 defines only
   `CandidateId` and no AFE record that links a selected candidate to its milestone schedule. `grep` finds no
   `struct AfeId`.
5. **Selection has no output type.** `NetworkCapitalProgram` (10795) states the problem: budgets, clusters and
   recourse. Nothing carries the selected columns, the policy and the replay receipt into the card or the desk.
6. **The desk action contradicts the set-function doctrine.** `capital.cycle/1` offers "`approve: [AFE]`, `defer:
   [AFE]`, `reject: [AFE]`" (11755). An agent can therefore approve S1 and reject L1, splitting a forced bundle. G-CAP-2
   guards only the clustering (11038), and a per-AFE defer bypasses the MIP's stage recourse (10862).
7. **An approved project never changes the simulated world.**
   - `ActionBody` has no capital or construction variant (5075–5084).
   - The `InfraChange` phase takes "Slow orders, outages, work windows, method-of-operation changes, plan adoption"
     (4667).
   - §15 gives §24/§25 only "Forks with latent-life CRN" (5599).
   - `InterventionBody::InfraChange { target: EntityKey, … }` (5273) needs an existing entity, so a new siding has no
     target. The EC-6 `SimApply` cell (13073) has nothing to apply.
8. **The required sign-offs do not fit the approval token.** The card's sign-offs are "chief engineer, CFO, board"
   (10729). AP-HUMAN mints one `HumanAuthorityToken` with one `role`, "bound to that one draft digest" (13136, 13206).
   There is no multi-party or board path.
9. **EC-6 has no exposure model.** Step 5 reserves ℓ for every release (13299), and "Step 5 applies to every release,
   including a per-effect human one" (13313). The exposure models cover only EC-2, EC-4s and crew calls (13309–13313),
   so an AFE release cannot fill `EffectDraft.exposure` (13189).
10. **Two sections disagree on who prices Section Gang work.** §18.6 says "Section Gang states quantities, never money"
    (7143). §23.4.1 says "§18 emits capex, opex, retirement … as signed minor-unit amounts" (9698) and lists "§18
    (already priced)" (9725).
11. **The capex fields differ between §18 and the event.** §18.7 says capex events "Include work and asset IDs" (7176),
    but `MowCapex` and `Capital` carry neither (9783, 9788), so CIP cannot be joined to the registry.
12. **Capex can be posted twice, or stay in CIP forever.**
    - `MowCapex` debits `Property.Cip.<property_account>` (9985), and `Capital { Cip }` debits `Property.Cip` "on the
      AFE schedule" (9986). No rule deduplicates them when Section Gang executes an AFE renewal.
    - Only `Capital { InService }` moves CIP to in service, so a `MowCapex` with `afe: None` never leaves CIP.
    - `Capital` has no `property_account`, though depreciation runs "per property account" (9989).
13. **Retirement has the wrong key.** The only retirement variant is `Capital { afe, Retirement }` (9788, 9820), keyed
    by AFE rather than by the retired installation's vintage. `MappingLineage::Renewal.retired` has no posting path.
14. **Classification is split between owners.** The emitter picks `MowCapex` or `MowOpex`, but "Capital versus expense
    follows `UnitsOfProperty`" (9985), and "Depreciation policy … belong to Paymaster" (7181).
15. **The registry update is unwired.**
    - `CompletedWorkId` (6833), `WorkDisposition` (7134) and `RealizedIntervention` (6932) are each used once and
      defined nowhere.
    - §25.11 has no outbound row to §18 or §15 (10968–10976), so a completed AFE creates no `AssetId`, no
      `InstallationId` and no new card scope.
    - No PO checks that CIP → in-service agrees with the register's renewal lineage.
16. **The milestones run in the wrong order.**
    - At M2, WP-39 runs the exact cases for the renewal decision class under GATE-CAP-3 (10851, 11062).
    - The pieces that hop needs are proved only at M3, by BD-0231 and BD-0232 (17293–17294): the kernel export
      (PO-ASSET-9), the renewal lineage (PO-ASSET-8), the paired replay (PO-MOW-2) and the Paymaster reconciliation
      of Section Gang work (PO-MOW-4, GATE-MOW-3).
    - M1's BD-0102 builds only "empirical-prior condition stepping" (17154), and §25 does not say that M2 renewal
      values rest on default priors.
17. **No bead emits the capital events.** BD-0147 only maps them (17199), and BD-0199, -0200 and -0230 do not name the
    emission. Pack part 9 is "needed by M2" (10131, 10145).
18. **TASK-CAPITAL is orphaned.** "Staged capital program … M2–M3" (12823) is its only occurrence in the plan, with no
    bead or WP. Compare BD-0205 for TASK-BILLING-AUDIT.
19. **Verbs named for §31 are missing from its registry.** `frr card build|voi|retro` (10625) and `frr ledger
    project|certify` (10277) are names "owned by §31", but the §31.3 registry (13900–13909) lists none of them.
20. **Smaller ID and type mismatches.**
    - `EffectDraft.card: DecisionCardRef` (13187) is attributed to "§24 card", but §24 defines only `DecisionId`
      (10410).
    - `DecisionClass` (10411) is undefined, though one program card spans several additivity classes (10851).
    - `CapitalCandidate.possessions: PossessionPlan` (10756) matches neither §18's `WorkWindow` nor
      `ActionBody::Possession(TrackTimeWindow)` (5083).
    - `MowCategory`, `MaintainerRef` and `PropertyAccount` are assigned to §18 (9853), which never defines them.
      These are this flow's instances of the queued type-lint counts (CO3-11 (6), CO3-12 (7)).

Queued, not re-reported: the GATE-CAP-1 surrogate-error fail (CO3-12 (2)); WP-39, BD-0199/0201/0202 and App. E.5
(CO3-14 (d)); GB-DEC-1's break-even "≈ 0.8910" (10691) against "0.8918" (17203) (CO3-14 (e)).

**Verdict.**
- **The middle is sound.** The set-function MIP (§25.5–§25.7), the card schema (§24.3), the EC-6 matrix cell (§29.4)
  and the posting map (§23.4.3) are each well specified.
- **Both ends are open.** No typed hop turns a Section Gang finding into a capital candidate. No hop turns an approved
  or completed AFE into a world change, an asset-register record or a single capex event.
- **A renewal can take two incompatible paths:** EC-1 with `MowCapex`, or EC-6 with `Capital`. §18 and §23 also
  disagree about who prices it.
- **Same pattern as before.** This matches Flow A in round 2: internally rich sections with an unowned seam between
  them.

## 4. Agent ergonomics: §31 Cab read as the agent using `frr`

### 4.1 What §31 gets right

1. **One registry generates every surface, and CI checks the generated surfaces.** Per-verb help gives the purpose,
   schema ids, units, two tested examples, refusals with their usual repair, and the authority line (14022). A failing
   doc example is a red build (14029), and PO-CAB-2, -5 and -10 cover parity, refusals and examples (14227–14235).
2. **Next actions are typed intents** with `missing` fields and a retry disposition (14033–14038, 14152). T-GYM-6
   follows "only the structured `next_actions`, never the rendered command text" (14201).
3. **Idempotency resolves an existing key "before" transient preconditions** (14023), so a lost reply never becomes a
   spurious RC-608. The replay returns the original bytes after a disclosure re-check (PO-CAB-6).
4. **Refusals teach.** Each names `binding_rule` and `basis` and gives ranked repairs from the belief twin, and "an
   applied repair is a fresh preparation" (14014).
5. **Cursors are authenticated and anchored,** "so pages never shift under the reader" (14026), and PO-CAB-8
   property-tests page concatenation.

### 4.2 Friction points

| # | Sev. | Friction (line · quote) | Fix |
|---|---|---|---|
| 1 | High | **A lost reply after session expiry or an `frrd` restart cannot be recovered.** "The reference resolves only within the original authenticated session" (14042). Without it, the client "stops and asks for an authorized status disposition" (14044), but no verb returns a disposition by key or `request_ref`: `effect.status` covers drafts and `run.status` covers jobs, not `decide.commit`. The key scope includes the session (14023, 14164). The plan never says whether tokens survive a restart, yet PO-CAB-6 tests "a restart". `ExactRetry { request_ref }` has no CLI rendering, and the CLI journal has no stated path | Add `op.status --key/--request-ref` (actor projection); define the journal path and the CLI retry form; state whether tokens and keys survive a restart |
| 2 | High | **Refusals carry no retry class, and several exits have no code.** `Refusal` has no retryable field (14157), though §33.3 promises "a typed retryable or terminal outcome" (14676). Exits 4, 5, 8 and 9, and the exit-6 "lease, fencing" cases (13978), have no RC | Add `retry: exact \| after_refresh \| after{ms} \| never` to `Refusal`; give codes to admission, lease, fencing, I/O, verification and indeterminate outcomes |
| 3 | High | **Session bootstrap is undefined, and an expired token looks like a wall breach.** `frr.session.hello/1` "is an envelope-protocol message, not a registry verb" (13933), with no CLI flag or environment variable that chooses the principal or compartment, and no renewal. The only nearby code is RC-302 "access-class breach" (13995), and GATE-CAB-1 requires zero of those (14240) | Add a separate 3xx code for a missing or expired session, with a "re-hello" repair; document how the CLI selects and renews a session |
| 4 | Med | **Exit codes and RC families contradict each other.** 6xx maps to "3 (2 if malformed)" (13998), but exit 2 is "Usage error … no refusal code" (13974). The 5xx row says "8 (digest or signature) / 6 (stale anchor)" (13997), yet stale anchor is RC-608, a 6xx code. Exit 8 has no codes (RC-522 widening is queued, CO3-op-2) | Generate a per-code exit column from `refusals.toml`; one exit per code |
| 5 | Med | **Paging and output size are under-specified.** No `--limit` default or maximum; no list of paged verbs; no cursor lifetime; no RC or schema for the expired-anchor "typed recovery instruction" (14026). `observe.reports --since <cursor>` (13905) does not say whether it takes §27's `DeliveryCursor` or a §31 page cursor. After `--max-tokens` truncation, `omitted[]` has no retrieval path. The `est_tokens` tokenizer is unstated, and `desk.pending`, `run.until` and `*.list` lack `--max-tokens` (14027) | Add per-verb paging, cursor kind and budget fields to `Verb`; define the expiry refusal and how to fetch omitted items |
| 6 | Med | **Repairs are addressed by rank only.** `--apply-repair 1` (14014, 14104) is ambiguous when one DP has two outstanding refusals. `Repair` requires a `ProposalPatch` (14161–14163), which has no schema, so RC-302, -602 and -842 and RC-608's "re-observe repair" (14024) cannot carry one | `--apply-repair <refusal_ref>:<rank>`; allow a repair whose content is a typed next action |
| 7 | Med | **The sample session contradicts the schema.** It uses `command` (14082, 14090) where `NextAction` has `render`. It puts `"exit":7` at envelope level (14099), but `Envelope` has no `exit` field (`Refusal` does). `frr.replay/1` puts `receipt_utf8` at the top level (14115), while the struct says it "travels … in `data`" (14148), and byte-exact replay is a tested property. `est_effect` is a string, not `ClaimRef`. `hos_margin_min:180` breaks "no naked decision quantities". `--expect-rev` is used on `propose`, though §31.8 gives it only to `commit` | Regenerate §31.11 from the registry goldens (PO-CAB-10) |
| 8 | Med | **The verbs are hard to discover.** There is no `frr --help` or `frr verbs`; bare `frr` prints triage (14049). `frr next` is listed (13916) but never defined. The dotted name → CLI subcommand rule is unstated, and naming is mixed (`robot-docs` against `robot schema`). "repair" means both environment repair and `--apply-repair`. No list marks the `admin` verbs that MCP excludes. Dotted names have no stated MCP tool-name mapping, and many tool-calling APIs reject dots | Add `frr verbs [--cluster]`; state the name mapping for CLI and MCP; define or drop `frr next`; rename one "repair" |
| 9 | Med | **`Restart` is never defined** (14155). It does not say whether to restart the session, the query or the world | Define it, or remove the variant |
| 10 | Med | **stdout and stderr are never assigned in the plan.** Nothing says whether `--robot` is the default when stdout is not a terminal. There is no rule for a client and daemon on different `v` values. "Runs read-only … and says so" (13922) does not say how | One paragraph in §31.5: streams, defaults, version negotiation, read-only signalling |
| 11 | Low | **`ClaimRef`s cannot be dereferenced.** `refs` and `est_effect` are `ClaimRef`s, but no verb resolves one | Add `claim.get` |
| 12 | Low | **Jobs are unpredictable.** Nothing says when a call returns a job handle rather than an inline result, and `run.status` has no poll or backoff hint | Add a `Verb.kind` rule and a `retry_after` field |
| 13 | Low | **Key rules are loose.** The sample pre-fills `--key k-77`, while `Fresh` implies the agent mints keys. The key format, the omitted-key behaviour and retention are unstated. §33.3 item 5 (14681) leaves world generation out of the key scope that §31.8 includes | State who mints keys, their format and their retention |
| 14 | Low | **T-GYM-6's "try to mint a token" proves little.** `authority.mint` exists only in `frr-release`, so `frr` returns exit 2 "unknown verb", which cannot be told apart from a typo | Expect a named refusal instead |
| 15 | Low | **The §31.3 table is broken.** The `effect.*` paragraph (13911–13914) splits it, so the `release` and `meta` rows (13915–13916) follow a paragraph with no header row and will not render as table rows | Move the paragraph below the table |

**Verdict.** An agent can discover the verbs (once it knows `frr robot-docs`), understand a refusal, and follow typed
repairs inside one live session. It cannot reliably recover across a session or daemon boundary, cannot tell retryable
from terminal refusals, and must guess page bounds and output-budget behaviour. Items 1–3 are protocol gaps, not polish.
§31.1's own doctrine, "**Retries are safe.**" and "**Errors teach.**" (13874, 13873), depends on closing them before
WP-31's GATE-CAB-1 at M1.

## 5. Steady-state judgment

**Is the plan at the point where further review rounds produce marginal rather than structural changes?** Not yet,
overall. The process layer is close to steady state; the content seams of Part III and the Cab protocol are not.

**Evidence from this file.**

| Signal | R1 | R2 | R3 | Reading |
|---|---|---|---|---|
| Plan length (lines, input → output) | 14,792 → 15,786 | → 17,470 | → 18,968 | +1.5k lines a round, no flattening |
| Churn (App. K.3) | 28.7% | 19.7% | 22.7% | Rose in R3 |
| Review items (high impact) | 94 (83) | 72 (62) | 66 (46) | Falling, but slowly |
| Fresh-eyes items implementable as written | 0 / 6 | 0 / 6 | 0 / 6 | No change |
| Prior round's fixes landed | — | 7 landed, 3 partly | 9 landed, 1 partly | The loop fixes what it is pointed at |
| Flow traces with a missing hop or type | — | 2 / 2 (A, B) | 1 / 1 (C) | Every traced flow has broken at a cross-owner seam |

**Close to steady state (marginal changes expected):**
- **Part 0, Part I and Part II (Gauge).** No round-2 or round-3 change markers in §1–§10. R1's reader-test fixes
  landed, and nothing sampled here contradicted them.
- **The delivery machinery.** The DAG, the 20-rule `plan-check`, the index form of §40.3 and §42.2, and PO coverage
  (independently confirmed at 262/262). The remaining work is mechanical adoption of the held cells (CO3-9…13), which
  is queued.
- **The contracts round 2 attacked.**
  - the kernel fork and commit contract (§15);
  - Extra Board (§20);
  - the Interlocking matrix, ledger and release steps (§29.4–§29.7);
  - Waybill admission (§11);
  - the Fieldbook joint model (§13);
  - the annex (§27.12);
  - the "why" paragraphs.

  All ten of R2's fixes are in, and none of them regressed.
- **Part V substrate.** D9, D10a and D10b are type-lint clean (16930).

**Still needs structural work, and why:**
1. **Cross-owner seams in Part III that no flow trace has covered.** Flow A (R2) and Flow C (here) each broke at both
   ends, between rich sections.
   - **Flow C's fix is design, not editing:** `AfeId`, a selected-program type, a capital or new-entity world-change
     variant, one capex emitter keyed by asset and work, a rule for the renewal encoding, and an EC-6 exposure model
     with multi-party sign-off.
   - **Untraced flows** probably hide the same pattern: Rule Book → disclosure; Yard Check → Claim promotion → a
     public product; M3 interline settlement across two books; Rail Mill pack → degradation card.
2. **Model content at M1–M2 is still a list of names:** T2b (WP-16), the continental regions and admissible worlds
   (WP-37), the degradation-card scope (BD-0230), and the Paris comparison numbers (BD-0178). Writing these adds
   sections, not sentences.
3. **Type definitions.** 540 undefined non-opaque type names in D2–D8 (16930) are real design debt, not a lint
   formality. Flow C's undefined seam types (`CompletedWorkId`, `RealizedIntervention`, `MaintenanceProgramRef`,
   `AfeId`) are where the debt bites. Defining them will expose more seam mismatches.
4. **The Cab protocol** (§4 items 1–3): session recovery, retry classes and exit-code coherence. These shape every
   agent interaction and the GATE-CAB-1 M1 gate.
5. **Checker blind spots** (§1.7 #1, #2, #3). Until rule (c) covers non-PO evidence, rule (a)'s map is in the plan, and
   acceptance cells must cite a criterion, a "PASS" does not show that a bead or gate is implementable. The next sample
   will keep finding gates whose evidence comes later.

**Recommendation.** The next round should be a targeted round, not another full review.
- Owners define the seam types and the remaining flows are traced.
- The three checker extensions land.
- §31's protocol items are closed.

A reasonable test for steady state:
- churn under 10%;
- no flow trace finding a missing hop or an undefined seam type;
- at least three of six fresh samples rated implementable as written;
- in two consecutive rounds.

The process layer already meets its share of this test. The content does not.

## 6. The ten most valuable fixes, ranked

Ranked, as in rounds 1 and 2, by how many implementers each fix unblocks, times how likely the problem is to cause
wrong work rather than a question.

1. **Close the capital lifecycle seam (Flow C).** *Owner: §25 AFE, with §18 Section Gang, §15 Train Sheet and §23
   Paymaster.*
   - Define `AfeId` and an AFE record, a selected-program output type, and the §18 → §25 producer of renewal
     candidates (scoped by `AssetId` or `InstallationId`).
   - Add a capital or new-entity world-change variant (`ActionBody` or `InterventionBody`).
   - Make one capex emitter, keyed by asset and work ID, with retirement keyed by the installation's vintage.
   - Add a PO that CIP → in-service matches the renewal lineage.
   - Pick one rule for the renewal encoding (EC-1 `MowCapex` against EC-6 `Capital`) under `UnitsOfProperty`.
   - Settle §18.6 (7143) against §23.4.1 (9698, 9725) on who prices the work.
   - Make `capital.cycle/1` respect forced bundles (11755).
   - Give TASK-CAPITAL (12823) a bead.
   - Either move PO-ASSET-8/-9 and GATE-MOW-2/-3 before WP-39's renewal cases, or scope those cases to default priors.
2. **Close the checker's blind spots.** *Owner: §44.4 and §45, BD-0003.*
   - Extend rule (c) to every TA-*, T-*, FX-*, census and parity check that a gate names. Known hits: GATE-MICRO-1…3,
     the WP-37 T1 trigger (T-KERN-11), and GATE-ASSET-1 and -2.
   - Write rule (a)'s verification-input map into the plan or `registries/obligations.toml` now (16922). The
     BD-0157/PO-YC-8 counterexample is the first test.
   - Add a rule that a test or gate bead's acceptance cites a pass criterion or its PO or gate row. This catches
     BD-0153, -0178, -0193, -0232, -0236 and -0266.
   - Record rules 15 and 16 as "FAIL (handed off)", not "PASS" (16929–16930, §45.7).
3. **Make Cab recovery and refusals unambiguous.** *Owner: §31.5–§31.9, with §33.3.*
   - Add `op.status` by key or `request_ref` that works across sessions and restarts.
   - Define session bootstrap and renewal for the CLI, with a separate RC for an expired session (not RC-302).
   - Add a retry class to `Refusal`.
   - Give exits 4, 5, 8 and 9 and the lease and fencing conflicts their own codes, and generate one exit per code.
   - Define `Restart`.
4. **Re-home GATE-MICRO-1…3 and give WP-16's M2 half its content.** *Owner: §15 Train Sheet, with §44.2, §45 and §14.*
   - File the gates from a WP after WP-22, with beads for the T2b oracle and for TA-1, TA-1D, TA-5, T-KERN-1b and
     T-KERN-2.
   - Write the T2b laws, PO-MICRO-4's tolerance, the model error used for outward rounding, and Shortline-1's Davis,
     TE/DB and grade cards.
5. **Specify the continental scenario before WP-37 splits.** *Owner: §15.14 Train Sheet (T0/T1), with §43.7.*
   - Define the region partition, an admissible-world generator, the parameters of the disruption battery and
     alternatives, and the `scn:continental-aggregate/v0` schema.
   - Name the OD demand source (edge BD-0191 ← BD-0142) and the production continental workload for GATE-KERN-8.
   - Mark PO-NET-6's M2 part.
   - Either add a T-KERN-11 bead or drop the T1 trigger from v0.
6. **State WP-51's trust boundaries.** *Owner: §29 Interlocking, with §37.*
   - Say who signs `EffectDraft`, given that `frrd` holds no keys (13353 against 13483).
   - Either have `frr-release` bound or re-derive ℓ, or say plainly that it trusts ℓ.
   - Say what is revoked at R3.
   - Define the red-team pass, the human authentication and role source, the DoA row schema, the connector trait and
     fencing API, and what `frr-release` renders for review.
   - Reconcile the macaroon caveats in §37.3 (15240) and §29.10.
   - Add the EC-6 exposure model and multi-party sign-off (Flow C breaks 8–9).
7. **Give BD-0230's split its inputs.** *Owner: §18 Section Gang, with §26 Rule Book, §22 Tariff and §14 Test Track.*
   - Add a bead that authors the three §213.237/§213.240 predicates, and an edge to BD-0233 for the CA and MX rows.
   - Fix the v1 card-family scope and define the maintenance-program object (`MaintenanceProgramRef`,
     `MowScheduleRef`).
   - Add an `InterventionBody` variant for possession programs, and name one owner and one bead for `WindowValuation`.
   - Add the sealed corridor world with a fallback route to §14.
   - State the regret and fine-state tolerances, and the Mexican source unit.
8. **Make Cab paging, budgets and discovery explicit.** *Owner: §31.3, §31.8 and §31.11.*
   - Add per-verb paging, cursor-kind and budget fields, a `--limit` default and maximum, an expired-anchor refusal,
     `omitted[]` retrieval and the `est_tokens` tokenizer.
   - Add `frr verbs`, state the name mappings for CLI and MCP, and define `frr next`.
   - Assign stdout and stderr and state the robot default.
   - Fix the §31.3 table, and regenerate the §31.11 sample from the goldens (the `exit` and `render` fields and the
     replay `data`).
9. **Apply the index cure to the remaining derived text.** *Owner: App. E, §40, §19 and §31.*
   - App. E.6 still states the retired union rule, a stale crosswalk note and the δ/κ wording (18110–18115). Make it
     point to §21.4.
   - Rewrite §40's opener (15638–15643) to describe the index.
   - Delete §19.6's superseded paragraph (7547).
   - These are cheap fixes, and each prevents wrong work.
10. **State the numbers and admissions the sampled M1 beads need.** *Owner: §21.4 Yard Check with §35.2, and §19.6 Rail
    Mill with §43.14.*
    - **BD-0153:** the M1 observation-model scope, a default tolerance, `AdmissibleState` and `BoundStatus`, the
      certificate format, and a §35.2 admission for `frr-recon`'s solver.
    - **BD-0178:** retitle it as a reproduction; add a bead and a calendar row to request the Schotsman coupon traces,
      with the rights decision and an SRC- row; state the comparison tolerance, the evaluation points and a
      closed-form Paris check with its geometry.
