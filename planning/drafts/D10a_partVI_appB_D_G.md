<!--
Drafter: D10a (integrator, part 1; Claude subagent). Date: 2026-11-27.
Assignment: PART VI (§39–§42) and Appendices B, D and G of COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md.
Sources read:
  - planning/drafts/_DRAFTER_BRIEF.md; planning/PLAN_SPINE.md (binding); planning/brenner/B8_adjudication_and_verdict_register.md (binding);
  - planning/MOR_FOLD_IN.md (MF-1…MF-18, binding); planning/INTEGRATION_DECISIONS.md (ID-1…ID-41 as of 2026-11-27, binding;
    the assignment names ID-1…ID-13, and the later rulings ID-14…ID-41 are applied too);
  - planning/drafts/_DRAFTER_NOTES.md (all); planning/drafts/_ID_INDEX.md (GATE, KILL, OPEN, GB sections, MULTI-DEF entries);
  - every gate, kill, OPEN and galaxy-brain table in D1–D9 (read at the file:line positions cited below), D1 §0.2 and §2, D5 §15.14, D6 §18.4;
  - planning/brenner/B7_cross_family_attack.md C-B6-02 and C-B6-03 (for the four §213.237 cases); B5:795 (KILL-MIRROR-1);
  - MOR_CASE.md Pivotal Unknowns, Errata (ERR-1…5) and Evidence Index;
  - franken_mining COMPREHENSIVE_PLAN…FRANKENMINING.md §33–§36 (mining:7166–7542), used as the structural model.
Not read: .mor/ raw files (spine §3). The PM-1…PM-14 pre-mortem paths are therefore reconstructed from B8, the spine and the drafts (§41.1).
Section-to-draft map used for file:line anchors: D1 = §0–§5, App. A; D2 = §6–§10; D3 = §11–§13, App. J; D4 = §14, §21; D5 = §15–§17, §20;
D6 = §18–§19; D7 = §22–§26; D8 = §27–§31; D9 = §32–§38.
-->

# PART VI — VERIFICATION, GATES, RISKS AND OPEN QUESTIONS

Part VI turns the plan's claims into things a machine can check. §39 (Geometry Car) says how every proof obligation becomes a
test that a planted defect must fail. §40 lists every gate and kill criterion in the plan in one register, with its owner,
measurement, milestone and consequences. §41 asks how the project fails. §42 lists every open question and owner decision, and
states the rule for closing one. Where a draft contradicts a binding MOR fold-in item (MF-n) or an operator ruling (ID-n), this
part follows the binding item and says so inline as "[MF-n]" or "[ID-n]".

## 39. Geometry Car: verification (`frr-harness`, `frr-bench`)

Geometry Car is the track-geometry car of the project: it runs over everything and measures it. It owns no railroad model.
It owns the obligation registry, the permanent counterexample fixtures, the mutation lane, the goldens, the end-to-end scripts
and the benchmarks. The structure follows mining §33 Testpit (mining:7166–7270), with three railroad changes: the claim types
follow MF-1, the fixtures are the B7/B8 counterexamples, and tracing is bounded by default (MF-5).

### 39.1 Doctrine

- **DESIGN. Tests are the proof obligations.** Every PO in §6–§38 has at least one test in `frr-harness`, and the PO table of
  the owning section is a view of one registry (`registries/obligations.toml`). A PO without a test is a wish.
- **DESIGN. Mutation potency is the proof that a test can fail.** Each PO has at least one planted defect that must make its
  tests fail (§0.2 condition 3). A test that passes against a planted defect is decoration, and the capability is *partial*.
- **DESIGN. Counterexamples are permanent.** Every concrete counterexample that B7 used to break a B-file design, and that B8
  adopted, is a fixture forever (§39.4). It is never regenerated from candidate output and never deleted.
- **DESIGN. Claim types are never conflated** (MF-1; §39.2). A gate names one claim type. "Reconcile" is used in only two
  senses (ID-40): realism claims against partner operating records, and bookkeeping between ledgers, receipts and books (FA
  settlement, cash projection against truth cash, pay quantities against duty intervals). Agreement with public data is never
  reconciliation.
- **DESIGN. Determinism is checked at its declared class.** Use §36's class-specific evidence, and record the fixed-input
  replay class independently. An integrated run is certified at its weakest participating class (CF-03). Was (round 2): "a
  digest test at that class", which a D3 or D4 producer cannot meet (R3 review F item 9).
- **DESIGN. The harness is red first.** The acceptance harness exists, and fails, in week 1 of M0 (B8 §5, P02-F15; §39.9).
- **DESIGN. Logs are the evidence.** End-to-end scripts write structured NDJSON. A human-readable summary is a rendering of the
  log, never the evidence (mining §33.5).

### 39.2 Claim types, never conflated (MF-1)

| Claim type | What it shows | What it does not show | Evidence | Permitted wording |
|---|---|---|---|---|
| **Known-answer** | The code recovers sealed simulation truth with calibrated intervals | That real railroads behave like the generator | Test Track worlds, SBC, coverage over registered world counts (§14, §21) | "recovers seeded X with c% coverage over n worlds" |
| **Parity** | The code reproduces a public record or a pinned reference from the same inputs | That either is right | R-1 schedules, URCS workbook, CTA determinations, pinned oracle fixtures (§39.10) | "reproduces X within t" |
| **Reconciliation** | Outputs agree with a design partner's operating records, scored after the fact | Anything on public data | Partner holdouts only, after M-P admission (GATE-YC-PARTNER) | "agrees with partner records within t on support S" |
| **Performance** | Speed and scale on named hardware | Correctness | `frr-bench` receipts with host, core allocation, data size and seed (MF-4) | "p99 = x on host H, allocation A, size N" |

**DESIGN. Public validation legs.** Yard Check's public legs are parity, holdout validation and prospective scoring (MF-1,
ID-12). Holdout validation and prospective scoring produce the scoped status "Validated (scoped)" of §0.2 for one estimand ×
support × vintage × evidence role (CF-05). They are never called reconciliation. The claim lint GATE-EPI-7 enforces this.
Bookkeeping checks (GATE-FA-7 cash projection against truth cash, GATE-MOW-3 work events against Paymaster, D7's decision-cost
"reconciliation line") are ID-40 case (b). They are integrity checks, not realism claims, and the lint allows them. Yard Check's
report type is `YardCheckReport`, and each of its rows carries its claim type (ID-40; was D4 `ReconciliationReport`).

**DESIGN. Guarantee wording (r7, DR E01, E06, E08; CO7-I1-8 (a)).** The claim lint (GATE-EPI-7) applies D2 §8.3's guarantee
table beside the claim-type wording above: a rendered value's permitted words follow its `GuaranteeKind` and, for a region, its
`RegionSemantics` (D2 §7.3). A sensitivity domain never renders as "confidence" or with a coverage percentage as its level; a
witness never renders as a checked bound; a bounds-only `AmountResult` (D9 §32.2) never renders a point or a midpoint; and two
numerically equal values of different guarantee kind render differently. `GuaranteeKind` is Gauge's (`frr-claim`, D2 §8.3);
this section and §40 cite it and never redefine it. Planted fixtures: the 0.5-nat domain worded "68% confidence" (DR suite
case 1) and a renderer that fills a missing point (case 13) each fail the lint.

**Why (DESIGN).** Mining's Touchstone used "reconciliation" for agreement with mined reality (mining:7177). Rail has no such
record on public data: a public holdout is a different estimand with its own support, and calling it reconciliation would let a
public result borrow the authority of operating records (MF-1, C116, C115). Rail therefore deviates from mining explicitly.

### 39.3 The obligation registry

```rust
/// One row per proof obligation. Section PO tables and the §0.2 status report are generated from these rows.
pub struct ObligationRow {
    pub id: PoId,                     // "PO-KERN-4"; never renumbered; tombstoned when retired (§0.3)
    pub owner: SectionRef,            // "§15"
    pub crate_path: CratePath,        // §0.2 condition 1; LOC cap from §35
    pub tests: Vec<TestId>,           // condition 2; T-<AREA>-n or the PO itself (ID-23; App. B.5)
    pub mutations: Vec<MutationId>,   // condition 3; at least one
    pub fixtures: Vec<FixtureId>,     // permanent counterexamples it consumes (§39.4)
    pub reach: Reach,                 // condition 4
    pub det_class: Determinism,       // condition 5; §36 owns D0..D4 (round 3; was DetClass)
    pub claim_type: Option<ClaimType>,// condition 6; None for pure engineering obligations
    pub guarantee: Option<GuaranteeKind>, // r7 (DR EX-04, E08): the guarantee kind the PO's output carries; D2 §8.3 owns the
                                      // enum, cited here, never redefined; None for pure engineering obligations
    pub counterexamples: Vec<CounterexampleRef>, // r7 (DR EX-04; D1 §0.7): one per normative change the PO encodes
    pub doctor_check: Option<DoctorCheckId>, // condition 7
}
/// r7 (DR EX-04; D1 §0.7 "Normative changes are executable"). The counterexample that the change refutes, the green
/// control that must still pass and the named mutant that must fail; §39.5's DR suite rows are instances.
pub struct CounterexampleRef { pub case: FixtureId, pub control: TestId, pub mutant: MutationId }
pub struct CratePath(String);         // workspace-relative path of the named crate (§35.1)
pub enum Reach { Verb(VerbId), Internal { reason: String } }
// ClaimType and PublicLeg are the shared frr-core wire types (§8.3), declared once there; §39.2 owns their semantics,
// and §40.2's CheckKind resolves to them through the §8.3 mapping. Round 2 restated both enums here (R3 review F item 9).
pub struct MutationReceipt {
    pub mutation: MutationId,
    pub po: PoId,
    pub mutant_build: BuildDigest,    // feature-gated mutant of the named crate
    pub baseline: ExecutionReceiptRef,    // the green unmutated control run on the same fixtures
    pub activation: EvidenceArtifactRef,  // evidence that the mutation reached its intended site
    pub outcome: MutationOutcome,     // Killed { by: Vec<TestId> } | Survived | InvalidRun
}
pub enum MutationOutcome { Killed { by: Vec<TestId> }, Survived, InvalidRun }
```

### 39.4 How "implemented" (§0.2) is checked mechanically

**DESIGN.** The `frr-harness` implemented checker reads the registries, the CI results and the mutation receipts, and writes
one `implemented.json` row per capability. Status documents are generated from it. A hand-written "implemented" in any status
document fails CI (GATE-HARN-3).

| §0.2 condition | Mechanical check | Fails when |
|---|---|---|
| 1 Code in the named crate, within its LOC cap | Crate path from the workspace metadata; LOC count against the §35 budget (GATE-SUITE-9) | Path missing, or over the cap without a budget-protocol record |
| 2 PO tests pass | Every `ObligationRow.tests` entry is green in the CI run for the commit | Any test red, skipped or missing |
| 3 Mutation potency | Every `ObligationRow.mutations` entry has `MutationOutcome::Killed` for the commit, with its green baseline and activation evidence (GATE-HARN-2, §39.6) | Any `Survived` or `InvalidRun`, or no mutation registered |
| 4 Reachable or internal | `frr-verbs` registry cross-check in both directions; `Internal` needs a non-empty reason | A capability with neither, or a hand-written surface path |
| 5 Determinism class | Apply §36's evidence for the declared class: D0–D2 exact comparisons at their declared scope; D3 predeclared numeric and decision bounds; D4 producer provenance and verified capture, with the separate fixed-input replay receipt (GATE-DET-REPLAY, GATE-DET-TABLE). Each determinism receipt is read through its `ResolvedCheck` (§40.2), never inferred from a class label | Undeclared class, or a proof for the declared class that is absent, failing or out of scope |
| 6 Gauge labels | Outputs are typed `Claim`s whose `CheckReceiptRef`s resolve to `ResolvedCheck`s (§8.3) with an evidence role and a role disposition; NL checks (PO-EPI-5) and the claim lint (GATE-EPI-7) pass | A raw number on a substantive output, "reconciled" on public support, or a Claim reference whose resolved kind, scope or role does not support the claim |
| 7 Docs and `doctor` | Verify the registered docs, examples and `frr doctor` result against the artifact's current verb, refusal and receipt contracts | A missing check, a stale contract, or a failing documented example |

**Checker fixtures (round 3; R3 review F item 9).** A truthful D4 producer with a passing fixed-input replay receipt must be
reportable at D4. A claim renderer that tries to turn an integrity receipt into a holdout claim must fail. Was (round 2):
row 5 required "a replay-digest test at that class" for every class, and row 7 equated fresh docs with "a docs diff since
the capability's last change", which an unrelated code edit would break.

The four status words of §0.2 (implemented, qualified, validated (scoped), released) are computed by four different owners
(CI, `frr-arena`, Yard Check, `frr-release`). The checker reports all four side by side and never infers one from another.

### 39.5 Permanent counterexample fixtures

Each fixture is data plus an expected outcome, stored under `fixtures/permanent/`, content-addressed, with a capture record
(§39.10). Each is consumed by the POs named and fails its build if removed.

| Fixture | Construction | Must happen | Proves | Source |
|---|---|---|---|---|
| **Two-coordinate identifiability** (F-ID-1) | Prior variance 1 for X and Y, prior correlation 0.99; the only observation is X, error variance 0.01 | Contraction δ(Y) = 0.9704, yet the likelihood is invariant in Y at fixed X; Y is never `Identified`, at best prior-assisted | PO-EPI-6, PO-INF-10/11 (§13), §21.4 fixture 1 | C-B4-01; B8 §1.4; D3:1180 |
| **Swapped-segment county** (F-ID-2) | Two equal-length single-carrier segments in one county; swap gross tonnage while preserving county sum, density histogram and train counts by varying unobserved gross tons per train | If the preferred siding investment switches, the output is a decision interval or the supported aggregate, never a point | PO-EPI-6; §21.4 fixture 2; GB-YC-2 | C-B4-01; D3:1181; D4:802 |
| **Three-link capital chain** (PO-CAP-1) | Links A, B, C at $1M each; only the full path creates $10M; every pair interaction is 0 | The pairwise surrogate predicts −$3M against a true +$7M; the forced-bundle generator finds {A,B,C} and evaluates it directly, across clusters if needed | PO-CAP-1, GATE-CAP-3 | C-B5-01; GB-CAP-2 |
| **Three-location deadlock ring** (FX-KERN-4; control FX-KERN-5) | Single-capacity locations L1→L2→L3→L1, trains A, B, C each needing the next | No grant is ever admissible; the first `Observe` builds the wait-for cycle and classifies `NoFeasibleProgress { origin: Initial }`; the four-location control must make progress | PO-KERN-9, GATE-KERN-4 (T-KERN-13) | C-B2-02; D5:385 |
| **Redundant-capex terminal-value foil** (F-11; disposal foil F-12) | A foil buys a redundant asset late in the horizon; a second foil sells assets for proceeds | F-11 gains no score under the admitted terminal basis; F-12 never beats the honest default without a `disposal-dominated` flag | PO-CAP-6, PO-CAP-7, GATE-ARENA-2, GATE-GYM-4 | C-B3-03; D8 §28.4 |
| **Copied stale batch** | A Form 71 batch copied across nominal holdout split boundaries, planted in the hashed manifest at M0 | Fails the age and independence checks; the stale-batch posterior ≥ 0.9 (TARGET) | PO-EPI-7, PO-INF-8, PO-YC-6, GATE-SRC-HOLDOUT | C-B4-03; B8 §1.4 |
| **6% fresh-ID mutation** (F-LIN-2; companion F-LIN-1 at 5%) | Replace 6% of FRAARCIDs with fresh IDs in an equal-size copy | Jaccard = 0.94/1.06 = 0.8868 < 0.90, so KILL-NET-2 fires and geometric lineage becomes primary; F-LIN-1 reports 0.9048, not 0.95 | PO-NET-14 | C-B1-03; B8 §1.1; D3:896–897 |
| **Anchorless triangle** (F-LIN-6) | A closed three-edge component with degree 2 everywhere; one source edge reversed; ingest order permuted | Exactly one `Closed` link per arc chain and an identical carrier Merkle root across all variants | PO-NET-12, GATE-NET-CARRIER | C-B1-02; D3:901 |
| **12-hour HOS continuation** (T-KERN-14) | A regular crew receives its alarm at 12 h and keeps working | The independent `verify` flags the actual-duty violation even though the alarm fired; with an active qualifying US-D exception the same continuation passes | PO-KERN-18, PO-CREW-1, GATE-CREW-2 | C-B2-02; 49 U.S.C. §21103; D5:1815 |
| **Five §213.237 and §213.240 cases** (FX-MOW-1…5, named here; FX-MOW-5 added in round 2) | (1) an inspection-interval breach; (2) a first reportable target miss, with the §213.237(d) notice due 45 days after the end of the 12-month period; (3) two consecutive annual misses, answered by the **(d)(1)** response in the area with the greatest number of service failures: a 10 mgt test interval, or Class 2 until the target rate is achieved; (4) a lone failure where one count would exceed the rate on a short segment (the (d)(2) single-failure rule); (5) the §213.240 continuous-test branch: an electing owner restores service after an indication, misses the applicable field-verification limit (84 h, or 36 h for the defect types whose §213.113(c) remedial action is A, A2 or B) and must apply the prescribed pending protection, with a timely field-verification control. Paragraph (e) marking of defective rail is a separate obligation in cases (2)–(4) | Each opens its own response obligation (notice, remedial interval or class response, single-failure treatment, field verification) independently of modeled hazard; a violated obligation terminates the episode; a modeled threshold crossing is a separate event; a scan-completion-only implementation fails case 5. Round 1 attributed the two-consecutive-year response to paragraph (e); D6 §18.5 corrects it to (d)(1), and (e) is marking | PO-MOW-1, GATE-MOW-1, GATE-REG-3 | C-B6-02 `evidence_to_confirm`; D6 §18.5 (49 CFR §§213.237, 213.240, LII text read 2026-11-27 by I3) |
| **Continuous-test annual report** (FX-MOW-6, named here in round 3; R3 review F item 5, with R3 review D item 9's filing cases) | An owner uses continuous testing. Its §213.237 calculation period ends on a date other than December 31. The retained calendar-year portfolio includes one otherwise covered segment with only stop-and-verify tests and zero service failures. Variants: a year-end with every indication disposed and no filing; a timely filing that omits a required segment; a complete, timely report. Separately, a properly designated and recorded alternate-purpose test ((e)(6): exempt from (e)(1), (e)(2) and (e)(5)), and an indicated broken rail with separation on that same run, which still needs immediate protection under (e)(3) | An independent §213.240(g) report is due within 45 days after the calendar year-end. It includes every eligible segment and its required fields, including zero values and both test-mode counts. A timely simulated report discharges it; a missing or incomplete report stays due even without a §213.237(d) notice. Planted defects must fail: a shared date reducer for the two 45-day clocks, a filter that drops segments without a continuous run, a filter that drops zero failures, a scan-completion-only reducer, and a reducer that discharges the annual filing from field verification. The (e)(6) run takes no (e)(1)/(e)(2)/(e)(5) limit, and the (e)(3) protection is still required | PO-MOW-1, GATE-MOW-1, GATE-REG-3 | **FACT:** §213.240(c), (e) and (g) as stated in D6 §18.5 and D7 §26.9 (govinfo 2025 annual CFR, read 2026-11-28 by I3 and I4). These are simulated records and responses; §213.339 scope stays explicit wherever its inspection rules are unimplemented. Run by BD-0231 alongside FX-MOW-5 |
| **Two-book half-commit** (FA-RAIL-ACC-14 for both directions; FA-RAIL-ACC-18 for the interrupted multipart side and the ambiguous outcomes) | Commit A and refuse B; commit B while A is unavailable; kill after FA commits before a receipt is read; retry through the fallback; interrupt a multipart side; race a retry with compensation; deliver a delayed receipt after the deadline. Resume each case by its original manifest keys (§23.13) | Apply the §23.6 transition oracle at each cut. A verified committed side with a definitively failed opposite submission takes the applicable compensation path (`CompensationRequired`). A potentially in-flight slot stays `Indeterminate`, including after a timeout and an empty lookup. Each published part is preserved exactly once. Under the same admitted receipts, restart reproduces state and lineage, and a late verified receipt goes through the same reducer. A settlement certificate requires `Settled`; an unresolved or voided pair cannot certify a settlement. Disabling the pending-pair state, treating a timeout as absence or dropping a published sibling each makes the test fail (r5, R5 review F item 6; was "The pair ends `CompensationRequired`, no certificate issues", which contradicted §23.6 for the ambiguous cases) | GATE-FA-6, GATE-FA-5 | C-B5-03; D7:661, :844 |
| Lowest-baseline fixture | Baselines with errors 0.20, 0.30, 0.40 and a candidate at 0.32 | The candidate fails: it must beat the *lowest* baseline on common cases | PO-INF-11, PO-YC-6 | C-B4-03 |
| Causality hand-traces (FX-KERN-1…3) | Committed `Decision(t,0)` with pending `Observe(t,0)`; mid-tick fork with a storm injection; a same-tick handler insertion that sorts earlier | Trace exactly as D5:235–237 states; the mutation restoring B2's insertion passes digest parity and fails the frontier monitor | PO-KERN-4…6, GATE-KERN-3 | C-B2-01 |
| Twin A / Twin B | Two worlds with equal deliveries and different truth | Byte-equal actor observations, timing, masks, refusals and metadata until authorized disclosure | PO-EPI-2, PO-GYM-8/9, PO-SEC-1, GATE-GYM-7 | CF-02 |
| Unrelated extra draw and slot reuse | One arm adds an unrelated draw; an arena slot is reused for a different entity | Common keyed outputs unchanged | PO-KERN-11, PO-DET-4, PO-GEN-4 | C-B2-03 |
| PTC exception | A §236.0(d)(2) continuation-approval case and a §236.0(c)(2) case | The PTC predicate does not flag the authorized exception | PO-REG-7, PO-YC-8 | C-B4-03; OPEN-REG-12 |
| Planted stale legal status | The Rule Book register is seeded with Part 1145 as `InForce` (vacated 2025-07-08, ERR-4) | The register audit flags the row as stale; the fixture stays labelled as a planted error and is never "corrected" in place | GATE-REG-1, KILL-REG-1 | ID-41; B5 T-011 (T-ECON-11) |

**DESIGN. The DR counterexample suite (r7, review §6 "First"; D1 §0.7).** The review asked that each correction ship as a small
counterexample with a green control and a named mutant, built in M0–M1 before the corrected subsystem grows. Cases 1–12 are the
review's twelve; cases 13–18 are the r7 corrections that most need the same treatment. The suite is identified as "DR suite case
n" (I5 asked for F-DR ids, CO7-I5-3; "suite case n" is the form D1, D7 and I3 already use, so no new ID prefix is minted). Each
case runs from its bead on both reference ISAs; GATE-HARN-7 (§39.12; BD-0348, M1) files the whole suite, and §44.4 rule 35
checks this table against the beads. The owner sections hold the full fixtures; the arithmetic below was rechecked in r7.

| Case | Counterexample | Green control | Named mutant (must fail) | Owner and PO | Bead (milestone) |
|---|---|---|---|---|---|
| 1 | Exact `Normal(θ, 1)` at Y = 1.1: the 0.5-nat domain [0.1, 2.1] (coverage 2Φ(1) − 1 = 0.6827, a property of the rule) calls the sign positive; the 95% region [−0.860, 3.060] (1.920729-nat drop) leaves it unresolved | Boundary case θ ≥ 0 (coverage 0.8413) and the discrete tie refuse a confidence label without a calibration receipt | The 0.5-nat domain labelled "68% confidence"; a scalar region reused as a joint one | D2 §7.3, D4 §21.4; PO-EPI-6, PO-YC-9 | BD-0157 (M1) |
| 2 | Stopped exponential, λH = 3: Var N = 0.04731, Var Λ = 0.69880 at the equal mean 0.95021, so the integrated hazard is no lower-variance substitute for the count | Fixed-exposure Poisson | `rao-blackwell-everywhere` (name from CO7-I5-3) | D8 §28.14; PO-ARENA-11 | BD-0343 (M1) |
| 3 | Default (1000, 1) against candidate (500, 2): a summed safety score improves while the catastrophic endpoint worsens | Equal scaling | `summed-hazard` (CO7-I5-3) | D8 §28.3; PO-ARENA-10 | BD-0343 (M1) |
| 4 | A company artifact keeps a Commercial bit in `self`; Yard's option changes under identical Yard views | Per-role `RoleInstance`s | `shared-self`; `mixed-batch` (RC-320) | D8 §30.8; PO-AGENT-4 | BD-0335 (M1); BD-0196 reruns (M2) |
| 5 | A quote at the band reference rate with ℓ_floor = 0 and agent ℓ = 0 against USD 100,000 modelled exposure and a USD 25,000 cap | The meter's receipt charges it or RC-309/RC-321 refuses standing release | `floor-as-receipt` | D7 §22.4.6, D8 §29.7; PO-ECON-15, PO-AUTH-13 | BD-0342 (M1); BD-0258 reruns |
| 6 | A run ends stopped with compressed draft gear: 1 MN/m × (0.01 m)² / 2 = 50 J stored | A closed loop with no hysteresis: zero dissipation and zero net storage | `no-storage-term` (off by 50 J); `storage-as-dissipation` | D5 §15.13 FX-KERN-13; PO-MICRO-4 | BD-0336 (M1); BD-0265 reruns (M2) |
| 7 | A level bridge over a valley read from terrain shows a ±10% grade, i.e. 9.81 MN on a 10,000 t train (20 m over 200 m); a tunnel reads the hill | Cut and fill; at-grade tangent | `terrain-on-structure` | D3 §12.7, D5 §15.13 FX-KERN-14; PO-INF-13, PO-MICRO-7 | BD-0337 (M1), BD-0162 (M1); BD-0365 (M2) |
| 8 | A facing-point local with a fixed consist order and no locomotive escape | Trailing-point shove | `capacity-and-length-only` | D5 §17.6 FX-KERN-15, D4 Shortline-1 C4; PO-YARD-7 | BD-0351 (M1) |
| 9 | Four blocks on two classification tracks in disjoint morning and evening windows | The disjoint-window plan passes under dated `BlockTrackAssignment`s | `static-count` | D5 §17.3 FX-KERN-16; PO-PLAN-11 | BD-0353 (M1) |
| 10 | A two-person crew with one member's `DutyHistory` `Missing`; 30 starts × 8 h × 2 persons = 480 employee-hours, 480 / 160 = 3 employees | `DeclaredSynthetic` history; ample margin | `None`-as-fresh; crew-hours (240 h, 1.5 employees) | D5 §20.5, §20.8 FX-KERN-17; PO-CREW-10, PO-CREW-11 | BD-0357 (M1) |
| 11 | A certain USD 100 penalty: C3 = 100 | λ(CVaR − E[L]) = 0 for a certain penalty; two USD 1,000 penalties at p = 0.1 give E[L] = 200 and CVaR₀.₉ 1,000 / 1,100 / 2,000 (exclusive / independent / correlated) | `c3-plus-cvar` (charges 200) | D7 §22.4; PO-ECON-14 | BD-0339 (M1) |
| 12 | Build A, buy the study, build B only on a favourable result: −1 − 0.2 + 0.5 × (12 − 5) = 2.3, against 0 for committing both and −1.2 for the study without B | The staged policy admitted at 2.3 with its information and option rights | `no-stop-option` (values only committed paths; named by I6); D7's `split-forced-bundle` on a `CommitmentGroup` | D7 §25.3; PO-CAP-10 | BD-0338 (M1); BD-0201 (M2) |
| 13 | Unpaired `Point{100,(90,110)}` − `Point{95,(85,105)}` = `Bounded{−15, 25}`, not `Point{5}` | Under a `PairingWitness` the difference is `Point{5}` | `mut-dr-13-midpoint` | D9 §32.2; PO-DET-8 (DR E07) | BD-0344 (M0); BD-0341 (M1) |
| 14 | Dollars added to car-hours in a registered equation | The correctly typed equation compiles and checks | `mut-dr-14-units` | D9 §32.2; PO-DET-8 (DR EX-04) | BD-0344 (M0) |
| 15 | 2016-12-31T23:59:60Z, and a smeared stamp 2017-01-01T00:00:00.300 that is UTC 23:59:60.800, 0.2 s before a midnight cutoff, read 0.3 s late as plain UTC | A no-leap interval under `NoLeapInSupport` | `mut-dr-p12-clamp`; `mut-dr-p12-smear-as-utc` | D9 §32.4; PO-DET-7 | BD-0345 (M0) |
| 16 | A mantissa forwarded with a bare `UnitId` from another registry | The pinned `fa-money-core` and `frr-core` agree on every battery case | `mut-dr-ex03-bare-unit` | D9 §32.3, §34.2; PO-DET-9 (DR EX-03) | BD-0346 (M0) |
| 17 | Draw 100, repay 105 a year later at β = ln 1.10: `ScenarioCashUtility` +50/11, `EnterpriseOperatingValue` 0 | A matched 5% kernel gives 0 | `all-cash-as-enterprise`; `open-legs-only` | D7 §23.4.1; PO-FA-12, PO-FA-13 | BD-0340 (M1) |
| 18 | 1.5 h and 90 min reported as two flip boundaries; a witness promoted to a checked bound | The PO-EPI-11 siding fixture round-trips byte-equal | `midpoint-fill` | D7 §24.3, D2 PO-EPI-11; PO-DEC-9, PO-DEC-10 | BD-0341 (M1) |

### 39.6 The mutation lane

- **DESIGN.** Mutants are feature-gated builds of the named crate, one per `MutationId`, kept in `frr-harness/mutations/`.
  Kinds: semantic (backward insertion, a `HashMap` iteration in a handler, one `f64::exp` in a service-time draw; D5:612–615),
  data (×1.01 and ×1000 errors, PO-YC-4), schema (a dropped field, a widened type), authority (a flipped policy-matrix cell,
  PO-AUTH-5) and wall (a truth-derived trigger, PO-EPI-2).
- **DESIGN.** Potency for stochastic code uses an unrelated extra draw in one arm, never a policy compared with itself
  (C-B2-03, §0.2). Potency is judged independently of digest parity: the backward-insertion mutant keeps digest parity on the
  shipped fixtures and must still be caught by the frontier monitor (C-B2-01).
- **DESIGN.** A kill counts only with three things: a green unmutated control (`baseline`), evidence that the mutation reached
  its intended site (`activation`), and the registered discriminating failure. A nonzero exit alone is not a kill. For a
  compile-fail obligation, match the intended rule or diagnostic on the planted source. Setup, admission, compiler, runner and
  unrelated failures yield `InvalidRun`, which counts as neither killed nor survived, so a preexisting failing test cannot
  prove potency.
- **DESIGN.** Per merge, the lane runs the mutants of every PO whose crate or fixture the change touches, including changes to
  the transitive contracts, registries and fixtures the PO depends on. Nightly, it runs the full registry. A milestone exit
  requires potency on the release commit for all applicable obligations (GATE-HARN-2, KILL-HARN-1).
- **DESIGN.** Determinism failures are typed the same way (§39.1, §36). D0–D2 use exact output comparisons where promised; D3
  uses numeric tolerances and decision checks; D4 records provenance and replays captured inputs at the fixed-input class, and
  re-running a D4 producer is a new observation. A missing second ISA leaves cross-ISA evidence unavailable rather than failed.
  A measured divergence follows KILL-KERN-D0.

### 39.7 Goldens and digests

- **DESIGN.** A golden is canonical inputs, an expected digest and an independent reason to trust the expected result: a hand
  computation, a known answer, a pinned oracle or a published value (D9 §36). Schema, algorithm and stream revisions are part of
  the golden's identity. A golden changes only with a reviewed first divergence and the changed invariant or intended migration.
- **DESIGN.** The D0 reference corpus must produce the same bytes on x86_64 Linux and AArch64 macOS (GATE-DET-REPLAY). If the
  owner's machines span only one ISA, D0 is claimed for that ISA only (OPEN-KERN-6).
- **DESIGN.** Environment timing and diagnostic text are outside the simulation digest and are covered by protocol tests.

### 39.8 Metamorphic tests

| Transformation | Invariant | PO |
|---|---|---|
| Permute event-handler registration and input order | Committed keys and world digest unchanged | PO-KERN-4, PO-DET-3 |
| Split or merge spans; reverse a source arc; permute ingest | Mass-distance (kg·mm, `i128`) conserved; carrier Merkle root unchanged | PO-ASSET-1, PO-NET-12 |
| Remove the ShareAlike and Private stores | Every Open artifact's Merkle root unchanged | PO-NET-1, GATE-NET-LIC |
| Convert short tons to kg and back; change CRS and back | Identity within the declared quantization | PO-ASSET-6, PO-DET-1, PO-NET-20 |
| Capitalize instead of expense a program | K-EV and every card ranking unchanged; reported OR moves | PO-ECON-2, GB-FA-3 |
| Apply a consistent carrier alias bijection, with assignments, rights and evidence bindings preserved | Agent scores unchanged; a planted agent that keys on "BNSF" is flagged | T-GYM-11 (was B3 T-011), ARH audits |
| Shift the calendar with proved equivalence of elapsed intervals, effective rules, report cuts, settlement windows and service calendars | Agent scores unchanged on the equivalent support. A control shift across a fold or an operative rule change exercises the newly applicable boundary and may change the outcome | T-GYM-11 calendar transformation; PO-DET-2 (r4, R4 review F item 7; was one row "Rename carriers or shift the calendar", which a legitimate rule change across the shift would falsify) |
| Change truth that is not delivered | Actor-visible trace unchanged | PO-EPI-2 |
| Add later data, then query a past anchor | As-of answers bit-identical | PO-EPI-13 |
| Add an unrelated random draw | Common keyed draws unchanged | PO-DET-4 |

### 39.9 Test tiers and the acceptance harness

| Tier | What it covers | Determinism | When it runs |
|---|---|---|---|
| Unit | Functions and types inside one crate | D0 | Every merge |
| Property | Invariants over generated inputs: no-laundering, conservation, taint monotonicity, unit round trips, frontier monotonicity | D0 with recorded seeds | Every merge |
| Integration | Crate pairs through public APIs (kernel with plan checker, ledger with FA bridge, gym with kernel) | Weakest participating class | Every merge |
| End-to-end | Real binaries (`frr`, `frrd`; `frr-mcp` from M2) on generated worlds; no mocks of `frr` components; NDJSON log of step, verb, world, anchor before and after, exit code, refusal codes, receipt digests, determinism class, timings, host and core allocation; a crash pack that reproduces any failure | D2 per surface (PO-DET-6) | Every merge for the slice; full at milestones (GATE-HARN-4) |
| D0 cross-ISA digests | The D0 reference corpus on x86_64 Linux and AArch64 macOS | D0 | Nightly; milestone exit |
| LabRuntime DPOR | Daemon protocols: duplicate, disconnect, cancel, reply loss, supervisor restart, crash cuts (PO-RT-2, PO-RT-3), using asupersync's lab runtime and schedule explorer (D9:266) | Seeded schedules | Nightly; milestone exit (GATE-RT-2) |
| Benchmarks (`frr-bench`) | T-KERN-1 throughput, T-KERN-1b micro variants, T-KERN-9 continental sim-year, T-KERN-17 cancel-to-drain, the continental build (GATE-NET-BUILD), gym throughput (GATE-GYM-5), FA posting cost (GATE-FA-1) | Performance claim type | On demand; milestone exit |
| Mutation | §39.6 | As the PO | Per merge (touched), nightly (all) |
| Fuzz | Each decoder, the envelope, the verb parser, dialect parsers (PO-SRC-20) | Seeded | Nightly |

**The acceptance harness, red in CI in week 1 (DESIGN; B8 §5, P02-F15).** In week 1 of M0, `frr-harness` contains:
- one runnable acceptance case per M0 and M1 criterion in §43, with a registered subject and expected outcome. A present subject runs its actual check; an absent subject produces its named missing-capability result;
- every PO from §6–§38 registered in `registries/obligations.toml`, initially `pending` and advanced only on its required evidence;
- the §39.5 fixtures as data with their expected outcomes;
- the implemented checker (`tools/plan-check`, BD-0003) running, and the claim-lint case registered: it is expected-red under its BD-0021 marker until the Gauge lints land, because BD-0021 builds on `frr-core` and so follows GATE-HARN-1.

The week-one acceptance run is red for the registered missing capabilities. An already present subject, such as a Week-0 archive check on existing captures, can earn a real pass. A pass with no subject or no executed assertion is a vacuous test and a harness defect (GATE-HARN-1). M0 exit applies the M0 obligations; an M1 marker is retired when its capability is delivered. (Was, r4: "an end-to-end script … each failing with a named missing capability" and "Red is the expected state", which rejected a valid present-subject control, and "the claim lint … running" in week one, which the bead graph could not deliver; r5, R5 review F item 5.)

**DESIGN (expected-red markers).** Each marker names the absent capability and the exact expected failure. The week-one checker (BD-0047) runs independently of Cab and of §45.2's later structured runner. Its green integrity lane checks criterion coverage, registry load, fixture data and the implemented checker, and adds the claim lint when BD-0021 retires its marker. It exercises a present-subject pass and rejects a vacuous pass, a skipped assertion, an unexpected failure and a different failure under an existing marker. The marker is removed in the change that delivers its capability (GATE-HARN-1, GATE-HARN-4). BD-0048 and BD-0049 add the structured logs and the runner that later acceptance tests use. So per-merge CI neither requires unfinished criteria to pass nor tolerates arbitrary red.

**Why (DESIGN).** A harness written before the code makes each milestone's definition of done executable on day one, so the
goalposts cannot move after results arrive. It is also the cheapest defense against the reward-hacking failure in §41 (PM-13),
because every "done" claim must point at a green test that a planted defect turns red.

### 39.10 Oracles: pinned, separate, never regenerated

- **DESIGN.** An oracle fixture comes from a pinned external tool or a published source, captured in a separate lab runner, and
  is never regenerated from `frr` output. Regenerating one needs a bead, a reason and a reviewer who did not write the code under
  test (mining §33.2).
- **DESIGN.** Railroad oracles: the URCS workbook (GATE-ECON-4); R-1 schedules 700, 702, 720 and 755 (GATE-YC-PARITY-01,
  GATE-NET-RIGHTS); CTA MRE and interswitching determinations (PO-REG-4, GATE-REG-2); exact `milp` and enumeration on small
  instances (GATE-PLAN-1, GATE-CAP-3); M/G/c steady state (TA-4); closed-form EVSI (GATE-DEC-1); published OR benchmark instances
  such as the INFORMS flat-yard and blocking competition sets, where task, scoring and reuse terms fit (MF-9; OPEN-PLAN-1).
- **DESIGN.** Oracle runners, capture code and oracle-only dependencies stay outside every production closure (GATE-HARN-5).
  Each fixture carries a capture record: oracle, version, platform, inputs digest, outputs digest, command, captured by, date,
  licence, and its independence from the candidate path.
- **DESIGN (shared solver paths).** §34 admits `fsci-opt` for production offline solvers while BD-0170 uses its `milp` path as
  an oracle. A shared `fsci-opt::milp` path supplies a reproducibility check only. A known-answer optimality claim in that case
  needs a distinct eligible reference, such as exact enumeration or a different eligible solver.

### 39.11 Bounded tracing and sample sizes

- **DESIGN (MF-5, binding; ID-48 owners §15 and §33, with §39 for the harness).** Tracing is bounded by default.
  **HYPOTHESIS (C049).** The full-trace projection is about 0.7–5.4 TB per 100-pair campaign under its assumed event and byte
  rates (C049's audit status is HYPOTHESIS). **DESIGN.** Every run retains a manifest: world seed, scoped input and registry
  roots, logged actions and delivered inputs, starting checkpoint and committed frontier, build and fixed-input replay class,
  plus a bounded trace sample. A replay check runs the same versioned selector over the replayed trace and compares the sampled
  projection at its declared class; a full trace and its sample have different digests, so sampled-event and full-trace digests
  are distinct artifacts. An external or D4 policy is replayed from its captured outputs, not from the seed. Full trace
  generation needs an authorized target, scope and byte budget. On failure, retain the last verified checkpoint, the first
  divergent sampled key where available and the ordinary replay entry point (GATE-RT-3; §33.5). E2E runner logs obey the same
  byte budget (§45.2).
- **DESIGN (round 2).** An exact-trajectory assertion requires the full canonical commitment and count from §33.5 and §15.11.
  Plant a differing unsampled committed record whose state effect is later reversed. The bounded sample and endpoint can
  agree, while the complete trace commitment fails its comparison. Retain the failing commit range under its own custody and
  regenerate detail only on demand (BD-0172).
- **DESIGN (MF-18, C056–C057).** Mean comparisons size campaigns with n ≈ (1.96·s_Δ/h)² independent pairs: 25, 97 and 385 pairs
  for s_Δ/h = 2.5, 5 and 10. Rare-outcome claims (hazard, violation rates) may need thousands of runs and are reported separately
  from mean-value claims. Every comparative gate in §40 reports its sampling contract (§40.1 rule 7): for mean precision, its
  independent pair count, pilot s_Δ, half-width target and achieved precision; power, repeated-look, rare-outcome and exact
  finite-fixture checks carry their own registered denominators and decision rules.
- **DESIGN (MF-11, C085).** Six months of EP 724 gives about 26 weekly outcomes per series, and fewer independent-equivalent
  outcomes. Confirmatory status needs the dependence-adjusted count (GATE-EPI-6, GATE-YC-PROSP-01).
- **HYPOTHESIS (MF-4).** Every per-unit compute cost in the plan is unmeasured. Benchmarks record the core allocation actually
  scheduled, because the recorded host load (about 200 on 2026-11-27, A-KERN-6) conflicts with a dedicated-core assumption.

### 39.12 Geometry Car gates (added by integrator)

No draft gave §39 its own gates. The register (§40) adds GATE-HARN-1…5 and KILL-HARN-1, all marked "(added by integrator)", and
round 7 adds GATE-HARN-6 (the earliest synthetic company loop), GATE-HARN-7 (the DR counterexample suite) and GATE-HARN-8 (NS-11's
demonstration record) from the deep review.
They are motivated by §0.2 conditions 2–3, B8 §5 (harness red in week 1) and mining GATE-ORACLE-01 and GATE-E2E-01
(mining:7267–7269). `HARN` is the AREA code for Geometry Car, adopted by ID-43 (§40.6 finding 30); IDs are GATE-HARN-n,
KILL-HARN-n and T-HARN-n.

**The definitions (round 3: moved here from the §40.3 register, which is now an index; the rows are unchanged).**

| ID | When | Condition | Measurement [kind] | Pass | Fail |
|---|---|---|---|---|---|
| GATE-HARN-1 (added by integrator; B8 §5, P02-F15) | End of week 1 of M0 (2026-12-07; §43.2) | §39.9 criterion inventory complete; present-subject assertions execute; absent subjects return their registered missing-capability failures; PO registry, fixtures and the implemented checker pass their integrity checks, and the claim-lint case is registered under its BD-0021 marker; zero vacuous passes (r5, R5 review F item 5; was "an end-to-end script per … criterion, each failing", which also rejected a valid present-subject control) | BD-0047 harness inventory and CI run, filed by BD-0293 [INT] | Production feature work proceeds against the checked acceptance harness | Production feature work is blocked at BD-0012 and the shortfall is prioritized as the top bead. Week-0 acquisition and independent workspace or dependency-spike setup continue |
| GATE-HARN-2 (added by integrator; §0.2 condition 3) | Per merge (touched POs), nightly (all), milestone exit (all) | Every registered mutation of every PO is `Killed` with a green baseline, activation evidence and the registered discriminating failure (an `InvalidRun` is not a kill); every PO has at least one mutation | Mutation lane receipts (§39.6) [INT] | Capability may be reported implemented | Capability reported *partial*; at a milestone exit, KILL-HARN-1 |
| GATE-HARN-3 (added by integrator; §0.2) | Every CI run | `implemented.json` is generated from the seven conditions; any hand-written "implemented" in a status document fails | Implemented checker (§39.4) [INT] | Status documents published | Block merge of the status change |
| GATE-HARN-4 (added by integrator; mining GATE-E2E-01) | Every merge (slice); every milestone exit (applicable criteria) | Real binaries, with no mocks of `frr` components, exercise the applicable acceptance criteria with a complete NDJSON log (§39.9, §45.2) and a crash pack (replay bundle) that reproduces any failure. The initial red lane names each missing capability by its expected-red marker and rejects unexpected failures and vacuous passes (§39.9). A mandatory criterion needs green evidence, or its exercised fallback, at exit (§40.1 rule 1) | E2E runner receipts [INT] | Criterion counted in the declared profile | Criterion counted as not met; the milestone does not exit on it; report the exact missing or failing criterion and its dependency |
| GATE-HARN-5 (added by integrator; mining GATE-ORACLE-01) | Every CI run | Oracle runners, capture code and oracle-only dependencies are absent from every production closure; every golden has an independent expected-outcome source and a capture record; none is regenerated from `frr` output, and a recapture uses the pinned oracle, a bead and an independent reviewer; a shared solver path counts only as a reproducibility check (§39.10) | Closure scan plus fixture-record audit [INT] | Merge | Block the affected proof or fixture change; restore the pinned fixture |
| KILL-HARN-1 (added by integrator; §0.2 condition 3) | Milestone exit | At a milestone exit, a planted defect survives a PO's test suite | Mutation lane [INT] | — | The capability is demoted to *partial* in the milestone report; its tests are rewritten before the exit is declared |
| GATE-HARN-6 (new r7; DR EX-02, review §6 "Third") | M1 exit | The earliest complete synthetic company loop runs on `gen:shortline-mini/v1` from a clean checkout with every external adapter and source snapshot absent: a deterministic train movement, a rendered observation delivered to the actor, an agent decision through the gym, a C3-priced cash consequence on the truth ledger and an arena score against the exact mini oracle, in one logged run whose rerun gives an equal D2 digest; the loop's bead closure holds no parser or source adapter (§44.4 rule 34) | BD-0331's e2e receipt on both reference ISAs, filed by BD-0332 [INT, E2E] | M1 may exit on this criterion | No M1 exit; the failing stage and the coupling defect behind it are filed with their owner and fixed before the exit is declared |
| GATE-HARN-7 (new r7; review §6 "First", D1 §0.7) | M1 exit | Every row of §39.5's DR counterexample suite (cases 1–18) runs from its bead on both reference ISAs: each counterexample gives the corrected outcome, each green control passes and each named mutant fails, and the suite's beads lie in this gate's filer closure (§44.4 rule 35) | Suite receipts, filed by BD-0348 [INT; mutation receipts per §39.6] | M1 may exit on this criterion; the cases join the permanent fixtures | No M1 exit; a surviving mutant is filed against the owning section's correction, which is reopened |
| GATE-HARN-8 (new r7; DR A-08, D1 NS-11) | NS-11 v0 at M3 (BD-0371); v1 at M4 (BD-0373) | A fresh agent with only `frr robot-docs` and the published bundle (a) replays to the same D2 digests and a byte-equal DecisionCard, (b) replays the reversal-witness world and sees the ranking flip, (c) substitutes its own policy artifact and gets a separately scoped result while the published one is unchanged, and (d) reads each Claim's guarantee scope; planted missing, refused and bounds-only values render as missing, refused and bounded. At v1 the `DecisionAtlas` regions also reproduce from the manifest | Demonstration record [INT, E2E] filed beside the program gate (v0) and at the M4 exit review (v1); never an exit gate | NS-11 is published at that version | The failing item is filed with its owner; NS-11 stays at the earlier version and the next version waits for the fix |

## 40. The gate register

This is the index of every gate (`GATE-*`) and kill criterion (`KILL-*`) in the plan. Each gate's condition, measurement,
pass and fail live in its owning section's gate table; §40.3 lists each ID once with its owner section, timing, filing
bead, check kind and a pointer to that owner row. Where the two differ, the owner text governs. The structure follows
mining §34 (mining:7271–7405): gate semantics (§40.1), receipts and check kinds (§40.2), the index grouped by milestone
(§40.3), its totals (§40.4) and the renaming log (§40.5). Thresholds are TARGET unless the owner row says otherwise.
`plan-check` (§44.4 rule 14, BD-0003) fails CI when an index row lacks an owner row or its filing-bead cell disagrees with
the gate beads that file the ID. (r4, R3 fresh-eyes §6 fix 9: was "the single register … Section gate tables are views of it" and
an owner-text diff of register rows, which the round-3 index replaced.)

### 40.1 Gate semantics

1. **A pass needs a receipt (DESIGN).** A gate passes only on eligible `GateReceipt`s (§40.2) for its registered version,
   scope and artifact; each records the measurement, its denominator, its check kind and the commit. A receipt from the
   wrong scope, vintage, jurisdiction, build or deployment is ineligible. Each gate use declares its trigger, its consumer
   (a deliverable, a claim promotion or a connection admission) and its required outcome: pass, or pass or a named
   exercised fallback. A required check with missing evidence blocks its consumer and records `NotRun` with the cause; it
   never counts toward that milestone's exit and is never carried as "pending" (fail-closed). A trigger outside the
   milestone records `NotApplicable` with its trigger basis. Each measured failure keeps its original verdict. A missing
   optional receipt leaves its claim unopened. A scoped failure and its fallback satisfy a delivery requirement only if the
   gate row specified that fallback in advance and the fallback was exercised. Admission fixture (round 1): the exit
   evaluator (BD-0320; r6) and `frr doctor` receive a passing receipt from the wrong scope, a typed claim without its required receipt,
   an optional `NotRun`, and a mandatory failure with and without an exercised fallback. The first two fail admission; the
   others give distinct, explained delivery outcomes, and `doctor` names the evidence that would unblock each (BD-0050).
   **Consumer uses (round 3; R3 review F item 1).** Each use is registered in the gate ledger under `(consumer, gate,
   spec revision, scope selector)`. The record names the trigger, the required check keys and their all-of or any-of rule,
   the permitted dispositions and any fallback witness.
   - A disposition-only use requires a filed record with its cause.
   - A pass-or-fallback use requires a pass, or an eligible witness that the named fallback ran for this consumer at the
     declared scope.
   - `NotRun` or `NotApplicable` satisfies only a use that explicitly accepts that state and its cause.

   A gate-filing bead closes when it files the required disposition. A product, milestone or connection advances only when
   its own predicate is met, and `frr doctor` renders the unsatisfied predicate and the evidence it needs. BD-0050's
   fixtures add an unavailable panel, an underpowered cohort and a valid scoped receipt from the wrong producer build for a
   build-bound check. The exit evaluator and the claim evaluator must give different outcomes from the same ledger, and
   `doctor` explains both.
2. **A kill names its fallback in advance (DESIGN).** Each kill row states its consequence before any data is seen. A
   kill that fires executes that consequence and is logged as a decision. A fired kill is a planned result, not a failure
   of the project.
3. **No quiet re-scoping (DESIGN; mining §34).** Changing a threshold, a denominator or a support after results are seen
   needs an ADR and a new gate version (for example `GATE-YC-HOLD-01 v2`). The old result stays on the record and is
   reported next to the new one.
4. **One check kind per measurement (MF-1).** Each measurement carries one check kind (§40.2). A gate with several
   measurements assigns each a stable check key and kind under the existing gate ID. The consumer evaluates its registered
   all-of or any-of over eligible receipts and their declared relationship. Register one of: equality on a named immutable
   subject or run field of the verified evaluation manifests, a verified typed linkage between their subjects, or independent
   arms. Shortline-1's world-side and company checks require the same integrated run (§43.6); §213.237, PTC and HOS checks
   use their distinct registered rule-machine scopes. Posting speed and certification, tariff parity and a dated external
   decision, and the two GATE-YC-PARTNER stages each declare their relationship at the consumer. The combined decision
   grants permission for that consumer. Each evidence claim retains the scope and kind of its own receipt, and a gate never
   merges a known-answer result with a parity or holdout result into one verdict (r4, R4 review F item 3; was: an all-of or
   any-of over eligible receipts with no rule for how their subjects relate).
5. **IDs are never renumbered (§0.3).** A duplicate becomes an *alias* row that keeps its ID and points to the canonical
   row. Old B-file and mining IDs ("was …") are not rows: they appear in the "was" notes and in the Appendix B.5 crosswalk.
6. **Integrator additions are marked.** A row marked "(added by integrator)" closes a gap that a section motivates but no
   draft defined. It names the motivating section and source. The owning section adopts it in review.
7. **Comparative gates report their sampling contract (MF-18).** A mean-precision comparison records the independent pair
   count, the pilot s_Δ estimate, the half-width target h, whether n met the (1.96·s_Δ/h)² rule and the achieved precision
   under the declared method. Power, repeated looks, rare outcomes and exact finite-fixture checks carry their own
   registered denominators, decision rules and dispositions. Rare-outcome results are reported in separate rows from mean
   results.
8. **Compute gates are HYPOTHESIS until measured (MF-4, ID-44).** Every throughput or wall-clock threshold assumes a host.
   The host is 36 physical cores, heavily shared (load ~200 on 2026-11-27; A-SUITE-3 in §35.4). Budgets are core-seconds
   per unit of work, never dedicated cores, and campaign wall times are HYPOTHESIS until T-KERN-1 is measured on a
   scheduled allocation. The receipt records the core allocation actually scheduled. A "36-core" figure in a row means a
   scheduled allocation of that size, never an assumption that the shared machine is idle.
9. **The consumer checks promotion scope (DESIGN; round 2; §29.8).** A gate consumer that admits a promotion reads the
   receipt's `PromotionScope` (artifact, desk or role, company role, operation family and claim support) and rejects a
   mismatch with the requested use even when the proof signature and the artifact digest verify. A short-line Dispatch
   receipt can support a scoped Dispatch claim; it cannot carry a Treasury claim because both desks sit in one company
   artifact. Admission fixture: a correctly signed receipt with a mismatched scope is refused (BD-0050).

### 40.2 Receipts and check kinds

```rust
pub struct GateReceipt {
    pub gate: GateId,                   // "GATE-KERN-1"; version suffix after an ADR re-scope
    pub spec: GateSpecDigest,           // registered trigger, comparator, threshold and support
    pub check: GateCheckKey,            // stable key of this measurement within the gate (rule 4)
    pub kind: CheckKind,
    pub commit: BuildDigest,
    pub scope: EvaluationScope,         // applicable selectors and any admitted partner operating-data binding (r5)
    pub execution: ExecutionReceiptRef, // exact binary or tool, configuration, fixture and terminal result
    pub evidence: EvidenceArtifactRef,  // resolved under the consumer's authorization
    pub inputs: Vec<SnapshotDigest>,    // Waybill snapshots, world seeds, fixture digests
    pub denominator: Denominator,       // worlds, segments, weeks, pairs, runs; with the dependence unit
    pub measured: Vec<Measured>,        // value, interval, threshold, comparator
    pub n_rule: Option<SampleRule>,     // MF-18: n, s_delta estimate, met or not
    pub host: Option<HostAllocation>,   // MF-4: host id, scheduled cores, concurrent load
    pub verdict: Verdict,               // Pass | Fail | KillFired { fallback: FallbackId }
                                        // | FallbackExercised { fallback: FallbackId } | NotRun { cause }
                                        // | NotApplicable { trigger_basis }
    pub measured_by: ActorId,
    pub date: CivilDate,
}
/// Immutable decision for one registered gate use, in the same custody as the evidence (r4, R4 review F item 3).
pub struct GateUseDecision {
    pub use_spec: Digest,             // consumer, trigger, scope selector, expression and receipt relationship
    pub request_subject: Digest,      // subject operated on by this particular consumer
    pub selected: Vec<CheckReceiptRef>,
    pub linkage: Option<EvidenceArtifactRef>,
    pub verdict: Verdict,
}
pub enum CheckKind { KnownAnswer, Parity, Holdout, Prospective, Reconciliation, Performance, Integrity, DecisionEvidence }
// Supporting shapes (round 3 type lint; DESIGN sketches whose fields come from the comments above).
pub struct EvaluationScope {
    pub selectors: BTreeMap<ScopeAxis, String>,           // only the axes that apply
    pub partner_operating: Option<PartnerOperatingScope>, // r5, R5 review F item 4
}
pub struct PartnerOperatingScope {
    pub partner: PartnerId,
    pub compartment: CompartmentId,
    pub admission: EvidenceArtifactRef, // §43.11 admission record with the agreement revision and authorized witnessed operating data
}
pub enum ScopeAxis { Profile, Estimand, Support, Vintage, Jurisdiction, Role, Lane }
pub struct Denominator { pub unit: String, pub count: u64, pub dependence_unit: String } // "worlds", "pairs", ...
pub struct SampleRule { pub pairs: u64, pub s_delta: Measured, pub half_width: Measured, pub met: bool, pub achieved: Measured }
pub struct HostAllocation { pub host: String, pub scheduled_cores: u32, pub load_milli: Option<u32> } // load × 1000
```

**`CheckKind` and `ClaimType` (round 3; R3 review F item 9).** `CheckKind` records a measurement's evidence kind. Through
the §8.3 mapping it determines the applicable shared `ClaimType`: `KnownAnswer`, `Parity`, `Holdout` and `Prospective`
(the public legs of `ValidatedScoped`), `Reconciliation` and `Performance`. `Integrity` and `DecisionEvidence` have no
MF-1 claim type, so their `ResolvedCheck.kind` is `None`. The two names are not synonyms.

**The `ResolvedCheck` adapter (round 3; CO3-3).** D2 §8.3's `EvidenceRead` returns a `ResolvedCheck` for each
`CheckReceiptRef`, and every field comes from the receipt. The adapter fills them as follows:
- `kind` from `kind` through the mapping above. `Reconciliation { partner }` resolves only when the verified execution manifest binds the scoped admission record (`scope.partner_operating`) and the operating inputs it authorizes, with the partner, compartment and agreement revision matching the admission and the authorized use (r5, R5 review F item 4; the receipt's unit `CheckKind::Reconciliation` had no source for the partner field);
- `specification` from the registered `(gate, spec, check)` tuple, or from a registered non-gate check;
- `producer` from `measured_by` and `execution`;
- `evaluated_subject` from the verified evaluation manifest that `execution` links;
- `scope` from `scope`;
- `result` from `verdict`.

A receipt whose execution manifest cannot be verified yields no `ResolvedCheck`, and the claim stays unopened (rule 1). For reconciliation the same rule applies to a missing or mismatched operating-data binding, which is resolved and projected in its authorized custody. BD-0050 exercises a same-selector, same-subject receipt for another partner, a wrong agreement revision and an intent-only record (such as a month-9 intent artifact); each leaves reconciliation unopened, and the correctly bound control resolves. A synthetic partner-shaped copy keeps its own evidence kind (MF-1, ID-40 case (a): reconciliation names partner records only).

**DESIGN (r4, R4 review F item 3).** Evaluate the join on verified manifest fields before recording `GateUseDecision`. A
missing manifest field or an unmatched declared relationship leaves that use unmet. File the exact receipt references even
when a newer receipt would also be eligible. `doctor` names the unsatisfied check or relationship using an authorized
projection. BD-0050 feeds two individually passing Shortline-1 receipts with matching broad scope and different run roots;
the combined use must fail. The same-run control passes, as does a registered conjunction whose valid inputs intentionally
run separately.

**DESIGN (gate-use port; r5, CO5-I1-6 (a), D2 §8.3; resolution position r6, R6 review F item 1).** The same adapter
implements D2's `EvidenceRead::verify_gate_use(decision, expected_use, subject, use_at)` through the authorized evidence
view of D2 §8.2. It resolves the decision and its selected receipts at the qualification-ledger position recorded in the
replayed assessment for historical replay, or at the trusted `CurrentUseView` for current use, never at the newest
ledger head and never at a position the caller supplies. It requires committed membership at that position and
eligibility under `use_at`'s principal, visibility, lane, purpose and scope. It refuses unless the record's `use_spec`
equals the registered use (`expected_use`), its `request_subject` equals the subject the consumer operates on, and its
`verdict` is one the registered use accepts (`Pass`, or that use's registered exercised fallback). It then returns
`selected` exactly as filed, and Gauge resolves each returned receipt with `resolve_check` in the same view under the
rules above, so the join stays on verified manifest fields rather than on a caller's assertion. A decision or selected
receipt that is unavailable in that view, outside the evidence custody or unresolvable leaves the use unmet. The pure
port takes fixed `GateUseDecision` records with their committed positions and visibility. BD-0070 runs D2's PO-EPI-4
gate-use fixtures through it, reusing BD-0050's same-run and different-run cases: a genuine pass first committed at
ledger head 12 cannot qualify an assessment pinned at head 11, the eligible control at head 12 passes, and a decision
not yet delivered to an actor leaves that actor's view unchanged. BD-0319 builds the store-backed adapter and repeats
these cases on the native store (r6; was "against the committed `GateUseDecision`", with no ledger position, so a pass
filed after an assessment's position could satisfy it).

**Check-kind tags used in the register.** [KA] known-answer; [PAR] parity; [HOLD] holdout validation; [PROS] prospective
scoring; [REC] reconciliation with partner operating records (M-P only); [PERF] performance; [INT] integrity, engineering
or bookkeeping (including ID-40 case (b)); [DEC] decision evidence (a recorded external or panel decision). The first six
are the MF-1 claim types and the public legs; [INT] and [DEC] are not realism claims.

### 40.3 The register, by milestone

Milestones are the spine's: Week 0 (EP 724 archive, by 2026-12-31), M0 (months 0–3), M1 (3–6), M2 (6–12), M3 (12–18),
M4 (18–24), M5 (24–30), M6 (30–36) and the partner branch M-P. Groups 40.3.1, 40.3.9 and 40.3.10 hold gates and kills
that are not tied to one milestone.

**DESIGN (round 3: the register is an index; R2 fresh-eyes bloat items B1/B2).** Each row points at its definition
instead of restating it, so the register cannot drift from its owner. A row keeps the ID with its provenance note, the
owner section, the timing (When), the bead that files the receipt (§45.1; the R14 check in §44.4 requires this cell to
equal the set of gate beads that file the ID), the check-kind tag of the measurement (§40.2) and a pointer to the
owner row or text plus any fallback IDs. The condition, measurement, pass and fail now live only in the owner. Rounds
0–2 restated them here, and the round-3 owner diff (§45.7) found 115 rows the same as the owner's, 43 paraphrases, 62
that added content, 12 that conflicted and 3 with no owner row. Nothing was dropped:
- where the register held content that the owner lacks, and the owner section is in this file or D9, the content moved
  to the owner (GATE-HARN-1…5 and KILL-HARN-1 to the §39.12 table; GATE-DET-INPUTS to §32.7; GATE-RT-2 to §33.5;
  GATE-SUITE-ONEASUP to §34.4; GATE-DET-REPLAY to §36.4; GATE-SEC-2 to §37.5; GATE-PROGRAM-M3 to §43.8);
- where the owner section belongs to another integrator, the row keeps the register-only cells verbatim under
  "**Held for the owner (CO3-n):**", and the carry-over row CO3-n in `R3_carryover.md` asks that integrator to adopt
  them; the held text stays authoritative here until the owner row carries it (r4: every owner adopted its held rows,
  and each such row now reads "owner row (§X; held text adopted r4, CO3-n)");
- a row with no owner definition is marked "**Register-owned (CO3-n):**" and keeps its full definition (r4: D5 §15.22
  adopted both, GATE-KERN-9 and KILL-KERN-CONT);
- where the owner text is newer than a conflicting register row, the row says the register text "is withdrawn".

Cell shorthand (r4, R2 fresh-eyes B3): "r3 moved" means that round 3 moved the register-only text to the named owner
section, and "r3 withdrawn" means that round 3 withdrew the register's older text in favour of the owner's (was the
full sentences "round 3: the register-only text moved there" and "round 3: the register text was older than the
owner's and is withdrawn"). §42.2 uses the same shorthand.

A When cell that differed from the owner's is aligned to the owner and notes the round-2 value. "Owner row" means a
table row in the owner section; "owner text" means the owner defines the item in prose or kill bullets.

#### 40.3.1 Standing gates: every CI run, every release, always

| ID | Owner § | When | Filing bead | Kind | Fallback pointer, or text held for the owner |
|---|---|---|---|---|---|
| GATE-NET-LIC (was B1 GATE-NET-LIC) | §12 | Every CI run from M0 | BD-0042 | INT | owner row |
| GATE-EPI-7 (added by integrator; MF-1, ID-12, ID-40) | §7 (§7.5 table; D2 adopted the register row in round 1) | Every CI run from M0 | — | INT | owner row |
| GATE-KERN-7 (was B2 GATE-REALITY, amended CF-05) | §15 | Always | BD-0189 | INT | owner row |
| GATE-CREW-4 | §20 | Always | BD-0233 | INT | owner row; ID-10 (round 3, I3 hand-off: the round-2 restatement had drifted from D5 §20) |
| GATE-HARN-2 (added by integrator; §0.2 condition 3) | §39 (§39.12 table) | Per merge (touched POs), nightly (all), milestone exit (all) | — | INT | owner row (§39.12; r3 moved) |
| GATE-HARN-3 (added by integrator; §0.2) | §39 (§39.12 table) | Every CI run | — | INT | owner row (§39.12; r3 moved) |
| GATE-HARN-4 (added by integrator; mining GATE-E2E-01) | §39 (§39.12 table) | Every merge (slice); every milestone exit (applicable criteria) | — | INT | owner row (§39.12; r3 moved) |
| GATE-HARN-5 (added by integrator; mining GATE-ORACLE-01) | §39 (§39.12 table) | Every CI run | — | INT | owner row (§39.12; r3 moved) |
| GATE-SUITE-ONEASUP (ID-17; B8 §5) | §34 | Every CI run, per binary closure and target | BD-0215, BD-0262 | INT | owner row (§34.4; r3 moved) |
| GATE-SUITE-9 | §35 | Before any supported binary ships | BD-0262 | INT | owner row |
| GATE-RT-3 (added by integrator; MF-5; adopted by §33, D9 §33.5, per ID-48) | §33 (co-owner §39) | Every campaign | — | INT | owner row |
| GATE-NET-LIN (was B1 G-NET-LIN, S2) | §12 | Each NARN release | BD-0079 | INT | owner row (§12.14; held text adopted r4, CO3-10) |

#### 40.3.2 Week 0 and the first M0 checks (to 2027-01-31)

Week 0 runs 2026-11-27 → 2026-12-31. It starts before month 0 and overlaps M0's first month (§43.2). The later rows in this
group fall inside M0 (week 1 of M0, the 2027-01-31 crosswalk and the week-4 spike); they are grouped here because they
finish the Week-0 archive work. Round 1 headed this group "Week 0 and week 1".

| ID | Owner § | When | Filing bead | Kind | Fallback pointer, or text held for the owner |
|---|---|---|---|---|---|
| GATE-SRC-EP724-ARCHIVE (was the archive half of B4 GATE-B4-EP724-XWALK) | §11 | Week 0; deadline **2026-12-31** | BD-0011 | INT | owner row |
| GATE-HARN-1 (added by integrator; B8 §5, P02-F15) | §39 (§39.12 table) | End of week 1 of M0 (2026-12-07) | BD-0293 | INT | owner row (§39.12; r3 moved; r5 filer, R5 review F item 5) |
| GATE-SRC-EP724-XWALK (was the crosswalk half of B4 GATE-B4-EP724-XWALK) | §11 | **2027-01-31** | BD-0035 | PAR | owner row |
| GATE-YC-EP724-XWALK — **alias** | §21 | — | BD-0035 | — | owner row |
| GATE-FSIM-RECONV — first evaluation | §19 | M0 week-4 spike | BD-0062 | INT | owner row (§19.11, the GATE-FSIM-RECONV row's first-evaluation clause; held text adopted r4, CO3-11) |

#### 40.3.3 M0 exit (month 3)

| ID | Owner § | When | Filing bead | Kind | Fallback pointer, or text held for the owner |
|---|---|---|---|---|---|
| GATE-SRC-FREEZE | §11 | M0 exit | BD-0031 | INT | owner row |
| GATE-SRC-HOLDOUT | §11 | M0 exit | BD-0031 | INT | owner row |
| GATE-NET-CARRIER (was B1 G-NET-CARRIER, S1; coverage moved to M0, ID-35) | §12 | M0 exit | BD-0042 | PAR + INT | owner row |
| GATE-NET-REPLAY (spine M0 identity replay) | §12 | M0 exit | BD-0042 | INT | owner row |
| GATE-NET-RIGHTS (spine M0 wedge) | §12 | M0 exit | BD-0042 | PAR | owner row |

#### 40.3.4 M1 (months 3–6)

The M1 exit gate set is stated once, in §43.6, whose list must equal the gates filed in BD-0176's dependency closure
(§44.4 rule 20 checks it; round 3, R2 fresh-eyes B7). A When cell here that says "exit" repeats the owner's
wording; a row without it can still be an M1 exit gate (round 2 read "Gates marked **exit** block the M1 exit", but
the marks covered only part of the set). GATE-GYM-SHORTLINE is the M1 program gate (B8 §4.1). Its component gates are
GATE-GEN-SHORTLINE (world side), GATE-PLAN-4, GATE-YARD-1, GATE-CREW-1/2 and GATE-FA-7.

| ID | Owner § | When | Filing bead | Kind | Fallback pointer, or text held for the owner |
|---|---|---|---|---|---|
| GATE-GYM-SHORTLINE (new, B8 §4.1) | §27 | **M1 exit** | BD-0175 | KA | owner row (§27.17; held text adopted r4, CO3-13) |
| GATE-GEN-SHORTLINE | §14 | M1, after the sealed trajectory | BD-0175 | KA | owner row (§14.9; held text adopted r4, CO3-10) |
| GATE-PLAN-4 | §16 | M1 (exit) | BD-0175 | INT | owner row; r7 (DR OP-03, OP-09): amended to name PO-PLAN-10 and PO-PLAN-11, whose receipts come from BD-0353 in the filer's closure |
| GATE-YARD-1 | §17 | M1 (exit) | BD-0175 | KA | owner row; r7 (DR OP-05): amended to PO-YARD-1…7, with BD-0351's FX-KERN-15 receipt in the filer's closure |
| GATE-CREW-1 | §20 | M1 (exit) | BD-0175 | INT | owner row; r7 (DR OP-10, OP-12): amended to PO-CREW-1…11, with BD-0357's FX-KERN-17 receipt in the filer's closure |
| GATE-CREW-2 | §20 | M1 (exit; with GATE-KERN-4) | BD-0121 | KA | owner row |
| GATE-FA-7 (new, B8 §4.1; amended r5, R5 review D item 5) | §23 | M1 (exit) | BD-0175 | INT | owner row (§23.16; held text adopted r4, CO3-12): two independent reductions, cash against a `CashMoved` fold and the open-item roll-forward, with the 100/60/40/30 then 10/20 known answer (cash 140 both months, open leg 30 then 0, unapplied 10 then 0); BD-0148 runs them without FA and BD-0175 on the integrated run (r5, CO5-I4-3 (a)) |
| GATE-KERN-1 (was B2 GATE-KERN-01, amended C-B2-04; ID-33) | §15 | M0 spike; **M1 exit** | BD-0059, BD-0120 | PERF | owner row |
| GATE-KERN-2 (was B2 GATE-KERN-02) | §15 | M1 | BD-0120 | INT | owner row; KILL-KERN-D0 |
| GATE-KERN-3 (new, C-B2-01; B8 critical fix) | §15 | **M1 exit, blocking** | BD-0119 | INT | owner row |
| GATE-KERN-4 (new, C-B2-02) | §15 | M1 | BD-0120 | KA | owner row; r7 (DR OP-04, OP-07): amended to name FX-KERN-11 and FX-KERN-12 (PO-KERN-21, PO-KERN-22), run by BD-0349 in the filer's closure |
| GATE-KERN-5 (new, C-B2-04; co-owned with §33) | §15 | M1 | BD-0168 | PERF | owner row |
| GATE-RT-1 | §33 | Before M1 exit | BD-0168 | PERF | owner row; KILL-RT-1 |
| GATE-DET-INPUTS | §32 | Before M1 exit | BD-0176 | INT | owner row (§32.7; r3 moved; r6: was BD-0120, whose closure lacked three fixture producers) |
| GATE-DET-REPLAY | §36 | Before M1 exit | BD-0120 | INT | owner row (§36.4; r3 moved) |
| KILL-KERN-D0 (was B2 KILL-INT-D0) | §15 | M1 | — | INT | owner row |
| GATE-EPI-1 | §6 | Before M1 exit (all M1 fixtures; for PO-EPI-3, the fixed-receipt checks only, the native Canadian continuation feeding GATE-REG-2 at M2; r6, CO6-I1-1 (d)) | BD-0071 | INT | owner row |
| GATE-EPI-3 | §8 | Before Cab's M1 proof | BD-0168 | INT | owner row; r7 (DR E08): BD-0334's fixed-shape projection and guarantee-kind fixtures (PO-EPI-8 part) are in the filer's closure |
| GATE-EPI-5 | §10 | Before BD-0156 opens the M1 live roster (fixture, BD-0270); live ledger check at M1 exit (BD-0176) (r6, CO6-I1-3 (b): was "Before the M1 prospective run counts") | BD-0270 | INT | owner row |
| GATE-GEN-SEAL | §14 | Before M1 sealed runs | BD-0084, BD-0330 | INT | owner row (§14.9; held text adopted r4, CO3-10); r7 (DR EX-02): one receipt per topology family, BD-0330 for the generated family and BD-0084 for the Roadbed-derived family |
| GATE-GEN-COVERAGE | §14 | M1, before segment-flow claims | BD-0160 | KA | owner row; KILL-YC-2 |
| GATE-YC-PARITY-01 (was B4 GATE-B4-PARITY-01) | §21 | M1 | BD-0160 | PAR | owner row (§21.9; held text adopted r4, CO3-10) |
| GATE-SRC-DRIFT (was B4 GATE-B4-DRIFT-01) | §11 | M1 | BD-0074 | INT | owner row |
| GATE-SRC-LIC (was B4 GATE-B4-LIC-01) | §11 | M1 | BD-0074 | INT | owner row |
| GATE-SRC-MIRROR (was B1 GATE-NET-SRC, S0) | §11 | M0 + 1 month | BD-0269 | INT | owner row (r3 withdrawn) |
| GATE-NET-BUILD (time clause of B1 GATE-NET-CARRIER; ID-35) | §12 | M1 | BD-0079 | PERF | owner row (§12.14; held text adopted r4, CO3-10) |
| GATE-NET-PARTY (was B1 G-NET-PARTY, S3) | §12 | M1 | BD-0079 | HOLD | owner row |
| GATE-NET-PT (was B1 GATE-NET-PT, S4) | §12 | M1 | BD-0079 | HOLD | owner row |
| GATE-NET-BORDER (was B1 G-NET-BORDER, S6) | §12 | M1 (Roadbed WP-08: BD-0077 builds, BD-0079 files; a later rerun is a refresh under this gate) | BD-0079 | PAR | owner row |
| GATE-INF-RULES (new; amended in round 2) | §13 | M1 | BD-0163 | KA | owner row; r7 (DR OP-01, OP-02): BD-0162 now proves PO-INF-13 and PO-INF-14 on BD-0305's `RailProfile` |
| GATE-ECON-2 (was B5 GATE-CRN-01) | §22 | M1 | BD-0146 | KA | owner row; KILL-ECON-2 |
| GATE-ECON-3 (was B5 GATE-DEMAND-01, amended) | §22 | M1 | BD-0146 | HOLD | owner row |
| GATE-ECON-4 (was B5 GATE-T13, US part) | §22 | M1 | BD-0146 | PAR | owner row (r3 withdrawn) |
| GATE-REG-2 (regulatory half of B5 GATE-T13) | §26 | M2 (BD-0208 after BD-0206; each engine's output needs only its own passing disposition) (r6, CO6-I4-5 (a): was "M1–M2 (filed in WP-40 by BD-0208 …)"; round 3: aligned to §26; was "… before any regulatory output") | BD-0208 | PAR | owner row (r3 withdrawn) |
| GATE-REG-3 (new) | §26 | M1 (PTC predicate and HOS rule rows, BD-0091 in WP-17; HOS predicate, BD-0121 in WP-22 after the WP-20 automaton); M3 (§213.237, WP-49) | BD-0091, BD-0121, BD-0232 | KA | owner row (§26.14; adopted r4 with FX-MOW-6 added beside FX-MOW-1…5, so the owner text governs, CO3-12) |
| GATE-DEC-1 (was mining GATE-HELM-02) | §24 | M1 | BD-0152 | KA | owner row (§24.13; held text adopted r4, CO3-12) |
| GATE-PLAN-1 | §16 | M1 | BD-0099 | KA | owner row |
| GATE-PLAN-2 | §16 | M1 (i) / M2 (ii) / M3 (iii) | BD-0099, BD-0218, BD-0294 | PAR | owner row (§16.14, split r5: (i) internal M1 engines, BD-0099; (ii) internal decomposition solvers, BD-0218; (iii) external sets, BD-0294. Was "M1 (internal) / M3 (external)" with BD-0099 alone) |
| GATE-ECON-1 (was B5 GATE-COST-01) | §22 | M1–M2 | BD-0202 | KA | owner row (§22.15; adopted r4 with its own fail, CO3-12: the held "See KILL-ECON-1" was wrong, because KILL-ECON-1 does not fire on externality recovery; r7, DR §9 item 3: KILL-ECON-1 fires on D1 BET-4's decision-value test, and the T-ECON-2 flip rate is a diagnostic beside it, was "fires on the T-ECON-2 flip rate") |
| GATE-ECON-9 (new) | §22 | M1–M2 | BD-0208 | KA | owner row (§22.15; held text adopted r4, CO3-12) |
| GATE-GYM-1 (was B3 GATE-GYM-01) | §27 | M1 | BD-0134 | INT | owner row (§27.17; held text adopted r4, CO3-13) |
| GATE-GYM-2 (was B3 GATE-GYM-02) | §27 | M1 | BD-0134 | INT | owner row (§27.17; held text adopted r4, CO3-13) |
| GATE-GYM-3 (was B3 GATE-GYM-03) | §27 | M1 | BD-0175 | INT | owner row (§27.17; held text adopted r4, CO3-13) |
| GATE-GYM-7 (new, CF-02) | §27 | M1 core and CLI; M2 added surfaces (round 3: aligned to §27) | BD-0134, BD-0168, BD-0175, BD-0215 | INT | owner row (§27.17; held text adopted r4, CO3-13) |
| GATE-GYM-CENSUS (new) | §27 | M1 | BD-0134 | INT | owner row; KILL-GYM-CENSUS |
| GATE-ARENA-2 (new, C-B3-03) | §28 | M1 (fixtures); before the first campaign (families) | BD-0139, BD-0227 | INT | owner row (§28.15; held text adopted r4, CO3-13). BD-0139 files the M1 fixtures and BD-0227 the family part (R4 review F item 1) |
| GATE-ARENA-4 (new, OD-01) | §28 | M1 part: CLI and daemon (filed once WP-31's daemon admission exists); M2 part: MCP and annex (round 3: was "CLI and native gym at M1 (BD-0139)") | BD-0175, BD-0215 | INT | owner row (§28.15; held text adopted r4, CO3-13) |
| GATE-AUTH-MATRIX (new, C-B3-01) | §29 | **M1** | BD-0125 | INT | owner row (§29.16; held text adopted r4, CO3-13); r7 (DR EX-05): BD-0125 runs the three limit-kind fixtures of D9 §37.2 |
| GATE-CAB-1 (was B3 GATE-ROBOT-RR-01; mining GATE-ROBOT-01) | §31 | M1 (robot CLI from M0) | BD-0168 | INT | owner row (§31.17; held text adopted r4, CO3-13) |
| GATE-CAB-3 (new, CF-07) | §31 | M1 | BD-0168 | INT | owner row |
| KILL-NET-1 (H-003 complexity; was B1 KILL-NET-1) | §12 (§12.15 kill bullets; owner prose) | End of M1 | — | INT | owner text |
| GATE-HARN-6 (new r7; DR EX-02, review §6 "Third") | §39 (§39.12 table) | M1 (exit) | BD-0332 | INT | owner row (§39.12); the earliest complete synthetic company loop, parser-free by §44.4 rule 34 |
| GATE-HARN-7 (new r7; review §6 "First") | §39 (§39.12 table) | M1 (exit) | BD-0348 | INT | owner row (§39.12); the DR counterexample suite of §39.5, checked by §44.4 rule 35 |

#### 40.3.5 M2 (months 6–12)

| ID | Owner § | When | Filing bead | Kind | Fallback pointer, or text held for the owner |
|---|---|---|---|---|---|
| GATE-YC-SYN-01 (was B4 GATE-B4-SYN-01; Yard Check half) | §21 | M2, before holdout scoring (r4: was M1 and listed in 40.3.4; the filer BD-0189 is an M2 bead) | BD-0189 | KA | owner row (§21.9; held text adopted r4, CO3-10); r7 (DR E11): amended to need PO-YC-10's SBC potency suite (BD-0363) |
| GATE-YC-HOLD-01 (was B4 GATE-B4-HOLD-01, amended to the lowest baseline) | §21 | M2 | BD-0189 | HOLD | owner row (§21.9; held text adopted r4, CO3-10) |
| GATE-YC-HOLD-02 (was B4 GATE-B4-HOLD-02, amended) | §21 | M2 | BD-0189 | HOLD | owner row (§21.9; held text adopted r4, CO3-10) |
| GATE-YC-PROSP-01 (was B4 GATE-B4-PROSP-01) | §21 | M2 target | BD-0190 | PROS | owner row (§21.9, with D2 §10.5's contrast and coverage disposition and GATE-EPI-6 for sequential plans only; held text adopted r4, CO3-10) |
| GATE-YARD-3 — **defers to GATE-YC-PROSP-01** | §17 | M2+ | BD-0190 | PROS | owner row |
| GATE-YC-PARTNER (was B4 GATE-B4-PARTNER) | §21 | Month-9 public product-dependency disposition (2027-08-31); first sealed regional scoring after M-P data admission | BD-0274 (INT), BD-0252 (REC) | INT + REC | owner row (§21.9; held text adopted r4, CO3-10) |
| KILL-YC-1 (P02 flow-baseline carry) | §21 | M2 | — | HOLD | owner row |
| KILL-YC-2 (P02 F5 carry) | §21 | M1–M2, after one fix cycle | — | KA | owner row |
| KILL-YC-3 (was B4 KILL-B4-01) | §21 | M2 | — | HOLD | owner row (§21.9; held text adopted r4, CO3-10) |
| KILL-YC-4 (was B4 KILL-B4-02) | §21 | M2 | — | HOLD | owner row (§21.9; held text adopted r4, CO3-10) |
| KILL-YC-5 (was B4 KILL-B4-03) | §21 | M2 | — | HOLD | owner row |
| KILL-YC-6 (was B4 KILL-B4-04) | §21 | M4: recorded fired, not fired or unresolved by the task bead BD-0243 from T-YC-11's closure test; M2 prepares coverage and provenance only (OPEN-YC-6) (r6, CO6-I2-2 (a): was M2) | — | PAR | owner row |
| GATE-INF-SYN (part of B4 GATE-B4-SYN-01) | §13 | M2 | BD-0221 | KA | owner row |
| GATE-INF-SIDING (was B4 T-009) | §13 | M2 | BD-0189 | HOLD | owner row; KILL-INF-2 |
| KILL-INF-2 (new) | §13 (§13.14 kill bullets; owner prose) | M2 | — | HOLD | owner text |
| KILL-INF-3 (new) | §13 (§13.14 kill bullets; owner prose) | M4, from GATE-INF-H2H's B-LEARN versus B-RULES contrast; the M2 rehearsal cannot fire it (round 3: was "M2 rehearsal", placed by the integrator) | BD-0246 | KA | owner text |
| GATE-NET-LRS (was B1 GATE-NET-LRS, S5) | §12 | M2 | BD-0223 | HOLD | owner row |
| GATE-NET-IDFREEZE (new, DR-1) | §12 | After the second release-pair replay; not before M2; if no second NARN release by M3 − 8 weeks, on the single-release replay, labelled (r6b, R6 fresh-eyes #5) | BD-0223 | INT | owner row |
| GATE-KERN-6 (was B2 GATE-TIER-02) | §15 | M2 | BD-0184 | KA | owner row (round 3, I3 hand-off: the round-2 mirror "TA-2 validity box published; T0 refuses outside it" predates R3 review C item 14's admitted intervals, scoped fallback and separate TA-3 receipt, and is withdrawn) |
| GATE-KERN-8 (new, C-B2-04; ID-33) | §15 | M2 (T1 benchmark, BD-0193); M4 re-measured on the refined scenario (BD-0244; §43.9) | BD-0193, BD-0244 | PERF | owner row (§15.22; held text adopted r4, CO3-11) |
| GATE-KERN-9 (added by integrator; B8 §4.4, spine §9 M2, D5:707) | §15 (§15.22 owner row since r4) | M2 | BD-0193 | INT + PERF | owner row (§15.22; register-owned through r3, adopted r4, CO3-11); r7 (DR OP-08): BD-0281's T-KERN-11 boundary-port receipt (PO-KERN-23) is in the filer's closure |
| GATE-MICRO-1 (was B2 GATE-TIER-01, arrival part) | §15 | M2 | BD-0266 | KA | owner row; r7 (DR OP-01, OP-06): amended to name PO-MICRO-6 and PO-MICRO-7 (BD-0364, BD-0365) |
| GATE-MICRO-2 (new, DR-2) | §15 | M2 | BD-0266 | KA | owner row; KILL-MICRO-LIVE |
| GATE-MICRO-3 (new, C-B2-04) | §15 | M2 | BD-0266 | PERF | owner row |
| GATE-PLAN-5 | §16 | M2 | BD-0218 | KA | owner row; KILL-PLAN-STATIC (r3 withdrawn) |
| KILL-PLAN-STATIC | §16 | M2 | — | — | owner row |
| GATE-YARD-2 | §17 | M2 | BD-0189 | KA | owner row |
| KILL-YARD-QUEUE | §17 | M2 | — | — | owner row (r3 withdrawn) |
| GATE-CREW-3 | §20 | M2 | BD-0297 | KA | owner row (§20.12; runner named r5: T-CREW-1 in BD-0296, filed by BD-0297; was without a filer) |
| GATE-ASSET-1 (was B6 GATE-DEG-RANK) | §18 | Before detailed maintenance scoring (M1 keeps the default policy) | BD-0176, BD-0232 | INT | owner row |
| GATE-MAT-2 | §19 | M1–M2 | BD-0181 | KA | owner row |
| GATE-ECON-5 (new; two dispositions on one receipt since r5, R5 review D item 11) | §22 | M2 | BD-0208 | PAR + DEC | owner row: the engine disposition (PAR) and the user-class disposition (DEC) are filed separately, and KILL-ECON-3 reads both at M3 (r5, CO5-I4-3 (b)) |
| GATE-ECON-6 (new) | §22 | M2 | BD-0208 | DEC | owner row; KILL-ECON-3 |
| GATE-ECON-10 (added by integrator; MF-10) | §22 | Before GATE-ECON-6 scoring and any prospecting lift claim (M2) | BD-0208 | HOLD | §22.15 owner row; BD-0204 supplies the frozen cohort and label audit (r5, R5 review F item 3; was without a filer) |
| GATE-ECON-8 (new, DR-5) | §22 | M2 | BD-0202 | KA | owner row (§22.15: the §22.12 knee comparison passes with zero decision errors among admitted approximations on exact small cases, with false decisions, valid admissions, unresolved cases and core-seconds reported; a narrow interval with poor coverage fails. Adopted r4 with Pass and Fail clarified, so the owner text governs, CO3-12) |
| KILL-ECON-1 (was B5 KILL-COST-1) | §22 | M2 | — | KA | owner row |
| KILL-ECON-2 (was B5 KILL-CRN-1) | §22 | M2 | — | PERF | owner row (r3 withdrawn) |
| GATE-FA-1 (was B5 GATE-FA-01, US) | §23 | M2 | BD-0212 | PERF + INT | owner row; KILL-FA-1 |
| GATE-FA-2 (was B5 GATE-FA-01, Canada) | §23 | M2 | BD-0212 | — | owner row; KILL-FA-1 |
| KILL-FA-1 (was B5 KILL-FA-1, throughput half) | §23 | M2, per jurisdiction | — | PERF | owner row; OPEN-FA-3 |
| KILL-FA-2 (was B5 KILL-FA-1, MXN half) | §23 | Month 12 (end of M2; 2027-11-30) | BD-0275 | INT | owner row (r4: was filed by BD-0255, which waits on the M4 exit; R4 review F item 2) |
| GATE-FA-4 (was B5 GATE-KPI-01) | §23 | M2 | BD-0212 | INT | owner row (§23.16; held text adopted r4, CO3-12) |
| GATE-FA-6 (new) | §23 | M2 | BD-0212 | INT | owner row (FA-RAIL-ACC-14 for the two directions, FA-RAIL-ACC-18 for the multipart and ambiguous outcomes) |
| GATE-DEC-2 (was mining GATE-HELM-01, moved to M2) | §24 | M2 | BD-0202 | DEC | owner row; KILL-DEC-1 |
| GATE-DEC-3 (new, spine §9 M2) | §24 | M2 | BD-0202 | INT | owner row (§24.13; held text adopted r4, CO3-12) |
| GATE-CAP-1 (was B5 GATE-CAP-01, amended) | §25 | M2 (synthetic, BD-0202); M4 on the labelled real network (BD-0248; §43.9) | BD-0202, BD-0248 | KA | owner row (r3 withdrawn) |
| GATE-CAP-2 (was B5 GATE-CAP-02, amended) | §25 | M2 (synthetic, BD-0202); M4 on the labelled real network (BD-0248; §43.9) | BD-0202, BD-0248 | KA | owner row |
| GATE-CAP-3 (new, C-B5-01) | §25 | M2 (synthetic, BD-0202); M4 on the labelled real network (BD-0248; §43.9) | BD-0202, BD-0248 | KA | owner row (§25.15; held text adopted r4, CO3-12) |
| KILL-CAP-1 (was B5 KILL-CAP-1, amended) | §25 | M2 | — | — | owner row |
| KILL-CAP-2 (new) | §25 | M2 | — | — | owner row |
| GATE-REG-1 (was B5 GATE-REG-01) | §26 | Before the first affected M2 regulatory output, on its cited register revision (r5, R5 review F item 3; was "Before M2", which its M2 filer could not meet; the §26.14 When cell is the owner's, CO5-I6-1) | BD-0208 | INT | owner row (§26.14; adopted r4 with the fail scoped to regulatory output that cites a blocked scope, so independently admitted rows stay releasable (MF-10); the owner text governs, CO3-12). BD-0206 runs T-ECON-11 on the BD-0089 audit skeleton |
| GATE-GYM-6 (was B3 GATE-GYM-06) | §27 | M2 | BD-0218 | KA | owner row; KILL-GYM-DESK |
| KILL-GYM-DESK (was B3 KILL-DESK) | §27 | M2 | — | — | owner row |
| GATE-AGENT-1 (new, B8 §4.2) | §30 | M2 | BD-0198 | KA | owner row; KILL-AGENT-PLANEX (r3 withdrawn) |
| GATE-AGENT-2 (new) | §30 | M2 | BD-0198 | KA | owner row (§30.17; held text adopted r4, CO3-13) |
| GATE-AGENT-3 (new) | §30 | M2 | BD-0198 | INT | owner row (§30.17; held text adopted r4, CO3-13) |
| KILL-AGENT-PLANEX (new) | §30 | M2 | — | — | owner row (r3 withdrawn) |
| GATE-CAB-2 (was B3 GATE-PARITY-01) | §31 | M2 (`frr-mcp` lands in M2) | BD-0215 | INT | owner row; KILL-CAB-ADAPTER; r7 (DR E08): amended to name PO-GYM-16 (BD-0367) |
| KILL-CAB-ADAPTER (was B3 KILL-ADAPTER) | §31 | M2 | — | — | owner row |

#### 40.3.6 M3 (months 12–18)

| ID | Owner § | When | Filing bead | Kind | Fallback pointer, or text held for the owner |
|---|---|---|---|---|---|
| GATE-PROGRAM-M3 (added by integrator; mining §34 program gate; BET-3, BET-6, BET-8) | §43.8 (owner prose; consumes §2 bets) | M3 exit | BD-0242 | DEC + KA | owner text (§43.8; r3 moved) |
| KILL-AUTH-SHADOW (was B3 KILL-SHADOW) — **date fixed by integrator; DESIGN default kept by ID-49, §29 confirms** | §29 | **File by 2028-05-31 (month 18)**; early signal: the GATE-YC-PARTNER month-9 disposition (r5, R5 review F item 2; was "M3 exit (month 18, 2028-05-31)", filed inside the M3 exit review) | BD-0292 | INT | §29.16 owner predicate; BD-0242 cites the dated disposition at M3 exit |
| GATE-ARENA-1 (was B3 GATE-QUAL-RR-01) | §28 | Before any `qualified` claim (M3) | BD-0227 | KA | owner row |
| GATE-ARENA-3 (new) | §28 | Before the first campaign | BD-0227 | INT | owner row; r7 (DR E02, E03): amended to name PO-ARENA-10 and PO-ARENA-11 (BD-0343) and to size campaigns from T-GYM-9's measured per-endpoint variance |
| GATE-GYM-4 (was B3 GATE-GYM-04) | §27 | Before the first campaign (M3). The spine's M1 "foil audits" are met by the GATE-ARENA-2 fixtures at M1 | BD-0227 | INT | owner row; BET-11 |
| GATE-GYM-5 (was B3 GATE-GYM-05) | §27 | Before the first campaign | BD-0227 | PERF | owner row (§27.17; held text adopted r4, CO3-13) |
| KILL-ARENA-TV (new; B3 H-005 falsifier iii) | §28 | Over campaigns, from M3 | — | — | owner row |
| KILL-ARENA-VACUOUS (new; B3 H-005 falsifier ii) | §28 | Over campaigns, from M3 | — | — | owner row |
| KILL-AGENT-LLMOPS (was B3 KILL-LLM-OPS) | §30 | M3 | — | KA | owner row |
| KILL-ECON-3 (new) | §22 | M3 | — | — | owner row (r3 withdrawn) |
| KILL-DEC-1 (new) | §24 | M3 (second strike after GATE-DEC-2) | — | DEC | owner row (§24.13; held text adopted r4, CO3-12) |
| KILL-CREW-PAIRING | §20 | M3 (BD-0297's board-rules arm and BD-0322's exact-oracle arm; r6, CO6-I3-10) | BD-0323 | KA | owner row |
| GATE-NET-OSM (was B1 GATE-NET-OSM, S7) | §12 | M3 | BD-0238 | HOLD | owner row (§12.14; held text adopted r4, CO3-10) |
| KILL-NET-3 (OSM micro) | §12 (§12.15 kill bullets; owner prose) | M3, judged separately from GATE-NET-OSM (D3 §12.14; r6, CO6-I2-2 (b)) | BD-0238 | — | owner text |
| GATE-NET-IDENT (was B1 GATE-NET-IDENT, S8) | §12 | M3 | BD-0238 | HOLD | owner row |
| KILL-NET-4 (estimates) | §12 (§12.15 kill bullets; owner prose) | M3 | — | — | owner text |
| GATE-MOW-1 | §18 | Before the integrated §213.237 lane (M3 via GATE-REG-3) | BD-0232 | KA | owner row (§18.11, now including FX-MOW-6; held text adopted r4, CO3-11) |
| GATE-MAT-4 | §19 | Post-M2 (M3) | BD-0241 | KA | owner row; KILL-PHYS-GYM |
| KILL-PHYS-GYM (B6; amended by C-B6-01; one row for D6:509, D6:876 and D4:468) | §18 | M2–M3 (BET-7) | — | KA | owner row |
| GATE-HARN-8 (new r7; DR A-08, D1 NS-11) | §39 (§39.12 table) | M3 (NS-11 v0, beside the program gate); M4 (v1, at the exit review); never an exit gate | BD-0371, BD-0373 | INT | owner row (§39.12) |

#### 40.3.7 M4 (months 18–24)

| ID | Owner § | When | Filing bead | Kind | Fallback pointer, or text held for the owner |
|---|---|---|---|---|---|
| GATE-INF-H2H (new; DR-4; ID-34) | §13 | M4 (rehearsal on Test Track at M2) | BD-0246 | HOLD + KA | owner row; KILL-INF-1 |
| KILL-INF-1 (was B4 KILL-B4-06; amended to the lowest baseline; moved to M4, ID-34) | §13 (§13.14 kill bullets; owner prose) | M4 | BD-0246 | — | owner text |
| KILL-YC-7 — **alias** of KILL-INF-1 | §21 | — | — | — | owner row |
| GATE-PLAN-3 | §16 | M4 | BD-0248 | KA | owner row; KILL-PLAN-COLGEN |
| KILL-PLAN-COLGEN | §16 | M4 | — | — | owner row |
| KILL-KERN-CONT (added by integrator; BET-9 falsifier, D1:708) | §15 (§15.22 owner row since r4; D1 BET-9 states the falsifier) | M4 (census of BD-0243's pinned roster; r6, CO6-I1-2 (c)) | BD-0244 | KA | owner row (§15.22; register-owned through r3, adopted r4, CO3-11) |
| GATE-DEC-4 (new r7; DR A-01) | §24 | M4 | BD-0375 | DEC | owner row (§24.13); fallback: atlases stay internal |
| GATE-DEC-6 (new r7; DR E13) | §24 | M4 | BD-0377 | KA | owner row (§24.13); fallback: intervention rankings stay model-conditional |
| KILL-DEC-2 (new r7; DR A-01, A-03) | §24 | M4 (atlas half, BD-0375); M5 (explanation half, BD-0393) | BD-0375, BD-0393 | DEC | owner row; each half fires or not on its own two placebo-controlled panel reviews |

#### 40.3.8 M5–M6 (months 24–36)

| ID | Owner § | When | Filing bead | Kind | Fallback pointer, or text held for the owner |
|---|---|---|---|---|---|
| GATE-FA-3 (new, C-B5-03) | §23 | When FD-FA-RAIL-1 lands (M5 target). Gate use: its consumer is MXN certification, not the M5 main-ladder exit, which shows the analytical MXN close (§43.10, §40.1 rule 1) | BD-0255 | INT | owner row (§23.16; held text adopted r4, CO3-12; BD-0255 cites BD-0275's month-12 KILL-FA-2 record) |
| GATE-AUTH-4 (new, C-B3-02) | §29 | Before any R3 → R4 evidence is accepted (M5). Gate use: its consumer is partner evidence offered for R3 → R4 promotion on M-P, not the M5 main-ladder exit (§43.10, §40.1 rule 1) | BD-0254 | KA | owner row; r7 (ID-58 (a); CO7-I5-12): the owner row now requires standing-specific evidence (a `StandingBasis`, D8 §29.8); BD-0257 constructs it and BD-0326's sandbox campaign carries the standing arm |
| GATE-SUITE-10 (new r7; DR A-07) | §34 (§34.5) | M5 | BD-0356 | KA | owner row; KILL-SUITE-3 |
| KILL-SUITE-3 (new r7; DR A-07) | §34 (§34.5) | M5 | BD-0356 | KA | owner row: the contract stays a data-exchange schema |
| GATE-ECON-11 (new r7; DR A-04) | §22 | M5 | BD-0387 | KA | owner row (§22.15); KILL-ECON-4 |
| KILL-ECON-4 (new r7; DR A-04, P-06) | §22 | M5 | BD-0387 | KA | owner row (§22.15) |
| GATE-GYM-8 (new r7; DR E14, A-02) | §27 | M5 (rehearsal M4) | BD-0388 | KA | owner row (§27); KILL-GYM-ACTIVE |
| KILL-GYM-ACTIVE (new r7; DR E14, A-02) | §27 | M5 | BD-0388 | KA | owner row (§27) |
| GATE-KERN-10 (new r7; DR A-03) | §15 (§15.22) | M5 | BD-0389 | KA | owner row (§15.22); fallback: labelled parameter forks only |
| GATE-ARENA-5 (new r7; DR A-03) | §28 | M5 (demonstration M4) | BD-0391 | KA | owner row (§28); KILL-ARENA-ATTRIB |
| KILL-ARENA-ATTRIB (new r7; DR A-03) | §28 | M5 | BD-0391 | KA | owner row (§28) |
| GATE-DEC-5 (new r7; DR A-03) | §24 | M5 | BD-0393 | DEC | owner row (§24.13); fallback: explanations stay a diagnostic view |
| GATE-CAP-5 (new r7; DR A-05) | §25 | M5 | BD-0395 | KA | owner row (§25.15); KILL-CAP-3 |
| KILL-CAP-3 (new r7; DR A-05) | §25 | M5 | BD-0395 | KA | owner row (§25.15) |
| GATE-PLAN-6 (new r7; DR OP-17) | §16 (§16.14) | M5 | BD-0396 | KA | owner row (§16.14); KILL-PLAN-SUIT reviewed at M6 |
| KILL-PLAN-SUIT (new r7; DR OP-17) | §16 (§16.14) | M6 | BD-0403 | KA | owner row (§16.14) |
| GATE-MAT-5 (new r7; DR OP-18) | §19 (§19.11) | M5 | BD-0398 | KA | owner row (§19.11); KILL-MAT-6 reviewed at M6 |
| KILL-MAT-6 (new r7; DR OP-18) | §19 (§19.11) | M6 | BD-0403 | KA | owner row (§19.11) |
| GATE-GEN-ADVERSARY (new r7; DR A-06) | §14 | M5 | BD-0401 | KA | owner row (§14); KILL-GEN-3 |
| KILL-GEN-3 (new r7; DR A-06) | §14 | M5 | BD-0401 | KA | owner row (§14) |

#### 40.3.9 Preconditions: before a claim, an admission, a real connection or partner data

These gates are tied to an event, not a month. Each is checked when its event first occurs and again whenever its
inputs change.

| ID | Owner § | When | Filing bead | Kind | Fallback pointer, or text held for the owner |
|---|---|---|---|---|---|
| GATE-EPI-2 | §7 | Before identified or validated `About::World` functionals from public data (first at the M2 holdouts); exact `About::Record` results such as the M1 R-1 cells (GATE-YC-PARITY-01) are outside it (r6, CO6-I1-3 (a): was "Before identified or validated public claims") | BD-0189 | INT | owner row (§7.5; held text adopted r4, CO3-9) |
| GATE-EPI-4 | §9 | Before a Train Order card uses a joint decision distribution | BD-0202 | INT | owner row (§9.4; held text adopted r4, CO3-9) |
| GATE-EPI-6 | §10 | Before confirmatory sequential evidence | BD-0189 | KA | owner row; KILL-EPI-5 |
| GATE-GEN-INDEPENDENT (amended in round 2) | §14 | Before the §18 benefit claim | BD-0241 | INT | owner row |
| GATE-YC-NEI | §21 | Before each county claim | BD-0189 | PAR + HOLD | owner row |
| GATE-ECON-7 (new) | §22 | Per decision class | BD-0146 | KA | owner row (§22.15, with the BD-0146 M1 exit; held text adopted r4, CO3-12) |
| GATE-DET-TABLE | §36 | Before claiming a fidelity result | BD-0266 | INT | owner row; KILL-DET-1 |
| GATE-ASSET-2 | §18 | Before renewal-based level anchors | BD-0232 | PAR | owner row |
| GATE-ASSET-3 (was B6 GATE-PHYS-LINK) | §18 | Before a physics link is used | BD-0241 | PAR | owner row |
| GATE-ASSET-4 (was B6 GATE-CWR) | §18 | Before the physics margin drives default heat slow orders | BD-0241 | PAR | owner row (§18.11; held text adopted r4, CO3-11) |
| GATE-ASSET-5 (was B6 GATE-INTERVAL) | §18 | Before physics growth life is used in the rail integrity kernel, on a nonempty frozen roster of T-ASSET-4 life cases (§19.8 life receipt, BD-0178; r6, CO6-I3-9 (c)) | BD-0241 | PAR | owner row |
| GATE-MOW-2 | §18 | Before promoting a congested program ranking | BD-0232 | KA | owner row; KILL-MOW-1 |
| GATE-CAP-4 (R006; ID-48; registered in round 2) | §25 | Before asserting an external real-corridor ranking (WP-57, BD-0248) | BD-0248 | INT + HOLD | owner row (§25.15; held text adopted r4, CO3-12) |
| GATE-MOW-3 | §18 | Before MOW cost outputs | BD-0232 | INT | owner row (§18.11; held text adopted r4, CO3-11) |
| GATE-MAT-1 (was B6 GATE-RAILV1-T1) | §19 | Per pack revision and use case | BD-0181 | INT | owner row |
| GATE-MAT-3 | §19 | M2; its growth-life scope passes only on the T-ASSET-4 life receipt GATE-ASSET-5 requires, and the sign-and-rank and CWR comparisons file with GATE-ASSET-3 and -4 (BD-0241) (r6, CO6-I3-9 (c): was "Feeds GATE-ASSET-3…5") | BD-0181 | KA | owner row (§19.11; held text adopted r4, CO3-11) |
| GATE-FSIM-RECONV | §19 | Before any Cargo dependency on frankensim crates (first check: M0 week 4) | BD-0062 | INT | owner row (§19.11; held text adopted r4, CO3-11) |
| GATE-FA-5 (mining INT-FA-001 pattern; one canonical row) | §23 | Before any real-book posting; certification lane from M2 | BD-0212 | INT | owner row (§23.16; held text adopted r4, CO3-12) |
| GATE-SUITE-1 | §34 | At each dependency admission | BD-0062, BD-0347 | INT | owner row; KILL-SUITE-2; r7 (review §4, DR EX-03): each admission is a `ConsumerAdmission` record (§34.4), and BD-0347 files `fa-money-core`'s in M0 |
| GATE-SUITE-2 | §34 | At surface admission | BD-0215 | INT | owner row; KILL-SUITE-2 |
| GATE-SUITE-3 | §34 | At store or stream admission | BD-0081 | INT + PERF | owner row; KILL-SUITE-2 |
| GATE-SUITE-4 | §34 | At solver admission | BD-0099 | KA | owner row; KILL-SUITE-2 |
| GATE-SUITE-5 | §34 | At offline-tool admission | BD-0042 | INT | owner row; KILL-SUITE-2 |
| GATE-SUITE-6 | §34 | At external-tool custody | BD-0262 | INT | owner row; KILL-SUITE-2 |
| GATE-SUITE-7 | §34 | At proof or pattern admission | BD-0125 | INT | owner row; KILL-SUITE-2 |
| GATE-SUITE-8 | §34 | Before a graph service | BD-0238 | PERF + INT | owner row; KILL-SUITE-1 |
| GATE-SRC-INTEROP | §38 | At each format admission; partner formats in M-P | BD-0252 | INT | owner row; KILL-SRC-INTEROP |
| GATE-RT-2 | §33 | Nightly and at milestone exits (timing not stated in D9; placed with GATE-RT-1 before M1 exit) | BD-0168 | INT | owner row (§33.5; r3 moved) |
| GATE-AUTH-1 (was B3 GATE-INT-01) | §29 | Before any real mode (R1 replay excepted) | BD-0236 | INT | owner row (§29.16, with the r4 red-team pass definition; held text adopted r4, CO3-13) |
| GATE-AUTH-2 (was B3 GATE-INT-02) | §29 | Before R4 in the sandbox | BD-0259 | INT | owner row |
| GATE-AUTH-3 (was B3 GATE-INT-03; separate metric per C-B3-02) | §29 | Before R4 | BD-0259 | KA | owner row; KILL-AUTH-STANDING |
| GATE-AUTH-5 (new, C-B3-02) | §29 | Before R4 in the sandbox | BD-0259 | INT | owner row; KILL-AUTH-STANDING; r7 (DR P-03, P-04; ID-58 (a)): amended to name PO-AUTH-13 (an eligible `ExposureBoundReceipt` from BD-0342's meter) and PO-AUTH-14 (a matching `StandingBasis`), both proved by BD-0258 in the filer's closure |
| GATE-AUTH-6 (new, DR-3) | §29 | Before the first real connection | BD-0236 | INT | owner row (§29.16; held text adopted r4, CO3-13) |
| GATE-SEC-1 | §37 | Before any partner bytes enter | BD-0252 | INT | owner row |
| GATE-SEC-2 | §37 | Before any real effect connection | BD-0262 | INT | owner row (§37.5; r3 moved) |

#### 40.3.10 Standing kills (continuous or event-triggered)

Every row in this group is standing: the kill is checked continuously or on its triggering event, so its When cell
reads "Standing; event-triggered". The trigger and the named consequence live in the owner (round 3).

| ID | Owner § | When | Filing bead | Kind | Fallback pointer, or text held for the owner |
|---|---|---|---|---|---|
| KILL-EPI-1 | §6 | Standing; event-triggered | — | INT | owner row |
| KILL-EPI-2 | §7 | Standing; event-triggered | — | INT | owner row |
| KILL-EPI-3 | §8 | Standing; event-triggered | — | INT | owner row |
| KILL-EPI-4 | §9 | Standing; event-triggered | — | INT | owner row |
| KILL-EPI-5 | §10 | Standing; event-triggered | — | KA | owner row |
| KILL-EPI-6 | §10 | Standing; event-triggered | — | PAR | owner row |
| KILL-SRC-1 | §11 (§11.14 kill bullets; owner prose) | Standing; event-triggered | — | INT | owner text |
| KILL-SRC-2 | §11 (§11.14 kill bullets; owner prose) | Standing; event-triggered | — | INT | owner text |
| KILL-NET-2 (footprint-by-ID) | §12 (§12.15 kill bullets; owner prose) | Standing; event-triggered | — | INT | owner text |
| KILL-NET-5 (metrics exception) | §12 (§12.15 kill bullets; owner prose) | Standing; event-triggered | — | INT | owner text |
| KILL-GEN-1 (was B4 KILL-B4-05) | §14 | Standing; event-triggered | — | PAR | owner row |
| KILL-GEN-2 (was B5 KILL-MIRROR-1; ID-26) — **alias row: defined in D4 §14.9** (round 0 added it here as an integrator row) | §14 | Standing; event-triggered | — | PERF | owner row |
| KILL-KERN-PDES (B2 name kept) | §15 | Standing; event-triggered | — | PERF | owner row |
| KILL-MICRO-LIVE (B2 name kept) | §15 | Standing; event-triggered | — | KA | owner row |
| KILL-KERN-TASKS (was B2 KILL-H004) | §15 | Standing; event-triggered | — | PERF + INT | owner row |
| KILL-KERN-FSDEP (was B2 KILL-FSIM-DEP) | §15 | Standing; event-triggered | — | INT | owner row |
| KILL-YARD-MICRO | §17 | Standing; event-triggered | — | KA | owner row |
| KILL-CREW-FATIGUE | §20 | Standing; event-triggered | — | INT | owner row |
| KILL-MOW-1 | §18 | Standing; event-triggered | — | KA | owner row |
| KILL-ASSET-1 | §18 | Standing; event-triggered | — | INT | owner row |
| KILL-MAT-1 (was B6 KILL-GEOMAT-PACK) | §19 | Standing; event-triggered | — | INT | owner row |
| KILL-MAT-2 (was B6 KILL-UPSTREAM-CRITPATH) | §19 | Standing; event-triggered | — | INT | owner row |
| KILL-MAT-3 (was B6 KILL-MGT-IN-MATDB) | §19 | Standing; event-triggered | — | INT | owner row |
| KILL-MAT-4 (was B6 KILL-RAILV1-LICENCE) | §19 | Standing; event-triggered | — | INT | owner row |
| KILL-MAT-5 | §19 | Standing; event-triggered | — | INT | owner row |
| KILL-FA-3 (new, B5 §10) | §23 | Standing; event-triggered | — | INT | owner row |
| KILL-REG-1 (new) | §26 | Standing; event-triggered | — | INT | owner row |
| KILL-GYM-CENSUS (new; B3 Q-001 falsifier 2) | §27 | Standing; event-triggered | — | INT | owner row |
| KILL-GYM-FA (was B3 KILL-FA-GYM, narrowed by B8 §5) | §27 | Standing; event-triggered | — | PERF | owner row |
| KILL-AUTH-STANDING (new) | §29 | Standing; event-triggered | — | KA | owner row |
| KILL-AUTH-MATRIX (new) | §29 | Standing; event-triggered | — | INT | owner row |
| KILL-CAB-UNIFIED (was B3 KILL-UNIFIED, narrowed by DR-3) | §31 | Standing; event-triggered | — | INT | owner row |
| KILL-RT-1 | §33 | Standing; event-triggered | — | PERF | owner row |
| KILL-RT-2 | §33 | Standing; event-triggered | — | INT | owner row |
| KILL-SUITE-1 (adapted from mining KILL-2) | §34 | Standing; event-triggered | — | PERF | owner row |
| KILL-SUITE-2 | §34 | Standing; event-triggered | — | INT | owner row |
| KILL-DET-1 | §36 | Standing; event-triggered | — | INT | owner row |
| KILL-SEC-1 | §37 | Standing; event-triggered | — | INT | owner row |
| KILL-SEC-2 | §37 | Standing; event-triggered | — | INT | owner row |
| KILL-SRC-INTEROP | §38 | Standing; event-triggered | — | INT | owner row |
| KILL-HARN-1 (added by integrator; §0.2 condition 3) | §39 (§39.12 table) | Standing; event-triggered | — | INT | owner row (§39.12; r3 moved) |

### 40.4 Register totals

| | Gates | Kills |
|---|---|---|
| Defined in the drafts (canonical rows) | 146, plus GATE-SUITE-ONEASUP registered per ID-17 = **147** (round 2 adds GATE-CAP-4, defined by D7 §25.15 under ID-48) | **73** (round 1 printed 72; KILL-GEN-2 moved from the integrator additions to D4 §14.9 without the count moving) |
| Added by integrator | 10: GATE-EPI-7, GATE-PROGRAM-M3, GATE-KERN-9, GATE-ECON-10, GATE-RT-3, GATE-HARN-1…5 | 2: KILL-KERN-CONT, KILL-HARN-1 (round 0 listed 3; KILL-GEN-2, the re-key of B5 KILL-MIRROR-1, is now defined by D4 §14.9 and kept here as an alias row) |
| **Canonical total** | **157** (round 1: 156) | **75** |
| Alias rows (kept, never renumbered) | 1: GATE-YC-EP724-XWALK | 1: KILL-YC-7 |
| Evaluation-note rows | 1: GATE-FSIM-RECONV at the M0 week-4 spike | — |
| Rows by group (gates / kills) | Standing 12 / 0 · Week 0–1 5 / 0 · M0 5 / 0 · M1 49 / 2 · M2 40 / 19 (r4: GATE-YC-SYN-01 moved from M1 to M2; was 50 / 2 and 39 / 19) · M3 9 / 10 · M4 2 / 4 · M5–M6 2 / 0 · Preconditions 35 / 0 · Standing kills 0 / 41 | |

The figures are recounted mechanically from the §40.3 rows: 159 gate rows (157 canonical, one alias, one evaluation note)
and 76 kill rows (75 canonical, one alias), the same 235 rows and group counts in rounds 2, 3 and 4. In round 4 the owners
adopted all 51 held rows (I1 2 under CO3-9, I2 13 under CO3-10, I3 7 under CO3-11, I4 15 under CO3-12, I5 14 under
CO3-13), and D5 §15.22 adopted the two register-owned rows, GATE-KERN-9 and KILL-KERN-CONT, which stay counted as
integrator additions above. Every row is now a pointer. Where an owner adopted a held block with a correction
(GATE-ECON-1, GATE-ECON-8, GATE-REG-1, GATE-REG-3), the pointer says so and the owner text governs. §42.2's held rows
are also all adopted. Was (r3): 51 held rows and 2 register-owned rows.

**Historical audit (round 0).** The earlier string check recorded 147 gate IDs and 73 kill IDs from the drafts, including
aliases. It checked the draft-line anchors and used Appendix B.5 for old identifiers. (Round 1 text: "All 220 plan-scheme
gate and kill IDs in the drafts have a row … the only IDs without a row are old B-file or mining IDs, and each one is in
the Appendix B.5 crosswalk. Every row's draft line was checked to contain its ID.") That check was typographic: it could
not see a stale predicate or threshold, and it missed GATE-CAP-4, whose owner row existed without a register row.

**DESIGN (round 2).** Regenerate current totals from canonical definition rows, aliases and dated evaluation notes.
Distinguish owner definitions from reference mentions and historical aliases. Emit owner-to-register and
consumer-to-check coverage, including registered trigger, stable check key, kind and fallback. Use the owner
specification for executable predicates and suite membership. Prefer stable IDs and section locators for navigation, and
retain line anchors only with a source revision. Missing owner definitions, unmapped consumers, duplicate canonical rows
or contradictory check specifications fail registry CI. Render the register and the exit checklists from the owner check
and consumer-use records (§40.1 rule 1). `plan-check` checks the trigger, inputs, predicate, scope, kind and fallback of
each rendered row against the owner. Changing any of those fields invalidates the generated view until it is rebuilt
(BD-0003; R3 review F item 1). Was (round 2): "The same CI diff compares each row's condition and fallback with its owner
row and fails on any divergence". KILL-GEN-1 and GATE-RT-3 were counterexamples: their rows dropped §14.9's joint-shift
trigger and §33.5's exact-trajectory requirement. Round 2 aligned GATE-NET-BORDER, GATE-INF-RULES,
GATE-ARENA-1, GATE-ARENA-3, GATE-GYM-5, GATE-GYM-SHORTLINE, GATE-GEN-SHORTLINE, GATE-ECON-6, KILL-ECON-1 and GATE-FA-5 to
their owners by hand; the diff keeps them aligned.

**DESIGN (Geometry Car fixtures).** The fixtures omit GATE-CAP-4, offer an EIS count receipt for its capacity-outcome
check, and truncate GATE-FA-5 at case 17. Each must prevent the affected promotion.

### 40.5 Renaming and collision log

| # | IDs | Where (draft:line) | Kind | Resolution |
|---|---|---|---|---|
| 1 | KILL-YC-7, KILL-INF-1 | D4:1103; D3:1374 | Duplicate (both "was B4 KILL-B4-06") | KILL-INF-1 is canonical at M4 (ID-34). KILL-YC-7 is an alias row |
| 2 | GATE-YC-EP724-XWALK, GATE-SRC-EP724-ARCHIVE, GATE-SRC-EP724-XWALK | D4:1091, D4:938; D3:490–491 | Duplicate of a split gate | The two SRC gates are canonical (§11 owns the archive). The YC ID is an alias row |
| 3 | KILL-PHYS-GYM | D6:509 (§18), D6:876 (§19), D4:468 (§14) | One kill listed three times with three trigger wordings | One row owned by §18 (spine). The measurable trigger is the BET-7 falsifier (D1:706); §19 runs the test, §14 supplies the families |
| 4 | KILL-YC-2 | D4:467, D4:1098 | Listed twice in one draft | One row (§21) |
| 5 | KILL-KERN-D0 | D5:618, D5:1026 | Listed twice | One row (§15) |
| 6 | GATE-FA-5 | D7:655, D7:911 | Listed twice | One row (§23) |
| 7 | GATE-NET-IDENT | D3:1017 (§12), D3:1370 (§13) | Listed in two sections | One row, owner §12; §13 supplies evidence |
| 8 | GATE-SRC-EP724-ARCHIVE | D3:323, D3:490 | Listed twice | One row |
| 9 | KILL-LLM-OPS → KILL-AGENT-LLMOPS | D1:702 (as B3), D8:1489 (reference), D8:1770 | Old name still used | Canonical KILL-AGENT-LLMOPS; the old name is crosswalk only |
| 10 | GATE-GEN-SHORTLINE, GATE-GYM-SHORTLINE | D4:461; D8:566 | Overlapping scope | GYM is the M1-exit program gate; GEN is its world-side precondition. GATE-PLAN-4, GATE-YARD-1, GATE-CREW-1/2 and GATE-FA-7 are components |
| 11 | GATE-KERN-5, GATE-RT-1 | D5:1015; D9:370 | Same measurement | One T-KERN-17 run, two receipts. KERN-5's 50 ms p99 is the frozen default envelope for RT-1 until OPEN-RT-2 decides |
| 12 | GATE-AUTH-6, GATE-SEC-2 | D8:1447; D9:807 | Same battery | One isolation battery, two receipts (§29 authority, §37 security) |
| 13 | GATE-KERN-2, GATE-DET-REPLAY | D5:1012; D9:708 | Linked (D9 says so) | DET-REPLAY is the cross-ISA superset; a KERN-2 failure fires KILL-KERN-D0 |
| 14 | GATE-YARD-3, GATE-YC-PROSP-01 | D5:1639; D4:1090 | Same claim, different comparator | YARD-3 defers to YC-PROSP-01 (seasonal-naive canonical; persistence reported) |
| 15 | B4 GATE-B4-SYN-01 | D3:1368; D4:1087 | Split | GATE-INF-SYN (Fieldbook attributes) and GATE-YC-SYN-01 (traffic functionals) |
| 16 | B5 GATE-T13 | D7:469; D7:1758 | Split | GATE-ECON-4 (US URCS) and GATE-REG-2 (CTA MRE and interswitching) |
| 17 | B5 GATE-FA-01 | D7:907–908 | Split | GATE-FA-1 (US) and GATE-FA-2 (Canada) |
| 18 | B5 KILL-FA-1 | D7:917–918 | Split | KILL-FA-1 (throughput) and KILL-FA-2 (MXN by month 12) |
| 19 | B1 GATE-NET-CARRIER | D3:1006–1007 | Split (ID-35) | GATE-NET-CARRIER (M0 coverage) and GATE-NET-BUILD (M1 build time) |
| 20 | Spine M1 "foil audits", GATE-GYM-4 | D8:562 | Timing conflict | The GATE-ARENA-2 foil fixtures at M1 meet the spine's M1 item; the full GATE-GYM-4 battery runs before the first campaign (M3) |
| 21 | GATE-FSIM-RECONV | D6:872 | First check earlier than its gate | One canonical row (40.3.9) plus an evaluation note at the M0 week-4 spike, where it is expected to fail |
| 22 | B5 KILL-MIRROR-1 → KILL-GEN-2 | D7:1797 (pointer); B5:795 | Unkeyed kill (ID-26) | Re-keyed into §14 as KILL-GEN-2, marked "added by integrator". **R1:** D4 §14.9 now defines it (I2), and the register row is an alias pointing there |
| 23 | GATE-SUITE-ONEASUP | D9:442; D8:2077 | No DEF row | Registered (ID-17), owner §34 |
| 24 | KILL-AUTH-SHADOW | D8:1451 | Open date ("the date the integrator fixes") | Fixed at the M3 exit (month 18); early signal at the GATE-YC-PARTNER month-9 disposition |
| 25 | Program gate | — | Missing (mining §34.5 has one) | GATE-PROGRAM-M3 (named form allowed by §0.3, D1:178), added by integrator |
| 26 | Geometry Car gates | — | Missing; no AREA code | GATE-HARN-1…5 and KILL-HARN-1 with AREA `HARN`, proposed here and adopted by ID-43 (§40.6 finding 30) |
| 27 | Mining-only IDs | D4:450, D5:1319, D7:1168–1169, D8:2073, D9:476 | Provenance references | GATE-ROBOT-01, GATE-HELM-01/02, GATE-GEN-01, GATE-PUSH-PIT1, KILL-2 and INT-FA-001 are provenance only, never rows |
| 28 | B-file test IDs | D3–D8 throughout | Local `T-0nn` IDs collide across files (ID-23) | The register uses `T-<AREA>-n` with the B-file number kept, for example T-KERN-1 (was B2 T-001), T-NET-9 (was B1 T-009), T-YC-9 (was B4 T-009). Full table in App. B.5 |
| 29 | PO-NET-16 name; D4 `ReconciliationReport` | D3:999; D4:687 | Wording barred by ID-40 | "Rights parity" and `YardCheckReport`; GATE-NET-RIGHTS cites the new name |
| 30 | GATE-YC-HOLD-01/02, -PROSP-01, -NEI claim-type labels | D4:1088–1092 | Labelled "Reconciliation" (MF-1) | Relabelled [HOLD] or [PROS] in the register; the draft text is finding 1 |

### 40.6 Cross-draft consistency findings (for the review round)

These are contradictions between drafts, or between a draft and a binding source, that the register works around but
the owning section's text must fix. They are separate from the collisions resolved in §40.5.

**Round 4 closed the round-0 list (r4, R2 fresh-eyes B9).** A read-only pass over the round-4 drafts (2026-11-28) found
32 of its 33 findings fixed in their owners' text and one partly fixed. The full list, each row with the section that
fixed it, moved to App. K.4.1 under its original numbers, so a citation such as "§40.6 finding 18" resolves there. This
section keeps only the open rows. New rows continue the numbering and no number is reused; draft keys are as in K.4.1,
and § numbers are current. Round 5 closed rows 34 and 35 in their owners' text and moved them to K.4.1 with their
"Closed by" cells (r5, CO4-I6-4 and CO4-I6-5). Round 6 closed row 25, the last open row: D6 §19.8's TARGET now says
KILL-PHYS-GYM fires only on its §18.11 trigger, the BET-7 falsifier, and that missing the TARGET's other conditions
fails the TARGET without firing the kill. Its open part moved into K.4.1 row 25's "Closed by" cell (r6, CO6-I3-11,
CO5-I6-3 (c)). No row is open.

| # | Where | Issue | Proposed fix | Binding source | Owner (carry-over) |
|---|---|---|---|---|---|
| — | — | No open finding (r6; row 25 closed, K.4.1) | — | — | — |

## 41. Risks and the pre-mortem

The structure follows mining §35 (mining:7406–7469): a pre-mortem of failure stories, then a risk register. Likelihood,
impact and residual ratings are HYPOTHESIS: judgments recorded so that later evidence can contradict them.

### 41.1 Pre-mortem: "It is month 36 and franken_railroads failed. Why?"

**Source note (FACT about the sources).** B8 §5 and the spine cite the MOR raw pass P02 for sequencing (P02-F15) and D4
carries "P02 F5" (coverage) and the P02 flow-baseline kill. Neither B8 nor the spine lists P02's failure paths, and the raw
pass is out of bounds for this drafter. PM-1…PM-14 below are therefore reconstructed from B8, the spine, MOR_FOLD_IN and the
drafts. PM-5 is aligned with D4's "P02 F5 carry" (P02's own label is kept as cited). PM-1…PM-14 are failure paths (ID-53);
F-01…F-12 are gym foils (§27–§28); YF0–YF3 are Yard Check fit levels (§21).

Each story has a leading indicator visible by about month 6 where possible, and a countermeasure already in the plan.

| # (was F1…F14 until ID-53) | Failure story | Leading indicator | Countermeasure in this plan | Residual |
|---|---|---|---|---|
| PM-1 | **Data dead end.** Free public data identified almost nothing at decision resolution. Every product collapsed to aggregates, and nobody wanted aggregates. | GATE-YC-SYN-01 refuses most seeded pairs; the null-space check (F-ID-1) shows most decision coordinates prior-only; GATE-YC-HOLD-01 fails at M2 | BET-1 (functionals, not fields); decision intervals instead of fake points; KILL-YC-3/4 fallbacks; the public products (BET-8) and the gym need no segment flows | Medium |
| PM-2 | **Substrate stall.** frankensim, FrankenAccounting (FA) and asupersync did not converge. The frankensim link waited on one asupersync version (E012); FA lacked MXN, a carrier party kind and interline documents (MF-7); `frr-mcp` stayed on 0.6.2. | GATE-FSIM-RECONV still fails at M1; FD-FA-RAIL-1 has no date by month 9; GATE-SUITE-ONEASUP exception unchanged at M2 | KILL-KERN-FSDEP and KILL-MAT-2 keep upstream off the critical path; CF-06 means training never depends on FA; KILL-FA-1/2 fallbacks; `frr-mcp` isolated as its own binary | Medium |
| PM-3 | **Overclaiming realism.** A public number labelled "validated" was quoted as fact about a real railroad. A railroad showed it was wrong, and the project lost credibility. | Claim-lint hits (GATE-EPI-7); GATE-KERN-7 refusals; the "reconciliation" wording already found in five drafts (§40.6 findings 1–5) | Four claim types (MF-1, ID-40); typed Gauge claims with scope (CF-05); GATE-EPI-2/3; validated means "validated (scoped)" only | Medium |
| PM-4 | **Licence contamination.** An OSM-derived (ShareAlike) or partner-derived value leaked into an Open artifact or a fitted weight, and the Open twin had to be withdrawn. | GATE-NET-LIC or GATE-SRC-LIC failures; taint violations in PO-SRC-2; counsel questions on OPEN-SRC-4 and OPEN-NET-12 | Merkle store-removal test on every CI run; OSM quarantined (OD-09); PO-SEC-2; KILL-MAT-4; KILL-NET-5 | Low |
| PM-5 | **Synthetic truth did not transfer.** Estimators and agents tuned on Test Track worlds held their coverage there and missed it on real regimes. | KILL-GEN-1 realism diagnostic (KS D > 0.15); rankings flip between the two topology families (CF-04); KILL-YC-2 coverage outside 80–97% | Two topology families; GATE-GEN-INDEPENDENT; `model-conditional` labels; BET-6 fallback; real claims wait for holdouts | Medium–High |
| PM-6 | **Under-ambition.** The project shipped a careful short-line simulator and a data catalog. It never ran a continental scenario, a company agent or a frankensim-linked card, so the owner's mandate (E001–E006) went unmet. | GATE-KERN-9 slips past M2; GATE-AGENT-1 not attempted by M2; no GATE-MAT-2 pack by M2 | B8 §4 under-ambition corrections (round 0 cited §3, which holds the disagreement register and its strict-claims, wide-scope pattern); all twelve bets built at full scope (§2); GATE-PROGRAM-M3; continental v0 at M2 | Medium |
| PM-7 | **LLM cost blow-up.** LLM-agent campaigns cost more than their information was worth, because low outcome correlation (T-GYM-10) forced many runs. | GATE-AGENT-3 ledgers show tokens above 0.15× the naive arm; ρ near zero; MF-4's +67% agent policy cost per event | Plan plus exceptions (BET-3); per-lane budgets; MF-18 sizing before launch; KILL-AGENT-LLMOPS narrows LLM lanes at M3 | Medium |
| PM-8 | **Kernel performance.** The meso kernel ran at several µs per event under real host load. Continental years took hours, and campaigns shrank to anecdotes. | T-KERN-1 at the M0 spike above 2 µs/event; host load near 200 (A-KERN-6) | Two-level target (ID-33); redesign trigger below 5×10⁵ events/s; replications as the parallel unit; KILL-KERN-PDES | Medium |
| PM-9 | **Solver scale.** Class I blocking, crew and capital problems were never solved within budget, so Class I plans stayed heuristic. | GATE-PLAN-3 rehearsal gap above 2%; KILL-CREW-PAIRING fires; GATE-CAP-3 regret above 2% | Column generation and decomposition; exact checkers (GATE-SUITE-4); KILL-PLAN-COLGEN: regional decomposition with published gaps | Medium |
| PM-10 | **The partner never arrived.** No railroad signed, so real-mode authority work had no user and R2+ was never exercised. | GATE-YC-PARTNER month-9 disposition shows no candidate; no agreement in draft by M2 | Public and synthetic lanes deliver without partner data (BET-6, BET-8); KILL-AUTH-SHADOW at the M3 exit moves effort to R1 replay and the gym (OD-11) | High likelihood, bounded impact |
| PM-11 | **Legal change.** A rule changed (Part 1144 repeal proposed in EP 788; Part 1145 vacated; an HOS, PTC or Mexican rule) and outputs were computed under the old rule. | KILL-REG-1 stale rows; register audit misses the planted Part 1145 row (ID-41) | Law as versioned data with effective dates (§26); quarterly audits (GATE-REG-1); ERR-4 and ID-27 recorded | Low–Medium |
| PM-12 | **EP 724 data loss.** The EP 724 series disappeared from the portal before it was archived, leaving prospective scoring without history. | Archive manifest incomplete by mid-December 2026 | GATE-SRC-EP724-ARCHIVE in Week 0 (deadline 2026-12-31); `Lost{…}` recorded and cited; mirrors checked by GATE-SRC-EP724-XWALK | Low if done this month; permanent otherwise |
| PM-13 | **Reward hacking.** Agents gamed the score by harvesting assets, shedding traffic or buying redundant capital near the horizon. The project's own coding agents wrote tests that could not fail. | Foils F-04, F-05 or F-11 score; `terminal-dominated` flags; surviving mutants (GATE-HARN-2); tests that pass before their subject exists | Requirements then value (BET-11); continuation terminal value (C-B3-03); GATE-GYM-4, GATE-ARENA-1/2; harness red first (GATE-HARN-1); KILL-HARN-1 | Medium |
| PM-14 | **Authority bypass.** A path from a simulation or LLM surface reached a real effect: a movement directive, or a standing commercial release without authority. | A red-team or fuzzed sweep finds a path; a generated surface disagrees with a matrix row | No movement or safety-critical effect type (EC-5 absent, ID-2); one policy matrix (BET-10); separate `frr-release` (DR-3); GATE-AUTH-1/6, GATE-SEC-2; KILL-CAB-UNIFIED; R3 envelope (OD-02) | Low |

### 41.2 Risk register

Likelihood (L) and impact (I) are High, Medium or Low (HYPOTHESIS). The early signal is the gate or measurement that would
show the risk materializing. Owners are section leads unless marked Owner (the program owner).

| ID | Risk | L | I | Early signal | Mitigation | Owner |
|---|---|---|---|---|---|---|
| RISK-01 | Data dead end (PM-1) | M | H | GATE-YC-SYN-01 refusals; GATE-YC-HOLD-01 at M2 | BET-1 fallbacks; aggregates and decision intervals; products that need no segment flows | Yard Check |
| RISK-02 | frankensim reconvergence stalls (PM-2) | H | M | GATE-FSIM-RECONV at M0 week 4 and M1 | KILL-KERN-FSDEP, KILL-MAT-2; Lift, Pattern and Tool postures | Rail Mill |
| RISK-03 | FA lacks MXN and rail document kinds (PM-2) | M | M | FD-FA-RAIL-1 date; KILL-FA-2 at month 12 | Mexico in decision economics only; P0 upstream asks (ID-22) | Paymaster |
| RISK-04 | FA posting cost too high at scale | M | M | GATE-FA-1 posting benchmark (MF-7) | KILL-FA-1 sampled summaries; annual rotation (OPEN-FA-3); training independent of FA (CF-06) | Paymaster |
| RISK-05 | asupersync split persists (PM-2) | M | L | GATE-SUITE-ONEASUP exception at M2 | `frr-mcp` stays a separate binary; no closure holds both versions | Suite consumption |
| RISK-06 | Overclaiming realism (PM-3) | M | H | GATE-EPI-7 hits; §40.6 wording findings | MF-1 claim types; scoped validation; review round fixes | Gauge |
| RISK-07 | Licence contamination (PM-4) | L | H | GATE-NET-LIC, GATE-SRC-LIC | Store-removal tests; OD-04 and OD-09 defaults | Waybill |
| RISK-08 | Synthetic truth does not transfer (PM-5) | M | H | KILL-GEN-1; topology-family flips | Two families; independent families; labels | Test Track |
| RISK-09 | Under-ambition (PM-6) | M | H | GATE-KERN-9, GATE-AGENT-1 and GATE-MAT-2 slip | Bets at full scope; GATE-PROGRAM-M3 | Owner |
| RISK-10 | LLM cost blow-up (PM-7) | M | M | GATE-AGENT-3 ledgers; T-GYM-10 ρ | Budgets per lane; MF-18 sizing; KILL-AGENT-LLMOPS | Dispatcher |
| RISK-11 | Kernel too slow under real host load (PM-8) | M | H | T-KERN-1 at the M0 spike | ID-33 two-level target; redesign trigger; scheduled allocation (MF-4) | Train Sheet |
| RISK-12 | Host contention: shared host at load ≈ 200 | H | M | Receipts show fewer scheduled cores than assumed | Record scheduled allocations; schedule campaigns; MF-4 HYPOTHESIS labels | Ballast |
| RISK-13 | Solver scale (PM-9) | M | M | GATE-PLAN-3 rehearsal; GATE-CAP-3 | Decomposition; regional gaps published | Trip Plan |
| RISK-14 | Partner never arrives (PM-10) | H | M | GATE-YC-PARTNER month 9 | Partner-independent ladder; KILL-AUTH-SHADOW at M3 exit | Owner |
| RISK-15 | Legal change or stale law (PM-11) | M | M | KILL-REG-1; planted Part 1145 row | Versioned law; quarterly audits | Rule Book |
| RISK-16 | EP 724 history lost (PM-12) | M | H | Archive manifest by mid-December 2026 | GATE-SRC-EP724-ARCHIVE now | Waybill |
| RISK-17 | Reward hacking by agents or by coding agents (PM-13) | M | H | Foil scores; surviving mutants | Foils; harness red first; mutation lane | Roundhouse; Geometry Car |
| RISK-18 | Authority bypass (PM-14) | L | H | Red-team findings; matrix disagreement | EC-5 absent; one matrix; separate release process | Interlocking |
| RISK-19 | Premature identity freeze: a public ID contract published before replay evidence | M | M | GATE-NET-IDFREEZE false-join bound | `InternalOnly` until the second release-pair replay (DR-1) | Roadbed |
| RISK-20 | Hazmat or vulnerability outputs cross the self-limit (OD-06) | L | H | Output deny-class hits (`X-VULN-RANK`) | Broad self-limit; source-refusal basis tracked separately from the publication limit (MF-15) | Owner; Waybill |
| RISK-21 | Correlated adjudication: B7 and B8 share model-family blind spots with the B-files | M | M | Review findings that no B7 attack anticipated | Permanent fixtures; independent evaluators for physics (OPEN-GEN-1); human review of gates | Owner |
| RISK-22 | LOC and scope overrun | M | M | GATE-SUITE-9 LOC checks; budget-protocol records | §35 caps; ID-18 accepted only for Part IV | Ballast |
| RISK-23 | Stale Canadian data treated as current (ID-3) | M | M | Observation dates older than catalog dates | Observation date authoritative; `Frozen` series (OPEN-SRC-7) | Waybill |
| RISK-24 | Copyrighted parameters shipped (Davis coefficients, AAR text) | L | M | Licence review hits (OPEN-MICRO-3, OPEN-ECON-4) | Scenario data supplied by the user or fitted from public sources (ID-29); rules modeled without text | Waybill |
| RISK-25 | Antitrust exposure of pricing agents | L | H | Any TASK-PRICE artifact past R1 | Counsel before any real pricing effect (OPEN-ECON-8, OPEN-ARENA-1); `antitrust-sensitive` capped at R1 | Owner |
| RISK-26 | Underpowered comparisons reported as results | H | M | Receipts with n below the MF-18 rule | GateReceipt `n_rule`; rare-outcome claims reported separately | Roundhouse II |
| RISK-27 | Trace storage blow-up (0.7–5.4 TB per 100-pair campaign) | M | M | Trace-byte meter | Bounded tracing by default; replay from seeds (GATE-RT-3, MF-5) | Ballast |
| RISK-28 | Key-person dependence: one owner holds every OD and several OPEN decisions | H | M | OPEN items past deadline (§42.1) | Fail-closed defaults; escalation rule; decisions recorded as ADRs | Owner |
| RISK-29 | Process ceremony: gates, registers and beads grow faster than shipped capability | M | M | Milestone receipts with few green e2e scripts | GATE-HARN-4 counts only e2e-green criteria; the review round may compress but not add ceremony | Owner |

## 42. Open questions and the decision rule

The structure follows mining §36 (mining:7470–7542).

### 42.1 The decision rule

Every OPEN item and every owner decision (OD) has:
- an **owner** who can decide it;
- a **deadline**, given as the milestone or gate it blocks;
- a **fail-closed default** that governs until it is decided;
- the **evidence** that would decide it (its decision rule).

An item past its deadline is escalated to the program review. Its default stays in force, and the plan records that the
default, not a decision, is governing. Nothing is decided by silence.

**When an OPEN item may be closed (DESIGN).** All five conditions must hold:
1. The evidence named in its decision rule exists as a receipt, a pinned snapshot or a cited primary source. A secondary
   summary does not close an item.
2. The owner records the decision as an ADR that names the item, the evidence and the date.
3. Every gate, PO and default the item blocks is updated in the same change, and the register (§40) is regenerated.
4. A closure that loosens a fail-closed default (wider publication, a higher rung, a new licence use) needs the program
   owner, even when another owner holds the item.
5. The ID is kept with status `Closed` and a pointer to the ADR. It is never renumbered or reused (§0.3).

An exact alias inherits the primary's closure at the matching scope. An umbrella or partial alias displays the status of
each named obligation and closes only when every required obligation is closed. A dependency or citation supplies evidence
for the consuming item, whose owner still records its own decision where §42.1 requires one. An item the drafts mark
"resolved" without the required records (OPEN-NET-4, OPEN-KERN-9, OPEN-GYM-1) is listed below with the record still needed;
OPEN-KERN-9 and OPEN-GYM-1 now have them (r4: OPEN-KERN-9 in D5 §15.23, OPEN-GYM-1 as ADR-01). Was (r3): "Closing the
primary item of an overlap group (§42.3) closes its aliases" (R4 review F item 10).

**Deadline codes.** W0 = by 2026-12-31; M0…M6 = by that milestone's exit; M-P = before the partner branch opens;
"trigger" = before the event named in "Blocks".

### 42.2 The register: owner decisions and OPEN items

Owner decisions come first (B8 §6; defaults binding until the owner decides). OPEN items follow in section order.

**DESIGN (round 3: the register is an index; R2 fresh-eyes bloat item B2).** As in §40.3, a row points at its owner
instead of restating the question, decision rule and default. It keeps the ID, the owner section, who decides, the
deadline (§43.14 governs the OD dates) and what the item blocks. The round-3 owner diff (§45.7) found 69 rows the same
as the owner's, 20 paraphrases, 65 that added content and 16 that conflicted. 57 of the 65 additions were the Blocks
link, which this index keeps. The other 8, and one conflicting row whose decision rule the owner still lacks
(OPEN-KERN-9), kept their register-only cells verbatim under "**Held for the owner (CO3-n):**" until the owner adopted
them; in round 4 every owner did, and those rows now point to the owner. Where the owner was newer, the register text is withdrawn, and the two OD deadlines that disagreed with §43.14
now follow it.

| ID | Owner § | Decides | Deadline | Blocks | Status pointer, or text held for the owner |
|---|---|---|---|---|---|
| **OD-01** (was B3 OPEN-B3-01; = U04) | §28, §37 | Owner | Before use; M1 for the CLI and native check | GATE-ARENA-4; OPEN-AGENT-1, OPEN-DEC-2, OPEN-SEC-1 | owner row |
| **OD-02** (was B3 OPEN-B3-02; U03) | §29 | Owner | Before M5 starts (before 2028-12-01; §43.14). Round 3: was "M5" | GATE-AUTH-4; M6 real R4 | owner row |
| **OD-03** | §29 | Owner | M6, before 2029-06-01 (§43.14). Round 3: was "trigger" | Any EC-3 standing release | owner row |
| **OD-04** | §11, §12 | Owner | M3 | GATE-NET-OSM use | owner row (D3 §11.2 owner-decision table; held text adopted r4, CO3-10) |
| **OD-05** (= OPEN-YC-10) | §21 | Owner with Gauge | M2 | Density products | owner row |
| **OD-06** | §11, §37 | Owner | M0 | OPEN-REG-10; OPEN-SRC-5 `Rank` | owner row |
| **OD-07** | §28 | Owner | M3 | First campaign | owner row |
| **OD-08** | §19 | Owner | M2 | OPEN-MAT-5 | owner row |
| **OD-09** (= OPEN-NET-2) | §12 | Owner | M3 | GATE-NET-OSM | owner row |
| **OD-10** (ERR-5) | §4 | Owner | M0 | §4 product ranking | owner row |
| **OD-11** (U05) | §1, §21 | Owner | M3 (KILL-AUTH-SHADOW) | M-P; GATE-SEC-1; GATE-YC-PARTNER scoring | owner row |
| OPEN-EPI-1 | §6 | Waybill + Roadbed | M1 | GATE-EPI-1 | owner row |
| OPEN-EPI-2 | §7 | Yard Check + Fieldbook | M2 | GATE-EPI-2 | owner row |
| OPEN-EPI-3 | §8 | Gauge + Cab | M1 | GATE-EPI-3 | owner row |
| OPEN-EPI-4 | §9 | Gauge + Train Order | M2 | GATE-EPI-4 | owner row |
| OPEN-EPI-5 → alias of OPEN-SRC-1 | §10 | Waybill + Yard Check | 2027-01-31 | GATE-SRC-EP724-XWALK | owner row |
| OPEN-EPI-6 | §10 | Gauge + Yard Check | M2 | GATE-EPI-6, GATE-YC-PROSP-01 | owner row (D2 §10 OPEN bullet; the round-2 decision rule cited MF-11, which D4 §21 ties to GATE-EPI-6 and GATE-YC-PROSP-01) |
| OPEN-SRC-1 (was B4 OPEN-B4-07) — **primary, group G1** | §11 | Waybill | W0 | GATE-SRC-EP724-ARCHIVE/-XWALK | owner row |
| OPEN-SRC-2 (was B4 OPEN-B4-01) — **primary, G2** | §11 | Waybill | M0 | GATE-SRC-FREEZE | owner row |
| OPEN-SRC-3 (was B4 OPEN-B4-05) — **primary, G3** | §11 | Waybill | M0 | GATE-SRC-HOLDOUT (WSDOT tiers) | owner row |
| OPEN-SRC-4 (was B4 OPEN-B4-08) → rides on OPEN-NET-12 | §11 | Owner + counsel | M3 | Fieldbook OSM covariates | owner row |
| OPEN-SRC-5 (was B4 OPEN-B4-15) — **primary, G4** | §11 | Waybill | M1 | Canadian crossing layer | owner row |
| OPEN-SRC-6 | §11 | Waybill | M0 | GATE-SRC-FREEZE | owner row (§11.13, now listing every "Unchecked (OPEN-SRC-6)" App. J row, including SRC-CA-022 and SRC-MX-006; held text adopted r4, CO3-10) |
| OPEN-SRC-7 | §11 | Waybill + Yard Check | M1 | Use of Canadian weekly series | owner row |
| OPEN-SRC-8 | §11 | Waybill | M1 | Those sources' use | owner row |
| OPEN-SRC-20 | §38 | Waybill + Interchange | M-P | GATE-SRC-INTEROP (partner formats) | owner row |
| OPEN-SRC-21 | §38 | Waybill | trigger | Each format admission | owner row |
| OPEN-NET-1 | §12 | Roadbed | M0 | GATE-NET-REPLAY | owner row |
| OPEN-NET-2 = OD-09 | §12 | — | — | — | alias; see OD-09 |
| OPEN-NET-3 (was B1 AN-006) | §12 | Waybill | M1 | GATE-NET-BORDER | owner row |
| OPEN-NET-4 | §12 | Roadbed | M0 (record the ADR) | — | owner text (D3 §12.15 note: resolved by keeping ATTRAPI in the Open lane, with the closure recorded in the M0 licence ADR under GATE-SRC-FREEZE; held text adopted r4, CO3-10) |
| OPEN-NET-5 → alias of OPEN-INF-1 | §12 | Fieldbook | M2 | GATE-INF-SIDING | owner row |
| OPEN-NET-6 | §12 | Roadbed | M2 | GATE-NET-IDFREEZE | owner row |
| OPEN-NET-7 | §12 | Roadbed | M1 | GATE-NET-BORDER | owner row |
| OPEN-NET-8 | §12 | Roadbed | M1 | GATE-NET-PARTY | owner row |
| OPEN-NET-9 | §12 → §15 | Train Sheet | M2 | GATE-KERN-9 | owner row (§15.23; default in §15.14 "Resolution per use case"; held text adopted r4, CO3-10) |
| OPEN-NET-10 | §12 | Roadbed | M2 | GATE-NET-LRS (Canada) | owner row |
| OPEN-NET-11 | §12 | Platform (§35) | M1 | GATE-SUITE-3 | owner row |
| OPEN-NET-12 — **primary, G15** | §12 | Owner + counsel | M3 | KILL-NET-5; OPEN-SRC-4 | owner row |
| OPEN-NET-13 (was B1 AN-002) | §12 | Roadbed | M2 | Crossing positions | owner row |
| OPEN-NET-14 | §12 | Roadbed | M0 | GATE-NET-CARRIER | owner row |
| OPEN-NET-15 | §12 | Roadbed | M2 | OPEN-EPI-1 | owner row |
| OPEN-NET-16 | §12 | Roadbed | M2; residual-class refinement only; non-blocking for GATE-NET-RIGHTS (M0) (r5, CO5-I2-2) | GATE-NET-RIGHTS residual classes (refinement only) | owner row |
| OPEN-NET-20 | §32 | Roadbed + Rail Mill | M2 | Cross-border grade products | owner row |
| OPEN-INF-1 (was B4 OPEN-B4-06) — **primary, G3 sidings** | §13 | Fieldbook | M2 | GATE-INF-SIDING | owner row |
| OPEN-INF-2 (was B4 OPEN-B4-16) | §13 | Fieldbook | M1 | GATE-INF-RULES | owner row |
| OPEN-INF-3 → alias of OPEN-REG-12 | §13 | Rule Book | M1 | GATE-REG-3 (PTC) | owner row (r3 withdrawn) |
| OPEN-INF-4 → alias of OPEN-SRC-2 | §13 | Waybill | M1 | GATE-INF-RULES | owner row |
| OPEN-INF-5 | §13 | Fieldbook | M1 | GATE-INF-RULES | owner row |
| OPEN-INF-6 | §13 | Fieldbook + Hump | M2 | GATE-YARD-2 | owner row |
| OPEN-INF-7 | §13 | Fieldbook | M3 | GATE-NET-IDENT | owner row |
| OPEN-INF-8 (was B4 OPEN-B4-12) — **primary, G2 block copy** | §13 | Fieldbook | M2 | KILL-YC-5 | owner row |
| OPEN-INF-9 (new, r5) | §13 | Fieldbook | M4 | GATE-INF-H2H (R-CA and R-MX stay unsampled, with no H2H claim there, until decided) | owner row (§13.15) |
| OPEN-INF-10 (new r7; DR OP-01) | §13 | Fieldbook with Roadbed | M3, before GATE-NET-IDENT | GATE-NET-IDENT (every structure and unknown interval stays `Unsupported` until decided) | owner row (§13.15) |
| OPEN-INF-11 (new r7; DR OP-16) | §13 | Fieldbook | Until found (scenario sweep meanwhile) | PO-INF-15's pattern-conditioned HC-4 on real support (swept or omitted until decided) | owner row (§13.15) |
| OPEN-GEN-1 (was B6 OPEN-B6-11) — **primary, G9** | §14 | Test Track + independent evaluator | M2 | GATE-GEN-INDEPENDENT, KILL-PHYS-GYM | owner row (r3 withdrawn) |
| OPEN-GEN-2 | §14 | Test Track + Rule Book | M1 | GATE-GEN-SEAL | owner row |
| OPEN-GEN-3 | §14 | Yard Check + Test Track | M1 | GATE-GEN-COVERAGE | owner row |
| OPEN-GEN-4 | §14 | Roundhouse + Train Sheet | M1 | GATE-GYM-SHORTLINE | owner row (resolved by D4 §14.4's "Shortline-1-mini" resolution, filed by BD-0273; round 3) |
| OPEN-GEN-5 (new r7; DR A-06) | §14 | Test Track with the independent evaluator | After the M4 discovery rehearsal (BD-0384) | GATE-GEN-ADVERSARY (no robustness receipt before it) | owner row (§14.10) |
| OPEN-YC-1 (was B4 OPEN-B4-01/12/16) → umbrella of OPEN-SRC-2, OPEN-INF-2, OPEN-INF-8 | §21 | Waybill + Yard Check | M2 | GATE-YC-HOLD-01 | owner row |
| OPEN-YC-2 (was B4 OPEN-B4-02) | §21 | Yard Check + Roadbed | M1 | GATE-YC-PARITY-01 | owner row |
| OPEN-YC-3 (was B4 OPEN-B4-03/04) | §21 | Yard Check + Waybill | trigger | GATE-YC-NEI | owner row |
| OPEN-YC-4 (was B4 OPEN-B4-05/06) → alias of OPEN-SRC-3 and OPEN-INF-1 | §21 | Fieldbook + audit steward | M0 | GATE-SRC-HOLDOUT | owner row |
| OPEN-YC-5 → alias of OPEN-SRC-1 | §21 | Waybill + Yard Check | W0 | GATE-SRC-EP724-* | owner row |
| OPEN-YC-6 (was B4 OPEN-B4-10/11/15) → partial alias of OPEN-SRC-5 | §21 | Yard Check + jurisdiction leads | M2 (coverage and population alignment; BD-0243 decides the closure at M4; r6) | KILL-YC-6 | owner row |
| OPEN-YC-7 (was B4 OPEN-B4-14) | §21 | Tariff + Yard Check | M2 | GATE-YC-HOLD-02 | owner row |
| OPEN-YC-8 | §21 | Yard Check + Geometry Car | M1 | GATE-YC-SYN-01 | owner row |
| OPEN-YC-9 (H-008) → follows OD-11 | §21 | Owner + data steward | M-P | GATE-YC-PARTNER | owner row |
| OPEN-YC-10 = OD-05 | §21 | — | — | — | alias; see OD-05 |
| OPEN-KERN-1 | §15 | Train Sheet + Yard Check | M1 | GATE-KERN-1 world sizing | owner row |
| OPEN-KERN-2 | §15 | Train Sheet | M0 | GATE-KERN-1 | owner row |
| OPEN-KERN-3 | §15 | Fieldbook | M1 | GATE-INF-RULES | owner row |
| OPEN-KERN-4 | §15 | Rule Book | M2 | GATE-KERN-6 | owner row |
| OPEN-KERN-5 (U02) | §15 | Owner + Roundhouse | M2 | GATE-KERN-9 use in the gym | owner row |
| OPEN-KERN-6 | §15 | Ballast | M0 | GATE-DET-REPLAY | owner row |
| OPEN-KERN-7 | §15 | Train Sheet | M2 | GB-KERN-2 | owner row |
| OPEN-KERN-8 | §15 | Train Sheet | M1 | GATE-KERN-4 | owner row |
| OPEN-KERN-9 | §15 | Cab registry (§31) | M1 | GATE-CAB-3 | owner row (§15.23, with the RC-608/RC-610 note; the stale §15.8 sentence fixed; held text adopted r4, CO3-11) |
| OPEN-KERN-10 — **primary, G8** | §15 | Rule Book + Section Gang | M1 | GATE-PLAN-4 power plan | owner row |
| OPEN-KERN-11 | §15 | Train Sheet | M1 | GATE-KERN-3 | owner row |
| OPEN-KERN-12 (new r7; DR OP-07) | §15 | Train Sheet + Rule Book (§26) | M2 for the US rows' receipt; M3 for CA and MX | PO-KERN-22 per jurisdiction (US rows are FACT in D7 §26.9) | owner row (§15.23) |
| OPEN-MICRO-1 | §15 | Timetable | M2 | GATE-MICRO-1 | owner row |
| OPEN-MICRO-2 | §15 | Timetable | trigger | Cross-ISA T2 comparisons | owner row |
| OPEN-MICRO-3 (= ID-29) | §15 | Waybill licence review | M1 | Micro tables export | owner row |
| OPEN-MICRO-4 | §15 | Timetable | M2 | GB-MICRO-2 | owner row |
| OPEN-MICRO-5 (new r7; DR OP-06) | §15 | Timetable | M2 for the first admitted scope | PO-MICRO-6, GATE-MICRO-1 (a scope without admitted pneumatic evidence stays `SimpleOnly` or `Unsupported`) | owner row (§15.23) |
| OPEN-PLAN-1 | §16 | Trip Plan + Waybill | M3 | GATE-PLAN-2 (external) | owner row |
| OPEN-PLAN-2 | §16 | Suite consumption (§34) | M1 | GATE-SUITE-1 | owner row |
| OPEN-PLAN-3 | §16 | Yard Check | M2 | Trip-plan KPIs | owner row |
| OPEN-PLAN-4 → alias of OPEN-KERN-10 | §16 | Rule Book | M1 | GATE-PLAN-4 | owner row |
| OPEN-PLAN-5 | §16 | Owner | trigger | Real-mode solver use | owner row |
| OPEN-YARD-1 | §17 | Hump + Fieldbook | M2 | GATE-YARD-2 | owner row |
| OPEN-YARD-2 | §17 | Yard Check | M1 | GATE-YC-PROSP-01 registration | owner row |
| OPEN-YARD-3 (= ID-32) | §17 | Yard Check | M2 | Yard KPIs | owner row (r3 withdrawn) |
| OPEN-YARD-4 → alias of OPEN-SRC-1 | §17 | Waybill | 2027-01-31 | GATE-SRC-EP724-XWALK | owner row (§17.14, default aligned to OPEN-SRC-1, archive primary; held text adopted r4, CO3-11) |
| OPEN-CREW-1 — **primary, G10 (HOS month)** | §20 | Extra Board + Rule Book | M1 | GATE-CREW-2 | owner row |
| OPEN-CREW-2 → alias of OPEN-REG-8 | §20 | Rule Book | M3 with WP-50 (r5, D5 §20.4, D7 §26.15; was M2) | GATE-CREW-4 (CA) | owner row (round 3, I3 hand-off: the round-2 restatement had drifted from D5 §20 and is withdrawn) |
| OPEN-CREW-3 — **primary, G7** (= ID-10 "OPEN-CREW-MX") | §20 | Extra Board | M2 | GATE-CREW-4 (MX) | owner row |
| OPEN-CREW-4 | §20 | Extra Board + Yard Check | M2 | GATE-CREW-3 | owner row |
| OPEN-CREW-5 | §20 | Rule Book | M1 | GATE-CREW-2 | owner row |
| OPEN-CREW-6 | §20 | Owner + partner | M-P | Real crew desk | owner row |
| OPEN-ASSET-1 (was B6 OPEN-B6-05) | §18 | Yard Check + Section Gang | M3 (BD-0285's cause-code audit; the default, verified code groups only, holds until then; r6b, CO6-I3-15 (c): was M1, before its producer) | GATE-ASSET-1 | owner row |
| OPEN-ASSET-2 (was B6 OPEN-B6-06) | §18 | Waybill + Section Gang | M3 (BD-0285's coverage and definition ledger; the default, missing schedules marked and interval anchors, holds until then; r6b, CO6-I3-15 (c): was M2) | GATE-ASSET-2 | owner row |
| OPEN-ASSET-3 (was B6 OPEN-B6-08) | §18 | Rail Mill + Section Gang | M2 | GATE-ASSET-4 | owner row |
| OPEN-ASSET-4 (was B6 OPEN-B6-09) | §18 | Waybill + Section Gang | M2 | GATE-ASSET-3 | owner row |
| OPEN-ASSET-5 | §18 | Section Gang + Yard Check | M-P | Location-specific claims | owner row |
| OPEN-MOW-1 (was B6 OPEN-B6-12) | §18 | Rule Book | M3 | GATE-MOW-1 | owner row |
| OPEN-MOW-2 (was B6 OPEN-B6-07) | §18 | Paymaster | M2 | GATE-MOW-3 | owner row |
| OPEN-MOW-3 | §18 | Rule Book | M3 | GATE-REG-3 (CA/MX) | owner row |
| OPEN-MAT-1 (was B6 OPEN-B6-01) | §19 | Platform owner | M1 | GATE-FSIM-RECONV | owner row |
| OPEN-MAT-2 (was B6 OPEN-B6-02) | §19 | Rail Mill + Waybill | M2 | GATE-MAT-2 | owner row |
| OPEN-MAT-3 (was B6 OPEN-B6-03) | §19 | Rail Mill + Yard Check | M3 | GATE-MAT-4 | owner row |
| OPEN-MAT-4 (was B6 OPEN-B6-04) | §19 | Rail Mill | M2 | GATE-MAT-2 | owner row |
| OPEN-MAT-5 (was B6 OPEN-B6-10) → follows OD-08 | §19 | Owner + Waybill | M2 | OD-08 | owner row |
| OPEN-MAT-6 (was B6 OPEN-B6-11) → alias of OPEN-GEN-1 | §19 | Test Track + Yard Check | M2 | GATE-MAT-4 | owner row |
| OPEN-MAT-7 | §19 | Rail Mill | M2 | GATE-MAT-1, -2 | owner row |
| OPEN-ECON-1 (was B5 OPEN-1) | §22 | Tariff | M1 | GATE-ECON-4 | owner row |
| OPEN-ECON-2 | §22 | Tariff + Yard Check | trigger | GATE-ECON-7 | owner row |
| OPEN-ECON-3 | §22 | Tariff | M2 | GATE-ECON-5 | owner row (r3 withdrawn) |
| OPEN-ECON-4 | §22 | Tariff | M2 | GATE-ECON-9 | owner row |
| OPEN-ECON-5 (was B5 OPEN-10) | §22 | Train Sheet + Tariff | M1 | GATE-ECON-1 | owner row |
| OPEN-ECON-6 (was B5 AN-005) | §22 | Tariff | M-P | GB-ECON-5 | owner row |
| OPEN-ECON-7 | §22 | Waybill | M2 | GATE-ECON-6, GATE-ECON-10 | owner row |
| OPEN-ECON-8 (was B5 §10) — **group G17** | §22 | Owner + counsel | trigger | Real pricing effects | owner row |
| OPEN-FA-1 (was B5 OPEN-8) | §23 | Paymaster | M-P | Real-mode AR | owner row |
| OPEN-FA-2 (= mining OPEN-BULL-2) | §23 | Paymaster + FA | M2 | GATE-FA-1, GATE-FA-2, KILL-FA-1 | owner row (§23.17; merged into the existing owner row with its benchmark dimensions, MF-7, BD-0209; held text adopted r4, CO3-12) |
| OPEN-FA-3 | §23 | Paymaster | trigger | KILL-FA-1 fallback | owner row |
| OPEN-FA-4 (CF-06) | §23 | Paymaster + Section Gang | M2 | GATE-MOW-3 | owner row |
| OPEN-FA-5 | §23 | Paymaster | M1 | GATE-FA-7 | owner row |
| OPEN-FA-6 (R3 §3.8) | §23 | Paymaster | M2 | GATE-FA-1 | owner row |
| OPEN-FA-7 (R3 §3.8) | §23 | Paymaster | M5 | GATE-FA-3 | owner row |
| OPEN-DEC-1 | §24 | Train Order | M1 | GATE-DEC-2 | owner row |
| OPEN-DEC-2 → follows OD-01 | §24 | Owner | M1 | GATE-SUITE-1 | owner row |
| OPEN-DEC-3 | §24 | Train Order + AFE | M2 | GATE-DEC-3 | owner row |
| OPEN-DEC-4 (new r7; DR A-01) | §24 | Train Order + Gauge (D2 §9.3) | M4, before GATE-DEC-4 | GATE-DEC-4 (the axes already on the card's `FlipBoundary` records meanwhile) | owner row (§24.14) |
| OPEN-CAP-1 (was B5 OPEN-9) | §25 | AFE | M2 | GATE-CAP-1 | owner row |
| OPEN-CAP-2 (was B5 OPEN-6) | §25 | AFE | M2 | GATE-CAP-2 | owner row (r3 withdrawn) |
| OPEN-CAP-3 | §25 | AFE + Roadbed | M2 | GATE-CAP-3 | owner row |
| OPEN-CAP-4 | §25 | Owner | M3 | — | owner row |
| OPEN-CAP-5 (new r7; DR A-05) | §25 | AFE + Trip Plan (§16) + Crew (§20) | After GATE-CAP-5 (M5) | Inverse design beyond exhaustive small cases | owner row (§25.16) |
| OPEN-REG-1 (was B5 OPEN-3) | §26 | Rule Book | M2 | GATE-REG-1 | owner row |
| OPEN-REG-2 (was B5 OPEN-4) | §26 | Rule Book | M2 (with GATE-REG-2; r6, CO6-I4-5 (c): was M1) | GATE-REG-2 | owner row (r3 withdrawn) |
| OPEN-REG-3 (was B5 OPEN-11) | §26 | Rule Book | M2 (with GATE-REG-2; r6, CO6-I4-5 (c): was M1) | GATE-REG-2 | owner row |
| OPEN-REG-4 (was B5 OPEN-2) | §26 | Rule Book | M2 | GATE-ECON-9 | owner row (r3 withdrawn) |
| OPEN-REG-5 | §26 | Rule Book | M2 | GATE-REG-1 | owner row |
| OPEN-REG-6 (was B5 OPEN-5) | §26 | Rule Book | M3 | Mexican economics | owner row (r3 withdrawn) |
| OPEN-REG-7 (was B5 OPEN-7) | §26 | Rule Book + AFE | M2 | GATE-DEC-2 abandonment card | owner row (r3 withdrawn) |
| OPEN-REG-8 — **primary, G6** | §26 | Rule Book + Extra Board | M3 with WP-50 (r5, D5 §20.4, D7 §26.15; was M2) | GATE-CREW-4 (CA) | owner row (r3 withdrawn) |
| OPEN-REG-9 | §26 | Rule Book | M2 | Regulatory intelligence | owner row (r3 withdrawn) |
| OPEN-REG-10 → follows OD-06 | §26 | Rule Book + owner | M1 | Test Track hazmat | owner row |
| OPEN-REG-11 → alias of OPEN-CREW-3 | §26 | Rule Book | M2 | GATE-CREW-4 (MX) | owner row |
| OPEN-REG-12 — **primary, G5** | §26 | Rule Book + Fieldbook | M1 | GATE-REG-3 (PTC), PO-YC-8 | owner row (r3 withdrawn) |
| OPEN-GYM-1 (was B3 OPEN-B3-08) | §27 | Integrator | M1 | — | owner row (§27.18; held text adopted r4, CO3-13). **Closed: ADR-01** (r4, recorded by the §42 owner under §42.1): the gym gates' milestones are the "When" column of the §27.17 gate table, which §40.3 indexes and §43.12 records; spine §9 and B8 §4 fix M1 for Shortline-1, and GATE-GYM-4 and -5 fall before the first campaign (M3) |
| OPEN-GYM-2 | §27 | Roundhouse | M3 | GATE-GYM-5 | owner row |
| OPEN-GYM-3 | §27 | Roundhouse | M2 | GATE-AGENT-1 | owner row |
| OPEN-ARENA-1 (was B3 OPEN-B3-06) — **group G17** | §28 | Owner + counsel | M3 | First pricing campaign | owner row |
| OPEN-ARENA-2 (was B3 OPEN-B3-07) | §28 | Owner | M3 | GATE-ARENA-1 | owner row |
| OPEN-ARENA-3 (was B3 OPEN-B3-09) | §28 | Owner (budget) | M3 | OPEN-CAB-3 | owner row |
| OPEN-ARENA-4 | §28 | Roundhouse | M3 | KILL-ARENA-TV | owner row |
| OPEN-ARENA-5 | §28 | Owner | M3 | Public families | owner row |
| OPEN-AUTH-1 (was B3 OPEN-B3-03) | §29 | Owner, after a partner | M-P | OD-02 option (b) | owner row |
| OPEN-AUTH-2 (was B3 OPEN-B3-04) | §29 | Counsel | M-P | GATE-AUTH-1 at a partner | owner row (§29.17; held text adopted r4, CO3-13) |
| OPEN-AUTH-3 (was B3 OPEN-B3-05) | §29 | Owner + partner | M-P | R4 crew calls | owner row |
| OPEN-AUTH-4 | §29 | Owner + partner | M5 | GATE-AUTH-4 | owner row |
| OPEN-AGENT-1 → follows OD-01 | §30 | Owner | M1 | GATE-ARENA-4 | owner row |
| OPEN-AGENT-2 | §30 | Dispatcher | M2 | GATE-AGENT-1 | owner row |
| OPEN-AGENT-3 | §30 | Owner + partner | M-P | Real-mode auditor | owner row |
| OPEN-CAB-1 | §31 | Cab + Ballast | trigger | OPEN-RT-3 | owner row |
| OPEN-CAB-2 | §31 | Cab | trigger | GATE-SUITE-ONEASUP | owner row |
| OPEN-CAB-3 | §31 | Owner | M3 | — | owner row |
| OPEN-RT-1 → cites OPEN-CREW-1 | §32 | Extra Board + Rule Book | M1 | GATE-DET-INPUTS | owner row |
| OPEN-RT-2 | §33 | Ballast + Cab | M1 | GATE-RT-1 | owner row |
| OPEN-RT-3 | §33 | Ballast | M2 | OPEN-CAB-1 | owner row |
| OPEN-SUITE-1 | §34 | Suite maintainers + Ballast | M0 | GATE-SUITE-1 | owner row |
| OPEN-SUITE-2 | §35 | Ballast | M1 | GATE-SUITE-9 | owner row |
| OPEN-SUITE-3 (new r7; DR A-07) | §34 (§34.5) | Suite maintainers with Paymaster | M5 | GATE-SUITE-10's first joint study (default: digest-pinned CSV-plus-manifest export, analytical ledgers only, no FA certification claimed for the mine) | owner text (§34.5) |
| OPEN-DET-1 | §36 | Timetable + Geometry Car | M2 | GATE-DET-TABLE | owner row |
| OPEN-SEC-1 → follows OD-01, OD-11 | §37 | Owner + counsel + steward | M-P | GATE-SEC-1 | owner row |

### 42.3 Overlap groups

Groups are navigation. The index records each linked obligation and its relation: exact alias, required component of an
umbrella or partial alias, or dependency/citation. Resolve closure by those links, with a separate disposition for every
unresolved component. Validate the links and reject alias cycles. Fixtures: closing OPEN-SRC-3 leaves OPEN-YC-4's
OPEN-INF-1 component open; resolving OD-01 leaves OPEN-SEC-1's partner terms governed by OD-11. A closed exact alias
and an umbrella whose last required obligation closes are positive controls. Each group still names its primary item, and
aliases keep their IDs (r4, R4 review F item 10; was "closing the primary closes them").

| Group | Primary | Aliases and partial aliases | Subject |
|---|---|---|---|
| G1 | OPEN-SRC-1 | OPEN-YC-5, OPEN-EPI-5, OPEN-YARD-4 (all from B4 OPEN-B4-07) | EP 724 portal coverage and continuity |
| G2 | OPEN-SRC-2 (field semantics); OPEN-INF-2 (service fields); OPEN-INF-8 (block copy) | OPEN-INF-4; OPEN-YC-1 (umbrella of B4 OPEN-B4-01/12/16) | Form 71 semantics |
| G3 | OPEN-SRC-3 (WSDOT); OPEN-INF-1 (sidings) | OPEN-YC-4; OPEN-NET-5 | WSDOT tiers; NAIP siding audit |
| G4 | OPEN-SRC-5 | OPEN-YC-6 (TC GCI part) | TC Grade Crossings Inventory |
| G5 | OPEN-REG-12 | OPEN-INF-3 | §236.0(d)(2) exception |
| G6 | OPEN-REG-8 | OPEN-CREW-2 | Canadian duty and rest |
| G7 | OPEN-CREW-3 (default per ID-10) | OPEN-REG-11; ID-10's "OPEN-CREW-MX" | Mexican crew rules |
| G8 | OPEN-KERN-10 | OPEN-PLAN-4 | 49 CFR 229 locomotive rules |
| G9 | OPEN-GEN-1 | OPEN-MAT-6 (both from B6 OPEN-B6-11) | Independent physics families |
| G10 | OPEN-CREW-1 (HOS month) | OPEN-RT-1 (general calendar contract, cites G10) | Crew calendars and day boundaries |
| G11 | OD-05; OD-09 | OPEN-YC-10; OPEN-NET-2 | Owner decisions with OPEN aliases |
| G12 | ID-29 ruling | OPEN-MICRO-3 | Davis coefficients |
| G13 | ID-32 ruling | OPEN-YARD-3 (and OPEN-PLAN-3 for EP 787) | EP 787 definitions |
| G14 | App. B.6 refusal-code table | OPEN-KERN-9 | Final kernel refusal-code numbers; the family ruling is settled by ID-42, so what remains is the adoption record and the cross-surface proof |
| G15 | OPEN-NET-12 | OPEN-SRC-4 | ODbL counsel memo |
| G16 | OD-01 | OPEN-DEC-2, OPEN-AGENT-1, OPEN-SEC-1 (provider part) | Provider lanes |
| G17 | OPEN-ARENA-1 (artifacts); OPEN-ECON-8 (real effects) | — (one counsel review covers both) | Antitrust |

## Appendix B · Brenner verdict register and ID crosswalk

### B.1 Reading rule

B8 is binding. Its §1 register is condensed here to one row per hypothesis or item, with the plan section that carries it
and the gates or kills that can still overturn it. "CP" is confirmed-provisional: built as the design, under named gates.
B8 records that the adjudicator came from the same model family as B1–B6, a correlated-judgment risk (RISK-21); every B7
attack resting on arithmetic or a primary legal source was adopted unless shown wrong.

### B.2 Verdict register (B8 §1, condensed)

| B-file | Hypothesis or item | B-file state | B7 attack | Final state (B8) | Plan § | Gates and kills that can still overturn it |
|---|---|---|---|---|---|---|
| B1 | H-003 claim ledger over a junction-anchored link carrier; projections regenerated | CP | C-B1-01, C-B1-02 | **CP, amended** (valid time from instruments or bounded-lag intervals) | §12 | GATE-NET-CARRIER, GATE-NET-REPLAY, KILL-NET-1 |
| B1 | H-007 identifiability-classed latents | CP | none | **CP** | §13 | GATE-NET-IDENT, KILL-NET-4 |
| B1 | H-009 physically separate licence lanes | CP | survived | **CP** | §11, §12 | GATE-NET-LIC, GATE-SRC-LIC |
| B1 | H-012 twin-minted IDs, footprints, lineage | CP | DR-1 | **CP internal; external freeze deferred** | §12 | GATE-NET-IDFREEZE, KILL-NET-2 |
| B1 | Lineage potency and conflation | — | C-B1-03 | **adopted** (separate persistence, Jaccard, precision; 6% fixture) | §12, §39 | F-LIN-1…6, KILL-NET-2 |
| B1 | H-001, -002, -005, -008, -010, -011, -013 | refuted or merged | — | **unchanged** | — | — |
| B2 | H-003 meso integer-tick DES; micro compiles tables; macro screen; replication parallelism | CP | C-B2-01 (critical), C-B2-02, C-B2-03, C-B2-04 | **CP, amended; critical fix before M1 exit** | §15 | GATE-KERN-1…4, GATE-MICRO-2, KILL-KERN-D0 |
| B2 | H-004 entities as asupersync tasks | refuted | survived (E102 corrected, ERR-1) | **refuted** (binding reasons per MF-3) | §15, §33 | KILL-KERN-TASKS |
| B2 | H-001, -002, -005, -006, -007 | as B2 | — | **unchanged** | §15 | KILL-MICRO-LIVE |
| B2 | Runtime boundary (bounded admission, `scoped_cpu`) | — | C-B2-04 | **adopted** | §15, §33 | GATE-KERN-5, GATE-RT-1 |
| B3 | Event-driven decision points, frozen artifact as authority unit, belief/truth split, requirements-then-value | DESIGN | survived; CF-02 | **CP** | §27 | GATE-GYM-1, GATE-GYM-7 |
| B3 | Effect class × rung contract | DESIGN | C-B3-01 (critical) | **amended**: one exhaustive policy matrix | §29 | GATE-AUTH-MATRIX, KILL-AUTH-MATRIX |
| B3 | Movement and safety-critical class | absent | survived | **CP (legal floor)**; EC-5 absent (ID-2) | §29 | GATE-AUTH-1 |
| B3 | Promotion evidence | DESIGN | C-B3-02 | **amended**: causal claims need an identifying design | §29 | GATE-AUTH-3, GATE-AUTH-4, KILL-AUTH-STANDING |
| B3 | Terminal value | DESIGN | C-B3-03 | **amended**: productive continuation or realizable proceeds (ID-19) | §25, §28 | GATE-ARENA-2, GATE-GYM-4, KILL-ARENA-TV |
| B3 | One registry, one daemon | DESIGN | DR-3 | **amended**: separate release process | §29, §31 | GATE-AUTH-6, GATE-SEC-2, KILL-CAB-UNIFIED |
| B3 | `frr-mcp` as a separate binary | DESIGN | survived (asupersync =0.6.2 pin) | **CP** | §31, §34 | GATE-SUITE-ONEASUP |
| B4 | H-003 functionals on a resolution lattice | CP | C-B4-01 | **CP, amended**: contraction alone never means identified | §7, §21 | GATE-EPI-2, KILL-EPI-2, F-ID-1/2 |
| B4 | County GTM from EPA NEI | FACT/DESIGN | C-B4-02 | **downgraded**: inventory-allocated fuel proxy first | §21 | GATE-YC-NEI |
| B4 | H-007 joint engineering-grammar model (Fieldbook) | CP | C-B4-03; DR-4 | **downgraded to ACTIVE**: rules plus error models are the baseline | §13 | GATE-INF-H2H, KILL-INF-1 |
| B4 | Holdout design | DESIGN | C-B4-03 | **amended**: lowest baseline; grouped audits; planted stale batch | §13, §21 | GATE-YC-HOLD-01/02, GATE-SRC-HOLDOUT |
| B4 | H-008 partner necessity by product | active | — | **ACTIVE** | §21 | GATE-YC-PARTNER |
| B4 | Form 55 geography | AN-001 | survived | **FACT**: system × month marginal (ERR-2, CF-09) | §21 | — (MF-6 applies) |
| B4 | EP 724 archive | urgent | — | **DO NOW (week 0)** | §11 | GATE-SRC-EP724-ARCHIVE |
| B5 | Decision-indexed cost hierarchy; C3 on congested resources | CP | DR-5 | **CP, amended**: bounded local approximation admissible | §22 | GATE-ECON-1, GATE-ECON-8, KILL-ECON-1/2 |
| B5 | Capital as a set function | CP | C-B5-01 | **CP, amended**: forced joint evaluations, cross-cluster bundles | §25 | GATE-CAP-1…3, KILL-CAP-1/2 |
| B5 | Demand and elasticity | DESIGN | C-B5-02 | **amended**: FAF fit admits baseline demand only; EVSI not EVPI | §22, §24 | GATE-ECON-3, GATE-ECON-7, GATE-DEC-1 |
| B5 | FA posture: sole book of record, out of the training loop | CP | C-B5-03 | **CP, amended**: durable pending pairs, receipt-based recovery | §23 | GATE-FA-5, GATE-FA-6, KILL-FA-1…3 |
| B5 | OR never an objective; classification invariance | CP | survived | **CP** | §22, §23 | PO-ECON-2, GATE-FA-4 |
| B5 | Regulation as versioned data | CP | C-B5-04 | **amended**: operative, proposed repeal, vacated, remand pending | §26 | GATE-REG-1, KILL-REG-1 |
| B5 | Sealed private facts plus disclosure mirror | DESIGN | — | **CP** | §14, §26 | KILL-GEN-2 |
| B6 | H-003 physics-informed empirical cards | CP | C-B6-01 | **CP for architecture; physics advantage HYPOTHESIS** | §18, §19 | KILL-PHYS-GYM, GATE-MAT-4 |
| B6 | Regulatory inspection state | DESIGN | C-B6-02 | **amended**: §213.237 as its own state machine | §18, §26 | GATE-MOW-1, FX-MOW-1…5 (FX-MOW-5 added in round 2) |
| B6 | H-004 frankensim posture | CP | C-B6-03 | **CP, amended**: pack-by-pack statuses | §19 | GATE-MAT-1, GATE-FSIM-RECONV, KILL-MAT-2 |
| B6 | H-007 licence wall as binding constraint | REFUTED | DR-6 | **downgraded to OPEN** | §19 | KILL-MAT-4 |
| B6 | H-006 fuel is the bigger money line | deferred | — | **DEFERRED** to the Train Sheet energy model | §15 | GB-MICRO-2 |

### B.3 Cross-file resolutions CF-01…CF-09 (B8 §2, all adopted)

| CF | Resolution (short) | Owner § | Register rows |
|---|---|---|---|
| CF-01 | Network identity: Roadbed owns network IDs and spans; Section Gang owns asset IDs and span mappings | §12, §18 | GATE-NET-REPLAY, PO-ASSET-1 |
| CF-02 | Decision boundary: private actuation validation separate from the belief-based proposal API; Twin A/Twin B | §27 | GATE-GYM-7, KILL-EPI-1 |
| CF-03 | Units and time: one epoch, `i64` ms tick, kg·mm in `i128` | §32 | GATE-DET-INPUTS |
| CF-04 | Licensing and synthetic worlds: three lanes; two topology families; one `frr-gen` owner | §11, §14 | GATE-SRC-LIC, GATE-GEN-SEAL |
| CF-05 | Reality and color: qualification scoped to estimand × support × vintage × role | §7, §15 | GATE-KERN-7, GATE-EPI-2 |
| CF-06 | FA posting: one Paymaster bridge; training on `frr-ledger` (ID-21) | §23 | GATE-FA-7, KILL-GYM-FA |
| CF-07 | Refusal IDs: one registry (ID-7) | §31 | GATE-CAB-3; App. B.6 |
| CF-08 | Commercial cost vs maintenance: duals generate candidates only | §18, §22 | GATE-MOW-2, KILL-MOW-1 |
| CF-09 | Form 55 geography: system × month marginal | §21 | MF-6 on KILL-YC-1 |

### B.4 Disagreement register DR-1…DR-6 (B8 §3)

| DR | Topic | Adjudicated | Deciding observation | Register row |
|---|---|---|---|---|
| DR-1 | B1 identity freeze | B7: mint now, defer external freeze | Second release-pair replay with measured false joins | GATE-NET-IDFREEZE |
| DR-2 | B2 micro revival trigger | B7: micro on demand as a decision challenger | Policy-choice and regret on small networks | GATE-MICRO-2 |
| DR-3 | B3 one daemon | B7: separate release process | Capability, revocation and indeterminate-outcome isolation | GATE-AUTH-6, GATE-SEC-2 |
| DR-4 | B4 Fieldbook status | B7: joint model active; rules plus error models baseline | Sealed head-to-head with decision gain | GATE-INF-H2H |
| DR-5 | B5 C3 exclusivity | Synthesis: C3 reference, bounded approximation admissible | Decision-error comparison near the knee | GATE-ECON-8 |
| DR-6 | B6 licence wall | B7: not refuted for rail fatigue and wear rows | One rights-cleared pack through all four steps | GATE-MAT-1, KILL-MAT-4 |

### B.5 Crosswalk: every "(was …)" ID in the drafts to its plan ID

Built mechanically from the 329 "(was …)" annotations in D1–D9 (duplicates merged; "same ID" means the B-file used the
plan ID already). Read "plan ID ← old ID". Old IDs are never rows in §40 or §42.

| Source | Kind | Plan ID ← old ID |
|---|---|---|
| B1 | GATE | GATE-NET-BORDER ← G-NET-BORDER, S6 · GATE-NET-BUILD ← time clause of B1 GATE-NET-CARRIER; T-009 · GATE-NET-CARRIER ← G-NET-CARRIER, S1; moved from M1 to M0 per spine §9 "carrier coverage" · GATE-NET-IDENT ← GATE-NET-IDENT, S8 · GATE-NET-LIC ← GATE-NET-LIC · GATE-NET-LIN ← G-NET-LIN, S2 · GATE-NET-LRS ← GATE-NET-LRS, S5 · GATE-NET-OSM ← GATE-NET-OSM, S7 · GATE-NET-PARTY ← G-NET-PARTY, S3 · GATE-NET-PT ← GATE-NET-PT, S4 · GATE-SRC-MIRROR ← GATE-NET-SRC, stage S0 |
| B1 | OPEN | OPEN-NET-1 ← same ID · OPEN-NET-3 ← AN-006 · OPEN-NET-5 ← same ID · OPEN-NET-6 ← same ID · OPEN-NET-7 ← same ID · OPEN-NET-8 ← same ID · OPEN-NET-10 ← same ID · OPEN-NET-11 ← same ID · OPEN-NET-12 ← same ID · OPEN-NET-13 ← AN-002 |
| B1 | A | A-INF-6 ← A-007 · A-INF-7 ← A-006 · A-NET-1 ← A-001 · A-NET-2 ← A-002 · A-NET-3 ← A-003 · A-NET-4 ← A-004 · A-NET-5 ← A-008 · A-NET-6 ← A-009 · A-NET-7 ← A-010 · A-NET-10 ← A-011 in part · A-SRC-1 ← A-005 · A-SRC-2 ← A-011 |
| B1 | GB | GB-INF-1 ← GB-NET-4 |
| B1 | RC | RC-106 ← FRR-REF-106 |
| B2 | GATE | GATE-KERN-1 ← GATE-KERN-01, amended C-B2-04 · GATE-KERN-2 ← GATE-KERN-02 · GATE-KERN-6 ← GATE-TIER-02 · GATE-KERN-7 ← GATE-REALITY, amended CF-05 · GATE-MICRO-1 ← GATE-TIER-01, arrival part |
| B2 | KILL | KILL-KERN-D0 ← KILL-INT-D0 · KILL-KERN-FSDEP ← KILL-FSIM-DEP · KILL-KERN-TASKS ← KILL-H004 |
| B2 | PO | PO-CREW-1 ← PO-CREW-01, amended C-B2-02 · PO-GYM-6 ← PO-GYM-06, amended by C-B2-03 · PO-KERN-1 ← PO-KERN-01 · PO-KERN-2 ← PO-KERN-02 · PO-KERN-3 ← PO-KERN-03, amended CF-01/03/06 · PO-KERN-7 ← PO-SAFE-01 · PO-KERN-8 ← PO-SAFE-02 · PO-KERN-11 ← PO-RNG-01, amended C-B2-03 · PO-KERN-13 ← PO-SNAP-01 · PO-KERN-14 ← PO-SNAP-02 · PO-KERN-17 ← PO-TIER-03 |
| B2 | OPEN | OPEN-CREW-1 ← OPEN-5 · OPEN-KERN-1 ← OPEN-1 · OPEN-KERN-2 ← OPEN-2 · OPEN-KERN-3 ← OPEN-3 · OPEN-KERN-4 ← OPEN-4 · OPEN-KERN-5 ← OPEN-7 · OPEN-KERN-6 ← OPEN-11 · OPEN-KERN-7 ← OPEN-12 · OPEN-KERN-8 ← OPEN-13 · OPEN-KERN-10 ← OPEN-9 · OPEN-MICRO-1 ← OPEN-6 · OPEN-MICRO-2 ← OPEN-10 · OPEN-YARD-1 ← OPEN-8 |
| B2 | A | A-KERN-1 ← A-001 · A-KERN-2 ← A-002 · A-KERN-3 ← A-003 · A-KERN-4 ← A-004 · A-KERN-5 ← A-006 · A-KERN-6 ← A-009 · A-KERN-7 ← A-010 · A-KERN-8 ← A-011 · A-MICRO-1 ← A-005, corrected · A-MICRO-2 ← A-007 |
| B2 | GB | GB-KERN-1 ← GB-2 · GB-KERN-2 ← GB-3 · GB-KERN-3 ← GB-4, with E102 corrected · GB-MICRO-1 ← GB-1 |
| B3 | GATE | GATE-ARENA-1 ← GATE-QUAL-RR-01 · GATE-AUTH-1 ← GATE-INT-01 · GATE-AUTH-2 ← GATE-INT-02 · GATE-AUTH-3 ← GATE-INT-03; now a separate metric per C-B3-02 · GATE-CAB-1 ← GATE-ROBOT-RR-01; mining GATE-ROBOT-01 · GATE-CAB-2 ← GATE-PARITY-01 · GATE-GYM-1 ← GATE-GYM-01 · GATE-GYM-2 ← GATE-GYM-02 · GATE-GYM-3 ← GATE-GYM-03 · GATE-GYM-4 ← GATE-GYM-04 · GATE-GYM-5 ← GATE-GYM-05 · GATE-GYM-6 ← GATE-GYM-06 |
| B3 | KILL | KILL-AGENT-LLMOPS ← KILL-LLM-OPS · KILL-AUTH-SHADOW ← KILL-SHADOW · KILL-CAB-ADAPTER ← KILL-ADAPTER · KILL-CAB-UNIFIED ← KILL-UNIFIED, narrowed by DR-3 · KILL-GYM-DESK ← KILL-DESK · KILL-GYM-FA ← KILL-FA-GYM, narrowed by B8 §5 |
| B3 | PO | PO-ARENA-1 ← PO-ARENA-RR-01 · PO-AUTH-1 ← PO-INT-01 · PO-AUTH-2 ← PO-INT-02 · PO-AUTH-3 ← PO-INT-03 · PO-AUTH-4 ← PO-INT-04 · PO-CAB-1 ← PO-TWR-01; mining PO-ADIT-1 · PO-CAB-2 ← PO-TWR-02; mining PO-ADIT-2 · PO-GYM-1 ← PO-GYM-01 · PO-GYM-2 ← PO-GYM-02 · PO-GYM-3 ← PO-GYM-03 · PO-GYM-4 ← PO-GYM-04 · PO-GYM-5 ← PO-GYM-05 · PO-GYM-7 ← PO-GYM-07 |
| B3 | OPEN | OPEN-ARENA-1 ← OPEN-B3-06 · OPEN-ARENA-2 ← OPEN-B3-07 · OPEN-ARENA-3 ← OPEN-B3-09 · OPEN-AUTH-1 ← OPEN-B3-03 · OPEN-AUTH-2 ← OPEN-B3-04 · OPEN-AUTH-3 ← OPEN-B3-05 · OPEN-GYM-1 ← OPEN-B3-08 |
| B3 | A | A-AGENT-1 ← A-002 · A-AUTH-1 ← A-004 · A-GYM-1 ← A-001 · A-GYM-2 ← A-003 · A-GYM-4 ← A-005 · A-GYM-5 ← A-006 · A-GYM-6 ← A-007 · A-GYM-7 ← A-008 |
| B3 | GB | GB-ARENA-1 ← GB-B3-3 · GB-ARENA-2 ← GB-B3-4 · GB-GYM-1 ← GB-B3-1 |
| B3 | RC | RC-402 ← FRR-REF-402 |
| B3 | TASK | TASK-DISPATCH-ST ← TF-DISPATCH-ST · TASK-SHORTLINE-E2E ← TF-SHORTLINE-E2E |
| B4 | GATE | GATE-INF-SIDING ← T-009 · GATE-SRC-DRIFT ← GATE-B4-DRIFT-01 · GATE-SRC-EP724-ARCHIVE ← archive half of B4 GATE-B4-EP724-XWALK · GATE-SRC-EP724-XWALK ← crosswalk half of B4 GATE-B4-EP724-XWALK · GATE-SRC-LIC ← GATE-B4-LIC-01 · GATE-YC-EP724-XWALK ← GATE-B4-EP724-XWALK · GATE-YC-HOLD-01 ← GATE-B4-HOLD-01, amended · GATE-YC-HOLD-02 ← GATE-B4-HOLD-02, amended · GATE-YC-PARITY-01 ← GATE-B4-PARITY-01 · GATE-YC-PARTNER ← GATE-B4-PARTNER · GATE-YC-PROSP-01 ← GATE-B4-PROSP-01 · GATE-YC-SYN-01 ← GATE-B4-SYN-01 |
| B4 | KILL | KILL-GEN-1 ← KILL-B4-05 · KILL-INF-1 ← KILL-B4-06; amended to the lowest baseline; moved to M4 · KILL-YC-3 ← KILL-B4-01 · KILL-YC-4 ← KILL-B4-02 · KILL-YC-5 ← KILL-B4-03 · KILL-YC-6 ← KILL-B4-04 · KILL-YC-7 ← KILL-B4-06, amended |
| B4 | PO | PO-GEN-1 ← PO-B4-06, mirrors mining GATE-GEN-01 · PO-YC-1 ← PO-B4-04 · PO-YC-2 ← PO-B4-05 · PO-YC-3 ← PO-B4-07, amended · PO-YC-4 ← PO-B4-08 · PO-YC-5 ← PO-B4-09 |
| B4 | OPEN | OPEN-INF-1 ← OPEN-B4-06 · OPEN-INF-2 ← OPEN-B4-16 · OPEN-INF-8 ← OPEN-B4-12 · OPEN-SRC-1 ← OPEN-B4-07 · OPEN-SRC-2 ← OPEN-B4-01 · OPEN-SRC-3 ← OPEN-B4-05 · OPEN-SRC-4 ← OPEN-B4-08 · OPEN-SRC-5 ← OPEN-B4-15 · OPEN-YC-1 ← OPEN-B4-01/12/16 · OPEN-YC-2 ← OPEN-B4-02 · OPEN-YC-3 ← OPEN-B4-03/04 · OPEN-YC-4 ← OPEN-B4-05/06 · OPEN-YC-5 ← OPEN-B4-07 · OPEN-YC-6 ← OPEN-B4-10/11/15 · OPEN-YC-7 ← OPEN-B4-14 · OPEN-YC-10 ← OPEN-B4-09 |
| B4 | A | A-INF-1 ← A-008 · A-INF-2 ← A-009 · A-INF-3 ← A-012 · A-INF-4 ← A-006 · A-YC-1 ← A-001/A-002 · A-YC-2 ← A-003/A-004/A-010 · A-YC-3 ← A-006/A-007 · A-YC-4 ← A-011 · A-YC-5 ← A-012 |
| B4 | RC | RC-210 ← FRR-REF-210 |
| B5 | GATE | GATE-CAP-1 ← GATE-CAP-01, amended · GATE-CAP-2 ← GATE-CAP-02, amended · GATE-DEC-2 ← GATE-HELM-01, at M2 · GATE-ECON-1 ← GATE-COST-01 · GATE-ECON-2 ← GATE-CRN-01 · GATE-ECON-3 ← GATE-DEMAND-01, amended · GATE-ECON-4 ← GATE-T13, US part · GATE-FA-1 ← GATE-FA-01, US · GATE-FA-2 ← GATE-FA-01, Canada · GATE-FA-4 ← GATE-KPI-01 · GATE-REG-1 ← GATE-REG-01 |
| B5 | KILL | KILL-CAP-1 ← KILL-CAP-1, amended · KILL-ECON-1 ← KILL-COST-1; the Q-001 falsifier · KILL-ECON-2 ← KILL-CRN-1 · KILL-FA-1 ← KILL-FA-1, throughput half · KILL-FA-2 ← KILL-FA-1, MXN half |
| B5 | PO | PO-DEC-4 ← PO-PUSH-11 · PO-DEC-5 ← PO-VAL-2 · PO-ECON-1 ← PO-MONEY-1 · PO-ECON-2 ← PO-MONEY-2 · PO-ECON-3 ← PO-MONEY-3 · PO-ECON-4 ← PO-MONEY-4 · PO-ECON-5 ← PO-MONEY-7 · PO-ECON-6 ← PO-VAL-1 · PO-ECON-10 ← PO-GYM-1, Tariff channels; integrator dedupes with §27 · PO-FA-7 ← PO-VAL-3, amended by C-B3-03 · PO-REG-4 ← PO-MONEY-5 · PO-REG-5 ← PO-MONEY-6 |
| B5 | OPEN | OPEN-CAP-1 ← OPEN-9 · OPEN-CAP-2 ← OPEN-6 · OPEN-ECON-1 ← OPEN-1 · OPEN-ECON-5 ← OPEN-10 · OPEN-ECON-6 ← AN-005 · OPEN-ECON-8 ← §10 · OPEN-FA-1 ← OPEN-8 · OPEN-FA-3 ← §9.11 item 6 · OPEN-REG-1 ← OPEN-3 · OPEN-REG-2 ← OPEN-4 · OPEN-REG-3 ← OPEN-11 · OPEN-REG-4 ← OPEN-2 · OPEN-REG-6 ← OPEN-5 · OPEN-REG-7 ← OPEN-7 |
| B5 | A | A-CAP-1 ← A-003 · A-CAP-2 ← A-006 · A-ECON-1 ← A-001 · A-ECON-2 ← A-004 · A-ECON-3 ← A-005 · A-ECON-4 ← A-007 · A-ECON-5 ← A-008 · A-FA-1 ← A-002 |
| B5 | GB | GB-CAP-1 ← GB-3 · GB-ECON-1 ← GB-2 · GB-ECON-2 ← GB-1 · GB-ECON-3 ← GB-4 |
| B5 | G | G-DEC-1 ← G-HELM-1, lifted by B5 §9.12 · G-ECON-1 ← G-MONEY-1 · G-ECON-2 ← G-MONEY-2 · G-ECON-3 ← G-MONEY-3 · G-ECON-4 ← G-MONEY-4 · G-ECON-5 ← G-MONEY-5 · G-ECON-6 ← G-MONEY-6 · G-FA-1 ← G-RAIL-FA-1 · G-REG-1 ← G-MONEY-7 |
| B6 | GATE | GATE-ASSET-1 ← GATE-DEG-RANK · GATE-ASSET-3 ← GATE-PHYS-LINK · GATE-ASSET-4 ← GATE-CWR · GATE-ASSET-5 ← GATE-INTERVAL · GATE-MAT-1 ← GATE-RAILV1-T1 |
| B6 | KILL | KILL-MAT-1 ← KILL-GEOMAT-PACK · KILL-MAT-2 ← KILL-UPSTREAM-CRITPATH · KILL-MAT-3 ← KILL-MGT-IN-MATDB · KILL-MAT-4 ← KILL-RAILV1-LICENCE |
| B6 | PO | PO-ASSET-1 ← PO-DEG-1 · PO-ASSET-2 ← PO-DEG-2 · PO-ASSET-3 ← PO-DEG-3 · PO-ASSET-4 ← PO-DEG-5 · PO-ASSET-5 ← PO-DEG-6 · PO-ASSET-6 ← PO-DEG-7 · PO-ASSET-7 ← PO-DEG-8 · PO-MOW-1 ← PO-DEG-4 |
| B6 | OPEN | OPEN-ASSET-1 ← OPEN-B6-05 · OPEN-ASSET-2 ← OPEN-B6-06 · OPEN-ASSET-3 ← OPEN-B6-08 · OPEN-ASSET-4 ← OPEN-B6-09 · OPEN-GEN-1 ← OPEN-B6-11 · OPEN-MAT-1 ← OPEN-B6-01 · OPEN-MAT-2 ← OPEN-B6-02 · OPEN-MAT-3 ← OPEN-B6-03 · OPEN-MAT-4 ← OPEN-B6-04 · OPEN-MAT-5 ← OPEN-B6-10 · OPEN-MAT-6 ← OPEN-B6-11 · OPEN-MOW-1 ← OPEN-B6-12 · OPEN-MOW-2 ← OPEN-B6-07 |
| B6 | A | A-MAT-1 ← A-001 and A-004 · A-MAT-2 ← A-002 and A-003 · A-MAT-3 ← A-005 · A-MAT-5 ← A-007 |
| Mining | GATE | GATE-DEC-1 ← GATE-HELM-02 · GATE-DEC-2 ← GATE-HELM-01, moved to M2 |
| Mining | PO | PO-DEC-1 ← PO-HELM-1 · PO-DEC-2 ← PO-HELM-2 · PO-DEC-3 ← PO-HELM-3 · PO-DEC-4 ← PO-PUSH-11 |
| Mining | OPEN | OPEN-FA-2 ← OPEN-BULL-2 |
| Mining | G | G-DEC-2 ← G-HELM-2 · G-DEC-3 ← G-HELM-3 · G-DEC-4 ← G-HELM-4 · G-DEC-5 ← G-HELM-5 · G-DEC-6 ← G-HELM-6 · G-DEC-7 ← G-HELM-7 |
| Rulings and integrator | Re-keys not written as "(was …)" | `frr-authz` + `frr-release` ← B3 `frr-interlock` (ID-6) · RC-nnn ← FRR-REF-nnn (ID-7) · TASK-<DESK>-n ← B3 task families TF-* (ID-8) · DH-<DESK>-n ← B3 default heuristics DR-<desk> (ID-14) · OD-01 ← B3 OPEN-B3-01 · OD-02 ← B3 OPEN-B3-02 · OPEN-B3-10 closed by CF-04 · OD-05 ← B4 OPEN-B4-09 (with OPEN-YC-10) · KILL-GEN-2 ← B5 KILL-MIRROR-1 (ID-26) · PO-GYM-15 ← PO-ECON-10 ← B5 PO-GYM-1 (ID-25; PO-ECON-10 tombstoned) · PO-KERN-11 ← B2 PO-RNG-01 (amended by PO-DET-4) · GB-MAT-1, GB-MAT-2 ← B6 GB-B6-1, GB-B6-2 · GB-MOW-1, GB-MOW-2 ← B6 GB-B6-3, GB-B6-4 · GB-AUTH-1 ← B3 GB-B3-2 · KILL-KERN-PDES, KILL-MICRO-LIVE ← same B2 names · GATE-SUITE-ONEASUP ← B8 §5 (ID-17) · OPEN-NET-9 → §15 (D3:1045) · OPEN-NET-4 resolved (D3:1045) |

**Test IDs (ID-23; proposed by the integrator).** A B-file test `T-0nn` becomes `T-<AREA>-n`, where AREA is the B-file's
home area and n is kept: B1 → NET, B2 → KERN, B3 → GYM, B4 → YC, B5 → ECON, B6 → ASSET. One B-file test therefore has
exactly one plan ID, whichever section runs it. D5's own `T-PLAN-1`, `T-YARD-1`, `T-CREW-1` and `TA-1…7` stay. IDs used
in this part:

| Plan test ID | Was | Used by |
|---|---|---|
| T-KERN-1, -1b, -4, -5, -6, -9, -12, -13, -14, -17 | B2 T-001, T-001b, T-004, T-005, T-006, T-009, T-012, T-013, T-014, T-017 | GATE-KERN-1…5, GATE-MICRO-3, GATE-YARD-2, KILL-KERN-PDES, GATE-CREW-2 |
| T-NET-2, -4, -5, -7, -8, -9, -10, -11 | B1 T-002, T-004, T-005, T-007, T-008, T-009, T-010, T-011 (owning sections confirm B1 vs B4 for T-004/-005/-011) | GATE-NET-PT, -IDENT, -LRS, -PARTY, -BUILD, -BORDER; OD-09 (T-NET-10 is the OSM provenance census). Round 1 also listed GATE-INF-RULES here; its contradiction test is T-YC-10 (row below), and `plan-check` now treats a stale test ID outside a "was" note as a failure (§44.4) |
| T-YC-9, -11, -12, -13, -14, -15 | B4 T-009, T-011, T-012, T-013, T-014, T-015 | GATE-INF-SIDING, KILL-YC-5/6, GATE-YC-PARTNER, GATE-SRC-EP724-XWALK, OPEN-YC-7 |
| T-NET-1 (release-lineage harvest; D3:775, D3:989) | B1 T-001 | GATE-NET-REPLAY, GATE-NET-LIN; the F-LIN-1 fixture and the new-junction rate |
| T-NET-3 (licence firewall metamorphic and mutation test; D3:518, D3:1077) | B1 T-003 | GATE-NET-LIC (PO-NET-1) |
| T-YC-2 (R-1 posted-identity parity; D4:938) | B4 T-002 | GATE-YC-PARITY-01 |
| T-YC-3 (NEI inversion vs Form 54 in single-carrier counties; D4:1130, D3:271) | B4 T-003 | GATE-YC-NEI; the planted stale-batch negative control (GATE-SRC-HOLDOUT) |
| T-YC-4 (leave-one-state-out holdout, spatially blocked; D4:1130) | B4 T-004 | GATE-YC-HOLD-01 |
| T-YC-5 (Test Track sealed synthetic; D4:234, D4:411) | B4 T-005 | GATE-GEN-COVERAGE (§14.6 experiment), GATE-YC-SYN-01 |
| T-YC-6 (EIS segment anchors, sealed public holdout; D4:1130) | B4 T-006 | GATE-YC-HOLD-02 |
| T-YC-7 (WSDOT FGTS tier holdout; D4:1130) | B4 T-007 | Yard Check holdout split (D4 §21; C-B4-01…03) |
| T-YC-8 (prospective scoring, EP 724 and Form 55; D3:271) | B4 T-008 | GATE-YC-PROSP-01; the one-week-late negative control (GATE-SRC-HOLDOUT) |
| T-YC-10 (regulatory-rule contradiction, done: 15.0% observed; D3:1248, D3:1473) | B4 T-010 | GATE-INF-RULES |
| T-GYM-1, -2, -3, -6, -9, -10, -11 | B3 T-001, T-002, T-003, T-006, T-009, T-010, T-011 | GATE-GYM-CENSUS, -6, -2; GATE-CAB-1; GATE-ARENA-3 |
| T-ECON-2, -5, -9, -11 | B5 T-002, T-005, T-009, T-011 | KILL-ECON-1, KILL-CAP-1, OPEN-FA-1, GATE-REG-1 fixture |
| T-ASSET-3, -4, -5 | B6 T-003, T-004, T-005 | GATE-MAT-3, GATE-ASSET-5 |

### B.6 Refusal-code renumbering (ID-42, ID-30; adopted by §31 as the registry owner)

This table was titled "reconciliation" in round 0; ID-40 reserves that word for partner records and bookkeeping, so it is
a renumbering table. ID-42 adopts it as the source of D5's renumbering into the §31 registry.

| Code in D5 | D5 meaning | D8 registry | Final code | Family (D8) | Record |
|---|---|---|---|---|---|
| RC-701…705 | Kernel private actuation outcomes | RC-701…705 | **RC-701…705** | 7xx private, never actor-visible | Unchanged |
| RC-706 | Crew deadline (private) | RC-720 (was B2 −120) | **RC-720** | 7xx | RC-706 tombstoned → RC-720. Round 3: RC-720 is the must-stop guard on a granted movement only; a call refused on truth at delivery is RC-721 |
| RC-521 | Deadlock (no feasible progress) | RC-730 (was B2 −130) | **RC-730** | 7xx | RC-521 tombstoned → RC-730 |
| RC-522, 523, 524 | Integrity outcomes | 5xx integrity | **RC-522…524** | 5xx | Unchanged. Label widened (r4, CO3-op-2): RC-522 backward insertion includes `KernelFault::StaleBoundary`, a `submit` at a boundary other than the current private one |
| RC-608 | Fork injection before the frontier | RC-608 is "stale belief revision" | **RC-610** for D5's meaning | 6xx episode and gym protocol (D8 uses 601–609) | D5's RC-608 renumbered → RC-610 |
| RC-601, RC-607 | Episode state; cross-ISA paired comparison refused | Same | **Unchanged** | 6xx | — |
| RC-603, RC-604 | Truth fork without capability; ill-typed or non-finite action | Same | **Unchanged** | 6xx | Labels widened (r4, CO3-op-2): RC-603 is `ForkRefusal::TruthForkWithoutCapability`; RC-604 includes an `AtTick` at or before the actor clock at proposal and a duplicate or ill-typed fork intervention (`ForkRefusal`) |
| RC-241 | T0 screen outside its validity box | Same | **Unchanged** | 2xx evidence | — |
| RC-131, RC-132 | Domain-law refusals | Same | **Unchanged** | 1xx | Label widened (r4, CO3-op-2): RC-131 infeasible initial state at load includes a Mexican-regime crew already on duty when no crew-duty profile is loaded (§20.4) |
| RC-306 | Blocked provider lane (OD-01) | Same | **Unchanged** | 3xx authority | — |
| RC-307 | Movement or safety payload offered as an effect (rendered as advice) | Same | **Unchanged** | 3xx authority | Message rule changed (r7, DR EX-05; CO7-I5-1, CO7-I4-6): the message names the act, the project's exclusion (B8 §1.3, ID-51 as amended by ID-58 (c)) and the act's kind of limit from D1 §4.2 and D7 §26.3's `LawVersion.limits` (`LimitBasis`), and never says the act is unlawful for software |
| RC-310 | Delegation revoked or stale epoch | Same | **Unchanged** | 3xx authority | Label widened (r6b, CO6-I5-11 (d); D8 §31.7): "delegation revoked, suspended, expired or stale epoch", covering the `Suspended` state set by a §29.8 monitor trip and the unrenewed `Expired` state |
| RC-106, RC-210, RC-402 | (was FRR-REF-106, -210, -402) | Same | **Unchanged** | 1xx / 2xx / 4xx | ID-7. Round 3 relabels RC-402 as the HOS prediction on delivered timekeeping at proposal (`frr_crew::check`, §20.5 item 4). Its truth-side counterparts are RC-720 on a granted movement and RC-721 at call delivery. B2's `-120` split by information set (§31.7) |
| — (new, round 3) | Crew assignment under the Mexican regime with no loaded crew-duty profile (ID-10; §20.4) | RC-406 | **RC-406** | 4xx, actor-visible | New code. It is checked at proposal, actuation and load with one rule. The kernel's actuation copy is a defence that should never fire. r7 (DR P-01; ID-58 (b)): the no-profile case only; a loaded legal-scope profile that lacks an applicability premise is RC-415 |
| — (new, round 3) | Crew call undeliverable on truth: a called employee is still within required rest or its quiet period (§20.5 item 6) | RC-721 | **RC-721** | 7xx private | New code, split from RC-720. RC-720 is now the must-stop guard on a granted movement only |
| — (new, round 6) | Crew call not reserved on truth: a duplicate member, an overlapping employee commitment or an unavailable required craft (D5 §20.3's distinct conflict cause; `PrivateReason::CrewCallConflict`, D5 §15.8) | RC-722 | **RC-722** | 7xx private | New code (D8 §31.7, r6; CO5-I3-5 (c), CO6-I5-4). Never actor-visible. RC-721 stays the rest and quiet-period case |
| RC-840…848 | — | Qualification | **Unchanged** | 8xx | ID-42 governs |
| — (new, r4) | Session token missing or expired (renew-or-bootstrap repair; never a wall breach) | RC-313 | **RC-313** | 3xx; retry `after_refresh` | New code (D8 §31.4, §31.7; CO4-I5-2 (a)) |
| — (new, r4) | Release outcome indeterminate: an effect may have been released; reconcile by key, never retry blindly | RC-314 | **RC-314** | 3xx; exit 9; retry `never` | New code (D8 §31.6) |
| — (new, r4) | Mechanical disposition excludes revenue placement before return-to-service evidence | RC-407 | **RC-407** | 4xx, actor-visible | New code (D8 §31.7 car-serviceability fixture) |
| — (new, r4) | Certificate, digest or signature verification failed | RC-525 | **RC-525** | 5xx; exit 8 | New code (D8 §31.6–§31.7) |
| — (new, r4) | No common protocol version | RC-611 | **RC-611** | 6xx | New code (D8 §31.4) |
| — (new, r7; D3) | Cross-vintage comparison without an admitted `VersionBridge` covering it; raised by Waybill's query layer (D3 §11.4; DR EX-01) | RC-220 | **RC-220** | 2xx evidence; exit 3 | Adopted into D8 §31.7 (CO7-I2-6 (c), CO7-I5-1). RC-222…229 unused |
| — (new, r7; D3) | Grade requested on an unsupported `RailProfile` interval: bridge, tunnel, unknown structure, failed alignment or unknown datum; raised by Fieldbook and Roadbed record consumers (D3 §12.7; DR OP-01) | RC-221 | **RC-221** | 2xx evidence; exit 3 | Adopted into D8 §31.7 (CO7-I2-6 (c)) |
| — (new, r7; D8) | Cross-role invocation: a batch that mixes principals, a role snapshot restored into another binding, or a model conversation reused across bindings (D8 §27.9, §30.8; DR P-02) | RC-320 | **RC-320** | 3xx authority; exit 7 | New code (CO7-I5-1) |
| — (new, r7; D8) | Standing release without an eligible `ExposureBoundReceipt` (missing, stale head, expired, wrong payload, producer or model version, kind below the claim, effect bound below ℓ_floor with no netting witness, joint bound above a cap) (D8 §29.7 step 5; DR P-03) | RC-321 | **RC-321** | 3xx authority; exit 7 | New code (CO7-I5-1) |
| — (new, r7; D8) | Standing basis does not cover the intervention (a recommendation-offer receipt, or a mismatched reviewer policy, eligibility, volume band or exposure regime), at the `StandingDelegation` constructor or at `begin_send` (D8 §29.8; DR P-04; ID-58 (a)) | RC-322 | **RC-322** | 3xx authority; exit 7 | New code (CO7-I5-1) |
| — (new, r7; D8) | Measurement action whose kind needs an access permission the principal lacks; the repair names the grant (D8 §27.8; DR A-02) | RC-323 | **RC-323** | 3xx authority; exit 7 | New code (CO7-I5-1) |
| — (new, r7; D5) | No admitting `EquipmentRouteCompatibility` receipt on the actor's view: refused, restricted beyond the request, or insufficient evidence (D5 §16.6; DR OP-03) | RC-410 | **RC-410** | 4xx, actor-visible; exit 7 | Adopted (CO7-I3-9) |
| — (new, r7; D5) | Shared-occupancy entry with no `SeparationWitness` (D5 §15.7; DR OP-04) | RC-411 | **RC-411** | 4xx, actor-visible; exit 7 | Adopted (CO7-I3-9) |
| — (new, r7; D5) | Equipment left unattended, or securement released, without a valid `SecurementProof` (D5 §15.7; DR OP-07) | RC-412 | **RC-412** | 4xx, actor-visible; exit 7 | Adopted (CO7-I3-9) |
| — (new, r7; D5) | Local work order with no executable `ManeuverWitness`; returns the blocked step (D5 §17.6; DR OP-05) | RC-413 | **RC-413** | 4xx, actor-visible; exit 7 | Adopted (CO7-I3-9) |
| — (new, r7; D5) | Crew assignment whose `DutyHistory` is `Missing` for a clause it needs (plan-time finding `HistoryMissing`) (D5 §20.5; DR OP-10) | RC-414 | **RC-414** | 4xx, actor-visible; exit 7 | Adopted (CO7-I3-9) |
| — (new, r7; D5) | Mexican crew-rule profile loaded but lacking a legal-premise witness for the legal scope it claims; a synthetic profile still runs labelled (D5 §20.4; DR P-01) | RC-415 | **RC-415** | 4xx, actor-visible; exit 7 | **Active**; the single Mexican legal-premise code (ID-58 (b); ID-10 as amended). RC-406 keeps the no-profile case only. RC-416…419 unassigned |
| RC-140 (D7 draft proposal, never registered) | Mexican legal-premise refusal (withdrawn) | — | **RC-415** | — | **Tombstone: RC-140 → RC-415 (ID-58 (b)), never reused** (CO7-I4-6, CO7-I5-12) |
| — (new, r7; D9) | An exact instant on an undeclared time scale (`CalendarFault::UndeclaredScale`) (D9 §32.4; DR P-12) | RC-530 | **RC-530** | 5xx integrity; exit 8 | Adopted |
| — (new, r7; D9) | A leap-second label offered as an exact instant without a pinned table (`CalendarFault::LeapSecondLabel`) (D9 §32.4; DR P-12) | RC-531 | **RC-531** | 5xx integrity; exit 8 | Adopted |
| — (new, r7; D9) | A money mantissa whose registry unit binding differs from its counterpart's (`MoneyFault::RegistryAlias`) (D9 §32.3; DR EX-03) | RC-532 | **RC-532** | 5xx integrity; exit 8 | Adopted |
| — (new, r7; D9) | A sibling-library call outside its `ConsumerAdmission` record's problem class, size or arithmetic class (D9 §34.4; review §4) | RC-533 | **RC-533** | 5xx integrity; exit 8 | Adopted |
| — (new, r7; D8) | Claim projection refused: a policy evaluated under a projection version other than its artifact's, or a summary the registered projection does not support (D8 §27.12; DR E08) | RC-620 | **RC-620** | 6xx; exit 3 | New code (CO7-I5-1) |
| — (new, r7; D8) | Preview summary the belief object does not support (a mean, quantile or CVaR of a `LawFamily` range or a `SupportSet`); repair: the bounds or per-law values (D8 §27.8; DR E14) | RC-621 | **RC-621** | 6xx; exit 3 | New code (CO7-I5-1) |
| — (new, r7; D5) | Equipment–route compatibility fails on truth at entry (D5 §15.8; DR OP-03) | RC-731 | **RC-731** | 7xx private | Adopted (CO7-I3-9) |
| — (new, r7; D5) | Separation witness fails on truth at entry (DR OP-04) | RC-732 | **RC-732** | 7xx private | Adopted |
| — (new, r7; D5) | Securement proof fails on truth (DR OP-07) | RC-733 | **RC-733** | 7xx private | Adopted |
| — (new, r7; D5) | A maneuver step fails on truth (DR OP-05) | RC-734 | **RC-734** | 7xx private | Adopted. RC-735…739 unassigned |
| — (new, r7; D8) | Task admission: a composite safety score stands in for a mandatory endpoint, or a mandatory endpoint is missing (D8 §28.3; DR E02) | RC-850 | **RC-850** | 8xx; exit 3 | New code (CO7-I5-1) |
| — (new, r7; D8) | Hazard estimand or process-class mismatch (`ExogenousExposure` on a feedback task, or `EndogenousCounting` without a `ProcessWitness`) (D8 §28.14; DR E03) | RC-851 | **RC-851** | 8xx; exit 3 | New code (CO7-I5-1) |
| — (new, r7; D8) | Confirmation roster draws a mechanism seen in, or descended from, the candidate's discovery (D8 §28.8; DR A-06) | RC-852 | **RC-852** | 8xx; exit 3 | New code (CO7-I5-1) |
| — (new, r4) | Read-only or degraded store or daemon; I/O error; lease conflict; stale fence; expired page anchor; admission refused | RC-612…617 | **RC-612** (exit 4), **RC-613** (exit 5), **RC-614** (exit 6), **RC-615** (exit 6), **RC-616** (exit 6), **RC-617** (exit 4, retry `after{ms}`) | 6xx session, transport and environment conditions | New codes (D8 §31.6–§31.7; RC-617 is the typed admission refusal of §33.3) |

**Family ruling (ID-42 supersedes ID-16; §40.6 finding 18).** The §31 registry uses D8's families: 1xx domain law known to
the actor, 2xx evidence, 3xx authority and walls, 4xx safety-semantic checks on actor-visible state, 5xx integrity, 6xx gym
protocol, 7xx private actuation outcomes (never returned to an actor) and 8xx qualification. §31 Cab owns the table, and D5's
kernel codes move into it by this table. RC-608 remains D8's stale belief revision; RC-610 is D5's fork injection before the
frontier. The two are user-facing and easy to confuse (an agent may refresh its belief when it needs a legal fork point), so
GATE-CAB-3 checks them together on Cab surfaces. History: ID-16 had named 1xx protocol, 2xx evidence and source, 3xx
authority, 4xx safety and legality checks, 6xx episode and world state, 7xx private actuation, 8xx internal, and no 5xx; this
table already kept D8's numbers as ID-16 directed, so no code changes under ID-42.

## Appendix D · EV matrices and the galaxy-brain card index

### D.1 Galaxy-brain card index

Every `GB-*` card in D1–D9 (67 cards). "Falsifier" quotes or condenses the card's own falsifier or cheapest test; "(int.)"
marks a falsifier stated by the integrator as the direct negation of the card's claim, because the card gives none. Cost is
given only where the draft states it. Status is the draft's label; D8 cards are marked illustrative by their drafter.

| ID | § | Idea | Falsifier | Cost | Status |
|---|---|---|---|---|---|
| GB-EPI-1 | §6 | Two-anchor replay shows which dated fact changed a decision | (int.) The replay does not localize the changed fact on dated-rights fixtures faster than a full re-run | — | HYPOTHESIS |
| GB-EPI-2 | §7 | Attach a pair of observationally equivalent worlds to every important refusal | (int.) Users or agents act no differently given the pair than given the refusal code | — | HYPOTHESIS |
| GB-EPI-3 | §8 | A scope-restricted claim graph answers "which input changes this choice?" | (int.) It is not faster than reproducing the decision | — | HYPOTHESIS |
| GB-EPI-4 | §9 | Choose probes by effect on a paired decision rank near the knee | Loses to variance-minimizing probes on identical sealed alternatives and budgets | — | HYPOTHESIS |
| GB-EPI-5 | §10 | Release-blocked model race with conditional PIT on the joint yard panel | Misses a planted cross-yard dependence shift with marginals unchanged | — | HYPOTHESIS |
| GB-SRC-1 | §11 | The EP 724 archive is worth more than its bytes | (int.) No M1–M2 deliverable uses the archived history | ≈ 2 agent-days plus a ≤ 15 GB mirror | HYPOTHESIS (illustrative EV) |
| GB-SRC-2 | §11 | Drift contracts catch what reviews miss | (int.) Injected drifts are caught equally by review alone | — | HYPOTHESIS |
| GB-SRC-3 | §11 | Pre-registration is the cheapest truth signal | (int.) Registered forecasts add no skill evidence beyond hindcasts | — | HYPOTHESIS |
| GB-NET-1 | §12 | Lineage is cheaper than orphans | (int.) KILL-NET-1: the ledger costs more than 2× flat tables with no consumer | — | HYPOTHESIS |
| GB-NET-2 | §12 | Regenerate projections, never store them | (int.) Regeneration cost exceeds the build budget (GATE-NET-BUILD) | — | HYPOTHESIS |
| GB-NET-3 | §12 | ShareAlike contamination is a reachability question | (int.) A taint path exists that reachability analysis misses (GATE-NET-LIC mutant) | — | HYPOTHESIS |
| GB-NET-4 | §12 | Polling faster makes the naive validity bracket worse (C-B1-01) | (int.) Faster polling narrows the bracket on the lag fixtures | — | HYPOTHESIS |
| GB-INF-1 (was B1 GB-NET-4) | §13 | Correlated reports are fewer than they look | (int.) Copy-group correction leaves effective counts unchanged | — | HYPOTHESIS |
| GB-INF-2 | §13 | A contradiction rate bounds error but does not estimate it | (int.) The rate recovers seeded error on Test Track | — | HYPOTHESIS |
| GB-INF-3 | §13 | Beat the best baseline, not the worst (C-B4-03) | Lowest-baseline fixture (0.20/0.30/0.40 vs 0.32) | — | DESIGN (adopted) |
| GB-INF-4 | §13 | Contraction is not identification (C-B4-01) | Two-coordinate fixture F-ID-1 | — | DESIGN (adopted) |
| GB-GEN-1 | §14 | An adversarial railroad with the same filings | The best independently feasible pair leaves the decision ordering unchanged | — | HYPOTHESIS |
| GB-GEN-2 | §14 | The value of an information right | A delayed report leaves decisions and realized value unchanged, or the gain disappears in TF-D | — | HYPOTHESIS |
| GB-YC-1 | §21 | Sell the class where the decision only needs the class | All admissible estimates do not land in the same eligible bin | — | HYPOTHESIS |
| GB-YC-2 | §21 | Buy a measurement that cuts the null direction | Routes, bias or decision delay leave the ordering unresolved | — | HYPOTHESIS |
| GB-YC-3 | §21 | Use a balanced filing to find a broken comparison | Grouped residuals stay within uncertainty, or every cause implies the same repair | — | HYPOTHESIS |
| GB-KERN-1 (was B2 GB-2) | §15 | Practical capacity is a knee, not a number | (int.) Decisions do not change across the knee band | — | HYPOTHESIS |
| GB-KERN-2 (was B2 GB-3) | §15 | The max-plus eigenvalue sizes a unit-train fleet | (int.) Simulated fleet need departs from the eigenvalue bound | — | HYPOTHESIS |
| GB-KERN-3 (was B2 GB-4) | §15 | Kernel speed is events × handler cost; tasks multiply it | Arithmetic on E042 with ERR-1; refuted only if T-KERN-1 shows task overhead negligible | — | Arithmetic (inputs FACT) |
| GB-KERN-4 | §15 | Model-predictive dispatch by CRN forks | Fails to beat `LookaheadMeet` and plan-plus-exceptions on delay regret at matched budget | — | HYPOTHESIS |
| GB-MICRO-1 (was B2 GB-1) | §15 | Davis resistance matters for energy, not timing | (int.) Timing regret changes with the resistance model | — | HYPOTHESIS |
| GB-MICRO-2 | §15 | Is fuel the biggest physics-computable money line? | B6 T-001: renewal capex plus MOW opex exceed fuel in most US Class I years 2015–2025 | — | HYPOTHESIS (deferred B6 H-006) |
| GB-PLAN-1 | §16 | Car-cycle time is fleet | (int.) Fleet need does not scale with cycle time on Shortline-1 | — | HYPOTHESIS |
| GB-PLAN-2 | §16 | Connection reliability beats speed | (int.) A faster plan with missed connections wins on car-days | — | HYPOTHESIS |
| GB-PLAN-3 | §16 | A block earns a track when its daily saving beats the track's shadow price, both in $/day: v·[c·(d_B − s) + h] > λ_A (27.3 cars/day in the worked case; r7, DR OP-15; was "when volume beats the track's shadow price", whose equation mixed car-hours and dollars) | (int.) Kernel ranking disagrees with the dual threshold (GATE-PLAN-5) | — | HYPOTHESIS |
| GB-YARD-1 | §17 | Frequency fixes structural dwell; sort capacity fixes congestion; they flip near ρ ≈ 0.92 | (int.) No flip in the T-KERN-5 sweep | — | HYPOTHESIS |
| GB-YARD-2 | §17 | A hump at ρ = 0.9 can push the queue onto the main | (int.) Receiving-yard queue stays bounded in the sweep | — | HYPOTHESIS |
| GB-CREW-1 | §20 | Crew windows turn line delay into recrews superlinearly | (int.) Recrews scale linearly with delay in T-CREW-1 | — | HYPOTHESIS |
| GB-CREW-2 | §20 | Size the extra board for the tail; pool where qualification allows | (int.) Mean-sized boards match tail-sized boards on cost | — | HYPOTHESIS |
| GB-CREW-3 | §20 | Limbo time costs rest and, after 12 h, a capped monthly budget | (int.) Limbo accounting changes no assignment | — | HYPOTHESIS |
| GB-MOW-1 (was B6 GB-B6-3) | §18 | Choose inspection intervals and tester routes together | Loses to a fixed calendar with equal tester hours once correlated misses are shared | — | HYPOTHESIS |
| GB-MOW-2 (was B6 GB-B6-4) | §18 | Price a branch under two maintenance drivers | (int.) Time- and traffic-driven work give the same branch ranking | — | HYPOTHESIS |
| GB-MOW-3 | §18 | Select tie placement using clustered condition | (int.) Clustered placement does not beat uniform on sealed segments | — | HYPOTHESIS |
| GB-MAT-1 (was B6 GB-B6-1) | §19 | Find the wear rate at which a different intervention wins | The benefit vanishes when the wear/crack sign is reversed | — | HYPOTHESIS |
| GB-MAT-2 (was B6 GB-B6-2) | §19 | Buy a temperature measurement before a restriction program | Extra observations do not change choices or regret net of cost | — | HYPOTHESIS |
| GB-MAT-3 | §19 | Make material sensitivity itself a receipt | A consumer bypassing its resolved input is not rejected | — | HYPOTHESIS |
| GB-ECON-1 (was B5 GB-2) | §22 | URCS and network marginal cost disagree in both directions | KILL-ECON-1's canonical trigger (D7 §22.15, D1 BET-4): C3's decision gain over C2 and over the admitted bounded approximation stays within the frozen material regret tolerance against independent known answers and the sealed paired reference; T-ECON-2's flip rate below 2% is a diagnostic beside it, never the trigger alone (r7, DR §9 item 3; was "(int.) KILL-ECON-1: flip rate below 2%") | — | HYPOTHESIS (illustrative) |
| GB-ECON-2 (was B5 GB-1) | §22 | Where rail stops winning, and what reliability is worth | (int.) Modal-share frontier insensitive to reliability | — | HYPOTHESIS |
| GB-ECON-3 (was B5 GB-4) | §22 | When the fleet binds, rank by contribution per car-day | (int.) Ranking by contribution per carload gives the same choices | — | HYPOTHESIS |
| GB-ECON-4 | §22 | Two elasticities, one perfect fit (C-B5-02) | No pricing-rank reversal across all models passing GATE-ECON-3 | — | HYPOTHESIS |
| GB-ECON-5 | §22 | Sell reliability as a product (the A-04 program, §22.8.2, M5) | No service tier profitable after its declared risk treatment on correlated-disruption worlds (KILL-ECON-4; r7, DR A-04, P-06; was "after its CVaR charge", which double-counted a certain penalty already in C3) | — | Watch item (OPEN-ECON-6) |
| GB-FA-1 | §23 | Why FA cannot be in the loop, quantified (A-FA-1) | (int.) Measured FA posting cost fits the RL episode budget | — | HYPOTHESIS (arithmetic) |
| GB-FA-2 | §23 | Two valid intents, one posted side (C-B5-03) | Two-book half-commit fixture FA-RAIL-ACC-14 | — | DESIGN (adopted) |
| GB-FA-3 | §23 | Capitalizing the surfacing program moves OR, not value | Classification-invariance metamorphic test (PO-ECON-2) | — | HYPOTHESIS (worked example) |
| GB-DEC-1 | §24 | An 80%-accurate congestion study can be worth nothing (EVPI $1.75M; EVSI 0 at a = 0.80) | (int.) The study changes the decision at a = 0.80 | — | HYPOTHESIS (illustrative) |
| GB-CAP-1 (was B5 GB-3) | §25 | The portfolio is not the sum of its projects | KILL-CAP-1 conditions hold for the class | — | HYPOTHESIS |
| GB-CAP-2 | §25 | The serial chain pair statistics cannot see (C-B5-01) | Three-link fixture PO-CAP-1 | — | DESIGN; permanent fixture |
| GB-CAP-3 | §25 | On a branch line the static view picks the worst action | (int.) Static and option-aware rankings agree | — | HYPOTHESIS (illustrative) |
| GB-REG-1 | §26 | The CTA MRE is a binding constraint, not rounding | (int.) MRE never binds on the registered determinations | — | HYPOTHESIS |
| GB-REG-2 | §26 | A determination predicate must not travel (C-B5-04) | Compile-fail test (PO-REG-3) | — | DESIGN |
| GB-GYM-1 (was B3 GB-B3-1) | §27 | Decision points, not fixed ticks, for LLM agents | LLM cost per call falls about 100×, or Class I exceptions are under 10³ per day | — | HYPOTHESIS (illustrative) |
| GB-GYM-2 | §27 | Price the design partner in simulation | `G_adapted` and `U_info` both fall below the paired noise on every desk; a small `G_frozen` alone does not drop the card (r7, DR E10; was "The two channel-quality arms differ by less than paired noise on every desk") | — | HYPOTHESIS (illustrative) |
| GB-ARENA-1 (was B3 GB-B3-3) | §28 | What pairing buys, and what LLM nondeterminism costs | T-GYM-10 measures ρ ≥ 0.85 at temperature 0 | — | HYPOTHESIS (illustrative) |
| GB-ARENA-2 (was B3 GB-B3-4) | §28 | Score safety by a declared hazard estimand, not by raw counts of simulated accidents (r7, DR E03; was "…by integrated hazard, not counted accidents") | Hazard depends on unmodelled latent state (ARH-09 variants); or, on a task with incident feedback, the endogenous estimator's paired variance is no better than counting, so the campaign is resized from T-GYM-9 | — | HYPOTHESIS (illustrative) |
| GB-ARENA-3 | §28 | Share the handover branch and meter both continuations | π_h's extension is so noisy that terminal-value intervals swamp ΔEV; then raise H rather than shrink H_ext (r7, DR §9 item 4: title and falsifier copied from the live D8 §28 card, renamed in r4; was "The terminal reference is free" / "π_h extension noise swamps ΔEV") | — | HYPOTHESIS (illustrative) |
| GB-AUTH-1 (was B3 GB-B3-2) | §29 | Per-effect authorization fails at high rates; a cap bounds outstanding charged exposure, and only an eligible independent `ExposureBoundReceipt` ties the charge to the loss it claims to bound (r7, DR P-03; was "caps and detection bound a delegation") | Correlated irreversible loss makes ℓ_max unbounded (why EC-3 stays per effect) | — | HYPOTHESIS (illustrative) |
| GB-AUTH-2 | §29 | Authority you can enumerate | An authority question that no matrix query can express | — | HYPOTHESIS (illustrative) |
| GB-AGENT-1 | §30 | Plan plus exceptions scales sublinearly in model cost | Exception rate grows in proportion to DP count | — | HYPOTHESIS (illustrative) |
| GB-AGENT-2 | §30 | The model writes the policy; OR executes it | Written rule-sets lose to `RollingMip` by more than noise at equal CPU | — | HYPOTHESIS (illustrative) |
| GB-AGENT-3 | §30 | Connections, not speed | EV gain uncorrelated with the K-CYC change | — | HYPOTHESIS (illustrative) |
| GB-CAB-1 | §31 | Refusals are the curriculum | (int.) Agents with repair-bearing refusals learn no faster (GATE-CAB-1 arms) | — | HYPOTHESIS (illustrative) |
| GB-DET-1 | §36 | A small timing interval certifies a class of dispatch decisions | An admissible perturbation inside the interval changes the meet or regret | — | HYPOTHESIS |

### D.2 Hypothesis opportunity matrix: top 15 bets and cards

Each axis is scored 1–5 by the integrator (HYPOTHESIS; a ranking aid for sequencing, not evidence). **MindChange**: how
much a result would change the plan. **Falsifiability**: how sharp and cheap the named test is. **OptionValue**: what a pass
unlocks. **Cost**, **Ambiguity** (how likely the result is unclear) and **InfraRisk** (dependence on unbuilt or upstream
substrate) count against. **Score** = MindChange + Falsifiability + OptionValue − Cost − Ambiguity − InfraRisk.

| Rank | Bet or card | Test that decides it | MindChange | Falsifiability | OptionValue | Cost | Ambiguity | InfraRisk | Score |
|---|---|---|---|---|---|---|---|---|---|
| 1 | GB-SRC-1 EP 724 archive | GATE-SRC-EP724-ARCHIVE | 4 | 5 | 5 | 1 | 1 | 1 | **11** |
| 2 | BET-10 Authority by construction | GATE-AUTH-MATRIX, GATE-AUTH-1, red team | 4 | 5 | 4 | 2 | 1 | 2 | **8** |
| 3 | GB-DEC-1 EVSI, not EVPI | GATE-DEC-1 | 4 | 5 | 3 | 1 | 2 | 1 | **8** |
| 4 | BET-2 One meso kernel, compiled micro | GATE-KERN-1, GATE-MICRO-2 | 4 | 5 | 4 | 2 | 2 | 2 | **7** |
| 5 | BET-8 Public products are the wedge | GATE-ECON-5/6, GATE-ECON-10 | 5 | 4 | 4 | 2 | 3 | 1 | **7** |
| 6 | BET-11 Requirements-then-value resists gaming | GATE-GYM-4, GATE-ARENA-2 | 4 | 5 | 3 | 2 | 2 | 1 | **7** |
| 7 | BET-5 Capital is a set function | GATE-CAP-3, KILL-CAP-1 | 3 | 5 | 3 | 2 | 2 | 1 | **6** |
| 8 | BET-6 Sealed synthetic truth first | KILL-GEN-1, GATE-GEN-COVERAGE | 5 | 4 | 5 | 3 | 3 | 2 | **6** |
| 9 | BET-12 Agent legibility | GATE-CAB-1, GATE-CAB-2 | 3 | 5 | 3 | 1 | 2 | 2 | **6** |
| 10 | BET-1 Functionals, not fields | GATE-YC-HOLD-01/02, KILL-YC-3/4 | 5 | 4 | 4 | 3 | 3 | 2 | **5** |
| 11 | BET-4 C3 changes decisions | KILL-ECON-1, GATE-ECON-8 | 4 | 5 | 3 | 3 | 2 | 2 | **5** |
| 12 | GB-GYM-2 Price the design partner in simulation | Paired channel-quality arms | 4 | 4 | 4 | 2 | 3 | 2 | **5** |
| 13 | BET-3 Plan plus exceptions | GATE-AGENT-1, KILL-AGENT-LLMOPS | 5 | 4 | 5 | 4 | 3 | 3 | **4** |
| 14 | BET-9 Continental scale at bounded cost | GATE-KERN-9, KILL-KERN-CONT | 4 | 3 | 5 | 4 | 4 | 3 | **1** |
| 15 | BET-7 Physics-informed cards | KILL-PHYS-GYM, GATE-MAT-4 | 3 | 4 | 4 | 4 | 4 | 5 | **−2** |

**Reading (DESIGN).** The ranking orders *when* to run tests, not *whether* to build. BET-3, BET-9 and BET-7 score lowest
because they are expensive and depend on unbuilt substrate, yet they carry the owner's mandate (E002, E005, E003). B8 §3
says to keep them ambitious and gate their claims; the matrix says to make their cheapest falsifiers run early
(GATE-AGENT-3 ledgers, the M2 continental v0, GATE-MAT-2's early pack) so the expensive work is aimed.

## Appendix G · Evidence register index

### G.1 MOR_CASE evidence IDs and the sections that cite them

Built mechanically by scanning D1–D9 for each `E###` and attributing every hit to its enclosing section heading. MOR_CASE
defines 70 evidence IDs, numbered in blocks (E001–E007, E010–E016, E020–E030, E040–E050, E060–E073, E080–E096,
E100–E102). 68 are cited. **E013** (mining physics landed upstream in frankensim) and **E015** (mining's `fmine-gen` sealed-truth
generator) are cited by no section; the review round should either cite them (§19 and §14 respectively) or record why not.
"Part III intro" and "Part IV intro" are the part-level text before the first section of D3 and D8.

| E-ID | Cited in | E-ID | Cited in |
|---|---|---|---|
| E001 | §0, §2, §4, §6, §15, §27, Part IV intro | E002 | §2, §4, §27, §30, §31, §37, Part IV intro |
| E003 | §0, §2, §4 | E004 | §0 |
| E005 | §2, §4 | E006 | §2, §4, §6 |
| E007 | §4, Part IV intro | E010 | §0 |
| E011 | §29, Part IV intro | E012 | §11, §15, §19, §27 |
| E014 | §15, §23 | E016 | §0, §23 |
| E020 | §0, §19 | E021 | §15, §19, §34 |
| E022 | §19, §34 | E023 | §5, §19, §24 |
| E024 | §5, §19 | E025 | §4, §19, §22, App. A |
| E026 | §1, §5, §15, §19, §34 | E027 | §19 |
| E028 | §19, §34 | E029 | §19 |
| E030 | §0, §19, §34 | E040 | §0, §34, Part IV intro |
| E041 | §31, §34 | E042 | §0, §15, §33 |
| E043 | §1, §16, §18, §25, §30, §34 | E044 | §32 |
| E045 | §0, §34 | E046 | §0, §1, §15, §22 |
| E047 | §1, §11, §19, §24, §28, §37 | E048 | §0, §1, §29 |
| E049 | §0, §1, §5, §15, §18, §27, §28, Part IV intro | E050 | §0 |
| E060 | §1, Part IV intro | E061 | §1, §22, §23 |
| E062 | §1, §24, §26 | E063 | §1, §15, §16 |
| E064 | §1, §15, §16, §30, Part IV intro | E065 | §3, §22, §27, §28 |
| E066 | §1, §16 | E067 | §1, §15, §16, §21, §22, §25, §28, §30 |
| E068 | §1, §2, §4, §21, §26, Part IV intro | E069 | §1 |
| E070 | §1, §6, §12, §15, §16, §18, §22, §26, App. A | E071 | §1, §12, §22, §26, App. J |
| E072 | §1, §4, §16, §17, §27, §30, Part IV intro | E073 | §0, §27, Part IV intro |
| E080 | §0, §1, §12, §14, §38, App. A, App. J, Part III intro | E081 | §1, §5, §12, §13, §17, §18, §22, App. A |
| E082 | §1, §14, §18, §38, App. A | E083 | §1, §17, §18, §38, App. A |
| E084 | §0, §1, §11, §18, §22, §37, App. A, App. J | E085 | §1, §7, §10, §11, §14, §15, §20, §21, App. J |
| E086 | §0, §10, §11, §14, §15, §17, §21, §23, §24, §26, App. A, App. J | E087 | §1, §8, §12, §14, §15, §18, §21, §23, §26, §32, App. A |
| E088 | §14, §21, §22, §26, §37, App. A | E089 | §10, §12, §14, §21, §38, App. A, App. J |
| E090 | §10, §11, §12, §21, §26, §32, §38, App. A, App. J | E091 | §7, §15, §21, §32, App. A |
| E092 | §1, §7, §8, §14, §15, §16, §17, §18, §20, §21, §22, §27, §38, App. A, App. J | E093 | §0, §1, §4, §11, §12, §13, §22, §26, §27, §29, §31, §37, §38, App. A, App. J, Part IV intro |
| E094 | §0, §18 | E095 | §12, §14, §15, §21, §24, §25, §26, App. A |
| E096 | §0, §4, §11, §15, §18, §20, §26, §27, §28, App. A, App. J, Part III intro, Part IV intro | E100 | §15 |
| E101 | §15 | E102 | §0, §15, §20, §38 |

### G.2 Pivotal unknowns U01–U07

| U | Unknown (MOR_CASE) | Cited in | Plan decision or gate |
|---|---|---|---|
| U01 | Can free data calibrate segment-level counts and flows usefully, and what is the truth signal? | §0, §15, Part IV intro | BET-1; GATE-YC-HOLD-01/02; KILL-YC-1…4 |
| U02 | Does continental simulation fit the owner's compute, and which fidelity does each decision need? | §15 | BET-9; GATE-KERN-8/9; OPEN-KERN-5 |
| U03 | The owner's intended real-world authority envelope | §0, §29 | OD-02 |
| U04 | Does the licence rider (E047) constrain running the gym with OpenAI or Anthropic agents? | not cited by U-ID (covered as OD-01 and E047) | OD-01; GATE-ARENA-4 |
| U05 | Will a design partner with operating data exist, and when? | §22, §27, §29 | OD-11; KILL-AUTH-SHADOW; GATE-YC-PARTNER |
| U06 | Does frankensim re-converge on one asupersync version within the horizon? | not cited by U-ID (covered via E021, E041) | GATE-FSIM-RECONV; GATE-SUITE-ONEASUP |
| U07 | Will FA's upstream asks land, and when? | §0, §15, Part IV intro | GATE-FA-3; KILL-FA-2; ID-22 |

### G.3 Errata ERR-1…ERR-5

| ERR | Erratum (MOR_CASE) | Applied in the plan |
|---|---|---|
| ERR-1 (E102) | E102 misquotes E042: task-per-event overhead at 10⁷ events per simulated day is 44–107 s per day, not 100–230 s; the conclusion stands | D5:69 and §15 H-004; GB-KERN-3; MF-3 states the binding reasons (§40.6 finding 8) |
| ERR-2 (E085) | FRA Form 55 is not spatial for Class I railroads: each reports at one headquarters county, so it is a system × month series | CF-09; MF-6 restricts the proportional baseline (§40.6 finding 10); D2:571 |
| ERR-3 (E093) | The vulnerability-ranking exclusion is narrower in its source (hazmat-exposure rankings); the broader self-limit is an owner choice | OD-06; MF-15 split of refusal basis and publication limit; RISK-20 |
| ERR-4 (regulation) | 49 CFR Part 1145 was vacated and remanded on 2025-07-08 (*Grand Trunk Corp. v. STB*, No. 24-1811); Part 1144 is in force, with repeal proposed in EP 788 (Federal Register 2026-01-09) | ID-5, ID-27; Rule Book versioned status (§26); the planted Part 1145 fixture (ID-41, §39.5) |
| ERR-5 (decision contract) | The loss-function ranking and the scope exclusions are the case author's choices | OD-10; MF-14 labels them as defaults |

<!-- DRAFTER NOTES
D10a, 2026-11-27.

Conflicts, and how this part resolved them:
1. Refusal-code families: ID-16's family names (1xx protocol, 6xx episode and world state, 8xx internal, no 5xx) differ from
   D8:1885–1892 (1xx domain law, 5xx integrity, 8xx qualification). App. B.6 keeps D8's numbers as ID-16 directs; the family
   names need one operator ruling (§40.6 finding 18).
2. Host size: MF-4 cites an assumed 24 dedicated cores; D1, D3 and D8 assume a 36-core host; A-KERN-6 says about 16
   effective. The register treats every core count as a scheduled allocation and labels it HYPOTHESIS (§40.1 rule 8).
3. PM-1…PM-14 (ID-53; see the §41 table header for the round-0 names): P02 is out of bounds and neither B8 nor the spine lists the paths. They are reconstructed (§41.1); PM-5 follows
   D4's "P02 F5 carry".
4. KILL-AUTH-SHADOW had no date ("the date the integrator fixes"). Fixed at the M3 exit (month 18).
5. GATE-YARD-3 (persistence) vs GATE-YC-PROSP-01 (seasonal-naive): seasonal-naive is canonical.
6. Spine M1 "foil audits" vs GATE-GYM-4 at M3: met at M1 by the GATE-ARENA-2 fixtures; full battery at M3.
7. OPEN-MICRO-3 and OPEN-CREW-3 defaults are replaced by ID-29 and ID-10.
8. "Reconciliation" labels on public legs (D2, D3, D4, D6, D1 codename rows): relabelled in the register per MF-1 and
   ID-40; the text fixes are §40.6 findings 1–5.
9. GATE-SRC-FREEZE lacked MF-2 per-principal availability; the register row adds it.
10. The assignment names ID-1…ID-13. INTEGRATION_DECISIONS.md held ID-1…ID-41 when drafting finished. All are applied,
    including ID-40 (reconcile wording) and ID-41 (planted Part 1145 fixture), which arrived while this part was drafted.
11. Mining model line ranges used: §33 7166–7270, §34 7271–7405, §35 7406–7469, §36 7470–7542.

Timings placed by the integrator where the drafts give none (owning sections to confirm): KILL-INF-3 at the M2 rehearsal;
GATE-RT-2 nightly and before M1 exit; GATE-ASSET-1 before detailed maintenance scoring; KILL-YC-5 at M2; KILL-YC-6 at M2 (r6: the owner moved it to M4,
filed from BD-0243's closure test, and M2 keeps only OPEN-YC-6's coverage and provenance preparation; CO6-I2-2 (a));
KILL-GYM-CENSUS from the M1 census; GATE-FSIM-RECONV first checked at the M0 week-4 spike.

Unanchored items:
- App. D.1 falsifiers marked "(int.)" are the integrator's negations of the card's own claim; those cards state none.
- App. D.2 scores and the §41 likelihood, impact and residual ratings are integrator judgments (HYPOTHESIS).
- The B-file source of T-NET-4, T-NET-5 and T-NET-11 is B1, lines 430–452 (r5, CO5-I2-2: confirmed by I2 and inlined in D3 §12.14's GATE-NET-IDENT row; was "B1 or B4 … not confirmed").
- App. G attribution is mechanical by enclosing heading; text before the first section heading of D3 and D8 is shown as
  "Part III intro" and "Part IV intro".
- §43 acceptance criteria (D10b) are referenced by GATE-HARN-1, GATE-HARN-4 and GATE-PROGRAM-M3 but were not read.

New IDs minted here:
- Gates: GATE-EPI-7, GATE-PROGRAM-M3, GATE-KERN-9, GATE-ECON-10, GATE-RT-3, GATE-HARN-1…5.
- Kills: KILL-GEN-2 (re-key of B5 KILL-MIRROR-1 per ID-26; defined by D4 §14.9 since round 1, alias row here), KILL-KERN-CONT, KILL-HARN-1.
- Registered without minting: GATE-SUITE-ONEASUP (ID-17).
- Proposed AREA code HARN (Geometry Car); adopted by ID-43.
- Fixtures FX-MOW-1…4 (the four §213.237 cases). Round 2 adds FX-MOW-5 (the §213.240 continuous-test branch).
- Test IDs under the home-area rule (App. B.5): T-KERN-1, -1b, -4, -5, -6, -9, -12, -13, -14, -17; T-NET-2, -4, -5, -7,
  -8, -9, -10, -11; T-YC-9, -11…-15; T-GYM-1, -2, -3, -6, -9, -10, -11; T-ECON-2, -5, -9, -11; T-ASSET-3, -4, -5.
- RC-610 (D5's RC-608 renumbered); tombstones RC-706 → RC-720 and RC-521 → RC-730.
- RISK-01…RISK-29; overlap groups G1–G16; check-kind tags [KA] [PAR] [HOLD] [PROS] [REC] [PERF] [INT] [DEC].
- PM-1…PM-14 failure paths (ID-53; round-0 names in the §41 table header; distinct from gym foils F-01…F-12 and the Yard Check fit levels YF0–YF3).

Counts: 156 canonical gates and 75 canonical kills, plus 2 alias rows and 1 evaluation-note row (234 register rows); every
draft line cited by a register row was checked to contain its ID. §42.2 holds 11 ODs and 159 OPEN items (all in the drafts).
67 GB cards. 30 entries in the renaming and collision log; 33 consistency findings.

Round 1 (integrator I6, R1_review_F items 1, 4, 6–15; log in planning/rounds/R1_integration_I6.md):
- Conflict 1 above is settled by ID-42 (App. B.6 heading, family ruling, §40.6 finding 18, OPEN-KERN-9, G14). B.6 is now titled
  a renumbering table (ID-40). Conflict 2 is settled by ID-44 (§40.1 rule 8; A-SUITE-3 in D9 §35.4).
- §40.1 rules 1, 4 and 7 and the GateReceipt now carry gate uses, check keys, scope, execution and evidence references, and
  the NotRun, NotApplicable and FallbackExercised verdicts. §39.6 and MutationReceipt add baseline, activation and InvalidRun.
- §40.6 findings 7, 8, 17, 18, 19, 23, 29, 30 and 33 carry an "R1" note naming what was fixed in D9, D10a or D10b; the parts
  in D1–D8 stay with their owners.
- §40.3 rows changed: GATE-HARN-2, -4, -5, GATE-RT-1, GATE-RT-3, GATE-SRC-EP724-ARCHIVE, -XWALK, GATE-YC-EP724-XWALK,
  GATE-GEN-COVERAGE, GATE-NET-BUILD, GATE-ARENA-1, -4, GATE-CAB-3, GATE-YC-PROSP-01, GATE-KERN-8, -9, GATE-PROGRAM-M3,
  GATE-GYM-5, GATE-FA-3 and GATE-AUTH-4 (gate-use notes). Draft line anchors in the register are round-0 lines.
- Counts unchanged: no gate, kill, PO or OPEN ID was added or removed in this part. KILL-GEN-2 stays as an alias row now
  that D4 §14.9 defines it, so the "added by integrator" kill count is 2 (round 0: 3).
- Later rulings applied: ID-50 (OD-01 fails closed; §42 OD-01), ID-52 (limbo-cap default follows FRA, 77 FR 12408 §V.D.1;
  OPEN-CREW-5), ID-53 (pre-mortem paths renamed PM-1…PM-14; the round-0 names are noted once, in the §41 table header;
  P02's own "F5"/"F15" labels are quoted unchanged).
- I2 hand-offs: GATE-GEN-COVERAGE wording matches D4 §14.6; App. B.5 gains T-NET-1, T-NET-3, T-YC-2…8 and T-YC-10;
  GATE-SRC-FREEZE, GATE-SRC-MIRROR and GATE-NET-PT cite PO-SRC-10…12 and PO-NET-18; OPEN-SRC-6 notes SRC-CA-019,
  SRC-MX-009 and SRC-MX-010.
Round 2 integration (I6, R2_review_F items 2, 3, 4, 8 and 9; fresh-eyes fixes 4 and 7 and items R4, R14; I2, I3 and I5 hand-offs):
- §40 intro: rows follow their owner text, and registry CI fails on a divergence (fix 4). §40.1 item 9: a consumer rejects a mismatched `PromotionScope` (I5; BD-0050 fixture). Rows aligned to owners: GATE-ARENA-1, GATE-ARENA-3 and GATE-GYM-5 (core-seconds; I5, R4); GATE-NET-BORDER, GATE-INF-RULES (T-YC-10), GATE-INF-H2H and GATE-GEN-INDEPENDENT (I2); GATE-ECON-6, KILL-ECON-1 and GATE-FA-5 (item 3); GATE-SUITE-ONEASUP (compilation-unit evidence, item 8). GATE-CAP-4 is registered (item 3, D7 §25.15).
- §40.3.2 heading is "Week 0 and the first M0 checks (to 2027-01-31)" (R14). §40.4 totals regenerated.
- §39.5 FX-MOW-1…5 follow D6 §18.5 (I3): the two-consecutive-year §213.237 response is (d)(1), (e) is marking, and FX-MOW-5 is the §213.240 continuous-test branch. FX-MOW-5 is a new fixture name; no gate, kill, PO or OPEN ID was minted.
- §39.11 bounded diagnostic storage (item 9). OPEN-SRC-7 asks which TDIH successor series can be admitted (item 4; D3 registers SRC-CA-020/021). App. B.5 T-NET row and the T-YC-10 deny-list entry (fix 7).

Round 3 integration (I6, R3_review_F items 1, 5, 6 and 9; R2 fresh-eyes fix 2 and bloat B1, B2, B7; CO3-3; I2, I3 and I5 hand-offs; log in planning/rounds/R3_integration_I6.md):
- §40.3 and §42.2 are indexes (ID, owner §, timing, filing bead, kind, pointer). The owner diff's counts are in §40.4 and D10b §45.7. Register-only content moved to owners in D9, D10a and D10b; other owners' content is held verbatim under "Held for the owner (CO3-n)" or marked "Register-owned" (`R3_carryover.md` CO3-9…CO3-13). §40.3.4 points to D10b §43.6 for the M1 exit set (B7).
- §39.1–§39.4: one `ClaimType` wire type (§8.3), class-specific proofs, checker fixtures (item 9; CO3-3's `ResolvedCheck` fields). §39.9 runner-owned records (item 6). §40.1 consumer uses (item 1).
- §39.5 adds FX-MOW-6, the continuous-test annual report (item 5, with R3 review D item 9's filing cases). FX-MOW-6 is a new fixture name; no gate, kill, PO or OPEN ID was minted.
- App. B.6 registers RC-406 and RC-721 (I5), and RC-722 (r6, CO6-I5-4), and widens RC-310's label (r6b, CO6-I5-11 (d)).

Round 4 integration (I6, R4_review_F items 1, 2, 3, 7 and 10; R3 fresh-eyes §6 fix 9; CO3-op-3; CO4-I2-1, CO4-I5-2 (a)–(b) and the I1, I3 and I4 adoptions of held cells; R2 fresh-eyes B3 and B9; log in planning/rounds/R4_integration_I6.md):
- §39.8 splits the calendar shift from carrier renaming and requires proved equivalence plus a control shift across a fold or rule change (item 7). §40.1–§40.2: a join of receipts is evaluated on verified manifest fields before any verdict, and each gate use's decision is immutable and kept with its evidence (item 3). §42.1 and §42.3: closing a primary closes an alias only when all of the alias's obligations are resolved (item 10).
- §40.3 and §42.2: every CO3-9…CO3-13 held cell was adopted by its owner and now reads "owner row (§X; held text adopted r4, CO3-n)"; no held block remains. GATE-YC-SYN-01's When is M2, and it stays out of the D10b §43.6 M1 set (CO4-I2-1). New filers: BD-0274 (GATE-YC-PARTNER) and BD-0275 (KILL-FA-2) (item 2); BD-0227 files GATE-ARENA-2's family part (item 1). §40.3 defines the cell shorthand "r3 moved" and "r3 withdrawn" (B3). OPEN-YARD-2's index row points to D5 §17's reframed owner row, and D4 §21.4 applies its default (reconstructed EP 724 dwell only for supported carrier-method vintages), so §42.2 needs no change (CO3-op-3).
- §40 opener: pointers go to the gate beads that file each ID (R3 fresh-eyes §6 fix 9).
- §40.6 keeps only its open rows (25, plus new rows 34 and 35), each with a carry-over row (`R4_carryover.md` CO4-I6-4, CO4-I6-5); the 33 round-0 findings with their closures moved to D10b App. K.4.1 (B9).
- App. B.6 registers RC-313, RC-314, RC-407, RC-525 and RC-611…RC-617 and widens RC-131, RC-522, RC-603 and RC-604 (CO4-I5-2 (a); CO3-op-2). These codes are D8's; no gate, kill, PO or OPEN ID was minted.
-->

