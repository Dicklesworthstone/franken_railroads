# Validation: PLAN_round0.md → PLAN_round1.md

Lines 14792 → 15786; ndiff +2623 / −1629; overall churn 28.7%

| Section | prev | curr | +add | −del | churn |
|---|---:|---:|---:|---:|---:|
| # COMPREHENSIVE PLAN FOR FRANKEN_RAILROADS | 46 | 46 | 1 | 1 | 4% |
| # PART 0 — DOCUMENT CONTROL | 376 | 401 | 50 | 25 | 20% |
| # PART I — THESIS | 2 | 2 | 0 | 0 | 0% |
| ## 1. What freight-railroad software gets wrong, and what FrankenRailroads is | 251 | 268 | 32 | 15 | 19% |
| ## 2. Bets, each with its falsifier | 32 | 33 | 15 | 14 | 91% |
| ## 3. Readers and their questions | 24 | 24 | 0 | 0 | 0% |
| ## 4. Goals, non-goals and anti-goals | 74 | 74 | 7 | 7 | 19% |
| ## 5. North-Star scenarios (before → after; TARGETs) | 172 | 227 | 109 | 54 | 95% |
| # PART II — THE EPISTEMIC CORE (Gauge) | 2 | 2 | 0 | 0 | 0% |
| ## 6. Gauge: the semantic truth model | 156 | 179 | 29 | 6 | 22% |
| ## 7. Gauge: evidence classes, knowledge states and the no-laundering rules | 114 | 128 | 19 | 5 | 21% |
| ## 8. Gauge: the universal Claim | 188 | 218 | 42 | 12 | 29% |
| ## 9. Gauge: known knowns, known unknowns, unknown unknowns | 86 | 88 | 4 | 2 | 7% |
| ## 10. Gauge: the forecast and calibration ledger, and surprise | 126 | 139 | 24 | 11 | 28% |
| # PART III — THE RAILROAD, END TO END | 46 | 46 | 4 | 4 | 17% |
| ## 11. Waybill: the source registry, provenance and licence lanes (`frr-src`, `f | 452 | 496 | 105 | 61 | 37% |
| ## 12. Roadbed: the network and rights twin (`frr-net`, `frr-net-sa`) | 532 | 583 | 147 | 96 | 46% |
| ## 13. Fieldbook: hidden-infrastructure inference (`frr-infer`) | 344 | 355 | 64 | 53 | 34% |
| ## 14. Test Track: sealed synthetic railroads | 475 | 509 | 65 | 31 | 20% |
| ## 15. Train Sheet: the simulation kernel | 1030 | 1091 | 192 | 131 | 31% |
| ## 16. Trip Plan: the operating plan (`frr-plan`) | 357 | 390 | 70 | 37 | 30% |
| ## 17. Hump: yards and terminals (`frr-yard`) | 247 | 266 | 59 | 40 | 40% |
| ## 18. Section Gang: assets, degradation, inspection and maintenance | 525 | 537 | 27 | 15 | 8% |
| ## 19. Rail Mill: materials, physics generators and the frankensim rail-v1 exten | 369 | 377 | 21 | 13 | 9% |
| ## 20. Extra Board: crews, hours of service and workforce (`frr-crew`) | 296 | 330 | 76 | 42 | 40% |
| ## 21. Yard Check: calibration, identifiability and the truth signal | 646 | 723 | 144 | 67 | 33% |
| ## 22. Tariff: commercial — demand, pricing, cost and interchange | 477 | 514 | 119 | 82 | 42% |
| ## 23. Paymaster: accounting through franken_accounting, the truth ledger and th | 438 | 470 | 94 | 62 | 36% |
| ## 24. Train Order: DecisionCards, the value of sample information and the scena | 251 | 266 | 56 | 41 | 39% |
| ## 25. AFE: the capital program as a set function | 300 | 328 | 67 | 39 | 35% |
| ## 26. Rule Book: regulation and operating rules as versioned data, compliance s | 298 | 332 | 103 | 69 | 58% |
| # PART IV — THE GYM AND THE AGENT (Roundhouse, Interlocking, Dispatcher, Cab) | 46 | 46 | 0 | 0 | 0% |
| ## 27. Roundhouse I: the environment (`frr-gym`, `frr-belief`) | 518 | 547 | 82 | 53 | 26% |
| ## 28. Roundhouse II: scoring, anti-reward-hacking and qualification (`frr-arena | 437 | 481 | 101 | 57 | 36% |
| ## 29. Interlocking: authority, effect classes and the ladder (`frr-authz`, `frr | 446 | 482 | 97 | 61 | 35% |
| ## 30. Dispatcher: the reference company agent (`frr-agent-ref`) | 314 | 325 | 36 | 25 | 19% |
| ## 31. Cab: surfaces and agent ergonomics (`frr-verbs`, `frr-cli` `frr`, `frr-da | 310 | 337 | 68 | 41 | 35% |
| # PART V — SUBSTRATE, SUITE AND ENGINEERING | 2 | 2 | 0 | 0 | 0% |
| ## 32. Units, money, time and coordinate reference systems | 236 | 233 | 5 | 8 | 6% |
| ## 33. Ballast: the runtime | 141 | 154 | 20 | 7 | 19% |
| ## 34. Suite consumption: what FrankenRailroads takes from its siblings, and how | 102 | 102 | 2 | 2 | 4% |
| ## 35. Workspace, crate map and budgets | 133 | 139 | 22 | 16 | 29% |
| ## 36. Numerics posture and determinism | 102 | 104 | 6 | 4 | 10% |
| ## 37. Security, confidentiality, safety and the exclusions | 97 | 97 | 1 | 1 | 2% |
| ## 38. Industry interoperability inside a closed universe | 88 | 88 | 6 | 6 | 14% |
| # PART VI — VERIFICATION, GATES, RISKS AND OPEN QUESTIONS | 8 | 8 | 0 | 0 | 0% |
| ## 39. Geometry Car: verification (`frr-harness`, `frr-bench`) | 210 | 242 | 45 | 13 | 28% |
| ## 40. The gate register | 445 | 470 | 74 | 49 | 28% |
| ## 41. Risks and the pre-mortem | 68 | 69 | 34 | 33 | 99% |
| ## 42. Open questions and the decision rule | 231 | 231 | 6 | 6 | 5% |
| # PART VII — DELIVERY | 4 | 4 | 0 | 0 | 0% |
| ## 43. Milestones M0–M6 (and Week 0, and the partner branch M-P) | 251 | 255 | 26 | 22 | 19% |
| ## 44. Work packages | 149 | 153 | 44 | 40 | 56% |
| ## 45. Seed beads | 364 | 368 | 49 | 45 | 26% |
| # APPENDICES | 2 | 2 | 0 | 0 | 0% |
| ## Appendix A · Glossary | 237 | 243 | 34 | 28 | 26% |
| ## Appendix B · Brenner verdict register and ID crosswalk | 160 | 177 | 23 | 6 | 18% |
| ## Appendix C · Idea-wizard: 30 → 5 → 15 | 46 | 46 | 1 | 1 | 4% |
| ## Appendix D · EV matrices and the galaxy-brain card index | 108 | 108 | 0 | 0 | 0% |
| ## Appendix E · Mathematics compendium | 179 | 198 | 36 | 17 | 30% |
| ## Appendix F · Upstream asks | 65 | 65 | 0 | 0 | 0% |
| ## Appendix G · Evidence register index | 69 | 69 | 0 | 0 | 0% |
| ## Appendix H · Fold-ins from the Brenner adjudication and the MOR audit | 167 | 167 | 22 | 22 | 26% |
| ## Appendix I · The deep research corpus | 54 | 54 | 1 | 1 | 4% |
| ## Appendix J · The free public data catalog (US, Canada, Mexico) | 230 | 237 | 36 | 29 | 28% |
| ## Appendix K · Process record | 41 | 41 | 1 | 1 | 5% |

## IDs lost (0)
none

## IDs new (66)
A-SUITE-3, G-CAP-8, G-CAP-9, G-DEC-11, G-ECON-10, GATE-CAP-4, ID-13, ID-24, ID-37, ID-43, ID-46, ID-47, ID-48, ID-49, ID-50, ID-51, ID-52, ID-53, KILL-HARN, PO-KERN-19, PO-KERN-20, PO-NET-17, PO-NET-18, PO-SRC-10, PO-SRC-11, PO-SRC-12, RC-844, SRC-CA-019, SRC-MX-009, SRC-MX-010, T-ASSET-1, T-ASSET-2, T-ASSET-5, T-ASSET-6, T-ASSET-7, T-ASSET-8, T-ECON, T-ECON-1, T-ECON-10, T-ECON-13, T-ECON-14, T-ECON-4, T-ECON-6, T-ECON-7, T-ECON-8, T-GYM-4, T-GYM-5, T-GYM-7, T-KERN-10, T-KERN-11, T-KERN-15, T-KERN-16, T-KERN-2, T-KERN-3, T-KERN-7, T-KERN-8, T-NET-1, T-NET-3, T-YC-10, T-YC-2, T-YC-3, T-YC-4, T-YC-5, T-YC-6, T-YC-7, T-YC-8

## MULTI-DEF candidates outside registers (5)
- F-02: ['## 28.', '## 30.']
- F-03: ['## 28.', '## 30.']
- KILL-PHYS-GYM: ['## 14.', '## 18.', '## 19.']
- KILL-YC-2: ['## 14.', '## 21.']
- T-ECON-13: ['## 22.', '## 26.']

## Sections >20 lines with no evidence label (1)
- ## 3. Readers and their questions

## 'reconcil*' lines needing manual ID-40 check (24)
- L6071: | PO-MOW-4 | **DESIGN** A partial job replay emits the same eligible condition changes and detailed cost identities. Reconcile totals through CF-06 after an int
- L6082: | GATE-MOW-3 | **DESIGN** Reconcile detailed work events to Paymaster's summary replay, and preserve the provenance and outcomes of interrupted, resumed and com
- L7097: | YF1 Linear balance fit (was R1 "Linear reconciliation"; briefly F1) | Fit extensive quantities to identities with weighted constraints, nonnegativity, and exp
- L7370: **DESIGN** · Adapt Touchstone's `ReconciliationCertificate` and InvestigationCase workflow (mining §20.5–20.11,
- L7371: lines 4057–4207), with one stated deviation. Touchstone calls agreement with mined reality "reconciliation". Rail has no
- L7631: pub urcs_view: Option<UrcsView>,           // side view only; shown on the reconciliation line
- L7636: **Why separate types instead of a `level` field and a runtime check.** B5 §9.5 proposed a `CostModelLevel` field plus guards. A field can be ignored by a carele
- L7675: #### 22.4.4 The reconciliation line
- L7920: | Out | §24 Train Order | `DecisionCost`, contribution ladders, reconciliation lines, demand ranges and equilibrium status |
- L7924: | Out | §31 Cab | Proposed verbs `frr econ cost`, `frr econ quote`, `frr econ reconcile`, `frr demand fit`, `frr prospect` (names owned by the §31 verb registry
- L8573: pub reconciliation: Option<ReconciliationLine>,      // §22.4: decision cost vs certified actual vs URCS view
- L8688: | In | §22 Tariff | Decision costs by level, C3 surfaces, reconciliation lines, demand ranges and equilibrium status |
- L10669: - **Indeterminate outcomes.** If a durable send intent lacks a definitive target outcome, the release ends with exit 9 and the charge stays in `committed` until
- L10782: **DESIGN.** `frr-release` admits an effect only if every step below passes, in this order. A failure before the send intent exits with the code §31.7 registers 
- L11421: | **9** | **Indeterminate.** An effect may have been released. Reconcile by key; never retry blindly |
- L12042: | KILL-RT-2 | A writer cannot prove its committed prefix or a commitment has an ambiguous outcome. | Freeze that scope's writes. Serve verified reads and reconc
- L12466: **DESIGN.** Authorize through §29's effect matrix before reserving or dispatching real effects. Use first-party macaroons bound to principal, audience, scope, m
- L12606: reconciliation.
- L12624: support × vintage × evidence role (CF-05). They are never called reconciliation. The claim lint GATE-EPI-7 enforces this.
- L12629: **Why (DESIGN).** Mining's Touchstone used "reconciliation" for agreement with mined reality (mining:7177). Rail has no such
- L12630: record on public data: a public holdout is a different estimand with its own support, and calling it reconciliation would let a
- L12676: | 6 Gauge labels | Outputs are typed `Claim` with an evidence role; NL checks (PO-EPI-5) and the claim lint (GATE-EPI-7) pass | A raw number on a substantive ou
- L12901: pub enum CheckKind { KnownAnswer, Parity, Holdout, Prospective, Reconciliation, Performance, Integrity, DecisionEvidence }
- L15358: | R003 | Claim-type discipline, per-principal availability, imputed and synthetic tracking before the freeze; "reconciled" lint (DOMINANT) | Partly (D1:408–418,
