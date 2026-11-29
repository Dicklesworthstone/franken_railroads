# Validation: PLAN_round1.md → PLAN_round2.md

Lines 15786 → 17470; ndiff +2398 / −714; overall churn 19.7%

| Section | prev | curr | +add | −del | churn |
|---|---:|---:|---:|---:|---:|
| # COMPREHENSIVE PLAN FOR FRANKEN_RAILROADS | 46 | 48 | 4 | 2 | 13% |
| # PART 0 — DOCUMENT CONTROL | 401 | 429 | 35 | 7 | 10% |
| # PART I — THESIS | 2 | 2 | 0 | 0 | 0% |
| ## 1. What freight-railroad software gets wrong, and what FrankenRailroads is | 268 | 289 | 27 | 6 | 12% |
| ## 2. Bets, each with its falsifier | 33 | 47 | 19 | 5 | 73% |
| ## 3. Readers and their questions | 24 | 28 | 4 | 0 | 17% |
| ## 4. Goals, non-goals and anti-goals | 74 | 74 | 0 | 0 | 0% |
| ## 5. North-Star scenarios (before → after; TARGETs) | 227 | 254 | 46 | 19 | 29% |
| # PART II — THE EPISTEMIC CORE (Gauge) | 2 | 2 | 0 | 0 | 0% |
| ## 6. Gauge: the semantic truth model | 179 | 204 | 30 | 5 | 20% |
| ## 7. Gauge: evidence classes, knowledge states and the no-laundering rules | 128 | 130 | 3 | 1 | 3% |
| ## 8. Gauge: the universal Claim | 218 | 322 | 119 | 15 | 61% |
| ## 9. Gauge: known knowns, known unknowns, unknown unknowns | 88 | 92 | 7 | 3 | 11% |
| ## 10. Gauge: the forecast and calibration ledger, and surprise | 139 | 166 | 35 | 8 | 31% |
| # PART III — THE RAILROAD, END TO END | 46 | 46 | 0 | 0 | 0% |
| ## 11. Waybill: the source registry, provenance and licence lanes (`frr-src`, `f | 496 | 521 | 36 | 11 | 9% |
| ## 12. Roadbed: the network and rights twin (`frr-net`, `frr-net-sa`) | 583 | 647 | 89 | 25 | 20% |
| ## 13. Fieldbook: hidden-infrastructure inference (`frr-infer`) | 355 | 385 | 62 | 32 | 26% |
| ## 14. Test Track: sealed synthetic railroads | 509 | 533 | 36 | 12 | 9% |
| ## 15. Train Sheet: the simulation kernel | 1091 | 1204 | 154 | 41 | 18% |
| ## 16. Trip Plan: the operating plan (`frr-plan`) | 390 | 450 | 81 | 21 | 26% |
| ## 17. Hump: yards and terminals (`frr-yard`) | 266 | 370 | 128 | 24 | 57% |
| ## 18. Section Gang: assets, degradation, inspection and maintenance | 537 | 549 | 24 | 12 | 7% |
| ## 19. Rail Mill: materials, physics generators and the frankensim rail-v1 exten | 377 | 394 | 22 | 5 | 7% |
| ## 20. Extra Board: crews, hours of service and workforce (`frr-crew`) | 330 | 372 | 54 | 12 | 20% |
| ## 21. Yard Check: calibration, identifiability and the truth signal | 723 | 747 | 49 | 25 | 10% |
| ## 22. Tariff: commercial — demand, pricing, cost and interchange | 514 | 526 | 21 | 9 | 6% |
| ## 23. Paymaster: accounting through franken_accounting, the truth ledger and th | 470 | 645 | 206 | 31 | 50% |
| ## 24. Train Order: DecisionCards, the value of sample information and the scena | 266 | 309 | 59 | 16 | 28% |
| ## 25. AFE: the capital program as a set function | 328 | 352 | 39 | 15 | 16% |
| ## 26. Rule Book: regulation and operating rules as versioned data, compliance s | 332 | 453 | 159 | 38 | 59% |
| # PART IV — THE GYM AND THE AGENT (Roundhouse, Interlocking, Dispatcher, Cab) | 46 | 46 | 0 | 0 | 0% |
| ## 27. Roundhouse I: the environment (`frr-gym`, `frr-belief`) | 547 | 620 | 105 | 32 | 25% |
| ## 28. Roundhouse II: scoring, anti-reward-hacking and qualification (`frr-arena | 481 | 581 | 118 | 18 | 28% |
| ## 29. Interlocking: authority, effect classes and the ladder (`frr-authz`, `frr | 482 | 512 | 46 | 16 | 13% |
| ## 30. Dispatcher: the reference company agent (`frr-agent-ref`) | 325 | 342 | 29 | 12 | 13% |
| ## 31. Cab: surfaces and agent ergonomics (`frr-verbs`, `frr-cli` `frr`, `frr-da | 337 | 366 | 38 | 9 | 14% |
| # PART V — SUBSTRATE, SUITE AND ENGINEERING | 2 | 2 | 0 | 0 | 0% |
| ## 32. Units, money, time and coordinate reference systems | 233 | 303 | 71 | 1 | 31% |
| ## 33. Ballast: the runtime | 154 | 158 | 7 | 3 | 6% |
| ## 34. Suite consumption: what FrankenRailroads takes from its siblings, and how | 102 | 102 | 2 | 2 | 4% |
| ## 35. Workspace, crate map and budgets | 139 | 152 | 27 | 14 | 29% |
| ## 36. Numerics posture and determinism | 104 | 104 | 2 | 2 | 4% |
| ## 37. Security, confidentiality, safety and the exclusions | 97 | 97 | 1 | 1 | 2% |
| ## 38. Industry interoperability inside a closed universe | 88 | 89 | 1 | 0 | 1% |
| # PART VI — VERIFICATION, GATES, RISKS AND OPEN QUESTIONS | 8 | 8 | 0 | 0 | 0% |
| ## 39. Geometry Car: verification (`frr-harness`, `frr-bench`) | 242 | 246 | 5 | 1 | 2% |
| ## 40. The gate register | 470 | 499 | 57 | 28 | 18% |
| ## 41. Risks and the pre-mortem | 69 | 69 | 0 | 0 | 0% |
| ## 42. Open questions and the decision rule | 231 | 231 | 1 | 1 | 1% |
| # PART VII — DELIVERY | 4 | 4 | 0 | 0 | 0% |
| ## 43. Milestones M0–M6 (and Week 0, and the partner branch M-P) | 255 | 255 | 13 | 13 | 10% |
| ## 44. Work packages | 153 | 166 | 52 | 39 | 59% |
| ## 45. Seed beads | 368 | 403 | 109 | 74 | 50% |
| # APPENDICES | 2 | 2 | 0 | 0 | 0% |
| ## Appendix A · Glossary | 243 | 245 | 10 | 8 | 7% |
| ## Appendix B · Brenner verdict register and ID crosswalk | 177 | 177 | 2 | 2 | 2% |
| ## Appendix C · Idea-wizard: 30 → 5 → 15 | 46 | 46 | 1 | 1 | 4% |
| ## Appendix D · EV matrices and the galaxy-brain card index | 108 | 108 | 0 | 0 | 0% |
| ## Appendix E · Mathematics compendium | 198 | 206 | 27 | 19 | 23% |
| ## Appendix F · Upstream asks | 65 | 65 | 1 | 1 | 3% |
| ## Appendix G · Evidence register index | 69 | 69 | 0 | 0 | 0% |
| ## Appendix H · Fold-ins from the Brenner adjudication and the MOR audit | 167 | 167 | 2 | 2 | 2% |
| ## Appendix I · The deep research corpus | 54 | 54 | 1 | 1 | 4% |
| ## Appendix J · The free public data catalog (US, Canada, Mexico) | 237 | 246 | 21 | 12 | 14% |
| ## Appendix K · Process record | 41 | 42 | 3 | 2 | 12% |
| ## Appendix L · Binding rulings register (MF and ID) | 0 | 98 | 98 | 0 | 9800% |

## IDs lost (0)
none

## IDs new (16)
BD-0267, BD-0268, BD-0269, F-LIN-7, ID-54, ID-55, ID-56, ID-57, SRC-CA-020, SRC-CA-021, SRC-CA-022, SRC-MX-011, SRC-US-090, SRC-US-091, SRC-US-092, SRC-US-093

## MULTI-DEF candidates outside registers (4)
- F-02: ['## 28.', '## 30.']
- F-03: ['## 28.', '## 30.']
- KILL-PHYS-GYM: ['## 18.', '## 19.']
- T-ECON-13: ['## 22.', '## 26.']

## Sections >20 lines with no evidence label (0)
none

## 'reconcil*' lines needing manual ID-40 check (24)
- L6761: | PO-MOW-4 | **DESIGN** A partial job replay emits the same eligible condition changes and detailed cost identities. Reconcile totals through CF-06 after an int
- L6772: | GATE-MOW-3 | **DESIGN** Reconcile detailed work events to Paymaster's summary replay, and preserve the provenance and outcomes of interrupted, resumed and com
- L7854: | YF1 Linear balance fit (was R1 "Linear reconciliation"; briefly F1) | Fit extensive quantities to identities with weighted constraints, nonnegativity, and exp
- L8143: **DESIGN** · Adapt Touchstone's `ReconciliationCertificate` and InvestigationCase workflow (mining §20.5–20.11,
- L8144: lines 4057–4207), with one stated deviation. Touchstone calls agreement with mined reality "reconciliation". Rail has no
- L8404: pub urcs_view: Option<UrcsView>,           // side view only; shown on the reconciliation line
- L8409: **Why separate types instead of a `level` field and a runtime check.** B5 §9.5 proposed a `CostModelLevel` field plus guards. A field can be ignored by a carele
- L8430: - **Escalation.** An unknown resource load, a reachable threshold crossing or a query outside the audited scope escalates to C3 or to an admitted DR-5 bound. St
- L8455: #### 22.4.4 The reconciliation line
- L8705: | Out | §24 Train Order | `DecisionCost`, contribution ladders, reconciliation lines, demand ranges and equilibrium status |
- L8709: | Out | §31 Cab | Proposed verbs `frr econ cost`, `frr econ quote`, `frr econ reconcile`, `frr demand fit`, `frr prospect` (names owned by the §31 verb registry
- L9536: pub reconciliation: Option<ReconciliationLine>,      // §22.4: decision cost vs certified actual vs URCS view
- L9691: | In | §22 Tariff | Decision costs by level, C3 surfaces, reconciliation lines, demand ranges and equilibrium status |
- L13513: | KILL-RT-2 | A writer cannot prove its committed prefix or a commitment has an ambiguous outcome. | Freeze that scope's writes. Serve verified reads and reconc
- L13950: **DESIGN.** Authorize through §29's effect matrix before reserving or dispatching real effects. Use first-party macaroons bound to principal, audience, scope, m
- L14091: reconciliation.
- L14109: support × vintage × evidence role (CF-05). They are never called reconciliation. The claim lint GATE-EPI-7 enforces this.
- L14114: **Why (DESIGN).** Mining's Touchstone used "reconciliation" for agreement with mined reality (mining:7177). Rail has no such
- L14115: record on public data: a public holdout is a different estimand with its own support, and calling it reconciliation would let a
- L14161: | 6 Gauge labels | Outputs are typed `Claim` with an evidence role; NL checks (PO-EPI-5) and the claim lint (GATE-EPI-7) pass | A raw number on a substantive ou
- L14397: pub enum CheckKind { KnownAnswer, Parity, Holdout, Prospective, Reconciliation, Performance, Integrity, DecisionEvidence }
- L16934: | R003 | Claim-type discipline, per-principal availability, imputed and synthetic tracking before the freeze; "reconciled" lint (DOMINANT) | Partly (D1:408–418,
- L17425: | ID-16 | Refusal-code ranges (D8 vs D5) | Families: 1xx protocol, 2xx evidence and source, 3xx authority and capability, 4xx actor-visible safety and legality 
- L17439: | ID-30 | Kernel refusal codes (D5: RC-701…706, 521…524, 608, 241, 131, 132) vs D8's mapping | Apply the ID-16 families. D10a reconciles to one table in §31 (th
