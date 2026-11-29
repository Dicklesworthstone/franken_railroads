# Validation: PLAN_round2.md → PLAN_round3.md

Lines 17470 → 18968; ndiff +2733 / −1235; overall churn 22.7%

| Section | prev | curr | +add | −del | churn |
|---|---:|---:|---:|---:|---:|
| # COMPREHENSIVE PLAN FOR FRANKEN_RAILROADS | 48 | 48 | 6 | 6 | 25% |
| # PART 0 — DOCUMENT CONTROL | 429 | 439 | 26 | 16 | 10% |
| # PART I — THESIS | 2 | 2 | 0 | 0 | 0% |
| ## 1. What freight-railroad software gets wrong, and what FrankenRailroads is | 289 | 289 | 0 | 0 | 0% |
| ## 2. Bets, each with its falsifier | 47 | 47 | 2 | 2 | 9% |
| ## 3. Readers and their questions | 28 | 28 | 0 | 0 | 0% |
| ## 4. Goals, non-goals and anti-goals | 74 | 74 | 0 | 0 | 0% |
| ## 5. North-Star scenarios (before → after; TARGETs) | 254 | 254 | 0 | 0 | 0% |
| # PART II — THE EPISTEMIC CORE (Gauge) | 2 | 2 | 0 | 0 | 0% |
| ## 6. Gauge: the semantic truth model | 204 | 212 | 18 | 10 | 14% |
| ## 7. Gauge: evidence classes, knowledge states and the no-laundering rules | 130 | 130 | 4 | 4 | 6% |
| ## 8. Gauge: the universal Claim | 322 | 329 | 18 | 11 | 9% |
| ## 9. Gauge: known knowns, known unknowns, unknown unknowns | 92 | 92 | 4 | 4 | 9% |
| ## 10. Gauge: the forecast and calibration ledger, and surprise | 166 | 184 | 39 | 21 | 36% |
| # PART III — THE RAILROAD, END TO END | 46 | 46 | 0 | 0 | 0% |
| ## 11. Waybill: the source registry, provenance and licence lanes (`frr-src`, `f | 521 | 568 | 73 | 26 | 19% |
| ## 12. Roadbed: the network and rights twin (`frr-net`, `frr-net-sa`) | 647 | 663 | 76 | 60 | 21% |
| ## 13. Fieldbook: hidden-infrastructure inference (`frr-infer`) | 385 | 444 | 106 | 47 | 40% |
| ## 14. Test Track: sealed synthetic railroads | 533 | 660 | 147 | 20 | 31% |
| ## 15. Train Sheet: the simulation kernel | 1204 | 1313 | 165 | 56 | 18% |
| ## 16. Trip Plan: the operating plan (`frr-plan`) | 450 | 483 | 53 | 20 | 16% |
| ## 17. Hump: yards and terminals (`frr-yard`) | 370 | 402 | 56 | 24 | 22% |
| ## 18. Section Gang: assets, degradation, inspection and maintenance | 549 | 573 | 38 | 14 | 9% |
| ## 19. Rail Mill: materials, physics generators and the frankensim rail-v1 exten | 394 | 405 | 16 | 5 | 5% |
| ## 20. Extra Board: crews, hours of service and workforce (`frr-crew`) | 372 | 460 | 117 | 29 | 39% |
| ## 21. Yard Check: calibration, identifiability and the truth signal | 747 | 763 | 35 | 19 | 7% |
| ## 22. Tariff: commercial — demand, pricing, cost and interchange | 526 | 726 | 225 | 25 | 48% |
| ## 23. Paymaster: accounting through franken_accounting, the truth ledger and th | 645 | 737 | 133 | 41 | 27% |
| ## 24. Train Order: DecisionCards, the value of sample information and the scena | 309 | 339 | 41 | 11 | 17% |
| ## 25. AFE: the capital program as a set function | 352 | 370 | 25 | 7 | 9% |
| ## 26. Rule Book: regulation and operating rules as versioned data, compliance s | 453 | 531 | 118 | 40 | 35% |
| # PART IV — THE GYM AND THE AGENT (Roundhouse, Interlocking, Dispatcher, Cab) | 46 | 46 | 0 | 0 | 0% |
| ## 27. Roundhouse I: the environment (`frr-gym`, `frr-belief`) | 620 | 704 | 108 | 24 | 21% |
| ## 28. Roundhouse II: scoring, anti-reward-hacking and qualification (`frr-arena | 581 | 624 | 61 | 18 | 14% |
| ## 29. Interlocking: authority, effect classes and the ladder (`frr-authz`, `frr | 512 | 528 | 25 | 9 | 7% |
| ## 30. Dispatcher: the reference company agent (`frr-agent-ref`) | 342 | 351 | 23 | 14 | 11% |
| ## 31. Cab: surfaces and agent ergonomics (`frr-verbs`, `frr-cli` `frr`, `frr-da | 366 | 392 | 44 | 18 | 17% |
| # PART V — SUBSTRATE, SUITE AND ENGINEERING | 2 | 2 | 0 | 0 | 0% |
| ## 32. Units, money, time and coordinate reference systems | 303 | 343 | 54 | 14 | 22% |
| ## 33. Ballast: the runtime | 158 | 182 | 27 | 3 | 19% |
| ## 34. Suite consumption: what FrankenRailroads takes from its siblings, and how | 102 | 107 | 5 | 0 | 5% |
| ## 35. Workspace, crate map and budgets | 152 | 157 | 9 | 4 | 9% |
| ## 36. Numerics posture and determinism | 104 | 110 | 7 | 1 | 8% |
| ## 37. Security, confidentiality, safety and the exclusions | 97 | 106 | 10 | 1 | 11% |
| ## 38. Industry interoperability inside a closed universe | 89 | 97 | 8 | 0 | 9% |
| # PART VI — VERIFICATION, GATES, RISKS AND OPEN QUESTIONS | 8 | 8 | 0 | 0 | 0% |
| ## 39. Geometry Car: verification (`frr-harness`, `frr-bench`) | 246 | 265 | 27 | 8 | 14% |
| ## 40. The gate register | 499 | 565 | 325 | 259 | 117% |
| ## 41. Risks and the pre-mortem | 69 | 69 | 0 | 0 | 0% |
| ## 42. Open questions and the decision rule | 231 | 240 | 181 | 172 | 153% |
| # PART VII — DELIVERY | 4 | 4 | 0 | 0 | 0% |
| ## 43. Milestones M0–M6 (and Week 0, and the partner branch M-P) | 255 | 273 | 21 | 3 | 9% |
| ## 44. Work packages | 166 | 173 | 63 | 56 | 72% |
| ## 45. Seed beads | 403 | 473 | 156 | 86 | 60% |
| # APPENDICES | 2 | 2 | 0 | 0 | 0% |
| ## Appendix A · Glossary | 245 | 246 | 7 | 6 | 5% |
| ## Appendix B · Brenner verdict register and ID crosswalk | 177 | 179 | 4 | 2 | 3% |
| ## Appendix C · Idea-wizard: 30 → 5 → 15 | 46 | 46 | 0 | 0 | 0% |
| ## Appendix D · EV matrices and the galaxy-brain card index | 108 | 108 | 0 | 0 | 0% |
| ## Appendix E · Mathematics compendium | 206 | 214 | 11 | 3 | 7% |
| ## Appendix F · Upstream asks | 65 | 65 | 0 | 0 | 0% |
| ## Appendix G · Evidence register index | 69 | 69 | 0 | 0 | 0% |
| ## Appendix H · Fold-ins from the Brenner adjudication and the MOR audit | 167 | 167 | 0 | 0 | 0% |
| ## Appendix I · The deep research corpus | 54 | 54 | 0 | 0 | 0% |
| ## Appendix J · The free public data catalog (US, Canada, Mexico) | 246 | 246 | 15 | 15 | 12% |
| ## Appendix K · Process record | 42 | 42 | 0 | 0 | 0% |
| ## Appendix L · Binding rulings register (MF and ID) | 98 | 98 | 1 | 1 | 2% |

## IDs lost (0)
none

## IDs new (10)
BD-0270, BD-0271, BD-0272, BD-0273, F-6180-3, RC-302, RC-406, RC-602, RC-604, RC-721

## MULTI-DEF candidates outside registers (1)
- T-ECON-13: ['## 22.', '## 26.']

## Sections >20 lines with no evidence label (0)
none

## 'reconcil*' lines needing manual ID-40 check (22)
- L8130: | GATE-CREW-1 (amended by R3 review C item 1) | Shortline-1 crew desk runs end to end with PO-CREW-1…9 green, including the company-run pay reconciliation (PO-C
- L8445: | YF1 Linear balance fit (was R1 "Linear reconciliation"; briefly F1) | Fit extensive quantities to identities with weighted constraints, nonnegativity, and exp
- L8748: **DESIGN** · Adapt Touchstone's `ReconciliationCertificate` and InvestigationCase workflow (mining §20.5–20.11,
- L8749: lines 4057–4207), with one stated deviation. Touchstone calls agreement with mined reality "reconciliation". Rail has no
- L9010: pub urcs_view: Option<UrcsView>,           // side view only; shown on the reconciliation line
- L9015: **Why separate types instead of a `level` field and a runtime check.** B5 §9.5 proposed a `CostModelLevel` field plus guards. A field can be ignored by a carele
- L9052: - **Escalation.** An unknown resource load, a reachable threshold crossing or a query outside the audited scope escalates to C3 or to an admitted DR-5 bound. St
- L9077: #### 22.4.4 The reconciliation line
- L9510: | Out | §24 Train Order | `DecisionCost`, contribution ladders, reconciliation lines, demand ranges and equilibrium status |
- L10433: pub reconciliation: Option<ReconciliationLine>,      // §22.4: decision cost vs certified actual vs URCS view
- L10618: | In | §22 Tariff | Decision costs by level, C3 surfaces, reconciliation lines, demand ranges and equilibrium status |
- L14778: | KILL-RT-2 | A writer cannot prove its committed prefix or a commitment has an ambiguous outcome. | Freeze that scope's writes. Serve verified reads and reconc
- L15240: **DESIGN.** Authorize through §29's effect matrix before reserving or dispatching real effects. Use first-party macaroons bound to principal, audience, scope, m
- L15389: reconciliation.
- L15408: support × vintage × evidence role (CF-05). They are never called reconciliation. The claim lint GATE-EPI-7 enforces this.
- L15413: **Why (DESIGN).** Mining's Touchstone used "reconciliation" for agreement with mined reality (mining:7177). Rail has no such
- L15414: record on public data: a public holdout is a different estimand with its own support, and calling it reconciliation would let a
- L15727: pub enum CheckKind { KnownAnswer, Parity, Holdout, Prospective, Reconciliation, Performance, Integrity, DecisionEvidence }
- L15738: (the public legs of `ValidatedScoped`), `Reconciliation` and `Performance`. `Integrity` and `DecisionEvidence` have no
- L18432: | R003 | Claim-type discipline, per-principal availability, imputed and synthetic tracking before the freeze; "reconciled" lint (DOMINANT) | Partly (D1:408–418,
- L18923: | ID-16 | Refusal-code ranges (D8 vs D5) | Families: 1xx protocol, 2xx evidence and source, 3xx authority and capability, 4xx actor-visible safety and legality 
- L18937: | ID-30 | Kernel refusal codes (D5: RC-701…706, 521…524, 608, 241, 131, 132) vs D8's mapping | Apply the ID-16 families. D10a reconciles to one table in §31 (th
