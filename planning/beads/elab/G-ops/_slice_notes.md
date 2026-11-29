# G-ops slice notes (WP-18, WP-19, WP-20, WP-38, WP-43)

## 1. Plan defects found

### WP-20 (Extra Board)
- **Ordering defect, `ServiceRun`.** `PlannedCrewAssignment.service: ServiceRun` (§20.5, owned by BD-0092) names a `frr-core::service` type that BD-0095 writes ("Writes `frr-core::service` (`ServiceRun`, …)"), but BD-0095 depends on BD-0092. As seeded, BD-0092 cannot compile its own schema type. Fix options: move the `frr-core::service` write into a bead upstream of both (e.g. a WP-03 bead), or have BD-0092 declare `service` as an opaque `ServiceRunRef` that BD-0095 later resolves. BD-0092.1 records a placeholder-path HYPOTHESIS.
- **RC-414 has no §15.8/§31.7 owner text beyond the registry row.** The meaning and repair are stated in §15.8's table and §20.5; the App. B.6 row exists (line ~23083). No defect, but its repair text ("supply the history or declare a synthetic state") is assembled from §20.5 prose, not a registry repair field.
- **The staffing fluid bound has no named owning function or bead.** PO-CREW-11 is proved by BD-0357's fixture, but no bead builds the `frr-crew` workforce evaluator that computes H*_r(m). BD-0357 tests a function no seed bead produces.
- **`check::call`'s signature takes one `&HosRegime`, while `roster::eligible` takes `&[HosRegime]`.** A crossing crew needs every applicable regime; `check::call` calls `roster::eligible`, so it must obtain the slice from somewhere. The plan does not say whether `check::call` is called once per regime or receives the full set. BD-0092.4 keeps the plan's signature.

### WP-18 (Trip Plan core)
- **`TrackEnd` ownership.** `BlockTrackAssignment.access: TrackEnd` is a `frr-core::service` value type (§16.2, homes registered in §35.1), but `TrackEnd` is declared in `frr-yard`. Either `TrackEnd` moves to `frr-core` or `frr-core` gains an edge to `frr-yard`, which the graph-root rule forbids. BD-0095 and BD-0095.1 record (HYPOTHESIS) that `TrackEnd` must move into `frr-core` (`frr-core::key`).
- **Missing edge BD-0097 ← BD-0096.** BD-0097.3's itinerary producer must emit dated boarding-cutoff rows that BD-0096's continuity and itinerary families check, and its own tests call the checker; BD-0097 does not depend on BD-0096 and BD-0096 is not in its closure.
- **GATE-PLAN-2 owner rows (ii) and (iii) have no numeric threshold.** Part (ii) says "internal exact parity" (implies equality); part (iii) says "reported with gaps". BD-0218 and BD-0294 file Pass on parity equality and on reporting completeness respectively.

### WP-19 (Hump)
- **Missing edge BD-0101 ← BD-0051.** BD-0101's yard battery uses `frr-harness::tier`'s M/G/c reference and potency mutations; BD-0051 is not in BD-0101's closure.
- **Stale type name.** BD-0100's plan acceptance names `CarView`, which §17 replaced with `YardInputs`. BD-0100 and its children use `YardInputs` and quote the acceptance verbatim.

### WP-43 (Trip Plan decomposition)
- **No world card for T-PLAN-1's synthetic three-yard, two-subdivision network.** §16.11 runs T-PLAN-1 part 2 on it, but no D4 card or bead builds or seals it.
- **No producer of GATE-PLAN-2 (ii) evidence.** The owner row says part (ii) is "filed by a WP-43 bead", but no bead's acceptance names the decomposition parity instance set. BD-0216.1 adds it on a proposed card `gen:plan-parity-decomp/v1` (HYPOTHESIS).
- **Oracle-injection enforcement is unspecified.** §44.5 says the trusted composition (never `frr-agent-ref`) injects the kernel `ReplayOracle`, but names no mechanism (constructor visibility, a `check-deps` rule, or a capability token). BD-0216.2 specifies a planted agent-side construction that must fail and leaves the mechanism open.

### WP-38 (Dispatcher)
- **GATE-CREW-3 has no pass/fail threshold.** The owner row requires only that the crew share of recovery delay and board-size marginal value be "reported". BD-0297 files Pass on a complete receipt with passing potency, Fail on a failed control or a missing Shortline-1 arm, and `NotRun` on an absent receipt; this is the elaboration's reading.
- **KILL-CREW-PAIRING has no interval rule.** "> 10% avoidable recrews or deadheads" is a point threshold, while BD-0322 must report intervals. BD-0323 fires only when the lower bound exceeds 10% and records a straddling interval as unresolved.
- **T-CREW-1's recovery time is undefined.** §20.9 measures "recovery time" without a definition. BD-0296.2 proposes one (return of the affected commitments' plan-adherence atoms within tolerance), labelled HYPOTHESIS.
- **T-CREW-1's crate is implicit.** §44.2 gives WP-38 only `frr-agent-ref`, yet the runs "need no agent". BD-0296.1 places the harness as a study module in `frr-agent-ref` (HYPOTHESIS).
- **KILL-CREW-PAIRING's positive branch has no bead.** If the kill fires, no bead builds crew pairing and rostering optimization; BD-0323 routes it to the M3 exit review as a new work item.

## 2. Proposed missing beads (proposal only)
- WP-20: a `frr-crew::workforce` bead that implements the §20.8 stock-flow and the PO-CREW-11 fluid bound (BD-0357 tests it).
- WP-15 or WP-43: a world card and seal for T-PLAN-1's synthetic three-yard, two-subdivision network.
- WP-43: a generator card for the decomposition parity instances (`gen:plan-parity-decomp/v1`) feeding GATE-PLAN-2 (ii).
- WP-38 (M3, conditional): crew pairing and rostering optimization, created only if KILL-CREW-PAIRING fires.

## 3. HYPOTHESIS labels introduced by this elaboration
- BD-0092.1: `ServiceRun` placeholder path until BD-0095 writes `frr-core::service`.
- BD-0093: check-deps rule name `symbol-forbidden-import`; e2e script name `e2e/m1_crew_verify_independence.sh`.
- BD-0094: e2e script `e2e/m1_crew_agree.sh`; mutant names `clean-prefix-permits`, `last-legal-equals-first-violation`, `generic-monthly-counter`, `literal-us-c1-default`, `securement-as-limbo` (the plan describes these mutants but names none except `None`-as-fresh, per-assignment, crew-hours and all-crafts-pooled for FX-KERN-17).
- BD-0357: e2e script `e2e/m1_fx_kern_17.sh`; the counterexample runs on a CA-shaped synthetic regime at M1.
- BD-0092.3 mutant name `single-deadline-minus-securement`, BD-0092.2 mutant `securement-as-limbo`, BD-0092.3 `average-member`.
- BD-0095, BD-0095.1: `TrackEnd` moved into `frr-core::key`.
- BD-0097.2: the `RollingMip` signature; BD-0216.1: the mutant name `restricted-master-as-lower-bound` and the parity card `gen:plan-parity-decomp/v1`.
- BD-0099, BD-0218, BD-0294, BD-0198, BD-0297, BD-0323: gate record paths follow conversion convention CV-1 (`docs/delivery/gates/<GATE-ID>/<YYYY-MM-DD>-<check-key>.md`, events under `docs/delivery/events/`). The check-key values (`part-i`, `part-ii`, `part-iii`, `wp18`, `<scope>`) and the filing of kill dispositions under `docs/delivery/gates/<KILL-ID>/` (with an extra event file when a kill fires or a disposition is `NotRun`, `Inconclusive` or unresolved) are this elaboration's reading of CV-1.
- BD-0216.3: the 2014 hump block-to-track INFORMS set treated as optional.
- BD-0195.1: the `ArmSpec` type and `frr-agent-ref::arms` module; BD-0296.1: the T-CREW-1 study module; BD-0296.2: the recovery-time definition.
- Every e2e script name in this slice other than `e2e/m2_dispatcher_disrupt.sh` is proposed by this elaboration; the plan names no other script for these beads. Proposed names: `e2e/m1_kernel_closure.sh`, `e2e/m1_plan_solve_shortline_mini.sh`, `e2e/m1_plan_checker_potency.sh`, `e2e/m1_gate_plan_records.sh`, `e2e/m1_fx_kern_16_18.sh`, `e2e/m1_yard_battery.sh`, `e2e/m1_fx_kern_15.sh`, `e2e/m2_plan_kernel_ranking.sh`, `e2e/m2_plan_publication_and_decomposition.sh`, `e2e/m2_gate_plan_records.sh`, `e2e/m3_external_parity.sh`, `e2e/m2_dispatcher_isolation.sh`, `e2e/m2_gate_agent_records.sh`, `e2e/m2_tcrew1.sh`, `e2e/m2_gate_crew3_record.sh`, `e2e/m3_tcrew1_oracle.sh`, `e2e/m3_kill_crew_pairing_record.sh`, plus the WP-20 names above.
- Cab flag spellings in e2e steps (`--task`, `--family`, `--seed`, `--robot`) follow the §31 examples; per-verb flags beyond those are illustrative.
- Refusals the plan names without a code (conversion convention CV-6), each written as "refusal (code to be registered in `registries/refusals.toml` by BD-0014's process; HYPOTHESIS)": the execution-identity refusal at launch and session admission when a loaded `PolicyEntry` mismatches `policy_root` (BD-0196, BD-0197 step 4); the PO-ARENA-8 refusal of a comparison over an incomplete compute ledger (BD-0197 step 7); the PO-PLAN-9 publication refusal of an artifact without a passing `CheckReceipt` (BD-0217 step 3). Other refusals named in prose without a code (unregistered memo route, refused `PolicyPatch`, coordinator commit under another owner, scoring without preregistration) assert no code and no exit.

## 3a. Conversion conventions applied
- CV-1: all gate and kill records use `docs/delivery/gates/<ID>/…` and `docs/delivery/events/…` (BD-0099, BD-0198, BD-0218, BD-0294, BD-0297, BD-0323).
- CV-2: no bead in this slice writes an ADR.
- CV-3: Cab exits in e2e steps follow BD-0014's table; RC-320 (3xx authority) expects exit 7, and the 4xx codes RC-402, RC-406, RC-410, RC-413, RC-414, RC-415 map to exit 7, RC-524 (5xx) to exit 8.
- CV-4: every script-owning bead states exit 0 / 2 / 3 per BD-0049; conditional steps (the two-district T-CREW-1 arm, oracle instances filed `NotRun`) are declared conditional so a `NotRun` is skipped with cause, not an unexecuted required step.
- CV-5: no blocking edges to BD-0048 or BD-0049 were added; BD-0197 ← BD-0049 is the plan's own seed edge and is unchanged.
- CV-6: no RC number was invented; every RC cited is a plan code used with its plan meaning.

## 4. Checker warnings and explanations
None outstanding: the last run reports 0 errors and 0 warnings.
