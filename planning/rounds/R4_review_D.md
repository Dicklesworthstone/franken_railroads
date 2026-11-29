# Review round 4, slice D: §21 Yard Check, §22 Tariff, §23 Paymaster, §24 Train Order, §25 AFE, §26 Rule Book

| # | Title | Kind | Impact | Plan lines affected |
|---:|---|---|---|---|
| 1 | Make the pricing and ledger contracts compile in dependency order | architecture | high | 9343–9352, 9396, 9698–9706, 9725, 9797–9801, 9853, 10271 |
| 2 | Carry charge components and revisions through recognition and settlement | correctness | high | 9316, 9394–9424, 9446–9447, 9462, 9711, 9771–9786 |
| 3 | Bind cross-cluster cash and resource effects to the same policy as value | architecture | high | 10829–10832, 10859–10863, 11050 |
| 4 | Make car-order acknowledgement atomic and preserve accepted quote terms | correctness | high | 9293–9302, 9310–9312 |
| 5 | Freeze the flow holdout denominator before any estimator can change it | test | high | 8345–8349, 8657–8666, 8866–8875 |
| 6 | Separate scenario rows from random-draw identity | correctness | high | 10538–10547, 10564–10565, 10693 |
| 7 | Make Canadian Prairie interswitching a dated, separately priced branch | domain | high | 11228–11229, 11257–11259, 11321, 11582 |
| 8 | Give the Mexican border fixture a scoped fiscal-document predicate | feature | medium | 11234–11235, 11482–11483 |
| 9 | Carry US financial-assistance purchase restrictions past closing | domain | high | 10899, 11427–11434, 11452 |
| 10 | Make fuel valuation invariant to event and transfer splits | correctness | medium | 9740–9741, 9754–9758 |

I read the full assigned slice and checked its handoffs against the adjacent contracts, the binding rulings, and the round-three dispositions. The revisions build on the adopted changes and require no reversal of an MF or ID ruling. The table uses assembled-plan line numbers. The hunks quote that snapshot and use offsets in the owning drafts. Apply each block against the original draft text, with `--unidiff-zero` for hunks without surrounding context. I checked the anchors and the illustrative arithmetic in the read-only workspace. The patches and proposed fixtures were neither applied nor executed.

## 1. Make the pricing and ledger contracts compile in dependency order

§35.2 already grants `econ → ledger` and `interchange → ledger`. The remaining cycle is in the actual types. `frr-ledger::PricingInput::Commercial` contains `&CommercialTrigger`, while §22.9 places `CommercialTrigger` in `frr-econ::billing`. A Rust reference still requires the defining crate. The same problem recurs if ledger imports the interchange-owned custody reference or AFE-owned finance types while those producers return ledger events.

Move the heterogeneous dispatcher input to the dispatcher that already knows the producing crates. Keep the lower priced-event contract in Paymaster. Put only shared value keys below the producers and consumers, leaving term resolution and policy with their current owners. This also resolves a concrete disagreement with §18.6. Section Gang emits physical work-attempt facts, including consumed resources on a zero-completion attempt, while §23 currently expects already-priced work. Pricing those facts at the existing seam gives the interrupted job a cost without a dependency from Section Gang to Paymaster. [Section Gang work-attempt contract](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round3.md:7143) · [Permitted dependency graph](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round3.md:14965)

BD-0147 should compile the producer-independent output contract. WP-26 should compile the dispatcher against it and exercise a linehaul charge, a custody interval, a non-completing work attempt and a fuel receipt. A closure check for the ledger target should fail on each reverse dependency. This is distinct from the round-three carry-over that adds the interchange-to-ledger edge.

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -459,1 +459,8 @@
-**DESIGN · Crate edges for the pricing contract (fresh-eyes Flow A item 13).** The pricers return `frr-ledger` contract types: `TypedEvent`, `PricingGap` and `PricingContext`. `frr-ledger` therefore depends on neither `frr-econ` nor `frr-interchange`. The identifiers it carries (`ShipmentId`, `ChargeId`, `SettlementId`, `ClearingRef`) are `frr-core::key` types. `InterchangeChargeKind` is an `frr-ledger` enum whose variants mirror §22.9's `InterchangeCharge` minus `CarHire`, and an exhaustive-match test checks the mirror. The §35.2 table grants `econ → ledger` but has no `interchange → ledger` edge. Without that edge `frr-interchange` cannot return a `TypedEvent` at all, and if `frr-ledger` imported §22.9 types instead, the dependency would form a cycle. Adding the edge is a §35.2 hand-off (D9).
+**DESIGN · Crate edges for pricing (fresh-eyes Flow A item 13).** `frr-econ::pricing` owns the dispatcher input below and calls the instrument-family pricers. Those functions take their own inputs and return ledger-owned `TypedEvent` and `PricingGap`, with the pinned ledger `PricingContext`. §35.2 grants `econ → ledger` and `interchange → ledger`. `InterchangeChargeKind` stays the ledger enum mirroring §22.9's `InterchangeCharge` minus `CarHire`, checked by exhaustive match.
+
+```rust
+pub enum PricingInput<'a> {
+    Usage(&'a UsageEvent), Commercial(&'a CommercialTrigger), Supply(&'a SupplyReceipt),
+}
+```
+The shared keys `ShipmentId`, `ChargeId`, `SettlementId`, `ClearingRef`, `AfeId`, `ScheduleRef`, `LeaseRef` and the financing `FacilityRef` are opaque `frr-core::key` values. `CustodyIntervalRef` is an opaque `frr-core::service` reference to §15's committed interval, resolved using §22.9's terms. The ledger can carry these keys without importing the producers' models. BD-0147 builds the contract alone. The WP-26 dispatcher build and §35.2 closure check reject every reverse dependency from `ledger` to `econ`, `interchange` or `capital`.
@@ -503,1 +510,1 @@
-pub struct CommercialTrigger {                 // the revenue input of price() (§23.4.1 `PricingInput::Commercial`)
+pub struct CommercialTrigger {                 // revenue input of frr-econ::pricing::PricingInput::Commercial (§22.8.1)
@@ -805,9 +812,9 @@
-   - **Owners that emit priced events directly.** §18 emits capex, opex, retirement and realized casualty events as signed minor-unit amounts with the maintainer. §25 emits capital, lease and financing flows from approved AFEs and contracts.
+   - **Work and other priced sources.** §18 emits committed work-attempt quantities, completion, retirement and realized casualty facts. Paymaster prices and classifies work against the pinned rates and policy, using approved claim or disposal amounts where applicable. §25 prepares capital, lease and financing flows from approved AFEs and contracts through the Paymaster output contract.
 2. **Pricing (owned by the owner of the pricing instrument).**
-   - **The function.** `price(input: PricingInput<'_>, ctx: &PricingContext) -> Result<Vec<TypedEvent>, PricingGap>` is a pure function. `PricingInput` is `Usage(&UsageEvent)`, `Commercial(&CommercialTrigger)` or `Supply(&SupplyReceipt)`. Round 2 accepted only a `UsageEvent`, which left linehaul revenue without an input.
+   - **The function.** The dispatcher entry is `frr-econ::pricing::price(input: PricingInput<'_>, ctx: &PricingContext) -> Result<Vec<TypedEvent>, PricingGap>` (§22.8.1). The episode dispatcher composes this routing with the stateful-in-input fuel fold below and the priced work and capital sources above.
    - **Owners.** The function is implemented per instrument family:
-     - crew pay and fuel in `frr-ledger`;
+     - crew pay, fuel and realized work pricing in `frr-ledger`;
      - tariff, contract, quote, fuel-surcharge and demurrage charges in `frr-econ`;
      - car hire, divisions, haulage, trackage rights and switching in `frr-interchange` (§22 crates).
 
      The dispatcher that calls them is `frr-econ::pricing::price_episode` (§22.8.1).
@@ -832,1 +839,1 @@
-| §18 maintenance and casualty events | §18 (already priced) | `MowCapex`, `MowOpex`, `Casualty` | None |
+| §18 committed work-attempt quantities, completion, retirement and casualty facts | Paymaster applies pinned rates and policy or uses the approved amount, preserving maintainer and source identity. Price each realized attempt once, including one with zero completion. Match payroll and contractor evidence to the same economic occurrence under §22.4.2's one-basis rule | `MowCapex`, `MowOpex`, `Capital { Retirement }`, `Casualty`, as applicable | A material missing basis yields a scoped `PricingGap`; physical quantities and completion facts remain available |
@@ -904,5 +910,0 @@
-pub enum PricingInput<'a> {                 // round 3: the input of price(); round 2 took only `&UsageEvent` (fresh-eyes Flow A item 1)
-    Usage(&'a UsageEvent),                  // §15 quantities
-    Commercial(&'a CommercialTrigger),      // §22.9 earning occurrences: linehaul, FSC, incentives, billing-path lines
-    Supply(&'a SupplyReceipt),              // external fuel receipts from an admitted scenario or authorized source record (review D item 3)
-}
@@ -960,1 +962,2 @@
-`CashTransferRef`, `AllocationId`, `ResolutionPairId`, `ResolutionEvidenceRef`, `EconomicLegRef`, `PricingContext`, `RateTableRef`, `PayRateTable`, `PricingGap`, `PaymentTerms`, `TermsRule`, `TermsSource`, `PayCalendarRef`, `PolicyRef`, `DisputeRef`, `CasualtyCode`, `FuelAttribution`, `FuelCostCentreRule` and `CostCentreRef` are `frr-ledger` types. A `CostCentreRef` is a row of `registries/cost_centres.toml` that maps a §15 yard or terminal to a cost centre, versioned with the `PolicySet` and the chart. `ResolutionKind` is the fieldless discriminant of `ResolutionReason`. `FxReceipt` is §32.3's dated FX receipt, returned by `MonetaryArithmetic::translate`; it binds the `FxRate` and its `conversion_law`. Round 2 review D proposed an `FxLawRef`, which no section defines. `PricingInput`, `SupplyReceipt`, `SupplyTermsRef` and `FuelFlow` are also `frr-ledger` types (round 3). `PartyId` is the Roadbed party key (§12.5). `RailroadId` is §15's, and every carrier field is keyed by it (§22.3). `ReportedQuantity` and `ConversionLawId` are §32's. `EntityKey`, `FuelPadId` and `UsageEvent` are §15's. `CrewId`, `Agreement`, `AgreementRuleRef` and `DutyInterval` are §20's. `MowCategory`, `MaintainerRef` and `PropertyAccount` are §18's. `AfeId`, `ScheduleRef` (milestone schedule), `LeaseRef` and `FacilityRef` (financing terms, §25.9) are §25's. `ShipmentId`, `ChargeId`, `ClearingRef` and `SettlementId` are `frr-core::key` types, and §22.3 and §22.9 define their meaning and derivation. `CommercialTrigger`, `CustodyIntervalRef` and the charge kinds are §22.9's. `InterchangeChargeKind` is the `frr-ledger` mirror of §22.9's `InterchangeCharge` minus `CarHire`, so `frr-ledger` never depends on `frr-interchange` (§22.8.1 crate edges). `LawVersionId` and `DeterminationRef` are §26.3's.
+`CashTransferRef`, `AllocationId`, `ResolutionPairId`, `ResolutionEvidenceRef`, `EconomicLegRef`, `PricingContext`, `RateTableRef`, `PayRateTable`, `PricingGap`, `PaymentTerms`, `TermsRule`, `TermsSource`, `PayCalendarRef`, `PolicyRef`, `DisputeRef`, `CasualtyCode`, `FuelAttribution`, `FuelCostCentreRule`, `CostCentreRef`, `SupplyReceipt`, `SupplyTermsRef` and `FuelFlow` are `frr-ledger` types. A `CostCentreRef` identifies a `registries/cost_centres.toml` row, versioned with the `PolicySet` and chart. `ResolutionKind` is the fieldless discriminant of `ResolutionReason`. §32.3's `MonetaryArithmetic::translate` returns the dated `FxReceipt`, binding `FxRate` and `conversion_law`; round 2's proposed `FxLawRef` has no definition.
+§22.8.1 specifies the shared key placements, the dispatcher input and the mirrored charge kinds. §12.5 owns the party's meaning; §15 owns `RailroadId`, `EntityKey`, `FuelPadId` and `UsageEvent`; §20 owns `CrewId`, `Agreement`, `AgreementRuleRef` and `DutyInterval`; §18 owns `MowCategory`, `MaintainerRef` and `PropertyAccount`; §25 owns expenditure, milestone, lease and financing semantics; §26.3 owns `LawVersionId` and `DeterminationRef`; §32 owns `ReportedQuantity` and `ConversionLawId`.
@@ -1378,1 +1381,2 @@
-| In | §18, §22, §25 | Priced typed events (§23.4.1) |
+| In | §18 | Committed work-attempt quantities, completion, retirement and casualty facts with evidence; priced and classified at §23.4.1's seam |
+| In | §22, §25 | Priced typed events under Paymaster's output contract (§23.4.1) |
```

## 2. Carry charge components and revisions through recognition and settlement

Round three fixed the identity of a billable occurrence. The next identity down is still missing. One trigger can produce linehaul, a fuel surcharge and several divisions. Two lines on the same economic side currently compete for the same `EconomicLegRef`. Depending on implementation order, the second line can be mistaken for a changed retry, overwrite the first, or be posted as a second original. Using only `ChargeId` for settlement ordering and dispute matching has the same ambiguity.

Keep `ChargeId` as the occurrence key and assign stable line keys within it. Bind each revision to the exact preceding revision. An identical replay returns its recorded outcome. An approved change emits only the signed difference, and an already allocated payment remains part of the roll-forward. For example, USD 100 linehaul plus USD 12 fuel surcharge, followed by an USD 80 payment and a USD 3 approved linehaul reduction, leaves USD 29 open. A replay of the correction leaves USD 29 open. The through-rate division check and separate-payer segments still apply. Add this to the PO-ECON-1 fixture and carry it into FA-RAIL-ACC-14/18 through BD-0210/0211.

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -423,1 +423,1 @@
-8. **Recognition.** Paymaster derives the `EconomicLegRef` from the `ChargeId` and the economic side, and emits `Recognized` and later the cash or resolution events (§23.4.1). Tariff emits priced events and stable charge IDs. It does not emit legs.
+8. **Recognition.** Tariff emits priced components of the `ChargeId`. Paymaster derives each `EconomicLegRef` and emits recognition and later cash or resolution events (§23.4.1).
@@ -526,5 +526,5 @@
-    pub lines: Vec<SettlementLine> /* canonical order: by ChargeId */, pub net: Money /* == Σ signed lines exactly */,
+    pub lines: Vec<SettlementLine> /* canonical order: by component, payer and payee */, pub net: Money /* == Σ signed lines exactly */,
 }
-pub struct SettlementLine { pub charge: ChargeId, pub kind: SettledKind /* CarHire | Interline(InterchangeChargeKind) */,
+pub struct SettlementLine { pub component: ChargeComponentRef, pub kind: SettledKind /* CarHire | Interline(InterchangeChargeKind) */,
                             pub payer: RailroadId, pub payee: RailroadId, pub amount: Money,
-                            pub basis: Blake3 /* digest of the itemized charge and its ChargeAuthorityReceipt */ }
+                            pub basis: Blake3 /* digest of the itemized charge and its authority; an amendment binds the previous version */ }
@@ -553,2 +553,3 @@
-  - **Charges into Paymaster.** Commercial triggers emit stable charge IDs into Paymaster. Paymaster derives each `EconomicLegRef` from the charge and the economic side, and it deduplicates replays with the same content. This settles round 2's two answers to who emits legs: Tariff emits priced events with charge IDs, and Paymaster emits the legs and their recognition (fresh-eyes Flow A item 11). Changed content needs an evidenced correction.
-  - **Verify and test.** Clearing and later corrections are verified against the original bills and the §23.6 settlement manifest. A useful end-to-end fixture has a parent shipment, two independently priced bills, one border hold, a challenged charge and a later corrected payment. Each desk must explain the same movement's lineage from its own authorized evidence.
+  - **Charges into Paymaster.** A charge is a billable occurrence; its stable line keys distinguish the base, surcharge, incentive or division components. A line key comes from the instrument's semantic line role and scope, including the beneficiary or segment where applicable. It is independent of vector order and survives an amount-only revision. Each priced component carries its evidence revision; Paymaster alone derives the legs and recognition.
+  - **Verify and test.** Verify clearing and corrections against the original bills and the §23.6 settlement manifest. In the PO-ECON-1 fixture keep the parent shipment, two independently priced bills, border hold, challenged charge and later corrected payment. Exercise a through bill with linehaul, FSC and divisions, plus partial payment and an FSC or linehaul correction after clearing. Permuting lines, replaying the same revision or replaying the same supplementary statement leaves all totals unchanged. A dropped sibling line, a second original, an out-of-order correction or a gross rebill fails.
+  - **Audit.** Each desk explains the movement lineage, its visible charge components and any authorized repair from its own evidence. A line can be challenged without assigning the entire bill to its dispute.
@@ -569,1 +570,1 @@
-- **DESIGN · Settlement identity and digest (fresh-eyes Flow A item 12).** Each carrier's `frr-interchange::settle` computes the bilateral `SettlementStatement` for an agreement and clearing cycle from its own authorized evidence. The statement's `SettlementId` is derived from the shared terms, so neither side has to send it first. The `SettlementDigest` is the Blake3 hash of the canonical statement encoding, which binds every line's charge identity, payer, payee, amount and basis, plus the net. §23.6 opens a pending pair only when both carriers' digests are equal. Equal digests prove agreement on intent only, not that both books committed (C-B5-03). A mismatch is resolved line by line by `ChargeId`, and a disputed line goes to `ResolutionReason::Dispute`. A late or corrected charge goes into a supplementary statement with the next `ordinal`, never into an edit of a statement that has already been digested. A multilateral clearing cycle lists its bilateral statements under its `ClearingRef`.
+- **DESIGN · Settlement identity and digest (fresh-eyes Flow A item 12).** Each carrier derives the same `SettlementId` from the agreement and clearing terms and computes the statement from authorized evidence. The canonical Blake3 digest binds each component and revision, payer, payee, signed amount and basis, plus the net. §23.6 requires equal digests to open a pending pair and verified FA receipts to certify it (C-B5-03). Resolve mismatches by component and revision and send disputed lines to `ResolutionReason::Dispute`. Late lines and the signed differences for approved revisions go into a supplementary statement with the next `ordinal`. A component revision can contribute to only one accepted statement for the bilateral settlement scope. Previously digested statements stay immutable. A multilateral cycle lists its bilateral statements under `ClearingRef`.
@@ -818,1 +819,3 @@
-   - **Legs.** Paymaster derives each `EconomicLegRef` from the priced event's `ChargeId`, or its source event identity where the family has no charge, and from the event's economic side. It emits `Recognized`, and it deduplicates replays with the same content (fresh-eyes Flow A item 11; review D item 2). Pricing owners emit priced events, never legs.
+   - **Legs.** Paymaster derives `EconomicLegRef` from the charge, semantic line key, firm and economic side. Families without a charge use their stable source identity and component within that source, such as `PayKind` on one duty interval. Pricing owners supply the priced facts; Paymaster emits recognition.
+   - **Amendments.** Apply each canonical component revision once. Identical content at a previously applied revision returns its receipt; conflicting content or a missing predecessor opens a conflict. Changes to amount emit the signed difference against the existing leg. A change to payer, payee or billing path atomically retires the outstanding basis and opens the replacement on its own key. Keep historical cash and apply any refund, unapplied amount or evidence-backed reallocation explicitly.
+   - **Known answer.** USD 100 linehaul plus USD 12 FSC, USD 80 collected, then a USD 3 approved linehaul reduction leaves USD 29 open. Replaying that reduction leaves USD 29 open and preserves the USD 80 cash receipt. The two-carrier arm verifies reciprocal component allocations before the pending pair opens.
@@ -878,4 +881,7 @@
+// frr-ledger contract used by Tariff, interchange and Paymaster.
+// `line` is the canonical semantic line key under `charge_id`, independent of line order.
+pub struct ChargeComponentRef { pub charge_id: ChargeId, pub line: Blake3, pub revision: u16 }
 pub enum TypedEvent {                       // emitted by pricing owners; Paymaster maps each to a family (§23.4.3) or a statistic
-    Revenue { charge_id: ChargeId, shipment: ShipmentId, payer: PartyId /* round 3: segment bills keep their own payers */,
+    Revenue { component: ChargeComponentRef, shipment: ShipmentId, payer: PartyId,
               kind: RevenueKind, amount: Money, earned: TickRange /* in-transit share is computed from this */ },
-    CarHire { charge_id: ChargeId, car: EntityKey /* round 2: `CarId`; the kernel's car key */, owner: PartyId, liable: RailroadId,
+    CarHire { component: ChargeComponentRef, car: EntityKey /* the kernel's car key */, owner: PartyId, liable: RailroadId,
@@ -892,1 +898,1 @@
-    Interline { charge_id: ChargeId, settlement: SettlementId /* derived before the cycle closes, §22.9 */, counterparty: RailroadId,
+    Interline { component: ChargeComponentRef, settlement: SettlementId /* derived before the cycle closes, §22.9 */, counterparty: RailroadId,
```

Carry the accessor change from `charge_id` to `component.charge_id` into the §22.3 key table and the §23.4.1 car-hire output row.

## 3. Bind cross-cluster cash and resource effects to the same policy as value

Round three made each cluster column carry its executable policy. The cross-cluster correction still changes only value. A joint context can also change a contractor due date, create a cash requirement, consume a shared possession, or change which report a later stage sees. A scalar value residual leaves the MIP free to rank a portfolio using one world's economics and another world's liquidity.

For an illustrative exact case, start with 100 units of cash and a floor of 20. A and B each spend 30 early, so both local columns pass and their sum leaves 40. The joint policy incurs another 25 for a shared mobilization before its grant arrives, leaving 15. A value-only correction admits the pair. Winner replay can reject that incumbent, but it cannot turn a bound over an incorrectly encoded feasible set into a certificate. Conversely, an interaction that saves early cash can make a pair feasible even when two singleton schedules appear to fail together. Both directions belong in BD-0201. Use one common baseline per leaf and require the same context activation for every coefficient corrected. This preserves the fast additive path where AFE has actually earned separability.

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -1936,4 +1936,5 @@
-   - **Isolated link.** Bind the measured residual to the exact cluster-column tuple it was computed with, on the common baseline.
-   - **Overlapping links.** Where simultaneous links share a credited flow, resource or member, evaluate their joint portfolio context. A joint column replaces the participating cluster value terms and corrections for that context, and it excludes separate activation of those terms. Unchecked contexts can generate candidates only.
-   - **Replay.** After selection, replay the full selected program and the decision-relevant challengers, including overlapping bundles, on the same scenarios. Re-solve on a breached hard requirement, a decision reversal or a missed registered value tolerance. The 5%-of-combined-value diagnostic (default, retained) and the three-round design budget are kept. Unbounded remaining error yields `Unresolved { CrossClusterDrift }`.
-   - **Receipt.** It carries the full-context value error, and the exact selected-portfolio regret only where the exact comparator is established. A repeated comparison against bundle points used to fit the surrogate is only an implementation check.
+   - **Isolated link.** Bind the joint replay to the exact compatible column tuple, its policies, the scenario digest and one common baseline. For each leaf, compute incremental value, dated cash and resource usage from that baseline once. An additive residual corrects all numeric coefficients it changes. A scalar value correction requires a checked witness that dated cash, resources and requirements compose without correction.
+   - **Replacement.** Where links overlap or where the joint replay changes admissibility or reachable observations, use the evaluated joint policy and replace every participating coefficient and requirement row. Disable the corresponding local terms and link corrections. Keep requirements and observation histories as verified records rather than arithmetic residuals.
+   - **Coverage.** Shared due dates, funding dependencies, binding resources and report dependencies can force joint work even with zero affected-flow overlap. An unchecked, material context can generate a candidate but cannot supply a certified coefficient, requirement or ordering.
+   - **Replay.** Replay the selected program and decision-relevant challengers, including overlapping bundles, on the same scenarios. Re-solve on a requirement breach, reversal or missed value tolerance. Retain the 5%-of-combined-value diagnostic and three-round budget. Unbounded remaining error yields `Unresolved { CrossClusterDrift }`.
+   - **Receipt.** Keep the full-context value, cash, resource and requirement checks, and exact selected-portfolio regret where the comparator is established. Comparison with a bundle point used for fitting remains an implementation check.
@@ -1966,2 +1967,2 @@
-  - **Columns.** Each selectable column now binds three things: a portfolio, its proceed/defer/stop policy, and its scenario-indexed replay coefficients for value, dated cash, resource commitments and requirements. The original dated cash and requirement records stay attached to the column. Binaries x_{k,p} choose one such column p per cluster k, or none, in M2's reference MIP.
-  - **Bundle links.** Each cross-cluster link keeps the §25.5 bundle indicator y_B, with y_B ≤ z_i for each distinct member i (z_i as defined in §25.5 step 5) and y_B ≥ Σ_{i∈B} z_i − (|B| − 1). Its value coefficient is the residual interaction correction I_B, or a joint column for an overlapping context. It is admitted only by the §25.5 step 5 context rule, and only in its measured portfolio-and-policy context.
+  - **Columns.** Each column binds a portfolio, its proceed/defer/stop policy and the replay's leaf value, dated cash, resource commitments and requirements. The reference MIP chooses one column per cluster, with an explicit empty column. Use incremental coefficients over the common baseline and add that baseline once per leaf.
+  - **Bundle links.** Keep the membership indicator y_B and its §25.5 AND constraints. Activate a measured correction only on the exact column tuple, with a separate AND of its selected column binaries. A replacement column consumes those cluster selections and carries the full joint replay rows. A bundle's membership alone never activates a coefficient from a different portfolio-and-policy context.
@@ -1970,1 +1971,1 @@
-  - **Before ranking.** Replay the selected joint policy. File separate bounds for the supplied columns and for any omitted portfolio or policy contexts. An unbounded material omission yields `Unresolved`.
+  - **Before ranking.** Replay and validate the selected joint policy. File the solver bound for the encoded problem separately from checked bounds on omitted contexts and coefficient error. A feasible replay can be retained when these bounds are missing; a material unbounded omission yields `Unresolved` for the ranking.
@@ -2157,1 +2158,1 @@
-| PO-CAP-2 (new) | Every forced bundle has a joint valuation. An activated correction is justified in its exact column context (§25.5 step 5). No MIP solution relies on a surrogate value for a bundle. Unresolved overlap precludes certification | Solver audit and exact portfolio replay. Keep the overlapping-links test and the two bundle members inside the same cluster column. Plant two exact bundles with one shared USD 10M benefit (illustrative): their joint value credits it once, and sum-of-pair corrections and context substitution must fail |
+| PO-CAP-2 (new) | Every forced bundle has a joint valuation and executable coefficients in its exact context (§25.5 step 5). Unresolved overlap precludes certification | Keep the USD 10M shared-benefit test, context substitution and two members in one cluster column. Add opening cash 100, floor 20, two early spends of 30 and a joint spend of 25 before a late grant. A value-only correction incorrectly leaves 40; exact replay leaves 15 and rejects the pair. Also include a joint saving that makes an otherwise excluded pair feasible. Compare the feasible set, selected policy and bound with independent exact enumeration (BD-0201) |
```

## 4. Make car-order acknowledgement atomic and preserve accepted quote terms

The acknowledging event makes a deterministic shipment ID on replay. It does not make a second acknowledgement of the same delivered business request idempotent. An actor can retry after a lost response, and two requests can race for the remaining quantity on the same quote. Both can receive different acknowledgement keys and mint valid-looking shipments. A second issue appears one step earlier. §29.7 recognizes that an accepted quote can create obligations beyond its offer window, but §22.8.1 validates a later car order against an “accepted, unexpired quote.” A timely acceptance followed by an authorized order after the offer window is therefore refused by one desk while the other still carries the commitment. [Commitment lifecycle](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round3.md:13315)

Use the original business request as the retry key, and commit acknowledgement, allocation, shipment and order together. Distinguish the time a shipper can accept an offer from the dates covered by the accepted terms. This is a synthetic design default for the fixture. Published instruments and real agreements supply their own applicable clocks. The Car desk should be able to answer whether the existing request succeeded, how much authority remains, and what premise blocks a new request.

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -400,2 +400,5 @@
-pub struct ShipmentId(Blake3);   // frr-core::key. Minted by frr-econ::shipment as H(origin RailroadId, the acknowledging event's EventKey),
-                                 // so a replay mints the same ID
+pub struct QuoteAcceptance {
+    pub offer: QuoteRef, pub shipper: PartyId, pub accepted: EventRef,
+    pub order_window: TickRange, pub service_window: TickRange, pub cars_committed: u32,
+}
+pub struct ShipmentId(Blake3);   // frr-core::key. H(origin RailroadId, the one committed acknowledgement's EventKey)
@@ -418,2 +421,5 @@
-3. **Shipment.** When the Car desk acknowledges a `CarRequest` whose authority resolves, `frr-econ::shipment` mints the `ShipmentId` and writes the `ShipmentRecord`. An authority resolves if it is an accepted, unexpired quote, a contract lane in term, a tariff item or a regulated determination. A request whose authority does not resolve gets a typed `CarrierReply::Refused` and opens no shipment. Tariff is the only minting owner. A connecting carrier learns the parent `ShipmentId` only from the bilateral interchange channel and its billing segment (§22.9), never from the shipper channel.
-4. **Car order.** `frr-econ::shipment` builds the §16 `CarOrder` from the acknowledged request; the `econ → plan` edge is granted (§35.2). D7 needs two fields on it, an I3 hand-off: `shipment: ShipmentId`, and `site: ShipperSiteId` in place of round 2's `customer: CustomerId`. I3 added both in round 3 (D5 §16 `CarOrder { id, site: ShipperSiteId, shipment: ShipmentId, car_type, count, window }`). The order reaches its quote, contract or tariff item through `ShipmentRecord.authority`. Copying the authority onto the order would create a second copy that could disagree with the first.
+3. **Shipment.** Resolve the authenticated shipper, request and service scope against an accepted quote, a contract lane in term, a tariff item or a regulated determination. In Shortline-1 a `QuoteAcceptance` is committed once for an authenticated acceptance received during the offered half-open validity window. It freezes the offer version, covered order and service windows and authorized car quantity. Later orders use those terms even after offer expiry. Missing or exhausted authority yields a typed `CarrierReply::Refused`, with the repair premise, and opens no shipment.
+4. **Car order.** `frr-econ::shipment` builds the §16 `CarOrder { id, site, shipment, car_type, count, window }`. One committed operation checks `(origin RailroadId, shipper PartyId, CarRequestId)` with the canonical request digest, allocates the permitted quantity, mints the shipment ID, and records the shipment, order and acknowledgement. An identical retry returns the same acknowledgement. The same key with changed content conflicts. A race for the final cars cannot allocate them twice.
+   - The order reaches its quote, contract or tariff item through `ShipmentRecord.authority`. A connecting carrier receives the parent shipment ID through the bilateral interchange channel and its billing segment (§22.9).
+   - Under §29.7, move the accepted portion of offer exposure into the resulting commitment without freeing it on offer expiry or retry. A cancellation or release of unfilled quantity needs its own disposition under the frozen terms.
+   - In the WP-26 one-partner fixture, lose an acknowledgement, retry with the same key and receipt from a later decision point, and race two new requests for one remaining car. Add a timely acceptance followed by an order in its authorized window after offer expiry, and an acceptance at the expired boundary. The fixture checks one shipment, order, acknowledgement and allocation per accepted request.
```

## 5. Freeze the flow holdout denominator before any estimator can change it

Yard Check already sets the right principles: the best baseline, incident and measurement-lineage grouping, a fallback score, and coverage. It still leaves three decisions to the implementation. A baseline can disappear when its actual prediction is missing, “common cases” can mean a different intersection for each baseline, and a full enrolled cohort can contain targets without independent truth against which to score the fallback.

Use the preregistered fit cut to decide which comparators apply, then seal target membership independent of predictions. Retain missing labels in the coverage denominator and keep them out of error calculations. Charge candidate or baseline abstention on scoreable targets through the frozen service policy. The minimum is meaningful only when it compares losses on the same cases. The zero case matters too. `0 ≤ 0.85 × 0` is true, but a tie with a perfect baseline establishes no 15% improvement. A declared absolute accuracy claim can still stand on its own evidence. This implements B8's lowest-error requirement and preserves MF-6 and the round-three lineage rules. Run the new controls in BD-0188 and consume their receipt in BD-0189.

```diff
--- a/planning/drafts/D4_testtrack_yardcheck.md
+++ b/planning/drafts/D4_testtrack_yardcheck.md
@@ -1173,10 +1173,10 @@
-**DESIGN** · Compare against the **lowest** baseline error on common cases. Report individual baseline scores, the intersecting
-sample, candidate coverage of the full eligible sample, and uncertainty at the grouped unit. Also score the candidate plus its
-frozen fallback on the full enrolled support against the comparable baseline service, charging the actual fallback or the
-declared abstention loss on every enrolled case. Predeclare coverage floors by material regime and the fallback or abstention
-loss. A refusal can be correct while its service remains underqualified, and an estimator cannot win the common-case
-comparison by abstaining on the hardest eligible groups. For the B4 relative-improvement
-target use candidate MALE ≤ \(0.85\min_b(\mathrm{MALE}_b)\), where MALE is median absolute log error on the declared positive support.
-Register treatment of zero, absent and refused rows at enrollment. Losing to the proportional baseline, where MF-6 admits it,
-triggers its own KILL even when another comparison appears favorable. Underpowered common support yields an inconclusive result.
-Keep the \(0.20,0.30,0.40\) baseline and \(0.32\) candidate fixture from C-B4-03. The candidate must fail.
+**DESIGN** · Freeze the comparison in the `ScoreRuleId`. Before opening labels or predictions, register the eligible target
+roster, the baselines that apply to each declared support, primary loss (including zero handling), the coverage and precision
+floors by material regime, and each service's fallback and abstention loss. A missing fit-side premise can exclude a baseline
+at enrollment under MF-6; missing predictions from an enrolled baseline do not change its applicability or the enrolled roster.
+Report eligible targets, independently scoreable targets, primary predictions and grouped precision as distinct denominators.
+Missing, unresolved or shared-lineage labels remain in coverage and supply no numerical error. On one common primary subset
+per comparison, report every applicable baseline and compare with the **lowest** loss. Score each frozen service with its
+fallback or abstention loss on the complete independently scoreable roster. Require that the candidate service is at least
+as good as the best comparable baseline service there, on the registered loss, as well as meeting the coverage floors.
+For a 15% improvement claim require \(m>0\) and candidate MALE ≤ \(0.85m\), where \(m\) is the lowest common-case baseline MALE on positive support. At \(m=0\), an exact tie supports parity of scores, with no relative improvement. An empty or underpowered comparison is inconclusive. Evaluate KILL-YC-1 on its own admitted matched support. Keep the \(0.20,0.30,0.40\) baseline and \(0.32\) candidate fixture; add disjoint baseline outages, a missing independent label and a zero-loss tie.
@@ -1382,1 +1382,1 @@
-| PO-YC-6 (C-B4-03) | **DESIGN** · Coverage and superiority are reported at the sampled group support, using the best common-case baseline, with registered coverage floors and fallback loss on the full enrolled support. Prospective confirmation uses the dependence-adjusted count (MF-11). Flow holdouts group by physical incident and by label measurement lineage (r3). | Plant copied stale counts, duplicated clusters and the exact losing-baseline fixture. Plant a candidate that drops the worst corridor group while improving its common-case score, and a carrier-week replicated across many yards; both planted passes must fail. Add two differently identified Form 54 reports of one incident and an EIS cell copied from a fit input: neither may increase independent evidence, and allocating the co-filings across fit and holdout fails. A genuinely independent same-scope count stays eligible (r3). |
+| PO-YC-6 (C-B4-03) | **DESIGN** · §21.4's frozen comparison rule governs grouped support, the common-case baseline minimum, coverage and full-service fallback loss. Prospective confirmation uses dependence-adjusted precision (MF-11). Flow holdouts group by physical incident and measurement lineage | Keep the copied-stale, duplicated-cluster, losing-baseline, worst-corridor abstention and replicated carrier-week mutants. Keep the Form 54 co-filing and copied EIS cases and the independent same-scope positive control. Add disjoint baseline outages, a missing independent label and a zero-loss tie. A refusal may change issuance or incur fallback loss; a missing label may reduce verified coverage; neither can alter the registered cohort to manufacture a passing comparison (BD-0188/0189) |
```

## 6. Separate scenario rows from random-draw identity

§24.5 requires duplicate-row invariance and also derives the Philox world key from `ScenarioId`. An evaluator that implements those rules literally changes the weather, failures and arrivals when it creates an alias with a new row ID. A unit test which duplicates already-computed values misses the problem. Even if outcomes are copied, treating those aliases as independent bootstrap units can make a weak decision look stable.

Bind the evaluator's draw identity and independent unit when generating the scenario set. Give aliases different row handles only for bookkeeping and combine their weights before inference. A new independent draw from the same scenario specification can still get a different world key. This is an extension of the existing Test Track world-address and Train Sheet draw contract. It also provides a safe way to reuse an exact replay across reporting aliases. [Test Track world address](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round3.md:4223) · [Train Sheet draw contract](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round3.md:5192)

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -1645,1 +1645,5 @@
-pub struct ScenarioSet { pub index_version: u32, pub draws: Vec<(ScenarioId, ScenarioIndex)>, pub weighting: Weighting, pub digest: Blake3 }
+pub struct ScenarioSet { pub index_version: u32, pub draws: Vec<ScenarioDraw>, pub weighting: Weighting, pub digest: Blake3 }
+pub struct ScenarioDraw {
+    pub id: ScenarioId, pub index: ScenarioIndex, pub draw_world: u64, // §15.10 DrawKey.world
+    pub independent_unit: Blake3, // evaluator-owned identity from the registered draw or cluster manifest
+}
@@ -1653,2 +1657,2 @@
-/// CRN: each ScenarioId maps to a Philox world key; entity streams keep (world, stream, stable_entity_key, ordinal) (spine §7.7).
-pub fn world_key(s: ScenarioId) -> WorldKey;
+/// CRN: bind draw_world at enrollment through the evaluator's §14/§15 address contract.
+/// Row IDs, mass, order, policy and proof IDs cannot derive or alter it.
@@ -1672,1 +1676,2 @@
-- **DESIGN · Weighting fixture.** Split one scenario into identical copies. Under a probability law, split its mass among the copies; under support-only evaluation, deduplicate their meaning. Rankings and bounds must be invariant. A model that falls back to equal probability per row must fail.
+- **DESIGN · Draw identity.** The scenario digest binds the row-to-draw mapping, the independent-unit manifest and the weighting. Copies of one evaluated leaf share its index, draw key and independent unit. Sum their exact mass per admitted law before statistics, deduplicate them for support-only bounds, and resample by the registered independent units. Registered sensitivity variants may intentionally reuse exogenous draws and remain in their shared independent unit. An independently enrolled draw can differ even when its scenario index matches.
+- **DESIGN · Weighting fixture.** Replay two leaves with an actual stochastic event. Alias one leaf under different row IDs and split its mass under each law. Its event trace, evaluated values, effective denominator, rankings, bounds and paired resampling results must agree with the unsplit case. Repeat under support-only weighting. Mutants that derive RNG from row IDs, default to equal mass per row, or count aliases as replicates must fail.
@@ -1800,1 +1805,1 @@
-| PO-DEC-8 (new) | All alternatives on one card, and all cards in one program, carry the same `ScenarioSetDigest` and the same bound `Weighting` | Card validator test, plus the §24.5 weighting fixture (split copies; an equal-probability-per-row fallback must fail) |
+| PO-DEC-8 (new) | All alternatives on one card, and all cards in one program, carry the same `ScenarioSetDigest` and the same bound `Weighting`. Row aliases preserve random draws and the independent denominator | Card validator and §24.5 stochastic replay fixture. Run it through both Train Order and the AFE comparison in BD-0201 |
```

## 7. Make Canadian Prairie interswitching a dated, separately priced branch

The glossary records the previous Prairie pilot, but the owning Rule Book resolver effectively has only ordinary 30 km interswitching and long-haul interswitching. That loses an admissible historical alternative. At the same geography, a retrospective tariff card can therefore infer the wrong competitive access before or after the sunset. The 2023 pilot started on September 20, 2023 and sunset on March 20, 2025. The statute required both the traffic endpoint and the interchange to be geographically in scope. The Agency issued separate Zone 5 rates. I also verified the Agency's straight-line interpretation directly, clearing the §26.4 evidence gap. [Budget Implementation Act, 2023]​(https://laws-lois.justice.gc.ca/eng/AnnualStatutes/2023_26/page-32.html?wbdisable=true) · [Transport Canada pilot dates](https://tc.canada.ca/en/binder/32-extended-interswitching-1) · [CTA Zone 5 determination notice](https://otc-cta.gc.ca/eng/content/notice-industry-agency-has-determined-2023-regulated-interswitching-rates-zone-5?wbdisable=true) · [CTA distance guidance](https://otc-cta.gc.ca/eng/interswitching)

There is also a useful forward scenario. Parliament records Bill C-39 at report stage on November 27, 2026. The introduced text uses separate commencement provisions for access and rate-setting and provides for a fourth-anniversary sunset. I could verify the introduced clauses and the subsequent stage, but could not retrieve the committee amendment text. Register the proposal with that version limitation. A branch can vary whether access has commenced and whether a rate determination is operative. The real evidence pack keeps each disposition distinct. This is a good fit for PO-REG-5 and the §22.10 field-level admission rule. [Bill C-39 as introduced, clauses 208–214](https://www.parl.ca/DocumentViewer/en/45-1/bill/C-39/first-reading) · [Parliamentary stage](https://www.parl.ca/legisinfo/en/bill/45-1/c-39)

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -2335,2 +2335,4 @@
 | CTA s.127 and s.127.1 (interswitching) | `InForce`; 2026 rates `Interim { R-2025-197, 2025-11-28; redetermination pending after 2025 FCA 184 }` (Canada Gazette Part I, 2025-12-13, table marked "Interim"; no final 2026 determination found 2026-11-27) | — | EV-020; R5:332 |
+| CTA historical Prairie extended interswitching, Zone 5 | `Expired` from 2025-03-20; effective from 2023-09-20 | Register the dated Zone 5 determinations independently | Budget Implementation Act, 2023, No. 1; Transport Canada, Extended Interswitching; CTA Zone 5 notice |
+| Bill C-39, proposed Prairie interswitching successor | No operative successor in this evidence cut | Proposed legislation at House report stage on 2026-11-27. Pin bill text and procedural stage independently | Parliament LEGISinfo; introduced clauses 208–214. Re-check the committee amendments and any enacted text and commencement orders before using a successor for current service |
 | CTA ss.129–136 (long-haul interswitching; eligibility and exclusions s.129; distance limit s.134(2)) | `InForce` | — | EV-020; text read round 1 |
@@ -2365,1 +2367,3 @@
   - **DESIGN.** Evaluate the continuous movement, the actual interchange, the geometric radius and any case-specific s.127(4) deeming order. Keep radius eligibility separate from the authorized rate-table distance, zone and shipment inputs. Long-haul interswitching applies the s.129 eligibility and exclusions, the s.134(2) distance limit and the dated order first; the s.135 first-30-km rate component applies only after those checks, so knowing that component never establishes eligibility. Historical and redetermined amounts stay distinct until the order resolves their effectivity; whether a redetermination can change 2026 rates retroactively is OPEN-REG-3 (was B5 OPEN-11).
+  - **DESIGN · Prairie branch.** Resolve Zone 5 only under a dated Prairie extended-interswitching instrument. Bind the continuous movement's relevant endpoint, the actual interchange, each object's covered provincial location, the greater-than-30-to-160-km radial band, the service date and the separately operative Zone 5 rate. Preserve ordinary and long-haul determinations on their own predicates. When extended access is established but its charge is unresolved, return the access evidence and a typed rate gap.
+  - **DESIGN · Proposed restart.** In a hypothetical C-39 branch, model access and the rate-setting provisions as separately commenced, using the evidence cut's bill version. An operative scenario tariff additionally needs a dated determination. Evaluate the sunset against the documented commencement date. Enactment, commencement and a payable amount each require their own witness.
@@ -2428,1 +2432,1 @@
-  - The statutory eligibility test, s.127(2)–(3), is the 30 km radius. That the Agency measures the radius as a straight line is HYPOTHESIS in D3: the source page failed TLS verification.
+  - Ordinary statutory eligibility under s.127(2)–(3) uses the 30 km radius. **FACT** · The CTA's Interswitching guidance measures it in a straight line. The RIR track-distance tests determine the ordinary rate zone separately.
@@ -2689,1 +2693,1 @@
-| PO-REG-5 (was B5 PO-MONEY-6) | The interswitching engine equals the pinned R-2025-197 interim tables, and refuses rate execution where eligibility fails. Radial eligibility and the track-distance zone are evaluated from separate typed distances (§26.4) | Known answer (T-ECON-13); s.127(4) deeming, an s.129 exclusion, the s.134(2) distance limit, and a change of operative order. Add the zone 4B case (28 km radial, siding wholly 43 km by terminal-carrier track), where swapping the distances must change or refuse the result; a radial interval straddling 30 km; and a deeming order for a different shipper (mirrors D3 PO-NET-17) |
+| PO-REG-5 (was B5 PO-MONEY-6) | Reproduce pinned R-2025-197 interim amounts and a pinned historical Zone 5 amount, with eligibility resolved before rate execution. Separate radial and track distances (§26.4) | Keep s.127(4) deeming, the s.129 exclusion, s.134(2) limit, order change, zone 4B (28 km radial, 43 km by track), radial straddle and wrong-shipper controls. Add the same eligible 100 km Prairie relation immediately inside and outside the historical interval, an interchange outside the covered provinces, and a simulated restart with access but no rate determination. A stale Zone 5 table or a bill used as operative law must fail (T-ECON-13, BD-0203) |
```

Synchronize §12.7 and SRC-CA-014 by pointing to the dated §26.4 branches and the verified CTA distance interpretation. The existing Canadian empty-leg and service settlement carry-over remains the implementation path for those checks.

## 8. Give the Mexican border fixture a scoped fiscal-document predicate

§38 already separates fiscal evidence, customs disposition and physical custody. Rule Book has no Mexican fiscal predicate for the synthetic adapter to load. This means the exercise can pass with a generic `document_ok` boolean and cannot explain who owes which document, whether it applies to this shipment revision, or why a corrected document leaves the car in the same physical custody.

Mexico's published RMF 2026 rules distinguish the CFDI for a covered freight transport service from the CFDI for covered movement using one's own means. The foreign-carrier rule has its own premise and documentary basis. RGCE 2026 rule 1.9.11 provides an actual freight-rail example of a customs exchange record with a scoped fiscal reference where applicable. Use those rules to give the existing data-only exercise a versioned predicate and a realistic repair path. The proposed fixture can be built from freely available rules and generated messages. Applicability to any actual case would require its own current-use rule receipt and authorized facts. [SAT, RMF 2026, rules 2.7.7.1.1–.2 and .5](https://sat.gob.mx/minisitio/NormatividadRMFyRGCE/documentos2026/rmf/rmf/RMF_2026-DOF-28122025.pdf) · [SAT, RGCE 2026, rule 1.9.11](https://www.sat.gob.mx/minisitio/NormatividadRMFyRGCE/documentos2026/rgce/rgce/ReglasGeneralesComercioExteriorpara2026.pdf)

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -2590,1 +2590,8 @@
 | Tariffs, FSC programs, demurrage tariffs | As published | Public documents | Published as generated | B5 §9.10 |
+
+**FACT · Mexican rail fiscal evidence.** The published 2026 RMF distinguishes covered freight transport services using CFDI de ingreso with Complemento Carta Porte (2.7.7.1.1), covered own-means movements using CFDI de traslado with the complement (2.7.7.1.2), and the scoped foreign-carrier documentary branch (2.7.7.1.5). RGCE 2026 rule 1.9.11 specifies a rail customs exchange-list record with a fiscal reference where applicable. Register the dated rules and verify subsequent amendments under §26.3.
+
+**DESIGN · §38.3 fiscal predicate.** The Rule Book register supplies the applicable obligation and acceptable document kind for the issuer role, shipment revision, movement scope and date. The controlled §38 adapter supplies only a scoped evidence reference and its authorized delivery time to Tariff. The same shipment can carry independent fiscal, customs and physical-custody dispositions. The reporting desk sees its permitted evidence, remaining premise and next verification action.
+
+**DESIGN · M2 known answer (BD-0192).** Use the existing scripted US–Mexico branch. Exercise covered transport-service and own-means profiles, a foreign-carrier profile with its alternative documentation, a superseded document reference and a valid fiscal receipt while customs still shows a hold. Fiscal evidence can resolve only its own predicate. A document received after the cutoff appears on its delivery clock. Physical custody and Paymaster recognition still require their own events. Private identifiers stay inside the synthetic actor's authorized channel. This fixture uses §38's data-only interface and does not qualify a filing connector.
+
```

Place the inserted paragraph after the disclosure table’s final `Segment density` row when applying it to preserve the table structure. The §26.3 register should index the same dated instruments, and BD-0192 should consume that version through the existing §38.3 adapter.

## 9. Carry US financial-assistance purchase restrictions past closing

The branch model now checks the offer of financial assistance (OFA) intent, offer, escrow, and consummation. It can still value an OFA acquisition as though the buyer could flip the property immediately, shut it down in year one, or run a mandatory subsidy forever. Those are decisions on the other side of closing. The statutory and regulatory rules make the acquisition instrument material to both the buyer's continuation value and the seller's bargaining range.

49 U.S.C. §10904(f)(4) and 49 CFR §1152.27 distinguish the two-year service and transfer restrictions from the five-year restriction on transfers to other buyers. The regulation carries a specific affiliate exception with its own approvals and restrictions. The subsidy limit is one year unless the parties mutually agree otherwise. The rule also provides a 60-day notice mechanism for discontinuing the subsidy, with separate Board proceedings. The synthetic oracle can hand these state transitions to the existing §28.4 continuation, which is where an otherwise tempting immediate resale would become a phantom return. [49 U.S.C. §10904(f)(4)](https://www.govinfo.gov/content/pkg/USCODE-2023-title49/pdf/USCODE-2023-title49-subtitleIV-partA-chap109-sec10904.pdf) · [49 CFR §1152.27(i)–(j)](https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol8/pdf/CFR-2025-title49-vol8-sec1152-27.pdf)

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -2006,1 +2006,1 @@
-    - **US:** authorization versus consummation, the OFA formal intent and the later offer on their own clocks, and interim trail use;
+    - **US:** authorization versus consummation, OFA intent and offer on their own clocks, OFA-specific post-closing transfer and service restrictions, subsidy terms and cessation, and interim trail use;
@@ -2537,2 +2537,5 @@
     - **What it means for modelling.** An investor who can file the eventual offer on time may already have missed the intent deadline. Round 2 summarized the offer clock only.
+    - **Post-sale restrictions (FACT, 49 U.S.C. §10904(f)(4)(A); §1152.27(i)(2)–(3)).** Start both clocks at consummation of the original OFA sale. The buyer generally cannot transfer the line or discontinue service before the end of the second year. Before the end of the fifth year it generally can transfer the line only back to the selling carrier. A transfer to a corporate affiliate has its own prior Board approval and continuing restrictions.
+    - **Subsidy (FACT, 49 U.S.C. §10904(f)(4)(B); §1152.27(j)).** The approved arrangement lasts at most one year unless the parties agree otherwise. Discontinuing the subsidy requires 60 days' notice under (j). Model the notice, any qualifying replacement subsidy and the Board's disposition as separate records.
+    - **DESIGN · Handover.** An OFA purchase carries its operative buyer, seller and dated service and transfer obligations into the next AFE gate and the §28.4 successor. The corresponding cash and required-service schedule follows the covered party. A conventional sale resolves its own terms. Where the restriction is unresolved the card names the closing instrument or determination needed to price the path.
     - **Trail use (1152.29).** A CITU (applications) or NITU (exemptions) needs the railroad's agreement to negotiate, and a sponsor that assumes management, legal liability and taxes. Use is "subject to possible future reconstruction and reactivation". The negotiation period is one year, extendable. Without an agreement the railroad may fully abandon.
@@ -2559,1 +2562,1 @@
-  - **US.** A US authorization with an open OFA or trail-use branch, followed by a later consummation. Add three cases: an offer filed on time after the formal intent was missed, which must be refused; a valid, timely OFA with its escrow computed from the preliminary financial-responsibility amount; and a trail-use or OFA barrier that precedes a later consummation.
+  - **US.** Keep authorization with open OFA or trail-use branches, late intent with timely offer, valid escrow, and a barrier followed by eventual consummation. With consummation fixed, refuse ordinary third-party resale in year one and year three, check a proposed year-three transfer back to the seller against its own premises, and exercise an evidenced affiliate transfer with continuing restrictions. A year-one discontinuance inside the terminal extension must remain infeasible. A subsidy without a mutual extension cannot produce second-year subsidy cash.
```

## 10. Make fuel valuation invariant to event and transfer splits

Round three correctly separates acquisition, issue and payment. It does not specify how an integer-minor-unit lot distributes its value when burns or transfers take fractional shares. An implementer can round every issue independently and still pass the 100 L at CAD 2/L fixture. A one-cent lot with three equal quantity units exposes the failure immediately. Three individually rounded issues can expense zero cents while the tank is empty. Event partitioning at a site change can then alter inventory expense, C3's stock-cost attribution and the certified statement despite identical operations.

Allocate value by differences of a rounded cumulative share of the original lot. Carry the allocated quantity ranges through refuelling instead of creating newly rounded sublots. A small exact fixture with a zero-value fragment catches the bug that the round-three fixture cannot. The design also calls out what the owner must supply to assign a burn across different book months. A known total over an interval is insufficient to assign its monthly quantities without a supported split.

```diff
--- a/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
+++ b/planning/drafts/D7_tariff_paymaster_trainorder_afe_rulebook.md
@@ -847,2 +847,5 @@
-   - **Fold.** Burns are folded in committed event order (the canonical `EventKey` order, so a replay values identically) against the inventory policy. The synthetic default is FIFO by acquisition event key (`PolicyKind::FuelInventory`). Each `UsageEvent::Fuel` is priced at its locomotive as an issue of that stock, giving one priced line per usage event.
-   - **Close quantity and value.** Quantity and value close independently: opening plus receipts and transfers in, less issues, transfers out and evidenced losses, equals closing. Each splits at book-month boundaries.
+   - **Fold.** Process burns and transfers in committed event order. The synthetic default is FIFO by acquisition event key (`PolicyKind::FuelInventory`), with canonical ordering of fragments of the same lot. Each burn gives one priced usage line with its per-lot contributions.
+   - **Exact minor units.** For a lot with original quantity Q and posted basis B, freeze a cumulative allocation rule R(k) = round(B·k/Q), for k in [0,Q], with R(0)=0 and R(Q)=B. A contiguous fragment [a,b) carries R(b)−R(a). Keep the original lot, interval and rounding law through internal transfers. A transfer cannot reset allocation or spend the same fragment again. The allocator uses exact rational or checked integer arithmetic and returns a scoped gap on overflow or missing basis.
+   - **Month boundary.** Assign issue quantities to their actual book months before grouping. For an interval that straddles month end use additive quantity evidence split at that boundary from §15.18 or an admitted source. An unresolved split keeps the episode total and a scoped month-allocation gap.
+   - **Close quantity and value.** Opening plus receipts and transfers in, less issues, transfers out and evidenced losses, equals closing independently for quantity and value. Adjacent fragments telescope to the original value even when the event boundary changes; attribute every fragment once to its evidenced recipient, train or cost centre.
+   - **Verification.** Check fragment membership, checked sums and replay before a monthly issue is eligible for the FA workpaper.
@@ -864,1 +867,2 @@
 - **Invariance.** An internal refuel and a retry keep those totals; a genuine second purchase changes them.
+- **Partition control (PO-FA-1).** A synthetic three-unit lot costing one cent under a floor cumulative rule allocates 0, 0 and 1 cent in unit order. Compare one burn, three burns, and a transfer of the last two units followed by burns across month end with known quantities. Full depletion expenses one cent and leaves zero stock and value in every arm; the month with the last unit gets the cent. Independent per-event rounding, re-rounding a transferred fragment, or posting the expense twice on retry must fail (BD-0148 and BD-0210).
```