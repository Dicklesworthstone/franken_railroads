# Slice K-gym-agent — notes

## Plan defects found (top three for the slice first)

**Top three for the slice:**
1. **GATE-GYM-1 cannot pass as written.** It requires "robotics E-1…E-5 analogues" (16117), but only E-4 and E-7 are defined. BD-0134 fails closed until the INT owner defines or withdraws the missing four.
2. **Two gates or tasks have no world producer.** T-GYM-1 needs a four-yard Class I corridor world (16041, 22222) that no bead builds, so GATE-GYM-CENSUS is unsatisfiable. TASK-REGIONAL-E2E needs a §14 world family that does not exist (16788, 22444), so BD-0267.2 cannot close.
3. **`ApprovalSession` is undefined** (BD-0234; details as item 1 below). Close behind it:
   - BD-0235's self-contradiction ("plants stale-epoch releases" against "no epochs at R3");
   - required refusals with no RC code (`monitor.observe` before WP-63, a missing monitor, closed ingress, the arena items).

Details for K's own WPs (WP-11, 23, 42, 51, 59, 60, 63) follow.

1. **`ApprovalSession` is undefined.** BD-0234's title names an "AP-HUMAN approval session (`ApprovalSession`)", but the plan defines only `ApprovalSessionRegion` (§29.10 region tree) and the `HumanApproval` release type; no `ApprovalSession` type or field list exists. BD-0234.3 defines it (HYPOTHESIS): human principal, authenticator receipt, DoA row reference, draft digest under review, minted token ids.
2. **BD-0235 "plants stale-epoch releases" vs "At R3 there are no delegation epochs".** The same acceptance says both. Interpreted (BD-0235, BD-0235.3) as releases carrying superseded DoA, route or nonce registry heads at R3; true delegation epochs are tested under standing caps in BD-0258.3.
3. **`monitor.observe` has no owner at M3.** §29.9 lists three intake commands from day one, but monitor evaluation exists only for standing delegation (WP-63). BD-0234.1 registers the command and refuses it until BD-0257.3 wires it (HYPOTHESIS).

## Other defects and ambiguities

- **GATE-AUTH-3 counting rule.** "≥ 95% of 200 sandbox runs" does not say how `NotRun` or never-detected runs count. BD-0326 / BD-0326.3 / BD-0259 use the conservative reading: denominator fixed at 200 by the roster; `NotRun` and not-detected runs count against (pass needs ≥ 190).
- **"Within one release cycle" (GATE-AUTH-2)** is undefined. BD-0326.2 reads it as: zero releases admitted between delivery of the trip input and suspension (HYPOTHESIS).
- **Sandbox world's process.** §14.5 says the feeds reach `frrd` (so `monitor.observe` can carry them), and §29.9 says `frr-release` links no kernel crate, but no section says where the Test Track sandbox world runs. BD-0257.4 places it in a separate registered sandbox-target service in the trusted simulation domain (HYPOTHESIS).
- **Missing-monitor refusal code.** The plan names no RC for constructing a delegation without its five monitors. Under CV-6, BD-0257.1 writes "refusal (code to be registered in `registries/refusals.toml` by BD-0014's process; HYPOTHESIS)". It notes RC-308 as the nearest existing meaning, because the T cell's `Requirements.live_monitors` is unmet. (This was RC-308 before CV-6.)
- **No e2e script for WP-42.** §44's list of eight e2e scripts has none at M2 for the new surfaces, although BD-0213 has user-visible effects. BD-0214.4 introduces `e2e/m2_surface_parity.sh` (name is a HYPOTHESIS).
- **GATE-ARENA-4 M2 and GATE-GYM-7 M2 batteries have no test bead.** BD-0214's acceptance covers neither the licence fixtures nor the §27.6 battery on the new surfaces. BD-0215 is therefore split so that BD-0215.1 and BD-0215.2 run them before BD-0215.3 files.
- **BD-0054 at M0 has no daemon.** "A retry returns the original receipt" cannot run through `frrd` at M0. BD-0054 proves it on an in-process reference `IdemStore` plus a conformance suite that BD-0164 adopts (HYPOTHESIS). PO-CAB-6 through the daemon stays with BD-0167.
- **Capability-status link.** BD-0056's acceptance says the log "lists present and missing capabilities", but no registry field names a verb's capability. BD-0052 adds a per-verb link to BD-0047's harness subjects (HYPOTHESIS).

## WP-24 findings (from the WP-24 helper, merged)

Plan lines are given in parentheses.
- **GATE-GYM-1 cites "robotics E-1…E-5 analogues" (16117), but the plan defines only E-4 (15658, 15810) and E-7 (15636).** As written, the gate cannot pass. BD-0134 fails closed with `Fail (analogue undefined)` until the INT owner files a re-scope event.
- **T-GYM-3's "five planted leaks (B3 §5)" are never listed (16045, 22220).** BD-0132 maps them to the ARH-11 to ARH-14 families plus the EV-032 reward sensor (HYPOTHESIS).
- **The four-yard Class I corridor world for T-GYM-1 has no producer (16041, 22222).** Without it GATE-GYM-CENSUS cannot be satisfied. A new WP-15 bead is proposed below.
- **BD-0126 is missing producer edges (22214).** BD-0097, BD-0096 and BD-0350 are needed (15378, 15390). The children add them; all three are M1 and acyclic.
- **BD-0128's "value from truth cash events" conflicts with §28.6 (16453),** where Gym has no cash source of its own. BD-0128 uses an evaluator-side `TruthCashIn` trait (HYPOTHESIS).
- **Specified too thinly to copy:**
  - the evaluator trace and scorecard fields (BD-0130);
  - constant-γ detection (BD-0128);
  - the FX-06 numbers (value 10, multiplier 0.99);
  - PO-GYM-11's numerical contract (f64 exp, 1×10⁻¹²);
  - the M1 belief estimator (BD-0127);
  - T-GYM-1's "aggregation into plan exceptions" and "economically material desk" (BD-0134).
  All are labelled HYPOTHESIS.
- **BD-0335 (M1) needs `RoleInstance` from `frr-agent-ref` (M2; 17941–17965).** It uses a test-local mirror of the §30.10 contract (HYPOTHESIS).
- **No gym Cab verb exists before BD-0164,** so the WP-24 task-bead e2e scripts are `artifact_step`-only, driven by `cargo test -p frr-gym --test e2e_native` (HYPOTHESIS).
- **The WP-24 row (21681) omits `registries/desks.toml` and `frr-gym::task`,** which §44.4 assigns to BD-0126.
- **The scale of PO-GYM-12's "10³ episodes" is ambiguous (16107).** BD-0133 runs at fixture scale; BD-0172 runs at company scale.
- **"301 desk not owned" never appears as "RC-301".** The beads write "code 301 (desk not owned, §31.7 3xx row)".
- **CV-6 refusals named without a code:**
  - a sealed world opened without its GATE-GEN-SEAL receipt (BD-0126, BD-0126.4);
  - an agent `TripPlanIssue` rejected by `frr-plan::check` (BD-0126.3);
  - a stale `RepairRef` on a newer brief (BD-0126.3, BD-0133);
  - a foreign belief cut (BD-0127);
  - a stale, forged or foreign delivery cursor (BD-0129).

## WP-25 and WP-47 findings (from the WP-25/WP-47 helper, merged)

- **TASK-REGIONAL-E2E has no world family (16788, 22444).** §14 defines only `gen:shortline`, `shortline-mini`, `shortline-mx`, `two-district`, `corridor-fallback`, `mine-rail` and `plan-parity-small`. BD-0267.2 cannot close, and BD-0227.2 records `NotApplicable` for this task.
- **Refusals the plan requires but gives no code for:**
  - PO-ARENA-8's incomplete compute ledger (16767, 16952);
  - the §28.8 sizing `Refused` for an infeasible design (16752);
  - an ambiguous or unregistered selection scope (16729; App. E.7 23388);
  - `eval.qualify` with an unresolved audit finding (16450).
  These and nine more are CV-6 items in BD-0135.2–.6, BD-0136, BD-0138.1, BD-0138.3, BD-0225, BD-0225.1, .3, .5, .6, BD-0267.1, BD-0276, BD-0276.1 and BD-0343. The helper's notes list all 13.
- **An unaffordable design maps to existing registry code 842** ("budget insufficient at the level"), as the nearest plan meaning (HYPOTHESIS). This reuses an existing code; it invents none (CV-6).
- **Codes 841, 842 and 845 appear only as bare numbers in the §31.7 8xx row (18281)**, so they are written as "registry code 84x".
- **The site of the provider-lane check at session start is unstated** (§28.10 against §35.2's gym ↛ arena rule). BD-0137 uses a sealed `LaneAdmission` token in `frr-core` (HYPOTHESIS).
- **Underspecified items:**
  - GATE-ARENA-2's "any family" at M1, read as the fixture families;
  - FX-10's numbers (illustrative values $500 and $300);
  - the files for the selection-family and task registries;
  - the campaign-close verb (§28.8 step 6, with no `eval` verb);
  - the construction of `adv-reselect/1`'s 20 noise variants;
  - the reference-ISA names for DR cases 2–3 (x86_64 and aarch64 used).
  All are labelled HYPOTHESIS.
- **The campaign summary path `docs/delivery/campaigns/<CampaignId>/summary.md` is a HYPOTHESIS outside CV-1 and CV-7.** No convention covers a closed campaign's summary.
- **The plan does not say who files GATE-PROGRAM-M3's candidate-receipt check key** (21542–21545).
- **Added edge:** BD-0276.1 → BD-0271 (`SL1-M1-CAND@1`). The plan has no seed edge for it; it is earlier-milestone and acyclic.

## Interpretations recorded

- BD-0234 wires `draft.submit` and `status`; `monitor.observe` is wired by BD-0257.3.
- BD-0225 "restates none of them": contract text owned by §28 is copied verbatim and marked as owned there, never redefined (self-containment rule wins over the literal wording).

## Conversion conventions applied (CONVENTIONS.md, 2026-11-28)

- **CV-1.** Every gate record in my files now uses `docs/delivery/gates/<GATE-ID>/<YYYY-MM-DD>-<check-key>.md`. Kill judgements and `NotApplicable` dispositions now go under `docs/delivery/events/`. Edited with Edit: BD-0123, BD-0124, BD-0125, BD-0236 (.md, .2, children), BD-0252 (.md, .1, .2, .3, children), BD-0254 and BD-0259. BD-0215.3 was written to CV-1.
- **CV-7.** Every PO receipt, e2e summary and evidence artifact in my files moved from `docs/delivery/M<n>/…` to `docs/delivery/receipts/<bead-key>/<YYYY-MM-DD>-<test-or-script>.json`. This covers BD-0055, BD-0056, BD-0214 and its children, BD-0215.1, BD-0215.2, BD-0235 and its children, BD-0236.1 (the signed red-team report and its digest receipt), BD-0251 and its children, BD-0253.4, BD-0258 and its children, BD-0326 and its children, and BD-0367. No `docs/delivery/M<n>/` path remains in the slice.
- **CV-2.** None of my files names an ADR number.
- **CV-3.** Exit codes already followed BD-0014's table. BD-0053 now cites CV-3.
- **CV-4.** Each script-owning E2E section now states 0/2/3: BD-0056, BD-0125, BD-0214.4, BD-0234.5, BD-0235.3, BD-0236.2, BD-0250.1, BD-0251.1, BD-0252.2, BD-0253.3, BD-0257.5, BD-0258.3, BD-0326.1.
- **CV-5.** None of my children files has an edge to BD-0048 or BD-0049. The seed edge BD-0056 → BD-0049 is the plan's own edge and is unchanged.
- **CV-6.** Refusals the plan names without a code now use the CV-6 phrase instead of a reused code:
  - BD-0234.1: `monitor.observe` before WP-63 (was RC-308).
  - BD-0257.1: missing monitor (was RC-308).
  - BD-0250.1 and BD-0252.2: ingress before GATE-SEC-1 (was RC-306).
  - BD-0251.1 step 4b: permitted-closure export (was "RC-302 or RC-303"; step 4 keeps RC-303 for a true cross-company plant).
  - BD-0251.1 step 6: unadmitted dialect (had exit 3 with no code).
  - BD-0053: internal fault (exit 8 via the 5xx family).
  - BD-0056 step 6: `doctor apply` with a wrong digest.
  - BD-0214.3: foreign cursor.

## HYPOTHESIS labels introduced

- BD-0234.1: `monitor.observe` refusal until WP-63, with its code left to BD-0014's process.
- BD-0234.3: `ApprovalSession` fields.
- BD-0257.1: missing-monitor refusal code (CV-6).
- BD-0257.4: sandbox world process.
- BD-0326, .2 and .3: the release-cycle definition and the 95% counting rule.
- BD-0250.1: closed-ingress refusal code (CV-6).
- BD-0250.4: `HoldoutReservation` names.
- BD-0252.1: the reviewer-independence reading for GATE-SEC-1.
- BD-0251.1: permitted-closure and unadmitted-dialect refusal codes (CV-6).
- BD-0052: per-verb capability link.
- BD-0053: internal-fault refusal code (CV-6).
- BD-0054: `IdemStore`, `KeyScope` and `Resolution` names, and the M0 reference-store reading.
- BD-0056: wrong-digest `doctor apply` refusal code (CV-6).
- BD-0214.3: foreign-cursor refusal code (CV-6).
- BD-0214.4: the `e2e/m2_surface_parity.sh` name.

## Proposed missing beads and edges

- **New bead (WP-15, M1):** a four-yard Class I corridor world instance of the generated family (BD-0328), sealed by BD-0330 or by its own receipt, as T-GYM-1's world. It is the producer for BD-0134 (from the WP-24 helper).
- **Plan correction:** define or withdraw the robotics E-1, E-2, E-3 and E-5 analogues in GATE-GYM-1.
- **Proposed edges:**
  - BD-0132 ← BD-0127;
  - BD-0134 ← BD-0272;
  - BD-0130 ← BD-0128;
  - the BD-0126 children edges to BD-0096, BD-0097 and BD-0350, which are already in BD-0126.children.json.
- **e2e edges to BD-0048 and BD-0049** are left to the operator's batch (CV-5).
- **A §14 regional world family** (for example `gen:regional/v1`) with its seal and hazard card. It is the producer for BD-0267.2 (from the WP-25/WP-47 helper).
- **A BD-0014-process bead to register the CV-6 refusals.** Codes for WP-24 and WP-25 at M1, and for WP-47 at M3.
- **TASK-REGIONAL-E2E readiness and campaign at M4.** This is the §30.12 row "It scales to a regional railroad" (18040), which no bead produces.
- **An evaluator-host crate or module** to persist the qualification ledger (BD-0225.2). No §35 crate or WP owns one.

## Explained warnings

None. The final checker run gives 0 errors and 0 warnings for the slice.
- Earlier warnings were fixed in place:
  - "RC-301" became "code 301 (desk not owned, §31.7 3xx row)";
  - "RC-842" became "registry code 842".
- Title-length errors were fixed on BD-0234.4, BD-0135.2, BD-0135.3 and BD-0276.2.

## Self-containment pass

Children that pointed to a parent for a PO statement, gate owner row or type now carry the verbatim text:
- BD-0235.3, BD-0236.2, BD-0250.2, BD-0251.1–.4, BD-0252.2–.3, BD-0253.4, BD-0257.1, BD-0258.1–.4 and BD-0326.2 (mine);
- the WP-25/WP-47 children, which their helper fixed: BD-0138.1–.3, BD-0226.1, .3, .4, BD-0227.1, .2, .4, BD-0267.1, .3 and BD-0276.1.

What remains not self-contained, by design: four children that cite steps of their parent's `e2e/m1_gym_dp_lifecycle.sh` instead of owning a script (BD-0126.1–.4), and items that wait on a world family the plan does not define (BD-0267.2, regional readiness).
