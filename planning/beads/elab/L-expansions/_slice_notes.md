# Slice L-expansions — notes

Slice: WP-66 (M3–M4 deep-review expansions) and WP-67 (M5–M6), 38 outline beads.

## Plan defects

### Industrial scenario contract (BD-0354…0356, BD-0402)
- D-IND-1. Cross-firm reads by an adapter have no refusal code.
  - §34.5 says such a read "is refused" but names no code.
  - The gym's cross-company wall, RC-303, is the nearest registered code.
  - BD-0354.4 uses RC-303 as HYPOTHESIS.
- D-IND-2. Two kinds of refusal have no registered RC:
  - the quality law's refusal ("an additive law applied to a non-additive attribute is refused");
  - the structural contract refusals.

  They stay typed refusal variants until §31 registers them.
- D-IND-3. Two statements of the mass identity disagree in their terms.
  - BD-0402's acceptance: "loaded = received + recorded transit loss + inventory change". This omits in-transit mass.
  - The §14 card: "mass loaded at the mine equals mass unloaded at the terminal plus mass in transit and in stockpiles". This omits the recorded transit loss.
  - BD-0402 states both and treats them as one identity: in-transit and stockpile mass are the inventory change, and the transit loss is the measured loss under the interface rule.
- D-IND-4. No Cab verb exists for running a joint study or for admitting an industrial adapter. The e2e scripts for this lane therefore use runner `artifact_step` records.

### Reliability products and inverse design (BD-0404, BD-0385…0387, BD-0394, BD-0395)
- D-REL-1. BD-0404's acceptance has the checker sum "per bottleneck resource, direction and interval", but:
  - `ResourceClaim` has no direction field;
  - `CapacityReservation.claims` carries no quantity.

  BD-0404 encodes direction in a directional `ResourceRef` and defaults the quantity to one slot (both HYPOTHESIS).
- D-REL-2. "Profitable" in KILL-ECON-4 has no stated noise rule. BD-0385.3 uses §28.6's paired-noise convention (h = 1.96·s_Δ/√n) as HYPOTHESIS.
- D-REL-3. The G-ECON-11 refusal ("refuse the offer or the price") has no RC number. The e2e step records the refusal under whatever code §31 assigns.
- D-REL-4. KILL-CAP-3's "two larger synthetic cases" have no size and no named generator.

### Mechanism interventions, attribution and explanations (BD-0382, BD-0389…0393)
- D-A03-1. Missing producer: no plan task bead builds the §28.4 `RegretAttribution` emitter. BD-0390 is a test bead ("Proves PO-ARENA-12"), and BD-0391 is a gate. BD-0390.1 builds the emitter as a child.
- D-A03-2. Missing producer: KILL-DEC-2 is judged on "two placebo-controlled panel reviews" for each half, but no bead runs them. BD-0375.1 runs the atlas reviews and BD-0393.1 the explanation reviews.
- D-A03-3. KILL-ARENA-ATTRIB's "after one revision" and KILL-GYM-ACTIVE's "after one discovery-only revision" are undefined for those lanes. The plan defines a discovery-only revision only for KILL-AGENT-PLANEX: one threshold revision followed by a fresh holdout. BD-0391 and BD-0388 adopt that reading as HYPOTHESIS.
- D-A03-4. GATE-ARENA-5 needs GATE-DEC-5 "on the same `AttributionBasis`", but no record field carries that basis digest between them. BD-0393.2 records it, and BD-0391 must match it.
- D-A03-5. An actor's request for an evaluator-only explanation has no assigned refusal code. RC-302 (access-class breach) is the nearest code (HYPOTHESIS).

### Choose how to learn (BD-0378, BD-0379, BD-0388)
- D-GYM-1. KILL-GYM-ACTIVE compares robust previews against "their particle-law equivalent", which is not defined. BD-0388.2 defines it as the same DP previewed under one `ProbabilisticLaw` at the same K (HYPOTHESIS).
- D-GYM-2. A desk that proposes a measurement kind its registry row does not list has no refusal code. RC-323 covers only a missing permission.
- D-GYM-3. BD-0378's seed row does not list BD-0379 or BD-0378 as upstream of one another, but both feed GATE-GYM-8. Valuing a measurement on a `SupportSet` cut (BD-0379) uses BD-0378's object without a bead edge. It works only because both are M4 and BD-0388 depends on both.

### Suitability, study design and M6 kills (BD-0380, BD-0381, BD-0383, BD-0396…0398, BD-0403)
- D-OP-1. Two suitability refusals have no assigned refusal code:
  - "a configuration claimed without an installation fact is refused" (BD-0380);
  - an assignment without a passing `EquipmentSuitability` (BD-0381).
- D-OP-2. KILL-PLAN-SUIT needs failures "on two independent families", but GATE-PLAN-6 (BD-0396) runs one family and no bead runs the second. BD-0403.1 runs the second. The plan does not define family independence.
- D-OP-3. KILL-MAT-6 needs "one registered re-attempt", but no bead runs it; BD-0403.2 does. If A-MAT-7 fails, no family is eligible, and "no gain on any eligible family" holds vacuously. The plan does not say whether the kill then fires or whether GATE-MAT-5's "not run" is final.
- D-OP-4. GATE-PLAN-6 does not say how to score a car-type-only plan that assigns an unsuitable car. BD-0396.1 scores it as an unfilled order (HYPOTHESIS).
- D-OP-5. The plan names no crate for `StudyPlan`. BD-0383 assumes Rail Mill's `frr-fatigue` (HYPOTHESIS).

### TF-E adversary (BD-0384, BD-0399…0401)
- D-TFE-1. Missing producer: no plan task bead builds the Arena-side RC-852 roster check (discovery exposure and lineage closure). BD-0400 is a test bead; BD-0400.1 builds the check.
- D-TFE-2. "Lineage descendant" of a mechanism and KILL-GEN-3's "differs from a parameter variant or reseed" are not operationalized. BD-0400.1 and BD-0401.2 use digest-based definitions (HYPOTHESIS).
- D-TFE-3. §14.4 lists GATE-GEN-SHORTLINE as a prerequisite of TF-E, but no TF-E bead depends on its bead.
- D-TFE-4. GATE-GEN-ADVERSARY is scoped "for each policy qualification that claims robustness to missing mechanisms". If none exists by M5, the gate has no target. BD-0401 then targets the M5 operating policies (HYPOTHESIS).

### NS-11 (BD-0370…0373)
- D-NS-1. NS-11's capital control (suite case 12, BD-0338) is not a direct producer of BD-0370. It is reached only through BD-0224.
- D-NS-2. Two NS-11 terms are undefined:
  - "Fresh agent" (GATE-HARN-8). BD-0371 and BD-0373 define it as a new session with no project memory, holding only the binary and the bundle (HYPOTHESIS).
  - "Nearest witnessed `FlipBoundary`". It is taken to mean the boundary whose `FlipWitness` replay reproduces the flip.
- D-NS-3. No `frr ns11` verbs exist in the Cab registry. The verb names in BD-0370.1 and BD-0370.2 are HYPOTHESIS.

## Proposed missing beads (proposal only)
- P-1. A §31 registry bead, or an amendment to the Cab registry bead, that assigns RC numbers to these refusals:
  - the industrial-contract admission refusals;
  - G-ECON-11's offer refusal;
  - the two suitability refusals (D-OP-1);
  - the unlisted measurement kind (D-GYM-2);
  - an unordered telescoping request (BD-0392.2);
  - the `StudyPlan` read-set and draft refusals (BD-0383.3).
- P-2. A task bead for the `RegretAttribution` emitter, upstream of BD-0390 (now BD-0390.1).
- P-3. A panel-review producer bead per KILL-DEC-2 half (now BD-0375.1 and BD-0393.1).
- P-4. A task bead for Arena's RC-852 roster check, upstream of BD-0400 (now BD-0400.1).
- P-5. A bead edge from TF-E to GATE-GEN-SHORTLINE's bead (D-TFE-3).

## HYPOTHESIS labels added because the plan is silent
- BD-0354 and BD-0354.4: RC-303 for adapter cross-firm reads; the refusal codes for structural and law refusals.
- BD-0354.2: whether curtailed production is lost or deferred (a card parameter).
- BD-0355.1: 10,000 generated event sequences per adapter.
- All gate beads: the gate-record path `docs/delivery/gates/<GATE-ID>.md`.
- BD-0402 and BD-0402.2: a 1,000-address sweep; RC-840 as the refusal for a sealed run without the card's receipt.
- BD-0404.1: a directional `ResourceRef`; one slot per reserved claim.
- BD-0404.2: "declared disruption cases" are read from the shared scenario set.
- BD-0385.2: λ and α are declared per card through `why_lambda`.
- BD-0385.3: the profitability noise rule; the number of sealed worlds.
- BD-0386: 200 enumerator instances of 1–3 reservations on a unit-capacity bottleneck over 5 scenarios.
- BD-0394.2: the Cab verb for capital studies.
- BD-0394.3: about 10–12 moves in each larger synthetic case.
- BD-0375.1 and BD-0393.1: at least three panelists per review; protocol choices recorded in the pre-registration. An unavailable panel leaves a half unjudged, neither fired nor passed.
- BD-0391 and BD-0388: the meaning of "one (discovery-only) revision".
- BD-0392.2: the refusal code for an unordered telescoping request; the actor-cut scenario details.
- BD-0379.1: the refusal code for a desk proposing an unlisted kind.
- BD-0388.1: at least 200 paired worlds; the policy's solver budget.
- BD-0388.2: the definition of "particle-law equivalent".
- BD-0380 and BD-0381: the refusal codes for an uninstalled configuration and an unwitnessed assignment.
- BD-0396.1: at least 100 paired worlds; unsuitable car-type-only assignments scored as unfilled orders.
- BD-0403: family independence; "gain" for KILL-MAT-6; the vacuous case when no family is eligible.
- BD-0383: the `StudyPlan` crate placement; refusal codes at BD-0383.3's steps 4–5.
- BD-0384: the rehearsal budget values; the scope of the mechanism grammar.
- BD-0400.1: the lineage operationalization.
- BD-0401: the novelty operationalization; the campaign targets when no qualification claims robustness.
- BD-0370 to BD-0373: `frr ns11` verb names; the fresh-agent definition; the replay cost in core-seconds (MF-4).
