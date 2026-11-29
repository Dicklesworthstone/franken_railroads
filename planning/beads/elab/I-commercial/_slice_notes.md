# Slice I-commercial — notes

Slice: WP-17 (Rule Book v0), WP-26 (Tariff core), WP-27 (Paymaster ledger) and WP-28 (Train Order); 34 seed beads.

These notes record:
- plan defects;
- missing-bead proposals;
- HYPOTHESIS labels;
- split decisions;
- convention alignment;
- checker warnings.

Nothing here creates a bead. The operator decides.

## 1. Plan defects

### 1.1 Missing dependency edges

| # | Bead | Missing edge | Why it is needed |
|---|---|---|---|
| D-1 | BD-0148 | → BD-0301 | PO-FA-1's fuel control (100 L at CAD 2/L → 80/20/200/100) and PO-FA-11's traces need `fuel_fold`, `price_crew` and `price_work`, which BD-0301 builds. Today the order is satisfied only by the build sequence. |
| D-2 | BD-0149 | → BD-0344 [contract] | The card schema uses `AmountResult<T>` and `PairingWitness`, which BD-0344 produces. BD-0149 reaches them only through inheritance. |
| D-3 | BD-0140 | → BD-0112 [contract] (fork) | The C3 estimator forks both arms from one restored state, which is BD-0112's snapshot, restore and fork. The edge exists only through WP-22 → BD-0111. |

### 1.2 Types and functions with no owning bead

| # | Item | Interim placement in this slice |
|---|---|---|
| D-4 | The `frr-core` declarations `AttributionBasis` and related types, `DecisionCardRef`/`DecisionId`, `MeasurementCost`, `ReviewerPolicyRef`, `InterventionMode`, `ExposureBoundReceipt`/`ExposureClaimKind`/`ExposureBoundReceiptRef`, and `PairedRunRef` | None. BD-0149, BD-0369 and BD-0342 cite them as inherited. `PairedAmounts` and `DiagnosticStatus` are D8-owned (§27.8). |
| D-5 | `price_call_exposure` | BD-0301, as a slice decision |
| D-6 | DR E10 | BD-0150 |
| D-7 | `AssertionSupport` and `SettlementTopology` (PO-FA-14/-15 are M2 obligations proved early) | BD-0340 creates the FA-free model modules `frr-fa-bridge::evidence` and `::topology` (owner-proposed) |
| D-8 | `RiskTreatment` and the CVaR evaluators. The type is §22.8.2's under `ReliabilityProduct` (M5, BD-0385–BD-0387), but PO-ECON-14 is M1. | BD-0339 builds `frr-econ::risk`. `ReliabilityProduct` stays at M5. |

### 1.3 Contradictions and unowned consumers

| # | Item | What the slice does |
|---|---|---|
| D-9 | PO-ECON-13. The PO owner table says "PO-ECON-13 \| full \| 0289" (plan line 21856), but BD-0289's seed acceptance says "BD-0231 proves PO-ECON-13 on it on the M3 Section Gang path". | BD-0289.3 runs the refusal fixtures and BD-0231 keeps the path proof. The operator should pick one owner. |
| D-10 | PO-DEC-2. The draft half needs WP-23 (§29 release). | Deferred to BD-0200/BD-0283. BD-0149 proves only the card-side half. |
| D-11 | The `econ.window` Cab row. §22.11 registers `econ.cost`, `econ.quote`, `econ.reconcile`, `econ.prospect` and `demand.fit`, but no verb runs a `WindowValuationRequest`. | BD-0289 proposes `econ.window` (`run`). |
| D-12 | `ledger.project` and `kpi.price-list`. The §23 interfaces imply these Cab reads, but §31.3 does not list them. | BD-0147 proposes both as `read`. |
| D-13 | §26.10's `regime.audit`, `regime.show` and `regime.branch` are owner rows with no verb-registration bead. | BD-0087.3 registers `regime.show` and `regime.branch`; BD-0089 registers `regime.audit`. |

## 2. Missing-bead proposals (operator decides)

| # | Proposed bead | Covers |
|---|---|---|
| P-1 | `frr-core` M1 declaration bead (WP-03 successor) | The shared types in D-4, so that BD-0149, BD-0342 and BD-0369 have a producer edge. |
| P-2 | ExposureMeter service-profile and key-custody bead (WP-23 side) | The `exposure-meter` profile in §31.4's manifest. BD-0342 owns the meter's code, but nothing owns its deployment entry. |
| P-3 | M2 Canadian HOS clause-row bead | OPEN-REG-8's Canadian clause rows (ss.3.1–10.1, 7.6–7.11 and the reading rows). These are due M3 with WP-50, and only BD-0233 (a gate) touches them. |

## 3. HYPOTHESIS labels and owner-proposed choices

### 3.1 HYPOTHESIS labels

**WP-28**
- The BD-0368 classifier.
- The staff-minute rate source used for `MeasurementCost`.

**WP-27**
- The PCAOB AS 1105 ¶¶.06–.10A citation in BD-0340. The plan records that pcaobus.org returned HTTP 403, and it was not read.

**WP-26**
- The replay compute for BD-0289 (MF-4).
- The acceptance and order windows in BD-0300, which are a synthetic fixture default.

**WP-17**
- BD-0317: the US release predicate, the EEI exemptions, the `UsCbp`/`UsCensus` names and the Mexican `AdvanceInfo` timing.
- BD-0360: the units of the 2026-05-01 transitory tables, whether art. 68's extension is phased, and SCJN tesis 242875 (the plan notes it was not read because of a bot challenge).
- BD-0360: that a speed restriction is a Part 213 remedial action.
- BD-0309: the §232.213 further conditions, which are assumed met in the extended-haul known answer.

### 3.2 Owner-proposed choices

**Names and labels**
- The mutant labels in BD-0148, BD-0150 (PO-DEC-12), BD-0090 (`one-enum-status`, `present-day-cut`, `preflight-reuses-draft`, `ptc-flags-exception`) and BD-0339's test names.
- The variant names `RankRefusal::DualsOnly`/`ScenarioMismatch`.

**Mechanisms and placements**
- The definition of "congested" in BD-0289.3: a touched resource × direction × window above the C2 admission bounds, or with unknown load.
- The file path `scenarios/shortline-1/instrument_book.toml` (BD-0303).
- RC-621 placed in the VOI column (BD-0150).

**Check keys** (CV-1 leaves them to the slice)
- `crn-rho`, `faf-share-mae`, `urcs-known-answers` and `first-disposition` (BD-0146);
- `voi-buy-rule` (BD-0152);
- `m1-ptc-hos-rows` (BD-0091).

### 3.3 Refusals the plan names without an RC number (CV-6)

Each of these is written as "refusal (code to be registered in `registries/refusals.toml` by BD-0014's process; HYPOTHESIS)":

| Guard or refusal | Bead |
|---|---|
| G-ECON-4 meta-model outside its trust region | BD-0140.2 |
| G-FA-6 metric with no basis | BD-0147.2 |
| G-DEC-2 card without a no-op | BD-0149 |
| G-CAP-7 / PO-ECON-13 duals-only ranking and scenario mismatch | BD-0289.3 |
| G-REG-1 stale or non-operative citation | BD-0087.2 |
| G-REG-7 exclusion-as-prohibition rendering | BD-0360 |
| G-ECON-11 `RiskRefusal` cases | BD-0339 |
| The meter endpoint refusing a non-Interlocking principal | BD-0342 |

Every RC number used in the slice exists in the plan with the meaning used: RC-220, RC-307, RC-309, RC-321, RC-323, RC-402, RC-406, RC-415 and RC-621. RC-140 appears only as its tombstone.

## 4. Split decisions

**Outline beads.** Three outline beads were all split, three children each:
- **BD-0368:** classifier, refusal and fixtures.
- **BD-0369:** measurement action, dual-purpose EVSI and fixtures.
- **BD-0289:** types and fork, joint replay, and refusal site.

None was judged atomic.

**Full-detail beads split** (≥ 3 separable deliverables, §45.1):

| Bead | Children | Deliverables |
|---|---|---|
| BD-0147 | 4 | truth-event contract; projection plus G-FA-5 lint; posting map plus `summarize`; metric engine |
| BD-0140 | 3 | types and reconciliation line; C3 estimator; C2 admission |
| BD-0087 | 3 | row types and `operative`; bundle, `resolve` and freshness; clauses, code lists and receipts |
| BD-0277 | 2 | engines; `price_episode` dispatcher |

BD-0277 counts as separable because the engines and the four-producer dispatcher build have distinct test and e2e surfaces and a dispatcher → engine order.

**Kept atomic**

| Bead | Reason |
|---|---|
| BD-0309, BD-0317 | Three jurisdictions' rows share one type, one evaluator and one fixture suite in one crate. Split per jurisdiction only if the operator wants parallel row authoring. |
| BD-0300 | Four modules, but one committed chain with a single step-4 fixture. Splitting would cut the idempotent car-order operation from the shipment it mints. |
| BD-0360 | Two deliverables (the MX profile and `LimitBasis` rendering) in one crate. |
| Gate beads BD-0091, BD-0146, BD-0152 | Atomic: they file records only ("**Split:** not needed"). |

## 5. Conversion conventions (CONVENTIONS.md, applied 2026-11-28)

- **CV-1.** Gate records now use `docs/delivery/gates/<GATE-ID>/<YYYY-MM-DD>-<check-key>.md` in BD-0091, BD-0146, BD-0152 and WP-26.md. Earlier text used `<GATE-ID>.md`.
- **CV-2.** No ADR is referenced in this slice.
- **CV-3.** Every Cab step that states an exit uses exit 0 for success. Expected refusals are captured without hard-coding a different code.
- **CV-4.** BD-0149, BD-0150 and BD-0151 now state the 0/2/3 script exit rule. Other e2e sections state only the runner summary, which is consistent with the rule.
- **CV-5.** No slice file adds an edge to BD-0048 or BD-0049.
- **CV-6.** See §3.3.

## 6. Checker warnings

The final checker run reports 0 errors and 0 warnings. The only warning seen during the work was this file being missing, and writing it resolved that.
