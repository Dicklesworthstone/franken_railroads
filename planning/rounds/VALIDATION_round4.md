# Validation: PLAN_round3.md → PLAN_round4.md

Lines 18968 → 19972; ndiff +2079 / −1075; overall churn 16.6%

| Section | prev | curr | +add | −del | churn |
|---|---:|---:|---:|---:|---:|
| # COMPREHENSIVE PLAN FOR FRANKEN_RAILROADS | 48 | 50 | 5 | 3 | 17% |
| # PART 0 — DOCUMENT CONTROL | 439 | 440 | 5 | 4 | 2% |
| # PART I — THESIS | 2 | 2 | 0 | 0 | 0% |
| ## 1. What freight-railroad software gets wrong, and what FrankenRailroads is | 289 | 299 | 14 | 4 | 6% |
| ## 2. Bets, each with its falsifier | 47 | 47 | 5 | 5 | 21% |
| ## 3. Readers and their questions | 28 | 28 | 0 | 0 | 0% |
| ## 4. Goals, non-goals and anti-goals | 74 | 74 | 1 | 1 | 3% |
| ## 5. North-Star scenarios (before → after; TARGETs) | 254 | 256 | 3 | 1 | 2% |
| # PART II — THE EPISTEMIC CORE (Gauge) | 2 | 2 | 0 | 0 | 0% |
| ## 6. Gauge: the semantic truth model | 212 | 212 | 5 | 5 | 5% |
| ## 7. Gauge: evidence classes, knowledge states and the no-laundering rules | 130 | 131 | 9 | 8 | 13% |
| ## 8. Gauge: the universal Claim | 329 | 350 | 39 | 18 | 17% |
| ## 9. Gauge: known knowns, known unknowns, unknown unknowns | 92 | 92 | 1 | 1 | 2% |
| ## 10. Gauge: the forecast and calibration ledger, and surprise | 184 | 195 | 20 | 9 | 16% |
| # PART III — THE RAILROAD, END TO END | 46 | 46 | 1 | 1 | 4% |
| ## 11. Waybill: the source registry, provenance and licence lanes (`frr-src`, `f | 568 | 598 | 58 | 28 | 15% |
| ## 12. Roadbed: the network and rights twin (`frr-net`, `frr-net-sa`) | 663 | 676 | 40 | 27 | 10% |
| ## 13. Fieldbook: hidden-infrastructure inference (`frr-infer`) | 444 | 461 | 39 | 22 | 14% |
| ## 14. Test Track: sealed synthetic railroads | 660 | 763 | 131 | 28 | 24% |
| ## 15. Train Sheet: the simulation kernel | 1313 | 1383 | 103 | 33 | 10% |
| ## 16. Trip Plan: the operating plan (`frr-plan`) | 483 | 495 | 21 | 9 | 6% |
| ## 17. Hump: yards and terminals (`frr-yard`) | 402 | 410 | 15 | 7 | 5% |
| ## 18. Section Gang: assets, degradation, inspection and maintenance | 573 | 601 | 42 | 14 | 10% |
| ## 19. Rail Mill: materials, physics generators and the frankensim rail-v1 exten | 405 | 412 | 13 | 6 | 5% |
| ## 20. Extra Board: crews, hours of service and workforce (`frr-crew`) | 460 | 474 | 23 | 9 | 7% |
| ## 21. Yard Check: calibration, identifiability and the truth signal | 763 | 904 | 174 | 33 | 27% |
| ## 22. Tariff: commercial — demand, pricing, cost and interchange | 726 | 741 | 58 | 43 | 14% |
| ## 23. Paymaster: accounting through franken_accounting, the truth ledger and th | 737 | 777 | 82 | 42 | 17% |
| ## 24. Train Order: DecisionCards, the value of sample information and the scena | 339 | 354 | 26 | 11 | 11% |
| ## 25. AFE: the capital program as a set function | 370 | 444 | 96 | 22 | 32% |
| ## 26. Rule Book: regulation and operating rules as versioned data, compliance s | 531 | 559 | 43 | 15 | 11% |
| # PART IV — THE GYM AND THE AGENT (Roundhouse, Interlocking, Dispatcher, Cab) | 46 | 46 | 0 | 0 | 0% |
| ## 27. Roundhouse I: the environment (`frr-gym`, `frr-belief`) | 704 | 711 | 27 | 20 | 7% |
| ## 28. Roundhouse II: scoring, anti-reward-hacking and qualification (`frr-arena | 624 | 637 | 34 | 21 | 9% |
| ## 29. Interlocking: authority, effect classes and the ladder (`frr-authz`, `frr | 528 | 581 | 75 | 22 | 18% |
| ## 30. Dispatcher: the reference company agent (`frr-agent-ref`) | 351 | 355 | 9 | 5 | 4% |
| ## 31. Cab: surfaces and agent ergonomics (`frr-verbs`, `frr-cli` `frr`, `frr-da | 392 | 416 | 99 | 75 | 44% |
| # PART V — SUBSTRATE, SUITE AND ENGINEERING | 2 | 2 | 0 | 0 | 0% |
| ## 32. Units, money, time and coordinate reference systems | 343 | 368 | 30 | 5 | 10% |
| ## 33. Ballast: the runtime | 182 | 190 | 13 | 5 | 10% |
| ## 34. Suite consumption: what FrankenRailroads takes from its siblings, and how | 107 | 107 | 1 | 1 | 2% |
| ## 35. Workspace, crate map and budgets | 157 | 191 | 43 | 9 | 33% |
| ## 36. Numerics posture and determinism | 110 | 110 | 1 | 1 | 2% |
| ## 37. Security, confidentiality, safety and the exclusions | 106 | 143 | 39 | 2 | 39% |
| ## 38. Industry interoperability inside a closed universe | 97 | 97 | 0 | 0 | 0% |
| # PART VI — VERIFICATION, GATES, RISKS AND OPEN QUESTIONS | 8 | 8 | 0 | 0 | 0% |
| ## 39. Geometry Car: verification (`frr-harness`, `frr-bench`) | 265 | 266 | 3 | 2 | 2% |
| ## 40. The gate register | 565 | 569 | 139 | 135 | 48% |
| ## 41. Risks and the pre-mortem | 69 | 69 | 0 | 0 | 0% |
| ## 42. Open questions and the decision rule | 240 | 249 | 38 | 29 | 28% |
| # PART VII — DELIVERY | 4 | 4 | 0 | 0 | 0% |
| ## 43. Milestones M0–M6 (and Week 0, and the partner branch M-P) | 273 | 274 | 12 | 11 | 8% |
| ## 44. Work packages | 173 | 219 | 89 | 43 | 76% |
| ## 45. Seed beads | 473 | 479 | 175 | 169 | 73% |
| # APPENDICES | 2 | 2 | 0 | 0 | 0% |
| ## Appendix A · Glossary | 246 | 247 | 12 | 11 | 9% |
| ## Appendix B · Brenner verdict register and ID crosswalk | 179 | 186 | 9 | 2 | 6% |
| ## Appendix C · Idea-wizard: 30 → 5 → 15 | 46 | 46 | 0 | 0 | 0% |
| ## Appendix D · EV matrices and the galaxy-brain card index | 108 | 108 | 0 | 0 | 0% |
| ## Appendix E · Mathematics compendium | 214 | 221 | 30 | 23 | 25% |
| ## Appendix F · Upstream asks | 65 | 65 | 0 | 0 | 0% |
| ## Appendix G · Evidence register index | 69 | 69 | 0 | 0 | 0% |
| ## Appendix H · Fold-ins from the Brenner adjudication and the MOR audit | 167 | 105 | 2 | 64 | 40% |
| ## Appendix I · The deep research corpus | 54 | 54 | 0 | 0 | 0% |
| ## Appendix J · The free public data catalog (US, Canada, Mexico) | 246 | 250 | 14 | 10 | 10% |
| ## Appendix K · Process record | 42 | 154 | 112 | 0 | 267% |
| ## Appendix L · Binding rulings register (MF and ID) | 98 | 98 | 1 | 1 | 2% |

## IDs lost (0)
none

## IDs new (36)
ADR-01, BD-0274, BD-0275, BD-0276, BD-0277, BD-0278, BD-0279, BD-0280, BD-0281, BD-0282, BD-0283, BD-0284, BD-0285, BD-0286, BD-0287, BD-0288, BD-0289, BD-0290, BD-0291, G-CAP-10, PO-FA-11, RC-313, RC-314, RC-407, RC-525, RC-611, RC-612, RC-613, RC-614, RC-615, RC-616, RC-617, SRC-CA-023, SRC-MX-012, SRC-NA-005, T-AREA

## MULTI-DEF candidates outside registers (0)

## Sections >20 lines with no evidence label (0)
none

## 'reconcil*' lines needing manual ID-40 check (23)
- L8480: | GATE-CREW-1 (amended by R3 review C item 1) | Shortline-1 crew desk runs end to end with PO-CREW-1…9 green, including the company-run pay reconciliation (PO-C
- L8882: | YF1 Linear balance fit (was R1 "Linear reconciliation"; briefly F1) | Fit extensive quantities to identities with weighted constraints, nonnegativity, and exp
- L9239: **DESIGN** · Adapt Touchstone's `ReconciliationCertificate` and InvestigationCase workflow (mining §20.5–20.11,
- L9240: lines 4057–4207), with one stated deviation. Touchstone calls agreement with mined reality "reconciliation". Rail has no
- L9501: pub urcs_view: Option<UrcsView>,           // side view only; shown on the reconciliation line
- L9506: **Why separate types instead of a `level` field and a runtime check.** B5 §9.5 proposed a `CostModelLevel` field plus guards. A field can be ignored by a carele
- L9544: - **Escalation.** An unknown resource load, a reachable threshold crossing or a query outside the audited scope escalates to C3 or to an admitted DR-5 bound. St
- L9569: #### 22.4.4 The reconciliation line
- L10016: | Out | §24 Train Order | `DecisionCost`, contribution ladders, reconciliation lines, demand ranges and equilibrium status |
- L10979: pub reconciliation: Option<ReconciliationLine>,      // §22.4: decision cost vs certified actual vs URCS view
- L11179: | In | §22 Tariff | Decision costs by level, C3 surfaces, reconciliation lines, demand ranges and equilibrium status |
- L13951: fn query(&self, key: &ConnectorKey) -> SendOutcome;                     // reconcile by key (§29.7 step 7)
- L14744: | 3xx | Authority and walls | 7 | 301 desk not owned · 302 access-class breach · 303 cross-company wall · 304 missing or invalid human token · 305 delegation ca
- L14753: **Retry class (r4; fresh-eyes Cab #2).** Each registry row carries a default `retry` class, copied into the `Refusal` object: `exact` (resend the same request),
- L16257: reconciliation.
- L16276: support × vintage × evidence role (CF-05). They are never called reconciliation. The claim lint GATE-EPI-7 enforces this.
- L16281: **Why (DESIGN).** Mining's Touchstone used "reconciliation" for agreement with mined reality (mining:7177). Rail has no such
- L16282: record on public data: a public holdout is a different estimand with its own support, and calling it reconciliation would let a
- L16610: pub enum CheckKind { KnownAnswer, Parity, Holdout, Prospective, Reconciliation, Performance, Integrity, DecisionEvidence }
- L16621: (the public legs of `ValidatedScoped`), `Reconciliation` and `Performance`. `Integrity` and `DecisionEvidence` have no
- L18788: | — (new, r4) | Release outcome indeterminate: an effect may have been released; reconcile by key, never retry blindly | RC-314 | **RC-314** | 3xx; exit 9; retr
- L19927: | ID-16 | Refusal-code ranges (D8 vs D5) | Families: 1xx protocol, 2xx evidence and source, 3xx authority and capability, 4xx actor-visible safety and legality 
- L19941: | ID-30 | Kernel refusal codes (D5: RC-701…706, 521…524, 608, 241, 131, 132) vs D8's mapping | Apply the ID-16 families. D10a reconciles to one table in §31 (th
