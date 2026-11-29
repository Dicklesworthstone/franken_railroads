# Conversion notes — author x5

Beads: BDX-0024, BDX-0025, BDX-0026, BDX-0027. Manifest: `elab/_conversion/x5.json` (4 new beads, 0 standalone edges, 9 comments CX-x5-01…09). Source: K-gym-agent `_slice_notes.md`, "Proposed missing beads and edges" and top defect 2, plus the BD-0235 stale-epoch reconciliation.

## Summary

| Bead | WP | ms | type | P | Change from provisional |
|---|---|---|---|---|---|
| BDX-0024 four-yard corridor world | WP-15 | M1 | task | 0 | none |
| BDX-0025 `gen:regional/v1` | WP-15 | **M2** (chosen) | task | 1 | milestone chosen |
| BDX-0026 regional readiness and campaign | WP-47 | M4 | task | 1 | type settled as task (it files a gate record and runs a campaign, not a test suite) |
| BDX-0027 qualification service host | WP-47 | **M3** (chosen) | task | 0 | milestone and home crate chosen |

- **Edges.** Every new edge is carried by a bead's `depends_on` or `dependents`. No edge between existing beads is proposed, and none repeats an entry in `rulings_r7c.json` (ER-017 BD-0175 → BD-0330 and ER-027 BD-0134 → BD-0272 are untouched).
- **Milestone order.**
  - BDX-0024: producers M0–M1 (BD-0328, BD-0082, BD-0330); dependent BD-0134 is M1.
  - BDX-0025: producers M0–M1; dependent BD-0267.2 is M3.
  - BDX-0026: producers M2–M3 (BDX-0025, BD-0267, BD-0227); dependent BD-0249 is M4.
  - BDX-0027: producers M0–M1 (BD-0164, BD-0044, BD-0135, BD-0002); dependent BD-0225.2 is M3.
  - So no bead depends on a later milestone.
- **Cycles.** A check over the seed edges, the children files (parent → child, plus child blockers), the r7c ruling edges and every `_conversion` manifest finds 0 cycles in total and 0 through any x5 bead.
- **E2E (§45.2).**
  - BDX-0024: `e2e/gen_four_yard_corridor.sh` (9 steps).
  - BDX-0025: `e2e/gen_regional.sh` (9 steps).
  - BDX-0026: `e2e/m4_regional_campaign.sh` (8 steps).
  - BDX-0027: `e2e/m3_qual_host.sh` (9 steps).
  - Each script uses CV-4 exits and the full `cab_step` field list. The e2e edges to BD-0048 and BD-0049 are left to the operator's batch (CV-5).
- **RC numbers.** Every code used was checked against the plan's registry rows (18257–18281) and cited with the plan's meaning: RC-302, RC-306, RC-310, RC-313, RC-525, RC-612, RC-615, RC-840, RC-843, RC-844, RC-847, RC-848 and RC-850. Codes 842 and 845 are written as "registry code 842/845", because the plan lists them only as bare numbers in the 8xx row. Every other refusal uses the CV-6 phrase. No number was invented.
- **Checker.** `python3 -I check_elab.py --conversion` reports 0 errors and 0 warnings for x5's files (final run in the report).

## BDX-0024 — `gen:four-yard-corridor/v1`

- **Why a later version of `gen:shortline/v1`.** It keeps the desk catalogue, interface and scorer identical, so a DP-rate difference between the census worlds comes from scale and structure. The precedents are `gen:two-district/v1` and `gen:corridor-fallback/v1`.
- **Yards.** It reuses §17.3's only fixtures: `fx-hump-1` at the two terminals and `fx-flat-1` at the two crew-change yards. A new Class I yard spec would need Hump's review and is not required for a census.
- **Seal.** It rides BD-0330's GATE-GEN-SEAL receipt and adds no new gate. It has its own evaluation-only hazard card so that a later TASK-CORRIDOR version can inherit the grammar. `BlindedPolicyQualification` is not an eligible use in v1.
- **Anti-circularity.** Traffic is fixed by a scale declaration and never tuned to a DP count.
- **HYPOTHESIS labels:**
  - the family name and `profile:four-yard-corridor-synthetic/v1`;
  - 3 × 320 km double track and the 40 km single-track section with 3 sidings;
  - 2 branches and 2 interchanges;
  - 24 manifest trains plus 4 run-through trains per day each way;
  - about 40 customers, about 5,000 cars and about 150 road locomotives;
  - 3 crew districts;
  - the 30-day horizon and at least 4 census addresses;
  - eligible uses `[Discovery, RoundhouseTraining]`;
  - no capital or financing events;
  - the `census.toml` path, the ISA names and the e2e name.

## BDX-0025 — `gen:regional/v1`

- **Milestone M2.** The producers are M0–M1, and BD-0267.2 and BD-0227.2's family gates must be done before the first M3 campaign. M2 is the earliest milestone after the producers, and it matches BD-0291 (`gen:two-district/v1`) and BD-0321. M3 would leave no slack for GATE-GYM-4 on the family before the campaign.
- **Every desk.** Each of the twelve desks has a decision source in the card, against KILL-ARENA-VACUOUS. Every v1 hazard endpoint has exposure (A-GYM-14): about 120 crossings, hazmat about 5% of carloads, single-track meets, and actual duty.
- **Custody.** It follows §14.4 "Hazard cards" for a qualification family: a discovery recipe with an inspectable card, never reused for confirmation, and a fresh sealed card per confirmation rotation, retired with the rotation. The frozen scenario limits card is the input Arena uses for each `ComparisonRangeReceipt`.
- **Known-answer world.** `regional-ka` supplies GATE-GYM-4's "registered known-answer world" for this task.
- **HYPOTHESIS labels:**
  - the family name, `regional-ka` and `profile:regional-synthetic/v1`;
  - 640 km in three subdivisions of 260, 220 and 160 km, sidings every 15 km, about 6 branches and about 120 crossings;
  - `fx-hump-1` at the hub;
  - about 60 customers, about 2,000 cars and about 40 locomotives;
  - the contents of each desk's decision source (capital card, revolving facility, strategic option event);
  - the hazmat share;
  - the limits derivation formulas;
  - the 10-year world horizon, the e2e name and the mutant names.
- **Correction made in drafting.** A first draft "verbatim" `HazardCard` sketch did not match the plan. It was replaced with the plan's struct at line 4899.

## BDX-0026 — regional readiness and campaign

- **Structure.** It is modelled on BD-0276 and BD-0227.4, so it adds no statistical code. The readiness record is filed under GATE-ARENA-3 with its own check key (`readiness-task-regional-e2e-<candidate>`). BD-0227 stays the gate owner, and this bead files no new gate.
- **Arithmetic** (illustrative, from the plan's own example range [−2, 2] and a = α_1 = 0.025):
  - feasibility needs n ≥ 8 (penalty 2.05 at n = 7, 1.92 at n = 8);
  - at n = 400 the penalty is about 0.27;
  - cost at a HYPOTHESIS 5 × 129.6 core-s per simulated year is 24,000 simulated years, 4,320 core-hours, or 120 h at 36 ideal cores.
- **Dependent BD-0249 (M4 exit review)** waits only for the record to be filed, whatever the outcome. §43.9's M4 exit list does not name the regional claim, so this edge is an **operator choice**: drop it if the M4 exit should not wait.
- **HYPOTHESIS labels:** the route order for this task, the selection family `regional-company-v1` (BD-0267.3's), the summary path `docs/delivery/campaigns/<CampaignId>/summary.md` (BD-0276's), the pre-draw refusal event slug, the e2e name and every arithmetic value.

## BDX-0027 — qualification service host

- **Home crate: `frr-daemon`** (existing). The module is `qual_host` behind package feature `qual-service`, compiled only into a second binary `frr-qualsvc` with `required-features`. It runs as its own process, service identity, scoped socket and sealed store.
- **Justification.**
  - §31.4 says "service profile".
  - §35.2 already checks daemon profiles separately (the ShareAlike profile precedent, and `BuildClosure.profile` with root-unit evidence).
  - The daemon DAG row allows runtime and approved model composition, and the crate row owns "stores".
  - §28.7 names `frr-store` and `frr-runtime`, which are already daemon edges.
- **Rejected homes.**
  - `frr-arena`: it must stay pure.
  - `frr-runtime`: `frrd` links it, so the arena would reach an actor surface.
  - `frr-store`: a pure contract.
  - `frr-release`: PO-AUTH-10 keeps the gym out of its graph, and `frr-arena` depends on `frr-gym`.
  - `frr-harness` and `frr-bench`: proof crates.
- **Milestone M3.** No consumer exists before BD-0225.2 (M3), and qualified receipts start at M3 (GATE-ARENA-1). The edge orders the host before BD-0225.2.
- **HYPOTHESIS labels:**
  - the feature, binary and module names;
  - the `QualStore`, `EvaluatorCompartment` and `ProxyIntake` APIs;
  - the region tree and CapSets: `QualNodeRegion` 1,1,0,1,0; `ProxyIntakeRegion` 1,1,0,1,0; `QualLedgerRegion` 0,1,0,1,0; `QualObjectStoreRegion` 0,0,0,1,0; `CustodyRegion` 0,0,1,1,0; no REMOTE;
  - key generation inside the compartment;
  - the `same-uid development` receipt label;
  - the e2e name and the mutant `qual-feature-in-frrd`.

## BD-0235 comment (CX-x5-06) and follow-ups

- **`ApprovalSession`** is defined as DESIGN/HYPOTHESIS. Its fields are id, human, authenticator receipt, company, DoA row and revision, `heads_at_open: AuthorityHeads`, reviewing digest, minted (issuer, nonce) pairs, and opened and expiry times. It is consistent with BD-0234.3's HYPOTHESIS list and with AP-HUMAN properties 1–5. It lives only in `ApprovalSessionRegion`, is neither Serialize nor Clone, re-reads the current DoA head before every mint, and uses token expiry min(15 min, session expiry, DoA `valid_until`).
- **Stale-epoch resolution, fail-closed.** At R3 `DelegationState::None` holds, and no `DelegationEpoch` authorizes anything. The R3 "epoch" is the `AuthorityHeads` vector bound in the `PreflightProof`.
  - Any stale head at `begin_send` or `resume_send` is refused with RC-310 ("stale epoch"). The refusal closes the unsent reservation and consumes neither the nonce nor a rate slot, mirroring step 6's expired-proof rule.
  - Only a fresh preflight at current heads can admit a send.
  - Reconciliation of already-admitted intents is bookkeeping (ID-40 case (b), OB-RECONCILE), so `reject-old-epoch-receipts` still fails.
  - EC-5 stays absent, and no rung unlocks a movement effect (ID-51).
- **Follow-ups.** CX-x5-07 adds BD-0235.3 tests 11–13 and sharpens test 10 to assert RC-310 and an unchanged ledger. CX-x5-08 aligns BD-0234.3.

## Comments

| ID | Bead | Purpose |
|---|---|---|
| CX-x5-01 | BD-0134 | corridor world producer BDX-0024; `census.toml` hand-off; closes the no-producer risk |
| CX-x5-02 | BD-0267.2 | the regional family is BDX-0025; what it supplies; when the absent-family event remains |
| CX-x5-03 | BD-0227.2 | run GATE-GYM-4 and the GATE-ARENA-2 family part on `gen:regional/v1` instead of `NotApplicable` |
| CX-x5-04 | BD-0267.3 | the regional readiness record is BDX-0026; selection-family ruling needed |
| CX-x5-05 | BD-0225.2 | replace `frr-eval-host::qual_ledger` with BDX-0027's host; extend the acceptance closure line |
| CX-x5-06 | BD-0235 | `ApprovalSession` definition; fail-closed stale-epoch resolution; EC-5 absent |
| CX-x5-07 | BD-0235.3 | tests 11–13 and the test-10 sharpening |
| CX-x5-08 | BD-0234.3 | `ApprovalSession` field and mint-rule alignment |
| CX-x5-09 | BD-0135.3 | the `Signer` key's host is BDX-0027's `EvaluatorCompartment` |

## Plan defects found

1. **No host for the qualification service profile.**
   - §31.4 and §28.7 require "a separate qualification service profile with its own process, identity and sealed store".
   - No §35.1 crate row, §35.3 profile row, §31.4 binary row, WP or bead builds it. BD-0225.2 cites an unregistered crate (`frr-eval-host`).
   - Proposed amendment: a §31.4 binary row (`frr-qualsvc` | `frr-daemon`, feature `qual-service` | 0.7.0 | qualification ledger, signing key, seed custody) and a §35.3 profile row.
2. **Feature-unification tension.** §35.1 principle 2 says a "never reaches X" rule holds only between packages, and the actor-surface ban ("Actor surfaces do not link the arena or sealed-world custody") is such a rule. BDX-0027 keeps it per emitted binary through `BuildClosure` root-unit evidence and an unsupported combined selection. If BD-0002 cannot express that, the principled fix is a new package (`frr-qual-host`) by plan amendment, which principles 2–4 justify.
3. **No qualification region tree.** §33.4's region table has no qualification-service regions, and §29.10 gives one only for `frr-release`. BDX-0027 proposes one (HYPOTHESIS).
4. **No regional world family in §14.** TASK-REGIONAL-E2E (§28.9, M3) names a task with no family. BDX-0025 fills the gap.
5. **No producer for T-GYM-1's corridor world** (16041, 22222), so GATE-GYM-CENSUS was unsatisfiable. BDX-0024 fills the gap.
6. **No producer for §30.12's regional claim (M4)**, and §43.9's M4 exit list does not cite it. WP-47 is an M3 WP, so BDX-0026 is an M4 bead in an M3 WP. Re-homing to WP-58 or a later WP is the operator's call.
7. **BD-0235's R3 "stale-epoch" wording** contradicts §29.7 step 8 ("epochs exist only at R4+"), and §29.7 step 6 and PO-AUTH-9 still say "rechecks the current epoch". CX-x5-06 resolves this fail-closed. The plan text should define the R3 epoch as the bound authority-head vector.
8. **`ApprovalSession` has no fields in the plan.** It is named only in BD-0234's row and `ApprovalSessionRegion`.
9. **GATE-GYM-5 is defined on TASK-SHORTLINE-E2E only.** No throughput rule exists for larger company tasks, so BDX-0026 reports the regional throughput without a threshold.
10. **WP-47 owns no crate** ("extends `frr-arena`, `frr-gym`"), yet BD-0225.2 and BDX-0027 need shell code in `frr-daemon`, which is WP-31's crate. Review ownership needs an explicit ruling.

## Unsettled items for the operator

- The edge BDX-0026 → BD-0249: keep it (the M4 exit waits for the regional record) or drop it.
- Whether regional and Shortline-1 company claims share a selection family (α_1 versus a continued index).
- Whether BDX-0026 moves out of WP-47 because of its M4 milestone.
- BDX-0027's fallback: a new package `frr-qual-host` if BD-0002 cannot mark a combined feature selection unsupported.
- The RC-310 reuse for an unrelated R3 head change, as opposed to a dedicated "preflight stale" code (none is registered; any new code goes through BD-0014's process, CV-6).
