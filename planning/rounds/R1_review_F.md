# Review round 1, slice F: Part V (substrate), Part VI (verification, gate register, risks, open questions), Part VII (milestones, work packages, seed beads) and Appendices A–K

| # | Title | Kind | Impact | Plan lines affected |
|---:|---|---|---|---|
| 1 | Make gate receipts executable and scope-bound | architecture | high | 11930–11975, 12147, 12676 |
| 2 | Remove optional work from mandatory delivery paths | architecture | high | 12860–12871, 12968–13054, 13183, 13372–13386, 13405–13417 |
| 3 | Resolve the crate graph before implementation | architecture | high | 10886–10892, 11298–11378, 13056–13069 |
| 4 | Preserve EP 724 history and qualify successor series individually | correctness | high | 12004–12007, 12718–12728, 13331–13333, 14601–14604, 14693 |
| 5 | Specify durable publication, retry and fencing semantics | architecture | high | 11107–11173, 11222–11233, 13158–13162 |
| 6 | Bound sweep cancellation and remove ordered-result stalls | architecture | high | 11070–11110, 11168–11180, 12038–12039 |
| 7 | Make red-first CI and mutation evidence trustworthy | test | high | 11777–11802, 11832–11902, 11992–11994, 12005 |
| 8 | Enforce provider permissions and partner admission before data use | correctness | high | 11585–11589, 12074, 12224, 12472, 12914, 13179, 13380–13383 |
| 9 | Make bounded traces replayable across producer classes | ergonomics | high | 11472–11510, 11904–11911, 11997, 13088–13110, 13292, 14154–14157 |
| 10 | Give the three-country screen an executable decision contract | feature | high | 12102–12103, 12807–12816, 12972, 13316–13318, 14346 |
| 11 | Fix the coverage and prospective evidence contracts | test | high | 12047–12048, 12086, 12489, 13315, 14140–14143, 14162–14165 |
| 12 | Protect adaptive qualification and C3 from repeated looks | correctness | high | 11947–11948, 12149, 14032–14043, 14089–14092 |
| 13 | Make capital bundle search account for missed enabling sets | correctness | high | 12130–12132, 13661, 14060–14068, 14374 |
| 14 | Correct cross-border rail semantics and source coverage | domain | medium | 11630–11644, 13487, 13523–13575, 14148–14150, 14555, 14586, 14618, 14682–14693 |
| 15 | Apply binding rulings to the remaining stale registers | consistency | medium | 12351, 12546, 12592, 12662, 13226, 13827–13832, 14008, 14767 |

I read lines 10804–14792 in full, used the plan’s heading index to check dependencies outside the slice, and checked the owner mandate, binding decisions, relevant sibling source and primary rail references. The hunks use line numbers and verbatim context from [PLAN_round0.md](/Users/jemanuel/projects/franken_railroads/planning/rounds/PLAN_round0.md:10804). Apply them to the owning drafts named in each revision. Cross-part references identify companion edits for the other reviewers. The graph paths and arithmetic cited below were checked against round 0. The proposed contracts are design changes awaiting implementation and validation. None requires reversing a binding decision.

## 1. Make gate receipts executable and scope-bound

**Owners** D10a and D10b.

§40.1 requires one check kind per gate, yet several rows explicitly combine kinds. For example, §40 uses one row for both FA posting speed and certification, one for tariff parity and an external decision, and one for a month-nine partner disposition and later partner reconciliation. Splitting the measurement receipts under stable check keys preserves every existing gate ID and every required result. It also lets the checker reject a passing receipt from the wrong vintage, jurisdiction, build or deployment.

The same distinction should govern **delivery**, **claim promotion**, and **connection admission**. A missing optional receipt should leave its claim unopened. A missing required measurement should block the applicable exit. A scoped failure and its prescribed fallback can satisfy a delivery requirement only if the plan specified that fallback and the fallback was exercised. This gives M1 a precise interpretation when GATE-NET-PARTY misses 95%, and prevents filing a failed record from silently satisfying a hard requirement.

GATE-PROGRAM-M3 currently grants all M4 spending after any one success. A qualified synthetic agent establishes progress on the owner’s gym mandate. It supplies no evidence that a shipper will change a routing or prospecting decision. Preserve the existing three ways to earn continued work and bind discretionary follow-on spend to the evidence that earned it. The mining precedent defines its external-use witness concretely, which is worth retaining for the external branch. [Mining program gate](/Users/jemanuel/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:7399)

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -11932,3 +11932,4 @@
-1. **A pass needs a receipt (DESIGN).** A gate passes only when a `GateReceipt` (§40.2) records the measurement, its
-   denominator, its check kind and the commit. A gate that has not been measured by its milestone counts as failed for
-   that milestone's exit. It is never carried as "pending" (fail-closed).
+1. **A pass needs a receipt (DESIGN).** A gate passes only on eligible §40.2 receipts for its version, scope and artifact.
+   A gate use declares its trigger, consumer and required outcome: pass, or pass or a named exercised fallback.
+   A required check with missing evidence blocks its consumer and records `NotRun` with the cause. A trigger outside
+   the milestone records `NotApplicable` with its trigger basis. Each measured failure keeps its original verdict.
@@ -11941,2 +11942,4 @@
-4. **One claim type per gate (MF-1).** Each row's measurement carries one check kind (§40.2). A gate never combines a
-   known-answer result with a parity or holdout result into one verdict.
+4. **One check kind per measurement (MF-1).** A gate with several measurements assigns each a stable check key and
+   check kind under the existing gate ID. Its transition evaluates an explicit all-of or any-of over eligible receipts.
+   A combined transition conveys permission for the named consumer. Each evidence claim retains the scope and kind of
+   its own receipt. Apply this rule to every multi-kind row in §40.3.
@@ -11956,4 +11959,8 @@
 pub struct GateReceipt {
-    pub gate: GateId,                   // "GATE-KERN-1"; version suffix after an ADR re-scope
+    pub gate: GateId,
+    pub spec: GateSpecDigest,            // registered trigger, comparator, threshold and support
+    pub check: GateCheckKey,
     pub kind: CheckKind,
     pub commit: BuildDigest,
+    pub scope: EvaluationScope,         // profile, estimand, support, vintage, role and lane as applicable
+    pub execution: ExecutionReceiptRef, // exact binary/tool, configuration, fixture and terminal result
+    pub evidence: EvidenceArtifactRef,  // resolved under the consumer's authorization
@@ -12147 +12154 @@
-| GATE-PROGRAM-M3 (added by integrator; mining §34 program gate; BET-3, BET-6, BET-8) | §2 (with §43) | M3 exit | At least one of: (a) GATE-ECON-5 or GATE-ECON-6 passed with a recorded external decision change; (b) GATE-DEC-2 passed; (c) a `qualified` receipt issued under GATE-ARENA-1 | Gate receipts [DEC] / [KA] | M4 spending proceeds as planned | A written re-scope ADR before any M4 spending, naming the failed bets and their fallbacks |
+| GATE-PROGRAM-M3 (added by integrator; mining §34 program gate; BET-3, BET-6, BET-8) | §2 (with §43) | M3 exit | At least one of: (a) GATE-ECON-5 or GATE-ECON-6 passed with a dated external decision change recorded by the decision owner; (b) GATE-DEC-2 passed on its retrospective panel task; (c) a candidate earned a `qualified` receipt in a registered company task after GATE-ARENA-1 passed | External-use [DEC], retrospective [DEC] and candidate receipt [KA], checked separately | Fund follow-on work in the supported lanes. File a scope and fallback decision for lanes lacking their evidence | File a re-scope ADR before M4 spending, naming the failed bets and their fallbacks |
@@ -12676 +12683 @@
-- **DESIGN.** Every milestone has five things: an objective, deliverables by codename and crate, exit gates by GATE ID, a demo of what a user or agent can do at the end, and an explicit "not in this milestone" list. A milestone exits only on filed gate records (§40), never on a date.
+- **DESIGN.** Every milestone has an objective, deliverables by codename and crate, exit gates, a demo and a scope boundary. Each listed gate names the deliverable, claim or connection it governs. Main-ladder exit requires the passing receipts or exercised fallbacks declared for its mandatory deliverables (§40). Optional targets, claim promotions and deployment preconditions retain their own dispositions and consumers.
```

**Decisive check.** Feed the exit evaluator a passing receipt from the wrong scope, a typed claim without its required receipt, an optional `NotRun`, and a mandatory failure with and without an exercised fallback. The first two must fail admission. The latter cases must produce distinct, explainable delivery outcomes. Run the same cases through `doctor` so an agent can tell which evidence would unblock it.

## 2. Remove optional work from mandatory delivery paths

**Owner** D10b, with §40 gate-use annotations in D10a.

The round-0 tables contain 65 WPs and 197 WP edges, and 266 beads and 461 bead edges. Their acyclicity check passed over the tables. It misses the important failure mode. WP-59 → WP-60 → WP-62 makes partner work a predecessor of M5 exit. BD-0252 → BD-0253 → BD-0254 → BD-0256 repeats it at bead level. The no-partner outcome in BD-0254 is itself behind the partner-only BD-0253. WP-53 → WP-54 and BD-0241 → BD-0242 make optional physics evidence mandatory. BD-0030 → BD-0068 similarly blocks M0 on the mirror that §43.5 calls tracked.

Use artifact dependencies for completion and record optional branches at review. Keep WP-59–61 and WP-53 fully tracked. They have legitimate terminal review and claim consumers even if the main ladder can proceed. This also applies inside a multi-milestone WP. The M2 review consumes WP-52’s M2 LRS checkpoint, while M3 consumes its M3 work. One graph sink is a poor requirement when several claims are intentionally conditional. The reported “critical path” is a topological chain of unweighted edges, so generate a blocking path view and avoid calling it a duration forecast.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -12862,2 +12862,3 @@
 - **Deliverables.** R3 drafts to a partner's named reviewers through the separately named human approval path (WP-60; R3 means drafts only, C-B3-01). FA certification of Mexican episodes once FD-FA-RAIL-1 lands (WP-61).
-- **Exit gates.** GATE-AUTH-4 (identification, before any R3 → R4 evidence is accepted; §29) and GATE-FA-3 (§23).
+- **Main-ladder evidence.** Replay the R3 draft-to-review path on synthetic data under OD-02's default and show a Mexican episode's MXN-denominated analytical close with explicit FA certification status.
+- **Conditional gates.** GATE-AUTH-4 governs evidence offered for R3 → R4 promotion. GATE-FA-3 governs MXN certification. The review records each status and any exercised fallback.
@@ -12866 +12867 @@
-- **Dependencies.** M4 exit; M-P for the partner deliverable; OD-02 decided. Without a partner, M5 exits on GATE-FA-3 alone and records KILL-AUTH-SHADOW's fallback.
+- **Dependencies.** M4 exit for the main ladder. WP-60 requires M-P. OD-02's R3 default governs until changed. Record KILL-AUTH-SHADOW separately if triggered. KILL-FA-2 preserves the analytical MXN close while certification is unavailable.
@@ -12871 +12872 @@
-- **Exit gates.** GATE-AUTH-2, GATE-AUTH-3, GATE-AUTH-5 (§29), GATE-SEC-2 (§37), GATE-SUITE-9 (§35).
+- **Exit gates.** GATE-AUTH-2, GATE-AUTH-3, GATE-AUTH-5 (§29) for sandbox delegation and GATE-SUITE-9 (§35) for supported binaries. Record the release isolation rehearsal. GATE-SEC-2 (§37) applies to the actual release deployment before the first real effect connection.
@@ -12968 +12969 @@
-| WP-33 | M0 exit review | File the M0 gate records | — | M0 | WP-02, WP-06, WP-07, WP-08, WP-09, WP-10, WP-11, WP-12, WP-13, WP-14, WP-15 | M0 exit (§43.5) | S |
+| WP-33 | M0 exit review | File the M0 gate records; record Test Track v0 as parallel progress | — | M0 | WP-02, WP-06, WP-07, WP-08, WP-09, WP-10, WP-11, WP-12, WP-13, WP-14 | M0 exit (§43.5) | S |
@@ -12981 +12982 @@
-| WP-46 | M2 exit review | File the M2 gate records; record GATE-YC-PARTNER's month-9 decision | — | M2 | WP-34, WP-36…WP-44, WP-52 | M2 exit (§43.7) | S |
+| WP-46 | M2 exit review | File the M2 gate records; record GATE-YC-PARTNER's month-9 decision | — | M2 | WP-34, M2 checkpoints of WP-36…WP-44 and WP-52 | M2 exit (§43.7) | S |
@@ -12989 +12990 @@
-| WP-54 | M3 exit review | File the M3 gate records and the program-gate record | — | M3 | WP-47…WP-53 | M3 exit (§43.8) | S |
+| WP-54 | M3 exit review | File the M3 and program records; report the independent Rail Mill claim checkpoint | — | M3 | WP-47…WP-52 | M3 exit (§43.8) | S |
@@ -12997 +12998 @@
-| WP-62 | M5 exit review | File the M5 gate records | — | M5 | WP-58, WP-60, WP-61 | M5 exit (§43.10) | S |
+| WP-62 | M5 exit review | File the main-ladder draft and analytical MXN close evidence; record WP-60 and WP-61 dispositions | — | M5 | WP-58 | M5 exit (§43.10) | S |
@@ -13049 +13050,3 @@
-- every WP except the single sink WP-65 has a successor (no orphan);
+- every WP reaches a named milestone checkpoint, branch review or independently gated claim;
+- removing M-P, pending MXN upstream work and optional Rail Mill tasks leaves a feasible blocking path to the M6 sandbox;
+- an edge to a multi-milestone WP resolves to a named bead or artifact available by the consumer's checkpoint;
@@ -13183 +13186 @@
-| BD-0068 | gate: M0 exit review | WP-33 | gate | P0 | 0006, 0016, 0017, 0018, 0023, 0030, 0031, 0035, 0042, 0046, 0050, 0051, 0054, 0055, 0056, 0059, 0061, 0062, 0064, 0067 | Every M0 gate of §43.5 has a filed record; GATE-SRC-MIRROR tracked |
+| BD-0068 | gate: M0 exit review | WP-33 | gate | P0 | 0006, 0016, 0017, 0018, 0023, 0031, 0035, 0042, 0046, 0050, 0051, 0054, 0055, 0056, 0059, 0061, 0062, 0064 | Required M0 records evaluated; GATE-SRC-MIRROR and Test Track v0 progress recorded at their own checkpoints |
@@ -13372 +13375 @@
-| BD-0242 | gate: M3 exit review and the program-gate record | WP-54 | gate | P0 | 0227, 0229, 0232, 0233, 0236, 0238, 0241 | §43.8 filed; KILL-AUTH-SHADOW checked at 2028-05-31 |
+| BD-0242 | gate: M3 exit review and the program-gate record | WP-54 | gate | P0 | 0227, 0229, 0232, 0233, 0236, 0238 | §43.8 evaluated; KILL-AUTH-SHADOW checked at 2028-05-31; BD-0241 status recorded |
@@ -13384,3 +13387,3 @@
-| BD-0254 | gate: GATE-AUTH-4, or the KILL-AUTH-SHADOW record dated 2028-05-31 | WP-60 | gate | P2 | 0253 | Record filed |
+| BD-0254 | gate: GATE-AUTH-4 for the admitted partner evidence | WP-60 | gate | P2 | 0253 | Scoped receipt filed; the timed shadow disposition is owned by BD-0242 |
 | BD-0255 | gate: GATE-FA-3 when FD-FA-RAIL-1 lands, otherwise the KILL-FA-2 record | WP-61 | gate | P1 | 0212, 0229, 0249 | Mexican episodes certified, or the gap recorded |
-| BD-0256 | gate: M5 exit review | WP-62 | gate | P1 | 0249, 0254, 0255 | §43.10 filed |
+| BD-0256 | gate: M5 exit review | WP-62 | gate | P1 | 0249 | Replay the R3 draft workflow and MXN analytical close; record WP-60 and WP-61 dispositions and applicable fallbacks |
```

Regenerate §44.3 and §45.7 from the amended tables. Preserve the round-0 counts as historical records if needed. Add a graph fixture with no partner, no MXN upstream support and a pending Rail Mill result. It must reach the M6 sandbox with all three qualifications correctly withheld. Keep the 2028-05-31 shadow disposition fixed under ID-49.

## 3. Resolve the crate graph before implementation

**Owners** D9 and D10b.

§44.5 already identifies the cycle. §35.2 still permits `frr-plan` → `frr-kernel` and fails to register `frr-flow` even though ID-36 binds the dependency. There is a second inversion in the type sketches. §32 declares `FxRate` in the substrate with an evidence type said to be owned by §8, while §35 makes `frr-claim` depend on `frr-core`. Carry an opaque evidence reference in the substrate and resolve it in Gauge.

Rust modules within a Cargo package share the package’s resolved dependencies. Listing `::schema` and `::check` as the modules called by the kernel leaves solver features in its closure if a supported build activates them for that package. Make §35 the canonical source of the direction and verify the **actual supported build selections**, including a combined profile if supported. Cargo metadata describes a resolved graph for its invocation, and Cargo’s feature rules permit feature unification across applicable dependencies. A checkout-wide duplicate scan or independently clean manifests cannot settle the selected binary’s closure. The inspected fsqlite manifests support retaining the native adapter in Ballast. [Cargo metadata](https://doc.rust-lang.org/stable/cargo/commands/cargo-metadata.html), [Cargo features](https://doc.rust-lang.org/cargo/reference/features.html), [fsqlite-core dependencies](/Users/jemanuel/projects/frankensqlite/crates/fsqlite-core/Cargo.toml:89), [fastmcp_rust pin](/Users/jemanuel/projects/fastmcp_rust/Cargo.toml:44)

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -10891 +10891 @@
-    evidence: ClaimRef, // owned by §8
+    evidence: ClaimRef, // opaque reference defined in frr-core; Gauge resolves it under §8
@@ -11298 +11298 @@
-| `frr-core` | Units, money, IDs, epochs and ticks, CRS, refusals | No | 12k |
+| `frr-core` | Units, money, IDs, epochs and ticks, CRS, `::rng` and `::refusal` | No | 12k |
@@ -11307,2 +11307,3 @@
 | `frr-recon` | Yard Check identifiability, calibration, parity and holdouts | No | 16k |
+| `frr-flow` | Yard Check traffic-field estimation and posterior flow ensembles at identified supports (ID-36) | No | 12k |
 | `frr-kernel` | Train Sheet authoritative DES and committed event frontier | No | 30k |
@@ -11312,3 +11313,3 @@
-| `frr-yard` | Hump classification, terminals and dwell | No | 12k |
-| `frr-plan` | Trip Plan blocking, trains, car trip plans, power and empty distribution | No | 25k |
-| `frr-crew` | Extra Board and US/CA/MX HOS and agreement logic | No | 10k |
+| `frr-yard` | Hump classification, terminals, dwell and phase handlers | No | 12k |
+| `frr-plan` | Trip Plan `::schema`, `::check`, `::solve`, `::dispatch`, `::decomp` | No | 25k |
+| `frr-crew` | Extra Board and US/CA/MX rules, `::hos`, `::plan`, `::check`, `::verify` | No | 10k |
@@ -11353 +11354 @@
-| World and study | `kernel`, `macro`, `plan`, `interchange`, `ledger`, `econ`, `decide`, `capital`, `infer`, `gen`, `recon` | `kernel` → pure system leaves and frozen input types. Timetable artifacts are data inputs. `plan` and `macro` may call `kernel` replay and `maxplus`. `interchange` and `ledger` consume typed realized events. `econ` → replay, demand, plan, interchange, ledger. `decide` uses study and claim outputs. `capital` may call these study oracles through owned contracts. `infer` consumes source and network views, `gen` composes world inputs, and `recon` compares generated, modeled and admissible observed views. |
+| World and study | `kernel`, `macro`, `plan`, `interchange`, `ledger`, `econ`, `decide`, `capital`, `infer`, `gen`, `flow`, `recon` | `kernel` → pure system leaves and the pure `plan` schema/checker profile. Timetable artifacts are data inputs. `plan` may use crew contracts and `maxplus`; comparative replay enters through `ReplayOracle` in §44.5. `macro` may call kernel replay and `maxplus`. `interchange` and `ledger` consume typed realized events. `econ` → replay, demand, plan, interchange, ledger. `decide` uses study and claim outputs. `capital` may call study oracles through owned contracts. `infer` consumes source and network views, `gen` composes world inputs, and `recon` → `flow` and the inputs for comparing generated, modeled and admissible observed views. `flow` consumes frozen flow problem inputs and returns ensembles to its caller. |
@@ -11378 +11379,2 @@
-| `xtask check-deps` | Use resolved Cargo metadata from the real target and feature matrix. Check the full ID, source, transitive forbidden edges, asupersync count, zero-runtime contracts, optional-feature imports and incompatible linkage. Keep normal, build, test and tooling reports identifiable. |
+| `xtask check-deps` | Resolve each supported package, target and feature selection using the locked release inputs, including any supported combined build. Check full IDs, sources, transitive forbidden edges, asupersync count, zero-runtime contracts, optional features and incompatible linkage. Keep normal, build, test and tooling reports identifiable and bind the closure to the binary build receipt. |
+| Pure checker profile | Build the selected kernel command and check its resolved closure for zero solver-only features and packages. Plant a reverse `plan` → `kernel` edge and a co-selected feature that would otherwise pull a solver into the kernel profile. |
@@ -13064,4 +13066,4 @@
-The default fix, stated here so WP-43 does not rediscover the cycle:
+**DESIGN.** §35.2 is the authoritative dependency direction. WP-18, WP-22 and WP-43 exercise it:
 - `frr-plan::schema` defines a `ReplayOracle` trait.
 - `frr-kernel` implements it.
-- The caller injects the implementation into `frr-plan::decomp`. The caller is `frr-macro`, `frr-gym` or `frr-agent-ref`, all of which sit above both crates.
+- The trusted composition injects the implementation into `frr-plan::decomp`. An actor caller receives a belief-scoped projection through the ordinary decision interface. Privileged replay stays evaluator-scoped.
```

## 4. Preserve EP 724 history and qualify successor series individually

**Owners** D10a, D10b, and Appendix J in D3. Apply the same contract to §11.5 and §21.4.

The STB notice discontinues the consolidated spreadsheet after December 31, 2026 and directs users to the portal for current EP 724 datasets. It also documents an actual missed reporting period after a carrier outage. Treat the archive manifest as an inventory of obligations, including explicit gaps and revisions. A source-wide 95% overlap rate could pass with the entire series for one yard missing. §11.5 already says substitution is cell-level. Bring the register into line and distinguish comparable keys, omitted keys and mismatches. [STB Rail Service Data](https://www.stb.gov/reports-data/rail-service-data/)

Appendix A and Appendix J also need the EP 787 distinction. Its final rule was effective June 7, 2026, with initial reporting July 8. Public OETA reporting is an aggregate percentage for manifest shipments, and industry spot-and-pull is reported by operating division and at system level. The published aggregates do not provide shipment-level event histories. Keep OPEN-YARD-3 for carrier implementation details and methodology vintages. [EP 787 final rule](https://www.govinfo.gov/content/pkg/FR-2026-05-08/html/2026-09189.htm)

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -12004 +12004 @@
-| GATE-SRC-EP724-ARCHIVE (was the archive half of B4 GATE-B4-EP724-XWALK) | §11 (D3:490; also D3:323) | Week 0; deadline **2026-12-31** | Every §11.5 target snapshotted with sha256 and listed in the archive manifest | Manifest audit [INT] | EP 724 history available to the M1 blind run and GATE-YC-PROSP-01 | Record `Lost{…}`; every EP 724 product cites the gap (§41 F12) |
+| GATE-SRC-EP724-ARCHIVE (was the archive half of B4 GATE-B4-EP724-XWALK) | §11 (D3:490; also D3:323) | Week 0; deadline **2026-12-31** | Freeze the enumerated §11.5 inventory and capture each listed artifact with sha256, retrieval and observed coverage. Re-enumerate through the cutoff and retain revisions. Report complete and lost counts by target class. | Manifest audit [INT] | Captured, verified history available to the blind run by series | Record `Lost{…}` with last attempt and expected support. Preserve all captured series and propagate gaps to affected products (§41 F12) |
@@ -12006,2 +12006,2 @@
-| GATE-SRC-EP724-XWALK (was the crosswalk half of B4 GATE-B4-EP724-XWALK) | §11 (D3:491, D3:337) | **2027-01-31** | ≥ 95% of overlapping (railroad, metric, yard, week) cells equal within rounding across workbook, AgTransport and portal; seeded mutations flagged | Cell match under the registered key [PAR] | Mirrors usable as substitutes | Mirrors that are not cell-equal are not substitutes; discrepancies registered |
-| GATE-YC-EP724-XWALK — **alias** | §21 (D4:1091, D4:938) | — | Alias of GATE-SRC-EP724-ARCHIVE plus GATE-SRC-EP724-XWALK; no separate measurement | — | — | — |
+| GATE-SRC-EP724-XWALK (was the crosswalk half of B4 GATE-B4-EP724-XWALK) | §11 (D3:491, D3:337) | **2027-01-31** | ≥ 95% equality within rounding on comparable cells by reporter × metric × yard × definition segment, with a predeclared minimum overlap. Record expected, comparable, equal, divergent, missing and noncomparable counts. Seeded cell, unit, identity and missing-series mutations are caught. | Cell match at a pinned revision cut [PAR] | Substitution eligible only on individually verified equivalent keys. Other successor series register independently. | Leave divergent and missing keys unavailable for backfill; keep the pinned legacy history and its gaps |
+| GATE-YC-EP724-XWALK — **alias** | §21 (D4:1091, D4:938) | — | References the archive disposition and the series-specific parity receipt. A new prospective series can register under its own verified definition and vintage. | — | — | — |
@@ -12725,3 +12725,3 @@
-- **Demo.** A reviewer re-hashes every archived file against its manifest, and sees `Lost{expected_title, reason}` for anything that could not be fetched. No later EP 724 product backfills from a mirror that failed cell equality (D3:340).
+- **Demo.** A reviewer re-hashes every archived file, compares the expected inventory to the captured manifest, and sees `Lost{expected_title, reason}` for missed targets. A backfill query resolves the cell-level parity receipt before substituting a mirror value.
 - **Not in Week 0.** No parsing beyond what the crosswalk needs, no schema freeze, no forecasts.
-- **Dependencies.** WP-01's first bead only (a repository with `docs/delivery/`). Nothing else may block it.
+- **Dependencies.** Capture into an authorized raw archive immediately. Adopt the manifest into WP-01 and Waybill when their scaffolding is ready. Week 0 can overlap M0 in December; the archive cutoff governs the acquisition lane.
@@ -14601 +14601 @@
-| SRC-US-041 | STB EP 724 weekly data and consolidated workbook | STB | Weekly per-carrier .xlsx; consolidated workbook | PD | Weekly through the week of 2026-11-18; **ends after 2026-12-31** (E086) | Class I, CTCO; Belt Railway of Chicago since 2026-08 | Dwell at ~70 named yards, train speed by type, cars online, trains held, cars not moved > 48 h, grain and coal plan vs actual, carloads | **Mon** | [V] | **Archive now** (GATE-SRC-EP724-ARCHIVE); Sub-No. 5 chemicals and plastics category added |
+| SRC-US-041 | STB EP 724 weekly filings and consolidated workbook | STB | [Rail Service Data](https://www.stb.gov/reports-data/rail-service-data/) | PD | R5 snapshot through the week of 2026-11-18; consolidated workbook discontinued after 2026-12-31 | Class I, CTCO; Belt Railway of Chicago since 2026-08 listed separately | Dwell at ~70 named yards, train speed by type, cars online, trains held, cars not moved > 48 h, grain and coal plan vs actual, carloads | **Mon** | [V] | Archive legacy files and definitions; current EP 724 datasets use SRC-US-042. Sub-No. 5 added a chemical and plastics category to the cars-held metric. |
@@ -14604 +14604 @@
-| SRC-US-054 | STB EP 787 service metrics | STB | — | PD | Separate collection | Class I | Original ETA, industry spot-and-pull | Mon | [V] | — |
+| SRC-US-054 | STB EP 787 service metrics | STB | [EP 787 final rule](https://www.govinfo.gov/content/pkg/FR-2026-05-08/html/2026-09189.htm); STB Rail Service Data | PD | Effective 2026-06-07; initial reporting 2026-07-08; weekly | Class I system OETA; operating-division and system industry spot-and-pull | Manifest OETA attainment and completed local-service window shares | Mon | [V] | Separate collection. Pin carrier methodology, denominator, notice and revision cut. Shipment-level ETA and placement event histories require independent evidence. |
@@ -14693 +14693 @@
-| Service metrics (dwell, speed, cars online) | **good** until 2026-12-31: US-041/042/043–049; US-054 | **none** current (CA-006 frozen); CA-010 grain only | partial: MX-005 annual |
+| Service metrics (dwell, speed, cars online) | **partial**, carrier and metric support: US-041 legacy workbook, US-042 portal, US-043–049 equivalent mirror cells; US-054 separately scoped OETA and local service | **none** current for the CA-006 weekly panel; CA-010 grain only | partial: MX-005 annual, at published indicator support |
```

In §45, let BD-0007 start from the publisher inventory before BD-0001 closes, and make BD-0011 file both the immutable inventory and the capture outcome. Keep SRC-US-050–052 in the wider archive inventory, with their already documented auction-bid, fuel-surcharge and PUWS roles. Only the EP 724 mirror series participate in EP 724 overlap denominators.

## 5. Specify durable publication, retry and fencing semantics

**Owners** D9 and D10b.

§33’s root-last rule promises a verified object before a metadata commit. A read-back hash verifies bytes as seen by the process. It does not establish persistence after power loss. For external blobs, a crash after the database commits can otherwise leave a durable head referencing a non-durable blob. Define the receipt in terms of actual persistence on the tested backend. For small artifacts, inline persistence in the same transaction is also a valid implementation.

There is another ambiguity at retries. Once a request commits, its original predecessor is stale. Checking the predecessor before resolving the in-scope idempotency record can reject an already-completed request after its reply was lost. Re-authorize the caller, resolve a committed retry under its original request scope and digest, and apply the fence and predecessor checks only when publishing a new mutation. Testing both competing writers and lost acknowledgments catches errors that orderly restart misses. Mining’s single-writer pattern and §33’s authority cells remain the design. [Mining plan](/Users/jemanuel/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md)

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -11107 +11107 @@
-5. **DESIGN.** Session actors serialize mutations of their own session or batch. They reserve requests and replies, commit atomically with the applicable state transition, and resolve duplicates by request identity and body digest. A retry with the same key and different body conflicts. Reconnect can retrieve a previously committed reply by key. Before committing a policy action, Train Sheet checks the committed frontier. Apply decision-originated effects in the next round or tick per §15. A resumed session or a fork obeys that same rule.
+5. **DESIGN.** Session actors serialize mutations of their own session or batch. After authorization, resolve `(principal, compartment, session, verb, idempotency key)` against the canonical request digest before applying new-write preconditions. A matching committed retry returns the original outcome under current disclosure policy, even after the head advances. A matching in-progress retry returns its durable disposition. A different digest conflicts. Publish the new state, idempotency row and reply reference atomically; acknowledge after commit. Train Sheet checks the frontier before new action adoption and applies effects in the next round or tick, including on resume and fork (§15).
@@ -11114,1 +11114,3 @@
 **DESIGN.** Adapt mining §26.1–§26.7 to a single-node baseline. An authority cell is a writer scope over a context, owner and licence or partner compartment. Grant it one fenced writer. Use `frr-store`'s versioned contract and Ballast's synchronous fsqlite driver for durable metadata (§34). Keep objects immutable and content-addressed. A successful object reference becomes visible only after all constituent bytes and digests verify, and the cell transaction publishes the root. This design borrows the root-last and single-writer properties without taking mining's distributed topology or storage formats as requirements.
+
+**DESIGN.** Verify and durably stage external objects in the authorized compartment before publishing their roots. Pin the backend's persistence semantics for both object installation and directory metadata where applicable. Inline objects may commit in the metadata transaction. Publish the fence, predecessor, head and request disposition under the same transaction. A crash before publication may leave an unreachable staged object. A verified published prefix must survive reopen with all reachable objects. An unresolved durability guarantee limits the receipt to its demonstrated profile.
@@ -11169,2 +11171,2 @@
-| PO-RT-2 | A cell has one next commit per predecessor, with verified root-last publication. | Inject crashes before and after fence, commit and root publication. Replay old and equal-epoch conflicting writers, a missing object and stale cross-cell reference. |
-| PO-RT-3 | Every admitted request has a stable committed result, explicit abort or durable pending disposition. | DPOR over duplicate, disconnect, cancel, reply loss and supervisor restart. Check receipt, pending resources and quiescence, including the withheld-reply mutation. |
+| PO-RT-2 | A cell has one next commit per predecessor, with verified and durable root-last publication. | Inject crashes at object staging, persistence, transactional fence check, metadata commit and acknowledgement. Reopen with competing writer epochs, an unreachable staged blob, a missing referenced blob and a stale cross-cell reference. Exercise process failure and the native storage fault model separately. |
+| PO-RT-3 | Every admitted request has a stable committed result, explicit abort or durable pending disposition. | DPOR and native restart over duplicate, disconnect, cancel, reply loss and supervisor restart. Replay the original key after an intervening commit and lease transfer. Plant early acknowledgement, a stale-head-first retry check and key reuse across principals. |
```

Make BD-0044 and BD-0046 exercise the persistence contract on both the reference and native paths. Measure the native durability cost separately from event-kernel throughput. The simulation can batch committed transitions into checkpoints while retaining the decision/request atomic boundary.

## 6. Bound sweep cancellation and remove ordered-result stalls

**Owners** D9 and D10a.

The pinned `Scope::map_reduce` explicitly bounds completed work waiting behind an earlier input. That prevents unbounded memory use. It can also stop admission when an early world is much slower than its neighbors, even after those neighbors have finished. The plan’s costs are hypotheses, so first measure a skewed batch using the default ordered path. If the retained window materially idles the worker pool, let completed worlds leave bounded compute memory by publishing compartment-scoped results keyed by world address. Fold the terminal results in canonical order. This preserves D0 reduction and ensemble denominators while keeping result ordering away from dispatch.

Cancellation has two clocks that matter operationally. There is time to stop scheduling work and time until owned work actually retires. A shared saturated blocking queue can dominate the second even when the event polling interval is small. Keep queued jobs in Ballast’s bounded queue until a worker permit is available. Exercise queue cancellation, a long handler, an unresponsive external solver, and worker retirement with finalizer capacity reserved. The tagged `map_reduce` documents child retirement and cancellation on drop. Test whole owned work in the actual runtime profile. [asupersync `map_reduce`](/Users/jemanuel/projects/asupersync/src/cx/scope.rs:321)

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -11071,1 +11071,3 @@
 **FACT.** E042's tagged README reports 4.4–10.7 µs for spawn plus join from a task with four workers, 12–23× the reported Tokio comparison, 1.37–2.13 µs for the reported four-worker mpsc round trip, and 0.27–0.69 µs for the current-thread fiber comparison. At the illustrative `10⁷` events per simulated day, a spawn plus join for each event costs about 44–107 wall seconds per sim-day in overhead alone. At B2's illustrative `5.9×10⁶`, the same multiplication gives about 26–63 seconds. These are benchmark rates and conditional arithmetic, with Railroad workload measurements still due (ERR-1, C-B2-04, B7 §10, `asupersync@v0.7.0:README.md:1232–1239`).
+
+**DESIGN (MF-3, ID-11).** Causal ordering, D0 determinism and replay decide the entity/task boundary. The fiber figure implies 2.7–6.9 seconds per 10⁷ children under the cited benchmark rates. The task-tier cost result applies to the task tier.
@@ -11106,1 +11108,3 @@
 4. **DESIGN.** The initial B2 cancellation polling quantum is at most 4,096 events, shortened at decision points and where an expensive handler would exceed the wall budget. Measure the longest noninterruptible work and apply tighter admissions or checked bounded slices there. Cancel stops new reservations. The current transaction reaches an event commit or abort boundary. Drain accounts for queued captures and live work. Finalize writes a terminal receipt and releases leases only when the owned work retires. A client timeout during drain retains a `Draining` status that another authorized connection can read.
+   Keep cancellable queued jobs in Ballast until a worker permit is available. Reserve finalizer capacity independently. A non-cooperative tool uses an admitted isolated process with a termination and reap contract, or an offline profile without the interactive drain claim.
+   **HYPOTHESIS.** A skewed batch may improve throughput by staging completed per-world results out of order under a hard byte cap. Compare against the ordered path at identical memory, data and core allocation. Final reduction and manifest order stay canonical, with every enrolled world accounted for.
@@ -11172 +11176 @@
-| GATE-RT-1 | **TARGET.** Before M1 exit, bounded saturation preserves the frozen interactive and cancel-to-drain envelopes and all configured resource caps. | Freeze reference host, job shapes and p95/p99 limits before the run. Probe interactive steps and cancellation with a full queue and with a saturated pool. Publish actual tail and unfinished-work counts. |
+| GATE-RT-1 | **TARGET.** Before M1 exit, bounded saturation preserves the frozen interactive budget, the GATE-KERN-5 default of 50 ms p99 cancel-to-drain, and all configured caps on the admitted daemon profile. | T-KERN-17 freezes job strata and sufficient tail denominators before execution. Report queue-cancel, active-handler, finalizer and total drain times, plus unfinished work in each stratum. Include skewed job durations and a slow first input. An unfinished drain is outside the passing denominator only as an explicitly reported failure. |
@@ -11180 +11184 @@
-| OPEN-RT-2 | **OPEN.** Reference interactive and drain latency budgets. | Ballast and Cab freeze them from T-001 and representative dispatcher and agent sessions before claiming `GATE-RT-1`. |
+| OPEN-RT-2 | **OPEN.** Reference interactive and drain latency budgets. | Ballast and Cab freeze the workload and interactive envelope using T-KERN-1 and representative sessions before T-KERN-17. The registered default is 50 ms p99 cancel-to-drain per GATE-KERN-5. A later budget change versions both gate uses. |
```

Mirror that denominator and default in §40.3.4. A run with 100 requests and only the fastest 98 retired must not earn a tail pass. Record completion, drain and budget use separately so a cancellation that holds a permit can be understood from the receipt.

## 7. Make red-first CI and mutation evidence trustworthy

**Owner** D10a, with BD-0047–0051 in D10b.

A mutant that fails to compile, a fixture that times out during setup and a test that detects a backward insertion can all give a nonzero process exit. Their evidence differs. §39 should require a known-good control, a demonstrated mutation hit and the expected failing assertion. Compile-fail obligations can still pass via a fixture that verifies the exact diagnostic contract. This also prevents a preexisting failing test from proving potency.

The week-one acceptance lane should stay visibly red for the named missing capabilities, while the harness integrity checks have their own green requirement. As capabilities land, remove the expected-red marker for that exact case and reject a new failure under its old marker. Otherwise the current wording oscillates between requiring all unfinished criteria to pass at every merge and allowing arbitrary red as part of the initial state.

Independence needs a specific rule for solvers. §39.10 bars oracle code from production, while §34 considers `fsci-opt` for production offline solvers and BD-0170 uses its `milp` path as an oracle. The reference runner and capture remain outside production. A shared solver path supplies repeatability, while independent enumeration or a different eligible solver supplies optimality evidence.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -11780,4 +11780,6 @@
     pub mutant_build: BuildDigest,    // feature-gated mutant of the named crate
-    pub outcome: MutationOutcome,     // Killed { by: Vec<TestId> } | Survived
+    pub baseline: ExecutionReceiptRef,
+    pub activation: EvidenceArtifactRef,
+    pub outcome: MutationOutcome,
 }
-pub enum MutationOutcome { Killed { by: Vec<TestId> }, Survived }
+pub enum MutationOutcome { Killed { by: Vec<TestId> }, Survived, InvalidRun }
@@ -11839,2 +11841,5 @@
-- **DESIGN.** Per merge, the lane runs the mutants of every PO whose crate or fixture the change touches. Nightly, it runs all
-  mutants. A milestone exit runs all mutants on the release commit (GATE-HARN-2, KILL-HARN-1).
+- **DESIGN.** A kill requires a green unmutated control, evidence the mutation reached its intended site, and the registered
+  discriminating failure. For a compile-fail obligation, match the intended rule or diagnostic on the planted source. Setup,
+  admission, compiler, runner and unrelated failures yield `InvalidRun`. For touched POs include changes to transitive
+  contracts, registries and fixtures. Nightly runs the full registry. Milestone exit requires potency on the release commit
+  for all applicable obligations (GATE-HARN-2, KILL-HARN-1).
@@ -11901,2 +11906,4 @@
-- **DESIGN.** No oracle tool or crate appears in any production closure (GATE-HARN-5). Each fixture carries a capture record:
-  oracle, version, platform, inputs digest, outputs digest, command, captured by, date and license.
+- **DESIGN.** Keep oracle runners, capture code and oracle-only dependencies outside production closures (GATE-HARN-5).
+  Each fixture carries a capture record with oracle, version, platform, input and output digests, command, author, date, licence
+  and independence from the candidate path. A shared `fsci-opt::milp` path supplies a reproducibility check. A known-answer
+  optimality claim in that case requires a distinct eligible reference such as exact enumeration.
@@ -11993,2 +12000,2 @@
-| GATE-HARN-4 (added by integrator; mining GATE-E2E-01) | §39 | Every merge (slice); every milestone exit (all) | Every acceptance criterion of the milestone has a green end-to-end script on real binaries with no mocks of `frr` components, a complete NDJSON log (§39.9) and a crash pack that reproduces any failure | E2E runner receipts [INT] | Milestone criterion counted | Criterion counted as not met; the milestone does not exit on it |
-| GATE-HARN-5 (added by integrator; mining GATE-ORACLE-01) | §39 | Every CI run | No oracle tool or crate in any production closure; every oracle fixture has a capture record; none regenerated from `frr` output without a bead and an independent reviewer | Closure scan plus fixture-record audit [INT] | Merge | Block merge; restore the pinned fixture |
+| GATE-HARN-4 (added by integrator; mining GATE-E2E-01) | §39 | Every merge (slice); every milestone exit (applicable criteria) | Real binaries exercise the applicable acceptance criteria with complete NDJSON and a replay bundle for failures. The initial red lane names each missing capability and rejects unexpected failures or vacuous passes. A mandatory criterion needs green evidence or its exercised fallback at exit. | E2E runner receipts [INT] | Criterion counted in the declared profile | Report the exact missing or failing criterion and its dependency |
+| GATE-HARN-5 (added by integrator; mining GATE-ORACLE-01) | §39 | Every CI run | Oracle runners and oracle-only dependencies are absent from production closures. Every golden has an independent expected-outcome source and capture record. Recapture uses the pinned oracle and an independent review. | Closure scan plus fixture-record audit [INT] | Merge | Block the affected proof or fixture change |
```

Apply the same failure-path typing to determinism in §39.1 and §39.4. D0–D2 use exact output comparisons where promised. D3 uses numeric tolerances and decision checks. D4 records provenance and tests replay of captured inputs at the fixed-input class. Re-running a D4 producer supplies a new observation. A missing second ISA leaves cross-ISA evidence unavailable. A measured divergence follows the existing KILL-KERN-D0 path.

## 8. Enforce provider permissions and partner admission before data use

**Owners** D9, D10a and D10b. Coordinate the provider default in §28.10 and associated BD-0137 tests.

§37 refuses uses without applicable permission. §42 and §43 allow `undecided` provider lanes to run internally. “Internal” is a publication disposition and does not resolve who executes the covered software, who receives observations, or what rights the use requires. The pinned licence terms and MF-12 already require express prior written permission for Restricted Party use and unmodified rider inclusion on derivative distribution. Preserve the distinct owner-use analysis. An owner-local deterministic or scripted run can remain available under its recorded position, while a separate grant or decision controls external processing and execution. Gate requirements must also follow deployment dates: MCP and the annex arrive in M2, while §40 currently requires them in M1. [Surveyed asupersync licence](/Users/jemanuel/projects/asupersync/LICENSE:12)

For M-P, BD-0250 currently mixes deployment preparation, dialect admission and holdout reservation before BD-0252 files the gate that must precede all partner bytes. Run a synthetic custody battery on the actual deployment first, then admit a witnessed sample under the applicable grant, then release only the authorized, partitioned data to consumers. Record the pre-ingress result distinctly from witnessed dialect admission.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -11587 +11587 @@
-- **FACT.** The surveyed suite rider expressly reaches specified ML uses. A provider name alone gives no legal permission (E047, B7 §10, `asupersync@v0.7.0:LICENSE:12–44`). **DESIGN.** Check `registries/licence_positions.toml` against the exact dependency/lift, provider, principal and proposed use at session admission. Record the position and segregate results by provider lane (OD-01). Refuse uses without a recorded applicable permission.
+- **FACT.** The surveyed suite rider covers specified ML uses and requires express prior written permission for Restricted Party use, including benchmark execution by such a party. Distribution of covered derivative works includes the rider unmodified (E047, MF-12, `asupersync@v0.7.0:LICENSE:12–44`). **DESIGN.** At admission and before any external transfer, resolve the exact dependency or lift, principal, executor or processor, payload, use and publication scope against the recorded position. Owner use and third-party reliance have separate decisions. `undecided` supplies no permission for the affected route. `internal-only` requires an affirmative scoped internal position. Enforce recipient and processor grants independently of the software licence and retain the provider lane on each result.
@@ -12074 +12074 @@
-| GATE-ARENA-4 (new, OD-01) | §28 (D8:1001) | M1 | A planted `blocked` provider lane is refused at session start in CLI, MCP and annex (RC-306) | Licence-lane fixture [INT] | Lanes enforced | No LLM campaign |
+| GATE-ARENA-4 (new, OD-01) | §28 (D8:1001) | CLI/native gym at M1; MCP and annex at their M2 admission | An ineligible or undecided route refuses before world opening or payload transfer (RC-306); a permitted local arm proceeds within scope. Test an internal-only position with a mismatched executor and test publication enforcement separately. | Per-surface licence-lane fixtures [INT] | Tested surface admitted in the eligible lane | Affected provider route closed |
@@ -12472 +12472 @@
-| **OD-01** (was B3 OPEN-B3-01; = U04) | §28, §37 | Licence rider: may the gym run OpenAI or Anthropic agents? | Owner | One-paragraph position as an ADR (D8:1012) with the MF-12 rider specifics | Provider is a manifest field; lanes segregated; `licence_positions.toml` checked at session start; `undecided` and `internal-only` lanes run but never publish; `blocked` refused (RC-306) | M1 | GATE-ARENA-4; OPEN-AGENT-1, OPEN-DEC-2, OPEN-SEC-1 |
+| **OD-01** (was B3 OPEN-B3-01; = U04) | §28, §37 | Licence rider: may the gym run OpenAI or Anthropic agents? | Owner | ADR with MF-12 scope and any applicable written permission; separate owner and third-party positions | Provider stays a manifest field. Check the exact use and executor under §37.3 before admission or external transfer. `undecided` and `blocked` refuse the affected use (RC-306). A recorded `internal-only` grant permits only its named use. | Before use; M1 CLI/native check | GATE-ARENA-4; OPEN-AGENT-1, OPEN-DEC-2, OPEN-SEC-1 |
@@ -13380,3 +13380,3 @@
-| BD-0250 | Private-lane deployment with its own roots and steward scope; partner dialect admission; regional holdout reserved before any fit | WP-59 | task | P1 | 0068, 0160 | Opens only on OD-11 |
-| BD-0251 | test: compartment views, lineage and taint, authority attenuation, excluded families, document inputs, dialect parsers and round trips | WP-59 | test | P1 | 0250 | Proves PO-SEC-1, PO-SEC-2, PO-SEC-3, PO-SEC-4, PO-SEC-5, PO-SRC-20, PO-SRC-21, PO-SRC-22 |
-| BD-0252 | gate: GATE-SEC-1, GATE-SRC-INTEROP, GATE-YC-PARTNER scoring | WP-59 | gate | P1 | 0251 | No partner bytes before GATE-SEC-1 |
+| BD-0250 | Prepare the private deployment, steward scope and proposed holdout rule with synthetic fixtures | WP-59 | task | P1 | 0068, 0160 | Verify the OD-11 agreement and steward. Keep real ingress closed. |
+| BD-0251 | test: compartment views, lineage and taint, authority attenuation, excluded families, document inputs, dialect parsers and round trips | WP-59 | test | P1 | 0250 | Exercise PO-SEC-1…5 and PO-SRC-20…22 in the actual deployment with synthetic fixtures. File GATE-SEC-1 before any partner ingress. |
+| BD-0252 | gate: witnessed partner dialect admission and regional scoring | WP-59 | gate | P1 | 0251 | After GATE-SEC-1 passes, admit the authorized witnessed sample in the private lane, file GATE-SRC-INTEROP and reserve the steward's regional holdout before fitting. File GATE-YC-PARTNER scoring after the sealed evaluation. |
```

Replace the stale “undecided lanes run internally” calendar and bead text at lines 12914 and 13179 with the same §37.3 evaluation. Withhold access when the exact grant cannot be resolved. The decisive fixture should prove that the unauthorized route receives zero bytes and that the eligible reference agent can still use its complete simulated company.

## 9. Make bounded traces replayable across producer classes

**Owners** D9, D10a and D10b.

A full trace and a strict sample of that trace normally have different digests. The replay gate currently compares them directly, and requests replay from a seed at the original producer’s class. The correct comparison applies the original selector to the replayed trace and compares canonical bytes at those positions. Include the action and delivery logs, input and registry roots, starting checkpoint and committed frontier. D4 producers can be replayed through their captured outputs in the fixed-input path. They cannot be reconstituted from the seed alone.

Make the diagnostics themselves bounded. As written, BD-0172 requests a line per decision-point batch and desk outcome on a ten-year episode. An E2E runner can exhaust storage through its outer logs while the kernel obeys its trace cap. Use a durable step-level envelope for assertions and budgeted event samples for diagnosis. Preserve an incomplete-run disposition on abrupt host loss. A missing terminal summary is evidence of an incomplete run and should not turn into an inferred pass.

ID-46 also applies here. §15.10 owns the `DrawKey` word layout. The substrate currently sketches `DrawAddress` and a `u64` output where §15 presents `draw_u32`. Bind the replay manifest to the packing and extraction convention, including how any consumer constructs wider values. The Philox known-answer tests verify the core block function. They do not verify the railroad’s addressing. [frankensim Philox core](/Users/jemanuel/projects/frankensim/crates/fs-rand/src/philox.rs:28)

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -11008,6 +11008,1 @@
-pub struct DrawAddress {
-    world: WorldAddr,
-    stream: StreamId,
-    entity: StableEntityKey,
-    ordinal: u64,
-}
+// DrawKey is the §15.10 contract implemented in frr-core::rng (ID-46).
@@ -11478 +11473 @@
-    fn u64_at(&self, at: &DrawAddress) -> Result<u64, DrawFault>;
+    fn u32_at(&self, at: &DrawKey) -> Result<u32, DrawFault>;
@@ -11906,3 +11901,6 @@
-- **FACT (MF-5, C049).** Full event tracing costs about 0.7–5.4 TB per 100-pair campaign. **DESIGN.** Tracing is bounded by
-  default: every run keeps its seeds, action log and sampled traces. A full trace is produced on demand by replaying from the seed
-  at the run's determinism class, and its digest must match the sampled trace (GATE-RT-3).
+- **HYPOTHESIS (MF-5, C049).** The full-trace projection is about 0.7–5.4 TB per 100-pair campaign under its assumed event and byte rates.
+  **DESIGN.** Retain a manifest with world seed, scoped input and registry roots, logged actions and delivered inputs, checkpoint and
+  frontier, build and fixed-input replay class, plus a bounded trace sample. Run the same versioned selector over the replay and
+  compare the sampled projection at its declared class. Record sampled-event and full-trace digests as distinct artifacts.
+  An external policy is replayed from captured outputs. Full trace generation needs an authorized target, scope and byte budget.
+  On failure retain the last verified checkpoint, first divergent sampled key if available, and the ordinary replay entry point.
@@ -11997 +11995 @@
-| GATE-RT-3 (added by integrator; MF-5) | §33 (co-owner §39) | Every campaign | Default trace mode is bounded: seeds, action log and sampled traces kept; trace bytes per run within the declared budget; a replay of a sampled run from its seed matches the sampled-trace digest | Nightly replay of sampled runs; trace-byte meter [INT] | Campaign runs with bounded tracing | Full tracing refused unless a storage budget is approved for that campaign |
+| GATE-RT-3 (added by integrator; MF-5) | §33 (co-owner §39) | Every campaign | Default trace and diagnostic output are bounded. Authorized fixed-input replay reproduces the registered sampled projection at its declared class, using the manifest and selector in §39.11. | Nightly sampled replay and byte-meter fixtures [INT] | Campaign runs with bounded tracing | Hold the replay claim on a mismatch; require a separate budget for full tracing |
@@ -13110 +13108,3 @@
-The summary line carries: counts by verdict, the first failing step, the replay digest where the script replays, and the bead ID the script serves. A script that skips a step must say why. A skip is never counted as a pass.
+The summary line carries counts by verdict, the first failing step, the run-manifest reference, the replay digest where applicable and the bead ID. Include before/after anchors and receipt references on stateful steps. A skipped step records its reason and earns no pass.
+
+The runner records each expected exit or refusal explicitly, emits one terminal summary for controlled exits, and records interruption separately when the child cannot finish. Simulation events and decision-point batches use the bounded sampler (§39.11). A summary covers the full step denominator without requiring a full event log.
@@ -13292 +13292 @@
-| BD-0172 | e2e: `e2e/m1_shortline1_10yr.sh` (NS-1) | WP-32 | test | P0 | 0049, 0165, 0171 | Proves PO-GYM-7, PO-GYM-12 at company scale. Frozen artifact digest, ten simulated years, one line per DP batch and desk outcome, the verdict record, and a D2 replay digest check |
+| BD-0172 | e2e: `e2e/m1_shortline1_10yr.sh` (NS-1) | WP-32 | test | P0 | 0049, 0165, 0171 | Proves PO-GYM-7, PO-GYM-12 at company scale. Frozen artifact digest, ten simulated years, complete per-desk counts, bounded DP sample, verdict record and D2 sampled projection replay from the manifest |
```

Align Appendix E.13 and PO-DET-4 with §15.10. Add a railroad-specific known answer that toggles each high-half packing field and a fork fixture where each arm independently introduces a different new entity. Common entities retain their addresses and the two new entities cannot silently reuse an address as if they were common.

## 10. Give the three-country screen an executable decision contract

**Owners** D10a and D10b, with Roadbed and Train Sheet as cross-part consumers.

M2 promises a public T0 aggregate scenario with selective T1 refinement. WP-37 closes only GATE-KERN-8, and BD-0193 treats the 2 µs M1 floor as though it were the 1.1 µs M2 target. Neither proves that a user can run the three-country product. Worse, if the team misses the 2 µs floor, a 72-minute budgeting assumption is unsupported. Keep the two-level performance target from ID-33 and make the application gate exercise T0, T1 refinement and country evidence independently. Report the projected annual cost only for a matching event population and name actual elapsed measurements separately.

The user-facing value is the ability to tell whether a decision survived assumptions about the border, service capacity and resource availability. Add a compact synthetic three-country exercise to the existing demo. It should show an end-to-end order, two interchanges and a late correction, including what each carrier knows. Reuse the existing one-partner and typed evidence mechanics in scripted form. This earns operating semantics without advancing the M3 independently acting multi-firm milestone. Public-network outputs should include **separate coverage denominators**, with zero explicitly recorded where a field remains unavailable. A matched boundary point is geometry evidence. It cannot grant a service right or guarantee handoff throughput. Carry the actual Mexican overlap census at the M1 border check before choosing the identity authority, as MF-16 and §40 already require.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -12102,2 +12102,2 @@
-| GATE-KERN-8 (new, C-B2-04; ID-33) | §15 (D5:1018) | M2 | Synthetic continental ≤ 1.1 µs/event (≤ 40 min per simulated year per core) | `frr-bench` on a scheduled allocation [PERF] | 40-min budget | Continental studies budget 72 min per simulated year and say so |
-| GATE-KERN-9 (added by integrator; B8 §4.4, spine §9 M2, D5:707) | §15 | M2 | The continental three-country aggregate scenario v0 runs one simulated year with per-country coverage shares, `Estimated` shares and scoped claims on every output (GATE-KERN-7) | E2E continental script [PERF] for the run, [INT] for the envelope | BET-9 proceeds to M4 screens | Continental deliverable slips; recorded against BET-9 |
+| GATE-KERN-8 (new, C-B2-04; ID-33) | §15 (D5:1018) | M2 | Synthetic continental T1 ≤ 1.1 µs/event, with actual event count, workload digest and scheduled allocation; the 40-minute projection uses the §15 workload | `frr-bench` [PERF] | Admit the measured performance scope | Use the measured cost and uncertainty for campaign budgets. Use the 72-minute projection only on a workload where the 2 µs floor was demonstrated. |
+| GATE-KERN-9 (added by integrator; B8 §4.4, spine §9 M2, D5:707) | §15 | M2 | T0 executes a one-year three-country study. Exercise T1 refinement on a validity-box exit or ranking disagreement. Emit country and boundary coverage by layer, `Estimated` shares and scoped claims (GATE-KERN-7). A scripted border fixture conserves car custody and suppresses advancement on a notice alone. | E2E continental scenario and evidence contract [INT]; GATE-KERN-8 measures T1 throughput separately | Continental v0 delivered for its tested scope; feed measured gaps to M4 | Record BET-9 shortfall and preserve admissible regional screens |
@@ -12816 +12816,3 @@
-  - **NS-2 v0.** The continental aggregate scenario runs a named disruption battery (washout, bridge outage, border-gateway closure, winter on a mountain corridor) and returns a robust ordering or the named evidence that would resolve each case, with a coverage row per country (D1:851–865).
+  - **NS-2 v0.** Run the named disruption battery (washout, bridge outage, border-gateway closure, winter on a mountain corridor). Return a robust ordering or the decision-flip witness and the evidence that would distinguish the alternatives. Print per-country coverage denominators separately for geometry, rights, service and traffic. Include crossing and yard linkage denominators from §12 (ID-48/R001).
+  - **Synthetic border witness.** A through order uses scripted Canada–US and US–Mexico interchanges. Change the delivery order of a notice and a custody confirmation and correct a car identifier. Check that the actor receipt, state and statement projection reflect their own clocks, country rules and currencies. Keep every illustrative operating parameter in the scenario manifest.
+  - **DESIGN.** A boundary match or reported O-D pair supplies evidence at its registered support. An unresolved operator right, duty rule or gateway capacity remains an explicit scenario axis or refusal on the affected decision.
@@ -12972 +12974 @@
-| WP-37 | Continental aggregate scenario v0 | T0 across three countries with per-country coverage; T1 refinement trigger | Scenario card `scn:continental-aggregate/v0` (extends `frr-macro`, `frr-net`) | M2 | WP-08, WP-35, WP-36 | GATE-KERN-8 | L |
+| WP-37 | Continental aggregate scenario v0 | T0 across three countries with per-country coverage, T1 refinement trigger and scripted border witness | Scenario card `scn:continental-aggregate/v0` (extends `frr-macro`, `frr-net`) | M2 | WP-08, WP-35, scoped artifacts from WP-36, synthetic handoff contract from WP-26 | GATE-KERN-9 delivery; GATE-KERN-8 T1 benchmark | L |
@@ -13316,3 +13318,3 @@
-| BD-0191 | `scn:continental-aggregate/v0`: T0 in three countries, per-country coverage rows, T1 trigger, named disruption battery | WP-37 | task | P0 | 0184, 0189 | Refinement only on a validity-box exit or an ordering change across admissible worlds |
-| BD-0192 | e2e: `e2e/m2_continental_v0.sh` (NS-2 v0) | WP-37 | test | P0 | 0049, 0191 | Proves PO-NET-6: unknown, conflicted and non-identifiable attributes render as such; one line per scenario and country |
-| BD-0193 | gate: GATE-KERN-8 | WP-37 | gate | P0 | 0192 | The 2 µs floor on a scheduled allocation, or the 72-minute-per-year fallback stated |
+| BD-0191 | `scn:continental-aggregate/v0`: T0 in three countries, per-country coverage rows, T1 trigger, named disruption battery | WP-37 | task | P0 | 0184, 0143 | Refinement on a validity-box exit or ordering change; accept WP-36 evidence only at its qualified scope and record unavailable fields |
+| BD-0192 | e2e: `e2e/m2_continental_v0.sh` (NS-2 v0) | WP-37 | test | P0 | 0049, 0191 | PO-NET-6, one structured row per scenario and country, and the synthetic border custody and correction cases |
+| BD-0193 | gate: GATE-KERN-8 and GATE-KERN-9 | WP-37 | gate | P0 | 0192 | File independent delivery and T1 performance receipts. Compare measured T1 cost with both ID-33 targets and budget campaigns from the tested profile. |
@@ -14346 +14348 @@
-| §4.4 Continental aggregate scenario v0 in M2 | §15.14, §43.7 | WP-37 · GATE-KERN-8 |
+| §4.4 Continental aggregate scenario v0 in M2 | §15.14, §43.7 | WP-37 · GATE-KERN-9 delivery, GATE-KERN-8 performance |
```

Add GATE-KERN-9 explicitly to §43.7 and the WP-46 gate inventory. Apply the workload-measured fallback to §43.5 as well. Ensure WP-26 is an ancestor for BD-0143’s explicit edge. Retain prospective and holdout gates on the claims that consume them. The labelled continental scenario can still expose evidence gaps when a corridor holdout is pending.

## 11. Fix the coverage and prospective evidence contracts

**Owners** D10a and D10b.

GATE-GEN-COVERAGE says **80% nominal**. Its owning §14.6 says **90% nominal**, with 80–97% empirical coverage and predeclared regime denominators. At exactly 80% true coverage over 200 independent worlds, the probability of meeting the observed 80% lower bound is about **54.2%**. Consequently the register’s wording can reject a correctly calibrated nominal-80% method almost half the time. Use §14’s declared 90% regime and keep Yard Check’s nominal-80% diagnostic under GATE-YC-SYN-01. A high apparent coverage obtained by refusing hard cases needs a visible denominator and guard, which §14 already requires.

Appendix E.13 uses an exchangeable design effect for a weekly series. The formula is valid for a common pairwise correlation under equal marginal variance. It does not follow from an estimated lag-one correlation. With 26 weeks and illustrative lag-one correlation 0.3, the exchangeable formula gives about **3.06** effective observations. A stationary AR(1) with the same lag-one correlation gives about **14.36** using the finite-sample autocovariance sum. The deciding object is the dependence of the predeclared **loss or coverage statistic**, including common release weeks across yards. Register the estimator, missingness rule, baseline and minimum independent information before confirmation. Open the forecast clock in time to accrue the required weeks or report a descriptive cohort as planned.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -12047 +12047 @@
-| GATE-GEN-COVERAGE | §14 (D4:460) | M1, before segment-flow claims | Known answers on ≥ 200 independent worlds; 80% intervals cover 80–97% at the registered scope, with regime denominators and refusal accounting | Coverage study [KA] | Segment-flow claims may proceed to holdout | KILL-YC-2 after one fix cycle |
+| GATE-GEN-COVERAGE | §14 (D4:460) | M1, before segment-flow claims | Per §14.6: nominal 90% intervals, empirical coverage 80–97% over ≥ 200 enrolled independent worlds, with one primary target per eligible world per tested regime. Required regimes meet their registered information minimum and coverage band; publish refusals, missingness and widths. | Coverage study [KA] | Segment-flow claims may proceed to holdout on qualifying support | One discovery-only fix and fresh confirmation for out-of-band coverage, then KILL-YC-2. An incomplete or underpowered scope remains unqualified. |
@@ -12086 +12086 @@
-| GATE-YC-PROSP-01 (was B4 GATE-B4-PROSP-01) | §21 (D4:1090) | M2 | ≥ 26 weeks of registered named-yard EP 724 dwell forecasts; CRPS skill ≥ 0.10 against seasonal-naive; 80% coverage 72–88%; **confirmatory status only on the dependence-adjusted count (MF-11)** | Registered forecasts scored on publication [PROS] (relabelled from "Prospective reconciliation", MF-1) | Prospective receipt per series, dates and effective coverage | `reality: no-claim` for yard dwell; descriptive scores only |
+| GATE-YC-PROSP-01 (was B4 GATE-B4-PROSP-01) | §21 (D4:1090) | M2 target | ≥ 26 weeks of registered named-yard forecasts, CRPS skill ≥ 0.10 against seasonal-naive and nominal-80% empirical coverage 72–88%. Confirmation requires the registered dependence, minimum-information and missing/revision rules at each claimed support (MF-11). | Registered forecasts resolved at the committed publication cut [PROS] | Scoped receipt with eligible, missed, withheld, scored and effective counts and the registered uncertainty method | Descriptive scores and `reality: no-claim` for the affected dwell claim |
@@ -14141 +14141,2 @@
-  - The null is `E[H_t | F_{t−1}] ≥ p₀`. With predictable negative stakes λ_t, `E_t = Π_{j≤t} (1 + λ_j(H_j − p₀))` is a nonnegative supermartingale under the null.
+  - For `H_t ∈ {0,1}` and `0 < p₀ < 1`, the conditional null is `E[H_t | F_{t−1}] ≥ p₀`. Predictable stakes `−1/(1−p₀) ≤ λ_t ≤ 0` keep each factor of `E_t = Π_{j≤t} (1 + λ_j(H_j − p₀))` nonnegative and its conditional mean at most one under the null.
+  - Freeze the filtration, release unit and handling of simultaneous yard observations. An effective-count diagnostic cannot restore the conditional-null guarantee after a dependence violation.
@@ -14164,2 +14165,2 @@
-  - The plan's adjustment is `n_eff = n/(1 + (n − 1)ρ)`, the form GB-INF-1 uses for Form 71 (D3:1319).
-  - GATE-YC-PROSP-01's "≥ 26 weeks" is descriptive. A confirmatory pass needs `n_eff` to meet the registered threshold (BD-0190).
+  - For an equal-weight stationary mean diagnostic, `n_eff = n / [1 + 2 Σ_{k=1}^{n−1}(1−k/n)ρ_k]`, with `ρ_k` the lag-k correlation of the score process. The Form 71 formula `n/[1+(n−1)ρ]` is the equal-pair-correlation special case. Any use of either formula states its assumptions and estimation rule.
+  - Freeze the dependence method, minimum information, publication cut, missingness and refiling rules before confirmation. Keep same-release yards grouped when constructing an interval for a panel. If dependence cannot be supported with the available data, GATE-YC-PROSP-01 remains descriptive (BD-0190).
```

Align BD-0156 and BD-0190 with the forecast start date, original-versus-restated target rule, and §10’s prospective registration. Add a sealed fixture in which a copied release duplicates every yard’s row and gains zero independent information. Keep calibration and prospective scoring on distinct registered slices.

## 12. Protect adaptive qualification and C3 from repeated looks

**Owners** D10a and D10b. Coordinate §22.4, §28.8 and the outcome description in BD-0140.

E.3 stops when one estimated SE is smaller than the estimated distance to a threshold. This is neither a prespecified error budget nor a valid confidence rule after repeated looks. E.7 has a defensible spending series for committed qualification requests, provided each request has fresh clusters, a conditionally valid test and a durable request index. It needs an explicit guard against resetting the same claim under a new `CampaignId`, and a control that distinguishes repeated independent opportunities from repeated use of the same cluster.

For example, 500 independent tests at a 0.05 constant level produce an ever-promote probability of `1 − 0.95^500`, which is above 99%. Repeating one identical p-value 500 times leaves the probability at 0.05. The current “reused clusters at a constant level give >99%” therefore requires a specific data and retry design. Test fixed-level independent retries and cluster reuse with separate mutants. Preserve the 123/2,000 engineering acceptance threshold and the planted-gain power measurement. The threshold alone does not establish nominal risk control over arbitrary future tests.

C3 also understates a sample count. At `ρ = 0.7`, `128 × 0.3 = 38.4`, so the planning ceiling is 39 pairs. Reserve shared draw keys for common modeled opportunities. Equivalent latent exogenous inputs may legitimately produce different endogenous visits. Report pairing coverage and both arm marginal checks.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -11947,2 +11947,2 @@
-7. **Comparative gates report their sample (MF-18).** A row that compares arms records n, the s_Δ estimate and whether n
-   met the (1.96·s_Δ/h)² rule. Rare-outcome results are reported in separate rows from mean results.
+7. **Comparative gates report their sampling contract (MF-18).** Mean-precision comparisons record independent pair count,
+   pilot `s_Δ`, half-width target and achieved precision under the declared method. Power, repeated looks, rare outcomes and exact finite-fixture checks carry their own registered denominators, decision rules and dispositions.
@@ -12149 +12149 @@
-| GATE-ARENA-1 (was B3 GATE-QUAL-RR-01) | §28 (D8:998) | Before any `qualified` claim (M3) | 2,000 simulated campaigns with 500 adaptive retries by a scripted adversary on no-signal worlds: ≤ 123 false promotions; a planted gain promoted within 10 requests in ≥ 80%; reused clusters at a constant level give > 99% false promotion | Simulated campaigns [KA] | `qualified` claims allowed | No `qualified` claim |
+| GATE-ARENA-1 (was B3 GATE-QUAL-RR-01) | §28 (D8:998) | Before any `qualified` claim (M3) | In 2,000 no-signal campaigns with 500 adaptive requests, ≤ 123 campaigns ever promote. The registered planted gain promotes within 10 requests in ≥ 80% of its independent campaigns. A constant-level mutant with independent uniform null p-values exceeds 99% ever-promote; separate reuse, restart and same-claim budget-reset mutants fail the ledger checks. | Simulated campaigns and failure-path fixtures [KA] | Qualification mechanism admitted; candidate promotion still requires a scoped receipt | No `qualified` claim |
@@ -14032,3 +14032,5 @@
-- **Procedure.** Run the base and base-plus-increment arms from one state. Both arms share every Philox key `(world, stream, stable_entity_key, ordinal)`.
+- **Procedure.** Run the base and base-plus-increment arms from one state. Couple common exogenous opportunities by `DrawKey`.
+  Record pairing coverage for endogenous occurrences with matched semantics and verify each arm's marginal distribution.
 - **Per-replication quantity.** Δ total system cost: delay train-hours × resource delay cost, car-days, crew starts, locomotive hours, fuel, missed connections, penalties and the TLC demand response.
-- **Report.** The mean, the paired SE and ρ_CRN. Stop when SE(Δ) is below the distance to the decision threshold, or at the compute cap (`Indeterminate{se}`).
+- **Report.** The mean, paired SE, ρ_CRN and interval for the decision contrast. Freeze the independent-pair schedule and error budget.
+  Default to a single confirmatory look sized from discovery pairs. If adaptive stopping is enabled, use preallocated error across planned looks or a justified anytime-valid procedure. Stop on interval separation from the threshold, or return `Indeterminate` with the final interval at the cap.
@@ -14042 +14044 @@
-  - CRN needs 38 at ρ = 0.7 and 13 at ρ = 0.9 (D7:144). (derived) `n_CRN ≈ n_unpaired·(1−ρ)`.
+  - With equal arm variance and those assumed correlations, the planning ceilings are 39 pairs at ρ = 0.7 and 13 at ρ = 0.9: `ceil(128·(1−ρ))`. Estimate actual paired variance on the registered study population.
@@ -14089,1 +14091,3 @@
 - **Rule.** Request i gets `α_i = α/[i(i+1)]`, so `Σ_{i≤n} α_i = α·n/(n+1) < α`. The index advances on every committed request, including inconclusive and refused ones. Each request gets fresh sealed clusters, and the cluster is the unit of inference.
+  Persist the index, level, candidate and cluster reservation atomically. A transport retry returns the same index and disposition.
+  Freeze the error-budget scope and campaign-renewal rule before scoring. A successor campaign for the same claim draws from its registered budget. Each request's test must be conditionally valid given the prior receipt history.
```

Keep the ID-49 default `α = 0.05` per campaign. For a public claim chosen across several campaigns, register how that selection is handled. In Appendix E.4, also add an EVSI check with a genuinely uninformative study and equally valuable choices. A nested estimator that maximizes noisy inner estimates can give that study positive apparent value. Enumerate the small case exactly and, on large cases, distinguish value of an independently scored fitted study policy from uncertainty in the optimum.

## 13. Make capital bundle search account for missed enabling sets

**Owners** D10a and D10b. §25 owns the solver and the ID-48/R006 capacity outcome.

E.5 claims every minimal candidate set is found by a search capped at five. The plan already relies on exactly the counterexample this invites. If a path requires six improvements, every subset searched can have zero benefit even though the complete portfolio dominates. A fail-closed result here is `Unresolved` for the affected class, which B8 already requires where higher-order coverage is weak.

Give the solver a route feasibility witness and a definition of completeness. When projects are tied to path requirements, enumerate or optimize inclusion-minimal satisfying sets on the candidate graph and test their necessity by removal. A hitting-set formulation is admissible when its constraints prove equivalence to that instance. Use absolute interaction magnitude for edge pruning so a strong negative interaction is not removed as “below τ”. For a known cross-cluster bundle, link membership variables explicitly. This keeps both the size cap and the cross-cluster obligations, and fixes the current ambiguous `y_B ≤ x` over cluster portfolio variables.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -13661 +13661 @@
-| Set function (capital) | Portfolio value V(S) over sets of projects, with interaction I(A,B) = V(A∪B) − V(A) − V(B) (B5:825). | §25 |
+| Set function (capital) | Incremental portfolio value V(S) over sets of projects, normalized at the empty portfolio. For disjoint project sets A and B, I(A,B) = V(A∪B) − V(A) − V(B) (B5:825). | §25 |
@@ -14060,7 +14060,10 @@
-- **Value and interactions.** Value is `V(S, ω)` over portfolios S and scenarios ω, with `V(∅) = 0`. The pairwise interaction is `I(A,B) = V(A∪B) − V(A) − V(B)`.
+- **Value and interactions.** Incremental value is `V(S, ω)` over portfolios S and scenarios ω, with `V(∅, ω) = 0`. For disjoint project sets, `I(A,B) = V(A∪B) − V(A) − V(B)` on the same scenario and base.
 - **GB-CAP-2 (why pairs are not enough).** Singles are worth −1, pairs −2 and the triple +7. Every pairwise I is 0, so a pairwise surrogate predicts −3 for the triple against a true +7.
-- **Forced bundles.** Every enabling declaration is a bundle. So is every minimal candidate set that makes a new route feasible, found by minimal hitting set (size ≤ 5).
-- **Clusters.** At most 10 candidates each. Edges with interaction below τ = 0.05 are dropped. No cut may separate a bundle.
+- **Forced bundles.** Always evaluate enabling declarations and discovered inclusion-minimal sets that make a route feasible. Record the route, decisive constraints, and removal witness for each member. A minimal hitting set may represent a declared equivalent feasibility problem. Size ≤ 5 is the baseline discovery budget for undeclared bundles. Report a completeness certificate, a conservative omitted-value bound, or `Unresolved` when the budget leaves a potentially decision-changing set unchecked.
+- **Clusters.** At most 10 candidates each. Prune only low absolute normalized interactions that the registered error budget allows. Co-locate forced bundles where feasible; otherwise link them explicitly and evaluate their joint correction.
 - **MIP.**
   - Binaries `x_{k,p}` choose one portfolio p per cluster k, or none.
-  - Cross-cluster corrections enter through `y_B ≤ x` for each member and `y_B ≥ Σ members − (|B| − 1)`.
+  - For project j in cluster k, `u_j = Σ_{p containing j} x_{k,p}`. A cross-cluster bundle indicator obeys `y_B ≤ u_j` for every j in B and `y_B ≥ Σ_{j∈B} u_j − (|B| − 1)`.
+  - Independently verify whole-portfolio feasibility, recompute selected value on the registered scenario set, and report any omitted-bundle bound separately from the MIP solve gap.
@@ -14374 +14377 @@
-| R006 | Capital screens internal until robust; predeclared capacity outcome (CONDITIONAL) | Partly (D7:1196–1469; D4:962) | BD-0186 (EIS hindcast internal); WP-57 labels the real-network program. **Gap:** a predeclared capacity-outcome comparison; proposed for GATE-CAP-1's record |
+| R006 | Capital screens internal until robust; predeclared capacity outcome (CONDITIONAL) | Partly (D7:1196–1469; D4:962) | BD-0186 keeps the EIS hindcast internal. §25 and BD-0201 register the capacity decision, comparator, outcome definition and evidence role before scoring. The exact small-case battery includes a six-project enabling path and a bundle linked across clusters. WP-57 reports scope, completeness and decision regret. |
```

Keep the three-link permanent witness and add the six-link witness with the known benefit large enough to reverse selection. A bounded search may return the feasible incumbent with a certified bound or `Unresolved`. A clean solver termination alone supplies neither.

## 14. Correct cross-border rail semantics and source coverage

**Owners** D1 for Appendix A, D9 for §38, D10b for Appendix E, and D3 for Appendix J.

The glossary says deadheading is off-duty movement to or from an assignment. Under US §21103(b)(4), deadheading **to** an assignment is duty, while transport **from** an assignment to final release is neither on- nor off-duty. The monthly 276-hour counter includes duty, applicable waiting/transport and other mandatory service. The separate 30-hour rule has a specific 12-consecutive-hour predicate and exceptions. Canada’s rules count deadheading and relevant waiting in the duty period with their own extensions and rest requirements. The same observation can therefore have different duty-counter effects across jurisdictions. Keep ID-10’s scenario-supplied Mexico rule and refusal when it is missing. [49 U.S.C. §21103](https://uscode.house.gov/us/usc/119-124/t49/s21103/), [Transport Canada Duty and Rest Period Rules](https://tc.canada.ca/en/rail-transportation/operating-federal-railway/railway-employee-work-rest-rules-medical-rules/duty-rest-period-rules-railway-operating-employees)

Canada’s ordinary interswitching screen uses straight-line distance or a CTA deeming decision. It is distinct from long-haul interswitching. Mexico’s statute defines *derecho de paso* and *derecho de arrastre* separately by whose train, equipment and crew perform the movement. Preserve that distinction in the rights model, especially when estimating crew and haulage costs. A public topology endpoint supplies no entitlement. [Canada Transportation Act §127](https://laws-lois.justice.gc.ca/eng/acts/C-10.4/section-127.html), [CTA interswitching guidance](https://otc-cta.gc.ca/eng/interswitching?wbdisable=true), [Mexico’s Ley Reglamentaria del Servicio Ferroviario](https://www.diputados.gob.mx/LeyesBiblio/pdf/LRSF.pdf)

X12 publishes the transaction-set names and descriptions. The exact implementation guides, rights and partner variants remain open. In particular, 418 is advance interchange information. A useful simulation control is to accept the notice, then hold the observed transfer state and downstream accounting trigger until the requisite evidence arrives. Keep Forms 54, 57 and 55a distinct, and distinguish Mexican aggregate running speed from a speed limit. The RFN facility layer and public reported O-D pairs warrant separate entries. I verified the RFN listing and SNIF publication pages. The RFN file fetch was unavailable in this review, so retain its existing file-level qualification requirement. [X12 transaction-set catalog](https://x12.org/products/transaction-sets), [FRA accident/incident definitions](https://railroads.fra.dot.gov/forms-guides-publications/guides/accidentincident-definitions), [ATTRAPI RFN listing](https://www.datos.gob.mx/dataset/red_ferroviaria_nacional_attrapi), [ATTRAPI SNIF](https://www.gob.mx/attrapi/articulos/sistema-nacional-de-indicadores-ferroviarios-snif-412715)

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -11630 +11630 @@
-**HYPOTHESIS.** The proposed AAR/X12 labels below are starting points for schema research. The supplied record does not establish the exact transaction titles, revisions, segments, partner guides or redistribution rights for these cases. For each row, a rights-cleared specification plus independent fixtures must support both the semantic mapping and the direction claimed. Until then, use railroad-owned synthetic message types, without a claim of conformance to the numbered transaction set.
+**FACT.** X12's public catalog verifies the transaction-set titles below. **HYPOTHESIS.** Field mappings, versions, segments, carrier implementation guides, jurisdictional use and reuse rights require review. Use owned synthetic message types until the rights-cleared specification and independent fixtures qualify the requested version and direction. [X12 transaction sets](https://x12.org/products/transaction-sets)
@@ -11634,5 +11634,5 @@
-| 404, bill of lading | **HYPOTHESIS.** Shipper tender, parties, equipment requirements, commodity and origin/destination in synthetic order-to-waybill studies. | Synthetic input and local output. Actual dialect read only after rights and semantic checks. |
-| 417, rail waybill | **HYPOTHESIS.** Shipment, carrier junctions and routing references, charges and revisions where the selected guide permits. | Synthetic round trip for the supported subset. Authorized partner read after qualification. |
-| 418, advance interchange | **HYPOTHESIS.** Expected delivery to the connecting carrier, declared cars and expected window. A subsequent event establishes observed arrival or handoff. | Synthetic send and receive inside Roundhouse. Authorized partner read with witnessed semantics. |
-| 322, terminal operations | **HYPOTHESIS.** Terminal or intermodal event statuses mapped to lifts, arrivals, departures or gates only where the guide supports that meaning. | Synthetic events first. Partner read requires fixture and terminology agreement. |
-| 214, shipment status | **HYPOTHESIS.** Status reports with location and timing for the subset that applies. Establish the transport-mode applicability before asserting a railroad mapping. | Synthetic status first. No claim of a freight-rail deployment convention. |
+| 404, Rail Carrier Shipment Information | **HYPOTHESIS.** Shipper tender, parties, equipment requirements, commodity and origin/destination in synthetic order-to-waybill studies. | Synthetic input and local output. Actual dialect read only after rights and semantic checks. |
+| 417, Rail Carrier Waybill Interchange | **HYPOTHESIS.** Shipment, carrier junctions and routing references, charges and revisions where the selected guide permits. | Synthetic round trip for the supported subset. Authorized partner read after qualification. |
+| 418, Rail Advance Interchange Consist | **HYPOTHESIS.** Expected delivery to the connecting carrier, declared cars and expected window. Require separate observed handoff evidence before moving custody. | Synthetic send and receive inside Roundhouse. Authorized partner read with witnessed semantics. |
+| 322, Terminal Operations and Intermodal Ramp Activity | **HYPOTHESIS.** Terminal or intermodal event statuses mapped to lifts, arrivals, departures or gates only where the guide supports that meaning. | Synthetic events first. Partner read requires fixture and terminology agreement. |
+| 214, Transportation Carrier Shipment Status Message | **HYPOTHESIS.** Status reports with location and timing for the subset that applies. Establish the transport-mode applicability before asserting a rail mapping. | Synthetic status first. Carrier deployment and revision stay open. |
@@ -13487 +13487 @@
-| Deadhead | Moving a crew member, off duty, to or from an assignment. | §20 |
+| Deadhead | Carrier-directed transport of a crew member without operating the movement. Classify its time under the applicable duty rule. For US train employees, transport to assignment is duty and transport from assignment to final release is neither on-duty nor off-duty under §21103(b)(4). Canadian federal rules include deadheading in the duty period, with applicable extensions and rest rules. | §20 |
@@ -13523 +13523 @@
-| HOS (hours of service) | US: 49 USC 21103, a 12-hour on-duty limit, 10 hours off, and monthly limits that include limbo time (B2 W1). Canada: freight Duty and Rest Period Rules, in force since 2023-05-25 (FACT[U], DR:272). Mexico: OPEN (§20). | §20 |
+| HOS (hours of service) | US: train-employee limits under 49 USC 21103, with actual-duty, consecutive-rest and distinct monthly counters. Canada: Transport Canada's Duty and Rest Period Rules for Railway Operating Employees, with freight provisions phased in as stated by the instrument. Mexico: applicable duty rules remain OPEN; a scenario supplies a regime or the crew assignment refuses (ID-10). | §20 |
@@ -13532 +13532 @@
-| Interswitching (CA) | Regulated switching of a shipper's traffic to a connecting carrier within 30 km. A 160 km extension pilot ran from 2023-09-20 to 2025-03-20 and expired. Long-Haul Interswitching is a separate remedy (FACT[U], DR:206). | §26 |
+| Interswitching (CA) | Transfer to a connecting railway at an interchange. Ordinary regulated eligibility uses 30 km straight-line distance from origin or destination, including points the CTA deems reasonably close under §127(4). Long-Haul Interswitching has separate eligibility. The historical 160 km pilot dates in DR:206 remain a dated research lead pending a pinned instrument. | §26 |
@@ -13575 +13575 @@
-| Spot / pull | Placing a car at a customer's track; removing it. EP 724 modernization adds Industry Spot and Pull measures (DR:156). | §16 |
+| Spot / pull | Placing a car at a customer's track or removing it. STB's separate EP 787 series measures industry spot-and-pull performance on planned local-service windows under the final rule. | §16, §21 |
@@ -14150 +14150 @@
-  - US clauses: ≤ 276 h per month (A1); ≤ 12 consecutive hours on duty (A2); ≥ 10 hours off in the prior 24 (A3); 48 or 72 h off at home after six or seven starts (A4); limbo ≤ 30 h per month (C1); additional rest = (limbo + on duty) − 12 h (C4); +4 h for wreck or relief trains (D); a quiet period (E).
+  - US clauses: A1 counts duty, waiting or transport from assignment to final release, and other mandatory service in the 276 h calendar-month limit. A2 and A3 use consecutive duty and rest. A4 uses consecutive days with initiated duty and its return-home conditions. C1's 30 h counter covers qualifying waiting or transport following 12 consecutive duty hours, with C2 exceptions and C3 reporting rules. C4 adds the excess above 12 h for its specified duty-plus-transport interval. D and E apply their own emergency and contact predicates. Use the versioned §20.4 rows and actual duty log for adjudication.
@@ -14586 +14586 @@
-| SRC-US-027 | FRA Form 57 | FRA | `7wn6-i5b9` | PD | Refreshed 2026-11-27 | US | Casualties (§18, §20) | Cal | [V] | — |
+| SRC-US-027 | FRA Form 57 highway–rail crossing accident/incident reports | FRA | `7wn6-i5b9` | PD | Refreshed 2026-11-27 per R5 | US | Crossing incidents and their reported casualty fields | Cal | [V] (R5) | Keep Form 54 equipment-accident and Form 55a injury/illness populations distinct. Verify the denominator before any workforce use. |
@@ -14618 +14618 @@
-| SRC-MX-005 | SNIF (Sistema Nacional de Indicadores Ferroviarios) | ATTRAPI | — | To be recorded | Annual PDF: 2018, 2020–2025 | MX | Average running speed, terminal waiting time | Cal | [V] | — |
+| SRC-MX-005 | SNIF (Sistema Nacional de Indicadores Ferroviarios) | ATTRAPI | [SNIF publisher index](https://www.gob.mx/attrapi/articulos/sistema-nacional-de-indicadores-ferroviarios-snif-412715) | To be recorded | Annual PDF: 2018, 2020–2025 | MX | Reported running speed and terminal waiting indicators at their published support (R5) | Cal | [V] | Register definition, coverage and denominator by edition. Authorized segment speed requires its own evidence. |
@@ -14682 +14682 @@
-| Authorized speed | partial: US-021, US-026, US-032 (720 means) | partial: CA-004 (2023) | partial: MX-005 (average running speed) |
+| Authorized speed | partial: dated speed fields in US-021 and US-026 at their sampled support | partial: CA-004 (2023) | **none verified at segment support**; MX-005 supplies a running-performance indicator |
@@ -14692 +14692 @@
-| O-D demand | **good**: US-061, US-062, US-066, US-063 | partial: CA-007 (0062/0063), CA-010 | **good**: MX-003 O-D pairs |
+| O-D demand | partial at published aggregate or sampled support: US-061, US-062, US-066, US-063 | partial: CA-007 (0062/0063), CA-010 | partial: MX-003 published main O-D pairs and operator totals; MX-001 facility geometry supports separate location queries |
```

Apply the verified *derecho de paso* and *derecho de arrastre* definitions to the Appendix A row at line 13491 and to the §12 rights fixture. In Appendix J, change SRC-US-011’s “Reconciliation only” to “Structural parity candidate” under ID-40. More generally, keep `listed`, `acquired`, `schema verified`, `rights cleared` and `admitted for the use` distinct. A catalog hit or a public landing page should leave itself useful to an agent without admitting a dataset or resolving redistribution.

## 15. Apply binding rulings to the remaining stale registers

**Owners** D10a and D10b.

A few contradictions survived even where the plan already contains the deciding evidence. ID-42 settles the refusal-family question. Appendix B assigns fork-frontier refusal to RC-610, while Appendix E and BD-0106 still assign RC-608, the stale-belief refusal. This is user-facing behavior. An agent may refresh its belief when what it needs is a legal fork point. Check the two refusals together on Cab surfaces.

MF-7 also directly contradicts OPEN-FA-2’s assertion of inherent O(n) posting cost. Appendix H already identifies the required correction and FD-FA-RAIL-2 has the right benchmark. Make the open register carry that same measured question. In App. K, account for ID-46 through ID-49 so the round history does not encourage the next integrator to reopen settled choices.

```diff
--- a/planning/rounds/PLAN_round0.md
+++ b/planning/rounds/PLAN_round0.md
@@ -12351 +12351 @@
-| 18 | ID-16 vs D8:1885–1892 | ID-16 lists 1xx protocol, 6xx episode and world state, 8xx internal and no 5xx; D8 uses 1xx domain law, 5xx integrity, 8xx qualification | Operator to confirm which family table governs; App. B.6 follows D8's numbers, which ID-16 names for the kernel codes | ID-16 |
+| 18 | ID-16 vs D8:1885–1892 | The earlier family names conflict with D8's registry | ID-42 settled the families. Finish applying App. B.6 through the one §31 registry and its generated projections. | ID-42, ID-30 |
@@ -12546 +12546 @@
-| OPEN-KERN-9 | §15 | Final RC numbers for 7xx, 52x, 608, 241, 131 | Cab registry (§31) | Proposed as App. B.6; needs operator confirmation of the ID-16 families (§40.6 finding 18) | App. B.6 numbers | M1 | GATE-CAB-3 |
+| OPEN-KERN-9 | §15 | Apply and verify the final kernel-to-Cab refusal mapping | Cab registry (§31) | File the ID-42 disposition and cross-surface receipt from App. B.6, including paired stale-belief and backward-fork cases | App. B.6 governs until the adoption receipt is filed | M1 | GATE-CAB-3 |
@@ -12592 +12592 @@
-| OPEN-FA-2 (= mining OPEN-BULL-2) | §23 | Cause of FA's O(n) per-post growth | Paymaster + FA | Upstream analysis | Treat as inherent | M2 | GATE-FA-1, KILL-FA-1 |
+| OPEN-FA-2 (= mining OPEN-BULL-2) | §23 | How does verified FA posting cost scale with book size? | Paymaster + FA | Direct posting benchmark at pinned revisions, with payload, book size, cold/warm state and concurrent load recorded (MF-7, BD-0209) | Unmeasured; query-scan data describes the query path | M2 | GATE-FA-1, GATE-FA-2, KILL-FA-1 |
@@ -12662 +12662 @@
-| G14 | App. B.6 refusal-code table | OPEN-KERN-9 | Final kernel refusal-code numbers (needs the ID-16 family confirmation) |
+| G14 | App. B.6 refusal-code table | OPEN-KERN-9 | ID-42 family ruling settled; record adoption and cross-surface proof |
@@ -13827,6 +13827,5 @@
-| RC-840…848 | — | Qualification | **Unchanged** | 8xx | Pending the family question below |
+| RC-840…848 | — | Qualification | **Unchanged** | 8xx | ID-42 governs |
 
-**Family question for the operator (§40.6 finding 18).** ID-16 names families 1xx protocol, 2xx evidence and source, 3xx
-authority, 4xx safety and legality checks, 6xx episode and world state, 7xx private actuation, 8xx internal, and no 5xx.
-D8:1885–1892 uses 1xx domain law, 5xx integrity and 8xx qualification. ID-16 also tells D10a to reconcile to D8's mapping,
-so this table keeps D8's numbers. The family *names* need one ruling.
+**Family ruling (ID-42 supersedes ID-16).** The §31 registry uses 1xx domain law known to the actor, 2xx evidence, 3xx
+authority and walls, 4xx actor-visible safety checks, 5xx integrity, 6xx gym protocol, 7xx private actuation outcomes and
+8xx qualification. RC-608 remains stale belief revision; RC-610 is fork injection before the frontier.
@@ -14008 +14007 @@
-- **Decision effects.** A decision-originated grant lands at `(t, r+1, Grant)` at the earliest. A fork injection lands at `(t, r+1, Exogenous, Intervention, oseq)` or later. Anything earlier is refused with RC-608.
+- **Decision effects.** A decision-originated grant lands at `(t, r+1, Grant)` at the earliest. A fork injection lands at `(t, r+1, Exogenous, Intervention, oseq)` or later. Anything earlier is refused with RC-610 (Appendix B.6).
@@ -14767 +14766 @@
-| Integration rulings | ID-1…ID-45, operator rulings on conflicts raised by drafters and by an operator sweep | `planning/INTEGRATION_DECISIONS.md` | Binding; ID-42…ID-45 were raised by D10a while this file was drafted and are applied here |
+| Integration rulings | ID-1…ID-49, operator rulings on draft and integration conflicts | `planning/INTEGRATION_DECISIONS.md` | Binding. Preserve supersessions and link each ruling to the section, registry or fixture that exercises it. |
```

Update BD-0106 to expect RC-610 and make BD-0018 cover both meanings through §31. Apply the MF-7 wording to §23’s companion OPEN-FA-2 row. Correct the remaining documentary discrepancies when regenerating the views: `T-004` is T-KERN-4 under ID-23, `HARN` is adopted under ID-43, and B8’s under-ambition corrections are in §4. These edits preserve the original provenance while giving implementation agents one current contract to follow.