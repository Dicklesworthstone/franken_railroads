# Slice C-waybill — notes for the operator

Slice: 34 beads in WP-02, WP-06, WP-07, WP-30, WP-44 and WP-56. These notes record the plan defects found, the beads that look missing (proposals only), every HYPOTHESIS label and the checker warnings. No bead was created for any of them.

## 1. Plan defects

1. **KILL-SRC-1 and KILL-SRC-2 have no evaluating bead.**
   - The §40.3 register rows (plan lines 20896–20897) give the filer as "—" and the kind as INT. Both kills are "Standing; event-triggered".
   - KILL-SRC-1: three consecutive missing ATTRAPI reference months (SRC-MX-003).
   - KILL-SRC-2: semantic-drift false-alarm rate, typed through `SemanticReview`.
   - No bead judges either trigger or records it as fired or not fired, although §44.4 rule 22 requires that.
   - BD-0072 and BD-0074 record the inputs (the drift battery and `SemanticReview`) as context only.
2. **The BD-0220 acceptance is truncated in the seed.**
   - Plan row 22360 contains raw `|` characters inside `P(high | long)`, `g(long | low)` and `P(high | present)`, so the markdown table splits the cell. The seed acceptance stops at "P(high".
   - BD-0220.md carries the full text, read from the plan line. The same pattern could truncate other rows that hold conditional-probability notation.
3. **BD-0269 (GATE-SRC-MIRROR) has a schedule conflict.**
   - It is due at M0 + 1 month but depends on BD-0073, which is M1 and sits after BD-0044 and BD-0046.
   - Either the due date or the dependency is wrong.
4. **BD-0034 has no edge to BD-0036 or BD-0290,** although its E-SRC step 1 (the offline rebuild) reads both.
5. **The `Licence` enum has no CC0 variant,** but the current SRC-US-016 (Iowa DOT Rail Lines) service is CC0 1.0, and the `CcBy4` comment still names Iowa DOT.
   - BD-0025 proposes `Licence::Cc0` (Open lane) before the freeze, as HYPOTHESIS. BD-0026 and BD-0028 carry the gap.
6. **The "M0 set" is referenced (PO-SRC-1, PO-SRC-4, BD-0029) but never enumerated.**
   - BD-0026 defines it, as HYPOTHESIS: the Week-0 targets plus every source a WP-07 parser reads at M0.
7. **No plan bead is named as the producer of the RolePlan v1 content,** although GATE-SRC-HOLDOUT requires it.
   - BD-0027 commits it, as HYPOTHESIS.
8. **BD-0010's e2e script uses the shared runner and validator (BD-0048, BD-0049), but there is no edge to them.**
   - The runner may land after Week 0. BD-0010 uses a minimal runner that emits the same records and reruns on the shared runner later, as HYPOTHESIS.
9. **Waybill has no refusal code for a lost content-addressed-store write.** BD-0073 uses exit 6 (conflict) as HYPOTHESIS.
10. **BD-0245 depends on BD-0238 (GATE-NET-OSM, GATE-NET-IDENT, KILL-NET-3) without a stated reason.**
    - Inferred reason: the OSM audit and the identification classes scope which attributes and lanes the head-to-head may claim.
11. **The GATE-INF-RULES owner row omits PO-INF-3 (M1 part), PO-INF-8 (M1 part) and PO-INF-12,** which BD-0162 proves at M1.
    - BD-0163 cites them as context only. This may be intended, but it is not stated.
12. **App. J and §11 spell SRC-US-044…048 only inside ranges** ("SRC-US-043 … SRC-US-052", "SRC-US-043…049"). See §4.

## 2. Beads that look missing (proposals only)

- **WP-06 standing-kill evaluator:**
  - judges KILL-SRC-1 and KILL-SRC-2 against their owner triggers at each milestone exit, and on event;
  - records each as fired or not fired, with the `SemanticReview` tallies and the ATTRAPI month ledger.
- **RolePlan v1 commit:** a WP-02 or WP-06 task that commits the per-source role assignment, if BD-0027 is not meant to own it.
- **Edges, not beads:**
  - BD-0034 ← BD-0036 and BD-0034 ← BD-0290;
  - BD-0010 ← BD-0048 and BD-0010 ← BD-0049;
  - either move BD-0269 to M1 or drop its BD-0073 edge.

## 3. HYPOTHESIS labels (places where the plan is silent)

**Exit codes (§31.6 classes chosen by me):**
- 8, verification failure, for:
  - an e2e runner failure;
  - BD-0310's differing stub;
  - BD-0245's harness mutants.
- 7, safety or authz:
  - BD-0162's red-team requests;
  - BD-0306's sealed-read refusal.
- 6, conflict: BD-0073's lost CAS write.
- 3, domain refusal: BD-0307's Val-H2H fit refusal.

**Paths and commands (invented names):**
- The gate-record path `docs/delivery/<GATE>.md`.
- `week0_inventory.toml` and `week0_manifest.jsonl`.
- The `frr-archive` module name.
- Every `e2e/*.sh` script name.
- CLI subcommands:
  - `frr src …`
  - `frr infer …`
  - `frr infer fit`
  - `frr eval h2h`
  - `frr label naip`
  - `frr regime resolve`

**Interpretations and design defaults:**
- **PO-SRC-12 "M0 contract scope":** read as the parser contracts for the M0 sources only.
- **NCDOT and WSDOT terms:** these keep the T-NET-2 references Quarantined or Private until the terms are read.
- **Column names:** the FAF6, PUWS and NARN-node column names in the parser fixtures. They are read from the dataset metadata at implementation (BD-0032.7, BD-0361.2).
- **Zone crosswalk (BD-0361.3):** a minimal area- or population-weighted `Modeled` allocation method, with its uncertainty, because the method card does not exist yet.
- **Iowa 0.4% ambiguity baseline (BD-0027):** measured under the earlier ambiguity rule. It is re-measured before the T-NET-2 manifest freezes and is expected to be ≥ 0.4%.
- **BD-0307.2:** the coupling priors (u, h_c, h_f, ρ_v, σ_cap) stay at their registered values for M4 and are not refitted.
- **BD-0245.1's planted-case numbers:**
  - inputs: n = 10, [L, U] = [−1, 1], a = 0.025;
  - result: a penalty of 0.859, so a gain of 0.15 has a lower bound of −0.709;
  - the equal α split across selectable scopes.

**Edges added beyond the seed (child level only):**
- BD-0161.2 ← BD-0087 and BD-0088;
- BD-0162.5 ← BD-0337;
- BD-0362.2 ← BD-0142.

## 4. Checker warnings explained

- **`BD-0009.md: ID not in plan: SRC-US-044` through `SRC-US-048` (5 WARNs).**
  - These are valid App. J IDs: plan line 23880 lists "SRC-US-043 … SRC-US-049" and spells each member as "-044 `2wy9-nmz4` train speeds" and so on.
  - The §11 tables use the ranges "SRC-US-043 … SRC-US-052" (lines 3056 and 2978).
  - The checker's ID scan does not expand ranges.
  - BD-0009 names each mirror individually because the brief requires every SRC-* ID with its publisher, licence and receipt fields.
- No other warnings remain.
