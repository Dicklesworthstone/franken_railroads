# Review round 6, slice D: §21 Yard Check, §22 Tariff, §23 Paymaster, §24 Train Order, §25 AFE, §26 Rule Book

| # | Title | Kind | Impact | `PLAN_round5.md` lines affected |
|---:|---|---|---|---|
| 1 | Correct the Mexican trackage-rights length calculation | domain | high | 12942, 12958–12959 |
| 2 | Give the capital oracle a portfolio that can span clusters | architecture | high | 12294–12298, 12345–12371 |
| 3 | Carry the division agreement from billing into pricing | correctness | high | 10751–10753, 10763, 10804–10805, 10811–10816 |
| 4 | Carry statutory payment deadlines into Paymaster | correctness | high | 11247–11248, 11323, 11373, 11493, 13051 |
| 5 | Make the Mexican O-D closure kill decidable | test | high | 10062–10066, 10143. Delivery references 18085 and 19637 |
| 6 | Require the full long-haul interswitching determination before pricing | domain | high | 12925, 12975 |
| 7 | Represent support-only studies and capital programs without probabilities | consistency | high | 11996–12002, 12033, 12058, 12341, 12362, 12507–12508 |
| 8 | Make write-off recovery replayable under the projection ceiling | correctness | high | 11319, 11348–11349, 11376–11379, 11434, 11843 |
| 9 | Put the Canadian engine acceptance at its actual milestone | consistency | medium | 10961, 13326. Delivery references 19576 and 19579–19581 |

The diffs quote the assembled round-5 text. Revision 5 belongs in `D4_testtrack_yardcheck.md`. The other owner edits belong in `D7_tariff_paymaster_trainorder_afe_rulebook.md`. I used the existing delivery placement where timing conflicted. No proposed edit reverses a binding ruling.

## 1. Correct the Mexican trackage-rights length calculation

§26.4 says initial-title rights consume the ceiling. The third paragraph of LRSF art. 36 includes the original-title kilometres in the length used to establish the ceiling. The CNA Investigating Authority makes the distinction explicit in §6.1.4.3 and Cuadro 139 of its preliminary opinion. For Ferromex, the table adds 8,162.3 km of concessioned track and 2,284.5 km of title rights to obtain 10,446.8 km, then subtracts 647.9 km of agreed rights to report 9,798.9 km remaining. That published calculation is new evidence against the round-2 interpretation. It supplies a numerical oracle for the calculation at the opinion’s scope. Operative access still requires the applicable title, agreement or order. [LRSF art. 36](https://www.diputados.gob.mx/LeyesBiblio/pdf/LRSF.pdf), [CNA preliminary opinion, §6.1.4.3 and Cuadro 139](https://www.antimonopolio.gob.mx/Micrositios/wp-content/uploads/2026/02/IEBC-003-2023-Dictamen-Preliminar-VP.pdf#page=327)

As written, Roadbed would reject some candidate rights for exceeding a ceiling the source calculation would pass. That changes which routings Tariff can compare and which access scenarios AFE can value. Keeping the title, existing rights and proposed additions as separate inputs preserves the plan’s documentary checks and makes the arithmetic independently testable.

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ §26.4 · Mexico length limit @@
-  - **Length limit (FACT, art. 36, re-read round 2).** A concessionaire's total trackage rights may not exceed the length of its own concessioned track, "incluyendo en dicha longitud los kilómetros de los derechos de paso establecidos en la concesión o asignación inicial". Rights in the initial title count against the limit.
+  - **Length limit (FACT, LRSF art. 36, third paragraph).** The ceiling includes the length of the concessioned or assigned track plus the trackage-right kilometres established in the original concession or assignment. **FACT (CNA Investigating Authority, IEBC-003-2023 preliminary opinion, §6.1.4.3 and Cuadro 139).** Its Ferromex example adds 8,162.3 and 2,284.5 km to obtain a 10,446.8 km ceiling and deducts 647.9 km of agreed rights to obtain 9,798.9 km remaining. This is the calculation reported in a preliminary opinion. The operative title, agreement or order controls the actual right.
@@ §26.4 · Operative rights and fixture @@
-    A preliminary case enters a hypothetical branch only: IEBC-003-2023 is a `PreliminaryAction` docket record (DR:274; E071; DR:54), and the branch can simulate its preliminary proposals. A loadable Roadbed right carries the operative title, agreement or order, grantee and host, track, products, endpoints, length, effectivity and scope restrictions. Title amendments and the statutory length constraint, counted with the initial-title kilometres, are verified before a new right is admitted. Roadbed keeps separate ledgers for title rights and for candidate additions, so that the length check can detect an omitted initial right.
-  - **Fixtures.** The actual IEBC-003-2023 preliminary record; a synthetic final finding still awaiting the operative access instrument; an order that admits one commodity on one named relation, which leaves a second commodity or relation unresolved or outside scope; and a title whose initial rights consume part of the statutory length limit.
+    A preliminary case enters a hypothetical branch only: IEBC-003-2023 is a `PreliminaryAction` docket record (DR:274; E071; DR:54), and the branch can simulate its preliminary proposals. A loadable Roadbed right carries the operative title, agreement or order, grantee and host, track, products, endpoints, length, effectivity and scope restrictions. Before admitting a new right, resolve the dated title and amendments, original-title kilometres in the ceiling, and existing and proposed art. 36 awards counted against that ceiling. Record the operands separately. An unresolved length or instrument leaves the dependent admission unresolved.
+  - **Fixtures.** Keep the actual preliminary record, a synthetic final finding still awaiting an operative instrument, and an order limited to one commodity and relation. Reproduce the Ferromex arithmetic at the published precision as a parity test. In a synthetic case with 100 km of assigned track, 20 km of original-title rights and 10 km of existing chargeable awards, an additional 110 km meets the length test and 111 km exceeds it. Both cases still require the other access predicates.
```

## 2. Give the capital oracle a portfolio that can span clusters

`Portfolio` carries one mandatory `ClusterId`, yet `CrossBundleLink::Replacement` holds a joint `ProgramColumn` and `SelectedProgram.replay` must describe the whole chosen program. In PO-CAP-1’s permanent three-link case, the replay must include links in three clusters. A caller following the signature must either pick an arbitrary cluster or invent a synthetic cluster ID. Either choice lets cluster identity diverge from the actual replay context used to validate the MIP.

There is a second hole at the same boundary. `Portfolio.members` can name only `CandidateId`s, and only `CapitalCandidate` carries one. A re-blocking plan or a maintenance schedule therefore cannot enter the same oracle through the specified membership model, even though I-11 requires that comparison. Keep the existing set function and column types. Give each candidate kind the same address, keep cluster identity on `ClusterPortfolios`, and bind oracle evaluation to the frozen catalog.

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ §25.3 · Candidate identities @@
 pub enum InterventionCandidate {                  // I-11: one type, one oracle, one scenario set
     Capital(CapitalCandidate),
-    OperatingChange(PlanChangeRef),               // §16 blocking, train plan, crew or power change, with its checker certificate
-    Maintenance(MaintenanceProgramRef),           // D6 §18.6 program; its MowScheduleRefs are valued by §22.4.5 (CF-08)
-    Commercial(CommercialChangeRef),              // §22 contract or service-offer change
+    OperatingChange { id: CandidateId, plan: PlanChangeRef },           // §16 change and its checker certificate
+    Maintenance { id: CandidateId, program: MaintenanceProgramRef },   // D6 §18.6; MowScheduleRefs valued under §22.4.5 (CF-08)
+    Commercial { id: CandidateId, change: CommercialChangeRef },       // §22 contract or service-offer change
 }
@@ §25.3 · Oracle input @@
-    fn value(&self, s: &Portfolio, policy: &StageGateRecourse, set: &ScenarioSet, tier: FidelityTier) -> PortfolioEval;
+    fn value(&self, candidates: &BTreeMap<CandidateId, InterventionCandidate>, s: &Portfolio,
+             policy: &StageGateRecourse, set: &ScenarioSet, tier: FidelityTier) -> PortfolioEval;
@@ §25.3 · Program and portfolio @@
 pub struct NetworkCapitalProgram {                // the problem statement the MIP solves
+    pub candidates: BTreeMap<CandidateId, InterventionCandidate>, // immutable for this program; key equals the candidate's id
     pub clusters: Vec<ClusterPortfolios>,         // binaries: one column per cluster, or the explicit empty column
@@ §25.3 · Column membership @@
-pub struct Portfolio { pub cluster: ClusterId, pub members: BTreeSet<CandidateId> }   // empty set = the explicit empty column
+pub struct Portfolio { pub members: BTreeSet<CandidateId> }   // empty set = no intervention
 pub struct ClusterPortfolios { pub cluster: ClusterId, pub columns: Vec<ProgramColumn> }
+// Each local column is a subset of its owning cluster. A joint replacement uses the union of its cited column members.
+// Whole-program replay uses the union of selected members. Both bind the frozen candidate catalog in their replay digest.
```

BD-0201’s existing serial-chain and same-constraint comparisons can prove the contract. The three-cluster replay must resolve all three member IDs, and an operating-only alternative must reach the same oracle with its own checked plan reference. A catalog substitution under the same member IDs must invalidate the replay comparison.

## 3. Carry the division agreement from billing into pricing

`price_episode` is required to call `price_divisions` with an agreement and version. Its commercial input is a slice of `CommercialTrigger`s. A through trigger can indicate `BillScope::ThroughBill`, but carries no agreement or agreed clearing context. `SettlementPath::JointThroughRate` carries a clearing cycle and a pricing authority, which can identify a tariff or quote. Multiple agreements can use the same clearing cycle. The dispatcher cannot recover the division agreement from either field. This breaks the Shortline-1 through-bill arm and lets a tariff revision or current agreement silently replace the division terms frozen for an earlier earning occurrence.

Pin the division terms when the billing fold emits the trigger. The dispatcher can then send the same priced lines and frozen agreement versions into the existing interchange pricer. A through bill spanning more than two carriers needs one allocation across its covered legs. Independently dividing the whole amount under each bilateral agreement can pay it more than once.

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ §22.8.1 · Division pricer @@
 pub fn price_divisions(charge: ChargeId, through: &[TypedEvent] /* the through bill's priced lines */,
-                       agreement: (InterchangeAgreementId, u32), ctx: &PricingContext)
+                       agreements: &[(InterchangeAgreementId, u32)], clearing: ClearingRef, ctx: &PricingContext)
                        -> Result<Vec<TypedEvent>, PricingGap>;                                            // frr-interchange::charges
@@ §22.8.1 · Commercial dispatch @@
-- **Commercial.** Each `CommercialTrigger` goes to `price_charge`. On a `JointThroughRate` path, `price_divisions` then divides the returned lines under the interchange agreement. Σ divisions equals the through rate exactly (PO-ECON-1).
+- **Commercial.** Each `CommercialTrigger` goes to `price_charge`. Its frozen `division` input routes the divisible through-bill lines to `price_divisions` once across all covered legs. The registered terms determine which lines participate. The sum of divisions equals the divisible through amount exactly (PO-ECON-1). A through occurrence lacking required division terms yields a scoped `PricingGap` for divisions. Separately quoted bills stay independently priced. BD-0145 prices two through triggers with the same clearing cycle and different versioned terms and verifies that substituting either agreement version changes or refuses the affected division.
@@ §22.9 · Billing path and trigger @@
 pub enum SettlementPath { SeparatelyQuoted { segments: Vec<BillingSegmentRef> },   // "Rule 11": one bill per carrier segment, linked to one parent shipment
-                          JointThroughRate { clearing: ClearingRef, authority: PricingAuthority } }   // the through rate's own authority
+                          JointThroughRate { clearing: ClearingRef, authority: PricingAuthority,
+                                             agreements: Vec<(InterchangeAgreementId, u32)> } }
@@ §22.9 · Frozen pricing input @@
 pub struct CommercialTrigger {                 // revenue input of frr-econ::pricing::PricingInput::Commercial (§22.8.1)
     pub charge: ChargeId, pub shipment: ShipmentId, pub occurrence: BillableOccurrence,
     pub authority: ChargeAuthorityReceiptRef, pub evidence: Vec<EventRef /* committed usage events and shipper messages */>,
+    pub division: Option<ThroughDivision>,     // copied from the applicable frozen path for a divisible occurrence
     pub revision: u16 /* evidence revision; the ChargeId does not change with it */,
     pub supersedes: Option<ChargeId> /* the explicit superseding or compensating charge on a billing-path change */,
 }
+pub struct ThroughDivision { pub clearing: ClearingRef, pub agreements: Vec<(InterchangeAgreementId, u32)> }
+// The billing fold verifies complete, compatible agreement coverage for the occurrence before emitting its division input.
```

## 4. Carry statutory payment deadlines into Paymaster

§26.6 correctly puts the MRE deadline 30 days after receipt of the Agency decision or order. §23.4.3 says to pay on the order date. `TermsRule::OrderDate` offers that same wrong clock, while `TypedEvent::Statutory` has neither an obligation identity nor a schedule field. The Mexican duty and Canadian branch-compensation producers already promise both. If Paymaster reconstructs them from `LawVersionId`, it can merge distinct periods or instalments and move cash into the wrong affordability checkpoint. The regulation also requires contemporaneous notice to the Agency when payment occurs. [SOR/2001-207, ss. 3–4](https://laws-lois.justice.gc.ca/eng/regulations/SOR-2001-207/FullText.html), [Canada Transportation Act, s. 146.1](https://laws-lois.justice.gc.ca/eng/acts/C-10.4/section-146.1.html)

Carry the existing scheduled obligation through the typed event. A deadline constrains the payment. The realized transfer still decides when cash moves. A synthetic order dated December 19 and received December 22 gives a January 21 deadline. A payment on January 10 appears in January’s cash and meets the deadline. A missing receipt leaves the deadline unresolved while retaining the forecast or determination.

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ §23.4.1 · Statutory event @@
     Statutory { payee: PartyId /* the authority or fund paid, e.g. the Western Grains Research Foundation */, kind: StatutoryFlow,
-                basis: Option<LawVersionId>, amount: Money },
+                basis: Option<LawVersionId>, amount: Money, obligation: Blake3,
+                terms: Option<PaymentTerms> /* absent while the due schedule is unresolved */ },
@@ §23.4.1 · Payment terms @@
-pub enum TermsRule { NetDays(u16), Calendar(PayCalendarRef), Clearing(ClearingRef), Milestones(ScheduleRef), OrderDate(DeterminationRef) }
+pub enum TermsRule { NetDays(u16), Calendar(PayCalendarRef), Clearing(ClearingRef), Milestones(ScheduleRef),
+                     StatutoryDue { due: CivilDate, witness: EvidenceRef } }
@@ §23.4.1 · Cash timing @@
-| MRE payout, taxes, fees, branch compensation | The date set by the order or filing (§26.6). Forecast liability, official determination and cash stay on separate clocks. CTA s.146.1 branch compensation follows its statutory schedule: three annual payments, the first on the date s.146.1(1) or (2) sets for the transition (round 3) |
+| MRE payout, taxes, fees, branch compensation | Rule Book supplies the statutory obligation identity and witnessed deadline or schedule (§26.6). The identity binds the liable entity, provision, covered period and scope, and distinguishes scheduled instalments. Forecast accrual and determination true-up refer to the same obligation. For MRE, the deadline is 30 days after receipt of the order, with written notice to the Agency at payout. CTA s.146.1 produces three annual instalments with the first date set by the applicable transition. An unresolved deadline leaves a scoped gap. Only realized payment emits `CashMoved` |
@@ §23.4.3 · MRE posting family @@
-| `Statutory { MrePayout }` | Per `MreRecognition` (for example Dr `ContraRevenue.Mre` / Cr `Payable.Statutory`, pack part 14) | Accrual at the forecast, trued up at the determination | Payment on the order date | — |
+| `Statutory { MrePayout }` | Per `MreRecognition` (for example Dr `ContraRevenue.Mre` / Cr `Payable.Statutory`, pack part 14) | Accrual at the forecast, trued up at the determination | Realized payment applied to the same statutory obligation. The receipt-based deadline is checked separately (§23.4.1) | — |
@@ §26.6 · MRE engine and consumer control @@
-  - **DESIGN · Engine.** Reproduce the available CTA 2024–25 figures on their published basis (PO-REG-4, was B5 PO-MONEY-5; GB-REG-1). Recompute scenario entitlement from eligible tonnes, haul distance and the dated index. Send forecast liability, official determination and actual cash to Paymaster on their separate clocks (pack part 14, §23.8; `Statutory { MrePayout }`, §23.4.1). Test at the entitlement, at exactly 1% excess, and just above 1%.
+  - **DESIGN · Engine.** Reproduce the available CTA 2024–25 figures on their published basis (PO-REG-4, was B5 PO-MONEY-5; GB-REG-1). Recompute scenario entitlement from eligible tonnes, haul distance and the dated index. Send forecast, determination, evidenced receipt and the derived deadline on their respective clocks under one carrier–crop-year obligation (§23.4.1 and pack part 14). Paymaster applies the realized transfer to that obligation. Keep the three tier controls. In the PO-REG-4 consumer fixture, an order issued December 19 and received December 22 is due January 21. A January 10 transfer appears in January's cash. Withhold the receipt and require a deadline gap. Replay the order and require one obligation and one transfer.
```

## 5. Make the Mexican O-D closure kill decidable

The owner row never defines “coverage-qualified.” §21.6 compares routed public O-D tonne-km to the operator’s reported total, even when the public O-D pairs cover only part of the tonnes. B4 T-011 treated roughly 70% mass coverage as a screen for whether the comparison could be informative. It did not establish that the unpublished movements contribute zero distance. With 75% of tonnes published, and identical distance per tonne in the published and unpublished groups, a perfect routing model shows an apparent 25% shortfall if the unpublished group is dropped. That implementation fires `KILL-YC-6` on missing coverage alone.

Compare both sides at the same operator, period and movement population. Bound the unobserved contribution when the comparison includes the whole operator. If the resulting interval can land on either side of the kill threshold, record `Unresolved`. §40 shows M2 without a filer, while §43.9 and BD-0243 explicitly place the named closure judgment in M4. Keep M2 for coverage and provenance preparation and use BD-0243 for the decision.

```diff
--- a/planning/drafts/D4_testtrack_yardcheck.md
+++ b/planning/drafts/D4_testtrack_yardcheck.md
@@ §21.6 · Mexico O-D experiment @@
-ordinal bands when `KILL-YC-5` fires. For Mexico, compare routed ATTRAPI O-D tonne-km to reported operator tonne-km.
-First measure the fraction of reported tonnes covered by the public O-D pairs. A closure test on a small share is inconclusive.
-A passed closure constrains aggregate routing plausibility. It does not by itself identify placement among alternate paths.
+ordinal bands when `KILL-YC-5` fires. For T-YC-11, pin an aligned ATTRAPI operator, period, movement population and native units, and report published O-D tonnes divided by total in-scope tonnes. Require coverage greater than 70% as a registered TARGET screen (B4 T-011). Enter the routed supported pairs and a checked interval for the omitted tonne-km on that same operator population. Keep missing or ambiguously assigned pairs in the omitted term.
+Given positive reported operator tonne-km R, compare the resulting full-population interval with [0.8R, 1.2R]. A disjoint interval fires the kill. An interval wholly inside the band is consistent on this aggregate test. Incompatible populations, inadequate coverage or an interval that overlaps and extends beyond the band are unresolved. An unevidenced omitted contribution gets only its justified bounds, including an open upper side when needed. Aggregate consistency establishes no allocation among alternate paths.
+BD-0243 files the M4 result. Its controls include 75% tonne coverage with routed known-pair tonne-km 75 and an evidenced omitted contribution of 25 against R = 100 (consistent), the same case without the omission evidence (unresolved), and a fully checked [125, 130] against R = 100 (kill).
@@ §21.9 · Kill disposition @@
-| KILL-YC-6 (was B4 KILL-B4-04) | **TARGET** · T-YC-11 (was B4 T-011) misses operator tonne-km by >20% on a coverage-qualified O-D closure test. | Drop the corridor-identifiability hypothesis on that support and retain Estimated-only Mexico segment scenarios. |
+| KILL-YC-6 (was B4 KILL-B4-04) | **TARGET** · BD-0243 at M4 finds that the coverage-qualified, population-aligned T-YC-11 full-population interval is wholly outside the ±20% band in §21.6. | Drop the corridor-identifiability hypothesis on that support and retain Estimated-only Mexico segment scenarios. An unresolved test retains Estimated-only scope without a kill finding. |
```

The delivery owner should index M4 and BD-0243 at §40.3 and add the three-case closure result to BD-0243’s acceptance. Its current acceptance only lists refined regions.

## 6. Require the full long-haul interswitching determination before pricing

`AccessRemedy::LongHaulInterswitching` can carry an eligibility receipt and the first-30-km rate, but has no field for the dated order or the total rate. §26.4 nevertheless directs Tariff to check the order before execution. Under s. 135(1)(b) and (2), the Agency determines a distinct rate for the remainder using comparable local-carrier traffic, subject to a statutory minimum. A Tariff implementer could otherwise return an apparently payable charge using only the first 30 km. The same paragraph’s shorthand for the 30-km exclusion also drops s. 129(3)(a)’s Canadian-interchange and reasonable-direction qualifications. [Canada Transportation Act, s. 129](https://laws-lois.justice.gc.ca/eng/acts/C-10.4/section-129.html), [Canada Transportation Act, s. 135](https://laws-lois.justice.gc.ca/eng/acts/C-10.4/section-135.html)

The existing evidence-pack path can display an independently verified component while a payable calculation waits on the applicable order and full rate. A fixture that removes only the remainder or full-rate evidence makes the distinction executable.

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ §26.4 · Canadian access and rate execution @@
-  - **DESIGN.** Evaluate the continuous movement, the actual interchange, the geometric radius and any case-specific s.127(4) deeming order. Keep radius eligibility separate from the authorized rate-table distance, zone and shipment inputs. Long-haul interswitching applies the s.129 eligibility and exclusions, the s.134(2) distance limit and the dated order first; the s.135 first-30-km rate component applies only after those checks, so knowing that component never establishes eligibility. Historical and redetermined amounts stay distinct until the order resolves their effectivity; whether a redetermination can change 2026 rates retroactively is OPEN-REG-3 (was B5 OPEN-11).
+  - **DESIGN.** Evaluate the continuous movement, actual interchange, geometric radius and any case-specific s.127(4) deeming order. Keep radius eligibility separate from the authorized rate-table distance, zone and shipment inputs. For long-haul interswitching, apply s.129 and the s.134(2) distance limit. The s.129(3)(a) exclusion tests an interchange in Canada in the reasonable direction of the traffic and destination. Tariff admits a payable amount only with the applicable dated order and its full scoped rate, including the Agency-determined rate for the remainder under s.135(1)(b) and (2). A verified first-30-km component can be shown on its own basis with a typed gap for the full rate. PO-REG-5 pairs an otherwise eligible movement with only the first component against the same movement with a complete operative order and rate. Historical and redetermined amounts remain distinct until effectivity is resolved (OPEN-REG-3).
@@ §26.4 · Access remedy @@
-                        LongHaulInterswitching { eligibility: PredicateReceiptRef /* s.129, s.134(2) */, first_30km: RateRef },
+                        LongHaulInterswitching { eligibility: PredicateReceiptRef /* s.129, s.134(2) */,
+                                                 order: Option<OrderRef>, first_30km: Option<RateRef>,
+                                                 full_rate: Option<RateRef> /* applicable entire movement under the order */ },
```

## 7. Represent support-only studies and capital programs without probabilities

§24.4 promises numerical decision bounds for a support-only study, but `InformationOption` puts its only bounds inside `by_law`, which must be empty on this path. It also requires a `VoiStatus` whose unresolved case requires a Monte Carlo standard error. §25 repeats the mismatch with required CVaR parameters and a required bootstrap selection frequency on `SurrogateValidated`, while §§24.5 and 25.7 explicitly permit support-only comparisons. A literal implementation must choose between inventing a statistic, returning an invalid card or refusing a comparison the plan permits.

Use a support-only bound slot with an explicitly absent bound when the search does not establish one. For AFE, omit distributional constraints only when the program never specified them. If the board requires a CVaR limit, a missing weighting law leaves that requirement unresolved and blocks the affected ordering.

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ §24.3 · Information option @@
                                pub by_law: Vec<StudyLawValue>,          // one per law: the ProbabilityLaw, or each Elicited family member
-                               pub witnesses: Vec<StudyWitness>,        // decision witnesses; the only content under SupportOnly
+                               pub support_net_bounds: Option<Bounds<Money>>, // checked per-leaf net advantage range under SupportOnly
+                               pub witnesses: Vec<StudyWitness>,        // decision witnesses, including under SupportOnly
                                pub status: VoiStatus,
@@ §24.3 · VOI status @@
-pub enum VoiStatus { Positive, Negative, Zero { reason: PremiseRef }, Indeterminate { se: Money } }
+pub enum VoiStatus { Positive, Negative, Zero { reason: PremiseRef }, Indeterminate { se: Option<Money> }, SupportOnly }
@@ §24.4 · Support-only coverage @@
-  - **Support-only coverage.** Under `SupportOnly`, EVSI and EVPI are unavailable. The card reports decision bounds and `StudyWitness`es: which observed results change feasible actions, where rankings reverse, and which bounds a study might narrow.
+  - **Support-only coverage.** Under `SupportOnly`, set `VoiStatus::SupportOnly` and leave `by_law` empty. Report checked bounds on the frozen study policy's net advantage over the declared feasible non-study comparator on the same leaves, when established, and retain the `StudyWitness`es. Unbounded or unfinished comparisons preserve their open sides or unresolved disposition. No expectation-based buy decision is emitted.
@@ §25.3 · Coverage and program constraints @@
-    SurrogateValidated { triple_err: Ratio, bundle_err: Ratio, selection_freq: Ratio },
+    SurrogateValidated { triple_err: Ratio, bundle_err: Ratio, selection_freq: Option<Ratio> },
@@ §25.3 · CVaR requirement @@
-    pub budget_by_year: Vec<(FiscalYear, Money)>, pub liquidity_floor: Money /* checked at ordered cash checkpoints (§25.7) */, pub cvar: (Ratio, Money),
+    pub budget_by_year: Vec<(FiscalYear, Money)>, pub liquidity_floor: Money /* checked at ordered cash checkpoints (§25.7) */,
+    pub cvar: Option<(Ratio, Money)> /* Some is a requested constraint, even when its weighting is missing */,
@@ §25.7 · Weighting-dependent evaluation @@
-- **CVaR.** The Rockafellar–Uryasev LP form over the discrete scenario set, cross-checked against the sorted-tail value (PO-CAP-5). CVaR needs an admitted probability or elicited weighting of the scenario set (§24.5). Under support-only weighting the program reports worst-case bounds instead.
-- **Robustness (mining §22.5).** 200-bootstrap selection frequency (< 0.8 is "fragile"), under the §24.5 resampling design; maximum regret, and mean regret under an admitted weighting; DRO over contested regime and demand weights.
+- **CVaR.** The Rockafellar–Uryasev LP form over the discrete scenario set, cross-checked against the sorted-tail value (PO-CAP-5), requires an admitted weighting (§24.5). `cvar: Some` with `SupportOnly` leaves a material requirement unresolved and withholds ranking subject to it. `cvar: None` allows support-only bounds and maximum regret. BD-0201 exercises both with the same unweighted leaves.
+- **Robustness (mining §22.5).** Report 200-bootstrap selection frequency (< 0.8 is "fragile") only with an admitted §24.5 resampling design. Under `SupportOnly` leave frequency absent and show reversal witnesses. Report maximum regret and, with an admitted weighting, mean regret and DRO over the declared contested weights.
```

## 8. Make write-off recovery replayable under the projection ceiling

§23.4.1 requires a recovered receivable to use a `Correction` that cites the write-off. The only `Correction` variant says it reverses a previous application. A strict implementation therefore rejects the recovery because the target is a `NonCashResolution`, or accepts the recovery and leaves no contract for reopening the written-off leg before applying cash. The projection lint then compounds the problem by banning any correction type exported by `frr-ledger`, the crate that owns the required event.

The distinction that preserves CF-06 is between consuming a committed economic fact and exposing a book-correction API. The truth fold can reverse the named noncash allocation and apply the new transfer. FA posting and period adjustment remain bridge operations.

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ §23.4.1 · Resolution identity @@
-    Correction { reverses: AllocationId },   // reverses a prior application; never edits it
+    Correction { reverses: AllocationId },   // cites a prior CashApplied or NonCashResolution allocation on the same leg
@@ §23.4.1 · Transfer conservation @@
-- Make a correction cite the application it reverses.
+- A correction cites the exact allocation it reverses, with same-leg, currency and remaining reversible-amount checks. Replaying the correction's allocation ID leaves the prior disposition unchanged. A reversal of an application updates unapplied cash on its existing transfer. A reversal of a noncash resolution updates the leg only.
@@ §23.4.1 · Recovery @@
-- **Recovery.** A later recovery is a `CashApplied` against the same leg, with a `Correction` that cites the write-off.
+- **Recovery.** Reopen the recovered amount by reversing that portion of the write-off allocation before applying the new realized transfer to the same leg. Preserve the original write-off and the new cash date. In the BD-0148 control, write off 20, later recover 8, and finish with 8 new cash, 12 still written off and zero open on that leg. A replay of either recovery event changes neither balance.
@@ §23.4.2 · Projection ceiling @@
-- **Ceiling (TARGET).** The projection module stays under about 3k lines of code with no posting, period or correction law (B5 H-009). A lint fails the build if `frr-ledger` exports any type that names a period state, a reversal or a posting intent (G-FA-5).
+- **Ceiling (TARGET).** The projection module stays under about 3k lines of code. It folds committed economic allocations and their reversals, and exposes no posting, book-period or journal-correction API (B5 H-009, G-FA-5). FA period law and posting corrections stay in the bridge.
@@ §23.16 · G-FA-5 @@
-| G-FA-5 (new, B5 §10) | `frr-ledger` exports a posting API, a period state or a correction type | Build fails |
+| G-FA-5 (new, B5 §10) | `frr-ledger` exports a book-posting, book-period mutation or journal-correction API | Build fails. The §23.4.1 economic allocation records are projection inputs |
```

## 9. Put the Canadian engine acceptance at its actual milestone

T-ECON-13 part 2 says M1 and requires the Canadian rate engines plus their pricing and posting consumers. §22.8.1 places the Canadian inputs at M2 in BD-0203. BD-0206 runs the known answers and BD-0208 files GATE-REG-2 in WP-40 at M2. A verifier following the owner timing would request a result before its producer exists, or count M0/M1 geometry stubs and admission checks as the Canadian rate-engine receipt. The URCS arm already has its own M1 bead and can keep that date.

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ §22.12 · T-ECON-13 timing @@
-| T-ECON-13 (was B5 T-013; the one owner row under ID-56, with two parts; §26.11 points here) known answers | Engine correctness | **Part 1, URCS:** within $1 or 0.1% per test movement against the STB program. **Part 2, Canadian MRE and interswitching (run with §26):** match the pinned CTA published values on their own basis and precision; check the statutory formula at exact precision; require interswitching eligibility before rate execution. For the CPKC 2024–25 case, record the public figure (C$133,012, release) and the formula's figure (5% × C$2,660,250 = C$133,012.50) as separate fields, and the same for the total (C$2,793,262 in the annual report, C$2,793,262.50 by formula) | The oracle is the regulator's own published output in both parts. Part 2 also exercises s.147 scope, s.150 revenue classification, the payout tier (exactly 1% and just above), an s.129 exclusion and the §22/§23 pricing and posting consumers; each must change the result where it should. PO-REG-5's interswitching cases (§26.15) are part 2's eligibility arm | Part 1: M1. Part 2: M1, public |
+| T-ECON-13 (was B5 T-013; the one owner row under ID-56, with two parts; §26.11 points here) known answers | Engine correctness | **Part 1, URCS:** within $1 or 0.1% per test movement against the STB program. **Part 2, Canadian MRE and interswitching (run with §26):** match the pinned CTA published values on their own basis and precision; check the statutory formula at exact precision; require interswitching eligibility before rate execution. For the CPKC 2024–25 case, record the public figure (C$133,012, release) and the formula's figure (5% × C$2,660,250 = C$133,012.50) as separate fields, and the same for the total (C$2,793,262 in the annual report, C$2,793,262.50 by formula) | The oracle is the regulator's own published output in both parts. Part 2 also exercises s.147 scope, s.150 revenue classification, the payout tier (exactly 1% and just above), an s.129 exclusion and the §22/§23 pricing and posting consumers; each must change the result where it should. PO-REG-5's interswitching cases (§26.14) are part 2's eligibility arm | Part 1: M1 (BD-0146). Part 2: M2 (BD-0206 after BD-0203) |
@@ §26.14 · Canadian regulatory gate @@
-| GATE-REG-2 (regulatory half of B5 GATE-T13) | Separate dispositions for PO-REG-4 (MRE) and PO-REG-5 (interswitching), each covering its payout-tier or eligibility boundaries and its applicable pricing and posting consumers. An output that uses an engine needs that engine's passing disposition (§22.10 dependency rule; E068 via B5). Round 0 required both before any public regulatory-intelligence output | M1–M2 |
+| GATE-REG-2 (regulatory half of B5 GATE-T13) | Separate dispositions for PO-REG-4 (MRE) and PO-REG-5 (interswitching), each covering its payout-tier or eligibility boundaries and its applicable pricing and posting consumers. An output that uses an engine needs that engine's passing disposition (§22.10 dependency rule; E068 via B5). M0/M1 interswitching scope and geometry fixtures retain their own receipts (§26.4) | M2, BD-0208 after BD-0206 |
```