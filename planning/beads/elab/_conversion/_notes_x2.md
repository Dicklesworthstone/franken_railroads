# Conversion notes — author x2

Beads: BDX-0008, BDX-0009, BDX-0011, BDX-0012, BDX-0013, BDX-0014, BDX-0015, BDX-0016, BDX-0023. Manifest: `elab/_conversion/x2.json` (9 new beads, 0 standalone edges, 42 comments CX-x2-01…09, 20…33, 40…48, 60…69).

## Summary

| Bead | WP | ms | type | P | Change from provisional |
|---|---|---|---|---|---|
| BDX-0008 | WP-39 | M2 | task | 1 | none |
| BDX-0009 | WP-39 | M2 | test | 1 | none |
| BDX-0011 | WP-03 | M1 | task | 0 | none (kept M1 inside an M0 WP; reason below) |
| BDX-0012 | WP-03 | M1 | task | 0 | none (scope extended; reason below) |
| BDX-0013 | WP-15 | M2 | task | 1 | **M1 → M2** |
| BDX-0014 | WP-36 | M2 | test | 0 | none |
| BDX-0015 | WP-36 | M2 | task | 1 | none |
| BDX-0016 | WP-36 | M2 | task | 2 | none |
| BDX-0023 | **WP-22** | M1 | task | 0 | WP-27/WP-22 choice settled as WP-22; milestone chosen M1 |

- **Edges.** Every new edge is carried by a bead's `depends_on` or `dependents`. No edge between existing beads is proposed, and none repeats an entry in `rulings_r7c.json`.
- **Milestone order.** No bead depends on a later milestone, and no dependent sits at an earlier one. The latest producers are M2 (BD-0199, BD-0185, BD-0324.3, BD-0324.5, BD-0150, BD-0369). The later dependents are BD-0379 and BD-0243.4 (M4) and BD-0390 (M5).
- **Cycles.** A check over the seed edges, the children (parent → child, plus inherited blockers), the r7c rulings and every `_conversion` manifest finds 0 cycles. That includes 0 through any BDX node.
- **E2E (§45.2).** BDX-0013 has `e2e/gen_three_yard.sh`, BDX-0014 has `e2e/m2_tyc14_kill_yc5.sh` and BDX-0015 has `e2e/m2_ident_separating_offers.sh`. BDX-0008, 0009, 0011, 0012, 0016 and 0023 say "Not applicable" and give a reason (library, type declaration or internal receipt; no Cab verb). Each names the consumer script that exercises it. Under CV-5, the operator adds the e2e edges.
- **RC numbers.** RC-201, RC-321, RC-322, RC-323, RC-522, RC-621, RC-850 and RC-851 were each checked against the plan and cited with the plan's meaning. Every other refusal uses the CV-6 phrasing.
- **Checker.** `python3 -I check_elab.py --conversion` reports "[_conversion] new beads 19: 0 errors, 0 warnings".

## BDX-0011 — `frr-core::service` run-identity values and `TrackEnd`

**WP, milestone and type.** WP-03 and task are kept, and so is M1. WP-03's own milestone is M0, but no M0 bead reads these types, and both dependents (BD-0092, BD-0095) are M1. Both producers (BD-0012, BD-0015) are M0, so M0 would also have been valid. M1 keeps the M0 exit from growing.

**Scope decision.** BDX-0011 takes only the rows of `frr-core::service` that resolve inside `frr-core`: `ServiceRun`, `PlanId`, `ServiceSymbol`, `ServiceDate`, `AssignmentRef`, `OwnerClass`, `WeekTime`, `LocalService` and `IndustryStop`. It also creates the module file and its data-only lint. BD-0095.1 keeps the rest of the module (car phase, placement, mechanical disposition, handoff, border, `BlockTrackAssignment`); CX-x2-04 records this. `HandoffState` stays with BD-0095.1 because `HandoffRefusal::CustomsHeld { hold: CustomsHoldId }` pulls in the border vocabulary. BD-0092 needs only `ServiceRun` and `AssignmentRef`.

**Comments.**
- CX-x2-01 and CX-x2-03 resolve the BD-0092/BD-0095 ordering defect.
- CX-x2-02 retires BD-0092.1's placeholder path.
- CX-x2-04 adjusts BD-0095.1's scope.
- CX-x2-05 (BD-0100.1), CX-x2-06 (BD-0012.1) and CX-x2-07 (BD-0117) record where the shared types now live.

**Plan defects found.**
- `YardId`, `TrackId`, `BlockId` and `LeadId` have no root home, yet `LocalService`, `IndustryStop` and `BlockTrackAssignment` (all `frr-core::service`) name them. §15.3 calls them "the existing `YardId`, `TrackId` and `BlockId`", and §27.8's typed-id table lists `YardId` under `frr-core`. BDX-0011 homes all four in `frr-core::key`. This is a DESIGN choice under the §15.3 root rule, extending the operator's `TrackEnd` ruling.
- `BorderInputBody::FilingReceived.step: CustomsStep` is a `frr-core::service` field, but §35.1 homes `CustomsStep` in `frr-regime`. Likewise, `MechanicalDispositionRecord.rule: LawVersionId` names a regime identity with no root home. `frr-core` cannot import `frr-regime`, so this is left open for BD-0095.1 (CX-x2-04).
- §17.3 declares `TrackEnd` inside the `frr-yard` block. Under the operator's ruling it lives in `frr-core::key`, so the plan text needs an erratum.

**HYPOTHESIS labels added.**
- `ServiceRun.section` is the section number of a symbol on a date, with 0 for the scheduled run.
- The opaque ids are `u32` newtypes.
- `AssignmentRef` is `{ id: AssignmentId(u32), version: u32 }`.
- In `LocalService.days`, bit 0 is Monday and bit 7 is rejected.
- `IndustryStop.window` imposes no order between its endpoints, so a window that wraps the week is legal data.

## BDX-0013 — `gen:three-yard/v1` world card and seal

**WP, milestone and type.** WP-15 and task are kept. **The milestone moves from M1 to M2.** The only consumer, BD-0216.2, is M2 (GATE-PLAN-5 is an M2 gate). The sibling family beads BD-0291 and BD-0321 are WP-15 M2 beads, and WP-15's milestone string allows M2. All producers (BD-0082, BD-0328, BD-0330) are M1 or earlier.

**Dependent.** BD-0216.2, the T-PLAN-1 part 2 runner (parent BD-0216); no other elaborated bead runs T-PLAN-1 part 2. CX-x2-08 gives BD-0216.2 the hand-off, and CX-x2-09 voids BD-0216's missing-world-card HYPOTHESIS.

**Plan defect.** `WorldUse` has no variant for a sealed design study, such as T-PLAN-1's decision test on held-out seeds. The family declares `[Discovery]` and keeps the held-out lane as an evaluator-held sealed seed set (HYPOTHESIS).

**HYPOTHESIS labels added.**
- The family name `gen:three-yard/v1`, read as a later family version of `gen:shortline/v1`.
- The topology: W–S1–M–S2–E, with S1 and S2 each about 100 km with 3 sidings, and the interchange at E.
- W and E use `fx-flat-1`. M has 4 classification tracks and 1 lead.
- About 12 customers.
- Pool boards at W and E, with a power roster sized so that power never binds.
- The profile card `profile:three-yard-synthetic/v1`.
- The knee-rule thresholds: ≥ 1.10 for the hub routing and ≤ 0.70 for the reference routing.
- The `near-knee` band [0.85, 1.00).
- The outage bands: 6–12 h on a subdivision and 2–4 h on M's lead.
- The overload-trace numbers: 120 s per car, 150 cars, cutoff 10:00, capacity 120, 60 pre-blocked cars (so 90 pass through M), handlings 150 vs 210.
- The inherited hazard card.
- The trace-sheet path `fixtures/gen/three-yard/overload-trace.toml`.
- The e2e name `e2e/gen_three_yard.sh`.
- Two CV-6 refusals without a code: a held-out run without the GATE-GEN-SEAL citation, and a held-out address requested before the seed commitment.

## BDX-0012 and BDX-0023

### WP, milestone and type decisions
- **BDX-0012** keeps WP-03, M1 and task.
  - Producers: BD-0012 and BD-0013, both M0.
  - Dependents: BD-0069, BD-0122, BD-0135, BD-0149, BD-0150 and BD-0342 at M1; BD-0368 and BD-0369 at M2; BD-0390 at M5.
  - No M0 bead needs these types, so the bead sits at M1 inside an M0 WP.
- **BDX-0023** goes to **WP-22** (Train Sheet v1, the `frr-kernel` owner) at M1, as a task. §15.18 is the kernel's interface, and the increments are staged in the kernel's `EventTxn`. WP-27 (Paymaster ledger) has no role in hazard exposure.
  - Producers: BD-0110 and BD-0112 (M1), and BD-0065.1 (M0).
  - Consumers: BD-0135 and BD-0111, both M1.
- **Child keys.** BD-0135.3 and BD-0135.6 are not in `id_map_r7.json`, so the dependents and comments target the parent BD-0135 and name the child in their text.

### Plan and cross-slice defects
1. **The D-4 list was partly stale.** BD-0012.1 (M0) already declares `DecisionCardRef { id: DecisionId, digest: Blake3 }`, `DecisionId`, `AltId` and `PairedRunRef` in `frr-core::key`. BDX-0012 imports them and does not redeclare them. BD-0136's scope also lists `PairedRunRef` and the other terminal references as its own `frr-core::key` declarations, which would create a duplicate nominal type. CX-x2-26 resolves this.
2. **BDX-0012's scope is extended** past the operator's list to the rest of §35.1's I5 `frr-core` set:
   - `ReviewerPolicy` and `ReviewSelection`, because `ReviewerPolicyRef` is their digest;
   - `EligibilityRef`, `VolumeBand`, `ExposureRegime` and `StandingBasis`, because BD-0122 (M1) imports them from `frr-core` and no bead declares them;
   - the supporting types `KeyId`, `CapRowId`, `SigAlg`, `Signature`, `ArtifactDigest` and `RoleRef`, which `ExposureBoundReceipt`, `ExposureRegime` and `ReviewerPolicy` need and which no elaborated bead declares. Their ownership is HYPOTHESIS, under an import-if-present rule.

   `PairedAmounts` and `DiagnosticStatus` stay out of scope with BD-0136 (as instructed), and `RegretAttribution` and `RegretChannel` stay with BD-0390.1.
3. **The home of `RoleRef`.** The §28.7 types table homes `RoleRef` at §29 (`frr-authz`), yet `ReviewerPolicy` and `SignoffRequirement` (both `frr-core`) hold it, which would need an upward edge. BDX-0012 declares it in `frr-core::key` (HYPOTHESIS). This needs a §35.1 erratum.
4. **`ExposureBasis` name collision.** §15.18's `ExposureBasis { DurationMs, DistanceMm, Occurrence }` (`frr-kernel`) and §29.6's `ExposureBasis { FloorBounded, AgentComputed, MeterBounded(ExposureClaimKind) }` (`frr-authz`) are different types with the same name. The §44.4 rule 16 type lint must key on the full path.
5. **`PromotionScope` home conflict.** BD-0257 says it is a `frr-core` type, while BD-0050 and BD-0320 say `frr-arena`, and §35.1 does not list it. This is outside x2's scope and is only flagged.
6. **`HazardSourceRef` is undefined** in the plan. BDX-0023 uses `{ card: Blake3, index: u16 }` (HYPOTHESIS).
7. **`span: (EventKey, EventKey)` cannot express a split between two events,** and both elapsed-duty bin crossings and registered window boundaries need one. BDX-0023 adds an `ExposureRecord { seq, at, inc }` wrapper that carries the exact bounds of each piece (HYPOTHESIS).
8. **`ExposureOccurrence { event, kind }` is not unique** when one committed event yields two occurrences of the same kind, such as two grade crossings in one movement event. HYPOTHESIS: the kernel commits one event per crossing passage, and world load refuses a binning that registers `CrossingPassage` for a tier that aggregates crossings.
9. **No bead owns the "versioned card compiler"** of §14.3 and §28.3, which seals the bins and `q`. BDX-0023 only projects its output.
10. **A derived `Ord` on `ExposureClaimKind` would invert §29.7's "kind at least the claim",** because declaration order puts `DeterministicBound` first. BDX-0012 forbids derived orderings on both claim enums (test 9), and CX-x2-24 tells BD-0122 to compare explicitly.
11. **Some `frr-core` scalars may be unowned.** Several round-6 I5 scalars, such as `TokenBudget` and `AccessClass`, have no declaring bead in A-substrate's elaboration. Not every slice was checked, and these are outside this assignment.

### HYPOTHESIS labels added
**BDX-0012**
- The module names `frr-core::decision`, `::exposure` and `::sig`.
- `reviewers` is canonically sorted and de-duplicated.
- The `signing_bytes` and `receipt_ref` encodings.
- The decode checks: `horizon.0 < horizon.1`; one currency for both bounds; parallel `cap_rows` and `caps`; `VolumeBand` lo ≤ hi; the `Sampled` share in (0, 1]; Shapley `approx_bound` is `None` exactly when `exact`.
- The ownership of the supporting types, including `RoleRef` in `frr-core`.
- The illustrative fixture amounts.

**BDX-0023**
- The module name `frr-kernel::exposure`.
- The shapes of `HazardSourceRef`, `ExposureBinning`, `SourceBinning`, `BasisKind`, `SubjectKind`, `CovariateDriver`, `ExposureRecord`, `ExposureCoverage` and `ExposureStream`.
- The mapping of subjects and units, including the off-train crew unit.
- The split points at elapsed-duty bin crossings and window boundaries.
- The floor-and-remainder rule for distance cuts.
- The mixed-radix bin index.
- The path `registries/hazard_covariates.toml`.
- One committed event per crossing passage.
- The 10 h bin edge in F3, and the illustrative values in F1–F8.

**CV-6 refusal without a code.** BDX-0023's world-load binding refusal covers three cases: a card-digest mismatch, an unknown `CovariateId`, and a tier that aggregates crossings while the binning registers `CrossingPassage`.

**Comments.**
- BDX-0012: CX-x2-20…29.
- BDX-0023: CX-x2-30 (BD-0110), CX-x2-31 (BD-0135.6), CX-x2-32 (BD-0111.1) and CX-x2-33 (BD-0065).

## BDX-0008 and BDX-0009 (J-commercial2 defect 2 and §2)

### WP, milestone and type choices
- **BDX-0008: WP-39, M2, task, P1**, as provisioned.
  - Producers: BD-0087, BD-0136 and BD-0147 (M1), and BD-0199 (M2).
  - Dependents: BD-0200.2, BD-0200.4, BD-0201.1 and BD-0283.1, all M2.
  - OPEN-REG-7 is due at M2 ("GATE-DEC-2 abandonment card").
- **BDX-0009: WP-39, M2, test, P1**, as provisioned. §25.12 says "When: M2".
  - Producers: BD-0328 and BD-0330 (M0–M1), and BD-0199 (M2).
  - Dependent: BD-0202.1 (M2), the J bead that reads T-ECON-5 for KILL-CAP-1.
- **BD-0199.5 is deliberately not a dependent of BDX-0009.** BDX-0009 needs BD-0199's oracle, and BD-0199 closes only after BD-0199.5, so that edge would form a cycle. BD-0199.5 reads the receipt at run time (CX-x2-41), and BD-0202.1 carries the gating edge.

### Plan defects found
1. **No bead registers the branch-exit regime rows:**
   - US: 49 U.S.C. §§10903–10904, 16 U.S.C. §1247(d), and 49 CFR 1152.27, 1152.29 and 1152.50;
   - Canada: CTA ss.141–146.1 and Schedule I;
   - Mexico: LRSF arts. 11, 14, 18, 20 and 21.

   No bead owns the §26.6–26.7 dated branch-rights state machine either; BD-0087 provides only the register types. BDX-0008 takes both.
2. **BDX-0008 spans two crates,** `frr-regime::branch` and `frr-capital::branch`. Under §45.1, a full-detail bead that spans more than one crate should split. The operator may split it into three children: .1 the regime rows and the state machine; .2 the LSM valuation and the hand-offs; .3 the fixtures and mutants. It is written as one bead because the BDX ID scheme assigns no child keys.
3. **`BranchAction` is never declared as a type.** Its variants appear only in a comment on `BranchLineOption.actions`, and `BranchLineOption`, `LsmResult` and `BranchAction` are all missing from §35's `frr-capital` type list.
4. **The meaning of `LsmResult`'s fields is undefined.** The plan does not say which action `static_npv` refers to, or what baseline `option_value` is measured against. BDX-0008 adopts the following reading (DESIGN, HYPOTHESIS):
   - `static_npv` is the best committed-now action;
   - `prospect_option` is that action's prospect cash;
   - `option_value` is the scored policy value minus both, signed;
   - `per_action` holds one `LsmResult` per action.
5. **"Normalized interaction" has no formula.** Three quantities sit close to it: §25.12's "normalized interaction", GATE-CAP-2's "% of combined value", and App. E.5's "absolute normalized interaction (|I| below τ)". §25.5 adds a fourth by applying τ to volume-weighted flow overlap. BDX-0009 registers |I| / max(|V(A)|+|V(B)|, |V(A∪B)|, m). BD-0199.3 and BD-0202.1 should use the same normalizer.
6. **KILL-CAP-1's per-class population is undefined.** It could mean pairs within D or any pair touching D. BDX-0009 uses the conservative reading: any pair with a member in D.
7. **No bead owns T-ECON-14** (the branch hindcast, M3, deferred). This is flagged only; it is outside BDX-0008's scope.
8. **GB-CAP-1's substitute example gives I = −$20.3M but not S2's single value.** BDX-0009's known answer assumes S2 = S1.

### HYPOTHESIS labels added
**BDX-0008**
- Paths and names: the module paths `frr-regime::branch` and `frr-capital::branch`; the types `BranchRightsState`, `PermittedStep`, `StepStatus`, `BranchStep` and `BranchValuationReceipt`; the fixture paths `frr-capital/tests/fixtures/gb_cap_3.toml` and `frr-regime/tests/branch_state.rs`.
- Method: the reading of `LsmResult`'s fields; the basis functions; the rule for the feasible adaptive baseline.
- Fixture values: the two-stage exercise fixture's numbers (13.8, 3.8, 14.4 and 11.4; arithmetic checked) and the escrow example's scrap price.
- The buyer's operating value is left unmodelled.

**BDX-0009**
- Names and paths: the study path `frr-capital/studies/t_econ_5`, the world family `gen:capital-corridor/v1`, the registration path and the receipt type names.
- Design:
  - k = 10 candidates per corridor, giving 66 portfolios per corridor and 660 in all;
  - the normalizer and its floor m;
  - nearest-rank quantiles;
  - the any-member class population;
  - the per-pair upper-bound rule for criterion (a);
  - the plant-recovery rule.
- Fixture value: S2 = S1.

Every refusal named without a code uses the CV-6 phrasing.

### Unsettled
- The operator may prefer to file BDX-0008's Rule Book part under WP-40 (`frr-regime` M2 work) rather than WP-39. It stays in WP-39 because OPEN-REG-7's owner is "Rule Book + AFE" and its consumer is the WP-39 abandonment card.
- Neither bead ships an e2e script. CX-x2-46 adds a GB-CAP-3 branch-card step to BD-0200.5's script instead.

**Comments.** CX-x2-40…48. CX-x2-48 updates WP-39's risk list.

## BDX-0014, BDX-0015 and BDX-0016 (E-yardcheck defects 1, 2 and 4)

### WP, milestone, type and priority
- **BDX-0014: WP-36, M2, test, P0**, as provisioned. The producers BD-0185 and BD-0324.3 and the dependents BD-0189 and BD-0224 are all M2. It is P0 because it now blocks the P0 gate bead BD-0189.
- **BDX-0015: WP-36, M2, task, P1**, as provisioned.
  - Producers: BD-0150, BD-0153, BD-0369 and BDX-0012 (M1).
  - Dependents: BD-0288 (M2) and BD-0379 (M4).
  - The plan puts step 6 in WP-36, although the code lives in `frr-recon::ident`.
- **BDX-0016: WP-36, M2, task, P2**, as provisioned.
  - It stays a task, not a test: its output is a preparation receipt, not a gate.
  - Producer: BD-0324.5 (M2). Dependent: BD-0243.4 (M4).
  - It is P2 because its only consumer is at M4.

### Plan defects found
1. **No bead files KILL-YC-5.** The §40.3 row reads "M2 | — | HOLD". The fix is to name BDX-0014 as its filer.
2. **Step 6 relies on M4 types.** §21.4 step 6 says each offer "is a D8 §27 `MeasurementAction`" valued on a §27.8 `BeliefObject`. Both types land only at M4 (BD-0379, BD-0378), yet step 6 runs at M2. The adopted reading (DESIGN) is that at M2 the offer is a §24.3 `InformationOption` with `measurement = Some(MeasurementCost)`, valued on §24.5's weighting bases. BD-0379 re-expresses the offers at M4 (CX-x2-64).
3. **`MeasurementStudyRef` is undefined.** It is read as the content address of BD-0150's study receipt (HYPOTHESIS).
4. **A `recon` → `decide` Cargo edge could form a cycle** (§35.2). BDX-0015 therefore values offers in the trusted study-driver composition, as BD-0162 does for its certificate.
5. **T-YC-14 is unordered against BD-0185 and BD-0189.** The adopted order is BD-0185 → BDX-0014 → BD-0189. When the kill fires, BDX-0014 refits the affected regimes under a new `FitManifestRef` before BD-0189 scores.
6. **T-YC-14's test parameters are undefined:** the neighbour-skill metric, the tie rule, the per-unit reference floor, the meaning of "affected regimes" and the ordinal band edges. All are labelled HYPOTHESIS, to be frozen under OPEN-YC-8.
7. **T-YC-14 has no reference roster.** Most EIS counts sit in GATE-YC-HOLD-02's sealed roster, so BDX-0014 imposes the §11.3 disjointness and aggregate-only rule. The run may come out `NotRun` underpowered.
8. **No bead covers OPEN-YC-6's Canadian half.** Inspecting a candidate Canadian density source has no owner, and the TC GCI part aliases OPEN-SRC-5. BDX-0016 leaves this out of scope, and an operator ruling is needed.
9. **Coverage rounding in BD-0243.4.** Comparing eligibility on the floored `coverage_milli` would misclassify 70.04%. CX-x2-65 asks for the exact test 10·od > 7·in_scope.
10. **Movement perimeters must match.** ATTRAPI net tonnes sum local and *remitido* movements, while tonne-km sums all movement types. BDX-0016 records both perimeters (DESIGN).

### HYPOTHESIS labels added
**BDX-0014**
- The neighbour set and the point prediction.
- The baseline, taken without copy deduplication.
- The MALE loss and its tie rule, failing closed.
- The per-unit floor of 3 references.
- The roster floor of 20 + 20.
- The meaning of "affected regime": 5K_r ≥ 3N_r for each regime tag.
- Band edges at 0, 1, 5, 15 and 30 trains/day.
- The e2e verb `eval.ledger`.
- The candidate reference sources.

**BDX-0015**
- `MeasurementStudyRef`.
- `SeparatingCatalog`.
- The worked fixture values.
- The second elicited law.
- The e2e verbs `eval.ledger` and `card.voi`.

**BDX-0016**
- All synthetic fixture numbers.
- That the O-D CSV carries operator and movement-type columns.
- The registered M2 window.

### CV-6 refusals without a code
- **BDX-0014.** Five refusals have no code:
  - a per-target read of a sealed holdout target;
  - a reference read before the commitment;
  - a roster edit after commitment (conflict, exit 6);
  - a continuous Form 71 count request on an affected regime after the kill;
  - a BD-0189 scoring citation of the pre-kill `FitManifestRef`.
- **BDX-0015.** A valued request on an `Unresolved` report.

### Edges deliberately not proposed
- **BD-0220 → BDX-0014.** It would couple WP-36's gate path to WP-44's test bead. BDX-0014 cites BD-0220's receipt when it is filed.
- **BDX-0015 → BD-0274.** GATE-YC-PARTNER is a dated disposition that reads its inputs at its cutoff.
- **BDX-0016 → BD-0224.** OPEN-YC-6 is an OPEN item, not an M2 gate.

**Comments.** CX-x2-60…69, which include the WP-36 and WP-55 risk updates.
