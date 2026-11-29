# Slice A-substrate — notes for the operator

Slice: WP-01, WP-03, WP-05, WP-09, WP-10, WP-31 (38 beads, all full-detail; no outline beads). Plan file: `COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md`; line numbers below refer to it. Nothing here creates a bead; every edge or bead below is a proposal for the operator.

## 1. Split decisions

Eleven full-detail beads were split (49 children). Each bundles three or more separable deliverables or spans more than one crate (brief §4):
- BD-0003 (11): the `xtask` checks and the `tools/plan-check` rule families, plus the potency corpus (.11 depends on .1–.10).
- BD-0333 (4): the contracts crate with rule 36; the equation lint, state-machine replay and oracle independence; rules 34, 35 and 37; the two registry schemas.
- BD-0012 (4): identities and digests; quantities and `ExactSpeed`; money and FX; CRS.
- BD-0013 (3): tick and epoch core with the purity check; operating calendars; clock witness.
- BD-0024 (3): store contract; memory driver and crash harness; semantic suite (rerun later on the native driver).
- BD-0043 (3): region shell and supervision; admission controller; world-job path.
- BD-0046 (3): the four runtime POs need three test setups (crash injection on two drivers; schedule exploration with restarts; saturation and replay).
- BD-0081 (3): GATE-SUITE-3 record; T-KERN-17 workload and hand-off manifest; GATE-RT-2 schedule suite and restart battery (three crates or locations, different consumers).
- BD-0047 (4): criterion inventory; `registries/obligations.toml`; §39.5 permanent fixtures as data; minimal checker and integrity lane.
- BD-0164 (5): socket and peer check; hello/tokens/renew and durable sessions; admission and RC-617; gym serving and `EvalCap`; `op.status` and `FinalNoMutation`.
- BD-0168 (6): one child per gate record (GATE-CAB-1 with T-GYM-6; GATE-CAB-3; GATE-EPI-3; the shared T-KERN-17 run for GATE-KERN-5 and GATE-RT-1; GATE-RT-2; the GATE-GYM-7 CLI receipt). Filing them independently is the plan's own requirement.

The other 27 are atomic and say "**Split:** not needed" with a reason.

## 2. Plan defects

### 2.1 Missing producers and edges
1. **BD-0164 ← BD-0054.** BD-0164's acceptance puts session records "in the idempotency store's transaction scope", but BD-0164 has no edge to BD-0054. The slice adds BD-0054 to the depends_on of BD-0164.2 and BD-0164.5.
2. **BD-0165 ← BD-0081.** BD-0081.2 hands off a digest-pinned T-KERN-17 workload manifest that names BD-0165 as its consumer, but BD-0165 has no edge to BD-0081. BD-0165 records this as a proposed edge, and BD-0168.4 checks that the strata in the two manifests agree.
3. **The e2e runner (BD-0049) is outside many closures.** BD-0014, BD-0016, BD-0045, BD-0080, BD-0344, BD-0345 and BD-0347 ship or need `e2e/*.sh` scripts but have no path to BD-0049. The children of BD-0046 and BD-0081 add the edge (.1, .3). Proposal: a [qualification] edge from each of those beads to BD-0049. WP-01's beads come before the runner, so their E2E sections say "not applicable" (see §3).
4. **BD-0043 ← BD-0014.** `WorldSliceOutcome::Failed` carries a `RefusalCode` (line 19111), which BD-0014 builds, but BD-0014 is not in BD-0043's closure.
5. **BD-0346 ← BD-0014.** BD-0346 must assert RC-532 but depends only on BD-0012. **BD-0345 ← BD-0014** is needed for the same reason (RC-530 and RC-531 rows).
6. **BD-0347 ← BD-0333.** BD-0347 files a `ConsumerAdmission` record under BD-0333's schema, with no edge to it. BD-0062 has the equivalent edge (line 22132).
7. **BD-0081 ← BD-0045.** GATE-SUITE-3 needs a [PERF] receipt (line 20867), and `frr-bench` (BD-0045) is not in BD-0081's closure. BD-0081.2 adds the edge.
8. **No adapter builder for `fa-money-core`.** No task bead builds the adapter (binding check, rounding map, ExactRequired pre-check). BD-0346, a test bead, carries it.
9. **BD-0050 names downstream components.** Its acceptance requires outcomes "in the exit evaluator and `frr doctor`" and in Gauge's claim evaluator. `frr doctor` is BD-0053 in WP-11, the claim evaluator is in WP-04 (BD-0070 depends on BD-0050), and WP-10 may depend on neither. Resolution adopted: BD-0050 asserts the evaluator's doctor-predicate record and pins the claim-side outcome of each case as an expected record. BD-0056 asserts the rendering, and BD-0070 asserts the claim side on the same cases.
10. **BD-0051 has no tier producer at M0.** It depends only on BD-0047, so no real tier pair exists when it runs. The slice adds a toy lower/higher tier qualification fixture (HYPOTHESIS).
11. **BD-0166 at M1 against BD-0234 later.** `frr-authz::verify_receipt` is produced by BD-0234 (WP-51, after M1). At M1, `execution_authorized` can only be false, and the release-status decoder is tested on fixtures only. This is consistent with ID-20 and PO-AUTH-7, but the producer map (line 21929) reads as if the function existed at M1.
12. **PO-DET-5 and §36.2 `Determinism` have no owner.** No bead owns PO-DET-5's meet-flip part (line 19838), and no bead produces §36.2's `Determinism`; BD-0012.2 places it.

### 2.2 Contradictions
1. **Two equation-lint rules.** BD-0344's acceptance (line 22145) calls the equation lint "rule-35"; §44.4 rule 35 (line 21810) is the DR-suite table check. The real check is §35.2's typed-equation plan-check function (lines 19703, 18703), built by BD-0333. Raised by two forks independently.
2. **Two identity sketches.** §32.6 gives `StableEntityKey { kind, lineage: LogicalLineageId }` (line 18992; `LogicalLineageId` is undefined). §15.4 and §15.10 give `EntityKey(u64)` laid out kind:8 | reserved:8 | serial:48 (lines 5928, 6664). §32.6's `EntityId<K>` uses a u32 generation; the kernel's private `ArenaHandle` uses u16. The slice builds `EntityKey`.
3. **`DrawKey` versus `RngCtx`.** `DrawKey.world` is a `u64` (line 6664), but `RngCtx.world_seed` is 32 bytes (line 6154), and the plan never says how one becomes the other.
4. **`IntQuantileTable` has two shapes:** `{ q: [Tick; 4097] }` at line 6636 and `{ values: Box<[i64]>, … }` at line 19808. BD-0015 uses the second, with a length check of 4,097.
5. **Two refusal sketches.** §32.6's `PublicRefusal`/`RankedRepair` (line 18999) differs from §31.12's `Refusal`/`Repair` (line 18460).
6. **Stale anchors.** §8.3 places "stale anchors" in 5xx (line 2011); §31.6 places them at RC-608/RC-616.
7. **PO-DET-8's sign crossing.** PO-DET-8 says "a sign-crossing … result is Unresolved" (line 19026), while §32.2 rule (1) gives `Bounded{−15,25}`. The slice reads it as: the sign query is Unresolved; the amount is Bounded (HYPOTHESIS).
8. **Two idempotency-key names.** `IdempotencyKey` (line 19147) and `IdemKey` (line 18489) name the same key.
9. **Who is the "implemented checker".** §39.9 (line 20330ff) calls `tools/plan-check` the implemented checker; §39.4 (line 20190ff) gives that role to frr-harness's `implemented.json`.
10. **Successor plants.** BD-0003's acceptance (line 22073) counts r7's six plants among its starting fixtures, but the five for rules 34–37 are implemented by its successor BD-0333 (line 22144). BD-0003.11 registers those five as expected-red; BD-0333.1 and BD-0333.3 retire them. §44.4's planted column for rules 34 and 36 lists more plants than the prototype self-tests contain; BD-0333 creates the extra ones.
11. **Store refinement citation and milestone.** BD-0044's row cites "Appendix H.2"; the actual row is App. K.4 row 41 (line 24219). BD-0044 sits in the M0 table (§45.3), while WP-09's scope and line 3000 call the native driver M1.
12. **Compare-and-append credit.** BD-0159 (line 22248) credits "BD-0046's durable compare-and-append", which BD-0044 builds and BD-0046 only tests.

### 2.3 Undefined types and unfixed values
- **Blob-store addressing hash.** Line 2927 says the hash "is fixed by §35–§36", but neither section fixes it. Adopted across the slice (HYPOTHESIS): store objects are addressed by `frr-core`'s 32-byte BLAKE3 `ContentHash` (BD-0012.1), matching mining's BLAKE3-for-content. A source snapshot keeps its sha256 identity (spine §8) as a separate interop field. The address algorithm is recorded in the store format version. BD-0024, BD-0024.1, WP-05, BD-0012.1 and BD-0048 now agree on this.
- **`CellFault` fencing.** `CellFault` (line 19153) has no fencing variant, yet lower-epoch writes must fail closed (line 19171). BD-0024 adds `Fenced` (HYPOTHESIS).
- **Unshaped references.** `CellId`, `AnchorRef`, `CellCommitRef`, `BlobRef`, `SnapshotRef`, `CommitRef` and `AuditRef` are never given shapes. They are modelled as opaque references.
- **Undefined quantities.** `CarHours` and the money-per-car-hour rate (line 18703) are undefined; BD-0344 gives them a HYPOTHESIS shape. §35.1 says `Ratio`, but only `Rational` is defined.
- **CRS refusal.** No unsupported-CRS refusal code exists beyond RC-106 (line 19015).
- **Sequencing conflicts inside WP-03:**
  - `FxRate.observation_date` needs `CivilDate`, yet BD-0013 depends on BD-0012, so `CivilDate` is placed in BD-0012.3.
  - `EventKey.t` is a `Tick`, yet the producer map assigns `frr-core::key` to BD-0012, so `Phase`, `EventKey` and `ConsistRevision` are placed in BD-0013.1.
  - `ClockWitness.scale` needs BD-0345's types, yet BD-0345 depends on BD-0013, so BD-0013.1 declares the vocabulary and BD-0345 implements it.

### 2.4 Registry gaps
- RC-202 (§8.4 County GTM worked example, line 2009) and RC-213 ("proposed", line 2970) are used in the plan but have no §31.7 or App. B.6 row. RC-202 matters at M1: GATE-EPI-3's County GTM worked example (BD-0168.3) needs it registered, or GATE-CAB-3 (BD-0168.2) fails on an unregistered code.
- RC-610's retry class is not stated; BD-0014 uses `never` (HYPOTHESIS).

### 2.5 Owner rows without consequences
GATE-CAB-3 (line 18566) and GATE-EPI-3 (line 2037) state no Pass or Fail consequence. GATE-CAB-1, GATE-KERN-5 and GATE-RT-1 state a Fail but no Pass. BD-0168 fills these cells from §40.1 rule 1 and marks each one *(H)*: a missing or failing required receipt is a fail-closed NotRun or Fail for that exit use, and a pass satisfies that use.

## 3. Proposed missing beads (proposal only)
- An `fa-money-core` adapter task bead, before BD-0346 (see §2.1 item 8).
- An `e2e/w0_workspace_checks.sh` §45.2 wrapper for the WP-01 checks, after BD-0049. Every WP-01 bead's E2E section is "not applicable" because they all come before the runner.

## 4. HYPOTHESIS labels (the plan is silent)

**WP-01**
- Stable toolchain pin and the nightly `--unit-graph` cross-check.
- Registry file names: topology, determinism, regions, loc_caps, equations, state_machines, known_answers, retired_phrases, shared_vocabulary.
- Rule-name formats and JSON report shapes; the plan-check implementation language and LOC-counting convention; `lifts.toml` field names.
- The `docs/delivery/` layout, TOML front matter and ledger-schema location; CI host placement.
- The 53-type shared-vocabulary list, rebuilt from §35.1 and §8.2–§8.3.
- The first entries of the state-machine, known-answer and problem-class registries, and the capability `implemented_by` mapping.
- The construction of rule 33's three unnamed parts; the part-to-section mapping for rule 16's counts; rule 35 read as applying to M0/M1 bead entries only; rule 37's was-quotation detector and flip-rate pattern.

**WP-03**
- The compile-fail mechanism; the module name `frr-core::crs`; the BLAKE3 implementation crate.
- How opaque references, `ConversionLawId`, the signed-delta types and `Bounds<T>` are represented; the tzdata pinning mechanism; `CellId` and `CellCommitRef` as opaque references.
- Which xtask check hosts the key-construction lint; the value of the non-origin LCC control point; the function names in BD-0345.
- TOML key names and disclosure-class names; the doc page path.
- The Philox u32 extraction word and key word order; the lift-header fields; the `frr-streams.toml` schema.
- BD-0346:
  - the zero-rate refusal variant;
  - how FA's `InvalidScale`, `ZeroWeights` and `InvariantViolation` map;
  - precedence when a pair differs in both currency and registry;
  - module and feature names.
- BD-0347: the posture choice, the `problem_class` wording, `ExactInteger`, the check key, the record path and the RC-533 planted case.
- BD-0018: the stand-in kernel enums, and which repair fields may differ between the twins.

**WP-05 and WP-09**
- The store's module and method names beyond `commit`/`read`, and the `Fenced` variant.
- The memory driver's two-state durable/volatile model; the native object-install sequence; the `NativeDurabilityProfile` fields.
- macOS thread affinity treated as advisory, so macOS receipts are marked `host-contended`.
- The `frr-bench` flags; the fixture world that stands in for the kernel at M0 (BD-0046); the storage fault-model mechanism (BD-0046.1).
- No numeric backlog threshold for GATE-SUITE-3.
- The refusal mapping in BD-0319 (RC-525, plus an 8xx code numbered 845); the names of the admission request and refusal types.
- Gate-record paths are named only as "under `docs/delivery/` in BD-0005's format".

**WP-10**
- Rust and file names throughout. The plan gives semantics only, so these names are proposals:
  - `frr-harness::acceptance` and `criteria.toml`;
  - the case outcome algebra `GenuinePass | ExpectedRed{marker} | Defect(VacuousPass | SkippedAssertion | UnexpectedFailure | WrongFailureUnderMarker)`;
  - `frr-harness::week1`, `::e2elog`, `::exit`, the `validate-log` and `exit-eval` CLIs, and the e2e runner helpers;
  - the GATE-HARN-1 record path.
- Criterion granularity: each exit-gate bullet and each demo bullet of §43.5/§43.6 is one criterion.
- PO registry status states `pending | evidenced { receipts }`; string-typed claim types until BD-0019 exists.
- A pending-data marker for fixtures whose data needs later schemas (BD-0047.3).
- The e2e script exit values 0/2/3 and the crash-pack contents; the `blake3:` log digest.
- The toy tier pair (BD-0051).
- `PromotionScope` compared as a digest-verified opaque record until `frr-arena` exists (BD-0320, BD-0050).
- `frr doctor` reads the evaluator's report from `docs/delivery/`, so `frr-cli` takes no dependency on `frr-harness`.

**WP-31**
- `frr-daemon` module names; session-record field names; the RC-617 retry-after estimator.
- The `FinalNoMutation` witness preimage (fence record plus journal range).
- The verified-status type name (`VerifiedReleaseStatus`).
- The T-KERN-17 manifest path `docs/delivery/T-KERN-17/manifest-v1.toml`; the test-suite path `frr-daemon/tests/m1_cab_battery/`.
- The e2e script names, none of which the plan gives:
  - `m1_frrd_sessions.sh`, `m1_opstatus.sh`, `m1_sweep_admission.sh`, `m1_effect_flag.sh`, `m1_cab_battery.sh`;
  - `m1_t_gym_6.sh`, `m1_cab3_registry.sh`, `m1_epi3_parity.sh`, `m1_t_kern_17.sh`, `m1_rt2_restart.sh`, `m1_gym7_cli.sh`.
- The *(H)* Pass/Fail cells in BD-0168 (§2.5).

## 5. Checker warnings
None remain. The interim findings seen while the slice was being written were fixed in the files, not explained away: two warnings (a truncated `PO-DET` token in BD-0004, a `GATE-ID` placeholder in BD-0005) and several errors (child titles over 200 characters, a reference to a bead number that does not exist).

## 6. Self-containment limits
- BD-0346 and BD-0347 depend on `fa-money-core` at `f32c64a6`. The API facts they copy (the nine `RoundingLaw` variants, the four-variant `AmountError` and the lowest-index tie rule) were read from a local clone on 2026-11-28 and are labelled FACT. An implementer still needs that pinned revision.
- BD-0015's Philox known-answer vectors come from frankensim `crates/fs-rand/src/philox.rs` at `fa79f7eb` (SHA-256 `2cb5bbfe…b4e3`, read 2026-11-28). The vectors are copied into the bead; the lift itself needs the source file.
- BD-0168.1's 20 T-GYM-6 tasks are given by category (§31.14). The plan does not enumerate all 20, so the run manifest must register them before execution, as the bead requires.
