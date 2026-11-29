# Validation: PLAN_round4.md → PLAN_round5.md

Lines 19972 → 21386; ndiff +2254 / −840; overall churn 15.5%

| Section | prev | curr | +add | −del | churn |
|---|---:|---:|---:|---:|---:|
| # COMPREHENSIVE PLAN FOR FRANKEN_RAILROADS | 50 | 51 | 4 | 3 | 14% |
| # PART 0 — DOCUMENT CONTROL | 440 | 447 | 11 | 4 | 3% |
| # PART I — THESIS | 2 | 2 | 0 | 0 | 0% |
| ## 1. What freight-railroad software gets wrong, and what FrankenRailroads is | 299 | 301 | 7 | 5 | 4% |
| ## 2. Bets, each with its falsifier | 47 | 47 | 1 | 1 | 4% |
| ## 3. Readers and their questions | 28 | 28 | 0 | 0 | 0% |
| ## 4. Goals, non-goals and anti-goals | 74 | 74 | 0 | 0 | 0% |
| ## 5. North-Star scenarios (before → after; TARGETs) | 256 | 263 | 13 | 6 | 7% |
| # PART II — THE EPISTEMIC CORE (Gauge) | 2 | 2 | 0 | 0 | 0% |
| ## 6. Gauge: the semantic truth model | 212 | 216 | 8 | 4 | 6% |
| ## 7. Gauge: evidence classes, knowledge states and the no-laundering rules | 131 | 131 | 0 | 0 | 0% |
| ## 8. Gauge: the universal Claim | 350 | 359 | 22 | 13 | 10% |
| ## 9. Gauge: known knowns, known unknowns, unknown unknowns | 92 | 92 | 0 | 0 | 0% |
| ## 10. Gauge: the forecast and calibration ledger, and surprise | 195 | 198 | 11 | 8 | 10% |
| # PART III — THE RAILROAD, END TO END | 46 | 46 | 1 | 1 | 4% |
| ## 11. Waybill: the source registry, provenance and licence lanes (`frr-src`, `f | 598 | 668 | 88 | 18 | 18% |
| ## 12. Roadbed: the network and rights twin (`frr-net`, `frr-net-sa`) | 676 | 727 | 96 | 45 | 21% |
| ## 13. Fieldbook: hidden-infrastructure inference (`frr-infer`) | 461 | 506 | 71 | 26 | 21% |
| ## 14. Test Track: sealed synthetic railroads | 763 | 842 | 101 | 22 | 16% |
| ## 15. Train Sheet: the simulation kernel | 1383 | 1507 | 167 | 43 | 15% |
| ## 16. Trip Plan: the operating plan (`frr-plan`) | 495 | 586 | 115 | 24 | 28% |
| ## 17. Hump: yards and terminals (`frr-yard`) | 410 | 424 | 20 | 6 | 6% |
| ## 18. Section Gang: assets, degradation, inspection and maintenance | 601 | 664 | 75 | 12 | 14% |
| ## 19. Rail Mill: materials, physics generators and the frankensim rail-v1 exten | 412 | 428 | 25 | 9 | 8% |
| ## 20. Extra Board: crews, hours of service and workforce (`frr-crew`) | 474 | 593 | 142 | 23 | 35% |
| ## 21. Yard Check: calibration, identifiability and the truth signal | 904 | 963 | 98 | 39 | 15% |
| ## 22. Tariff: commercial — demand, pricing, cost and interchange | 741 | 902 | 204 | 43 | 33% |
| ## 23. Paymaster: accounting through franken_accounting, the truth ledger and th | 777 | 823 | 86 | 40 | 16% |
| ## 24. Train Order: DecisionCards, the value of sample information and the scena | 354 | 372 | 31 | 13 | 12% |
| ## 25. AFE: the capital program as a set function | 444 | 457 | 28 | 15 | 10% |
| ## 26. Rule Book: regulation and operating rules as versioned data, compliance s | 559 | 630 | 100 | 29 | 23% |
| # PART IV — THE GYM AND THE AGENT (Roundhouse, Interlocking, Dispatcher, Cab) | 46 | 46 | 0 | 0 | 0% |
| ## 27. Roundhouse I: the environment (`frr-gym`, `frr-belief`) | 711 | 756 | 83 | 38 | 17% |
| ## 28. Roundhouse II: scoring, anti-reward-hacking and qualification (`frr-arena | 637 | 675 | 56 | 18 | 12% |
| ## 29. Interlocking: authority, effect classes and the ladder (`frr-authz`, `frr | 581 | 638 | 93 | 36 | 22% |
| ## 30. Dispatcher: the reference company agent (`frr-agent-ref`) | 355 | 363 | 20 | 12 | 9% |
| ## 31. Cab: surfaces and agent ergonomics (`frr-verbs`, `frr-cli` `frr`, `frr-da | 416 | 439 | 54 | 31 | 20% |
| # PART V — SUBSTRATE, SUITE AND ENGINEERING | 2 | 2 | 0 | 0 | 0% |
| ## 32. Units, money, time and coordinate reference systems | 368 | 377 | 13 | 4 | 5% |
| ## 33. Ballast: the runtime | 190 | 194 | 5 | 1 | 3% |
| ## 34. Suite consumption: what FrankenRailroads takes from its siblings, and how | 107 | 107 | 0 | 0 | 0% |
| ## 35. Workspace, crate map and budgets | 191 | 207 | 28 | 12 | 21% |
| ## 36. Numerics posture and determinism | 110 | 110 | 0 | 0 | 0% |
| ## 37. Security, confidentiality, safety and the exclusions | 143 | 143 | 5 | 5 | 7% |
| ## 38. Industry interoperability inside a closed universe | 97 | 98 | 1 | 0 | 1% |
| # PART VI — VERIFICATION, GATES, RISKS AND OPEN QUESTIONS | 8 | 8 | 0 | 0 | 0% |
| ## 39. Geometry Car: verification (`frr-harness`, `frr-bench`) | 266 | 261 | 7 | 12 | 7% |
| ## 40. The gate register | 569 | 587 | 37 | 19 | 10% |
| ## 41. Risks and the pre-mortem | 69 | 69 | 0 | 0 | 0% |
| ## 42. Open questions and the decision rule | 249 | 250 | 4 | 3 | 3% |
| # PART VII — DELIVERY | 4 | 4 | 0 | 0 | 0% |
| ## 43. Milestones M0–M6 (and Week 0, and the partner branch M-P) | 274 | 275 | 14 | 13 | 10% |
| ## 44. Work packages | 219 | 291 | 137 | 65 | 92% |
| ## 45. Seed beads | 479 | 521 | 144 | 102 | 51% |
| # APPENDICES | 2 | 2 | 0 | 0 | 0% |
| ## Appendix A · Glossary | 247 | 256 | 12 | 3 | 6% |
| ## Appendix B · Brenner verdict register and ID crosswalk | 186 | 186 | 0 | 0 | 0% |
| ## Appendix C · Idea-wizard: 30 → 5 → 15 | 46 | 46 | 0 | 0 | 0% |
| ## Appendix D · EV matrices and the galaxy-brain card index | 108 | 108 | 0 | 0 | 0% |
| ## Appendix E · Mathematics compendium | 221 | 220 | 4 | 5 | 4% |
| ## Appendix F · Upstream asks | 65 | 65 | 0 | 0 | 0% |
| ## Appendix G · Evidence register index | 69 | 69 | 0 | 0 | 0% |
| ## Appendix H · Fold-ins from the Brenner adjudication and the MOR audit | 105 | 105 | 0 | 0 | 0% |
| ## Appendix I · The deep research corpus | 54 | 54 | 1 | 1 | 4% |
| ## Appendix J · The free public data catalog (US, Canada, Mexico) | 250 | 251 | 7 | 6 | 5% |
| ## Appendix K · Process record | 154 | 156 | 3 | 1 | 3% |
| ## Appendix L · Binding rulings register (MF and ID) | 98 | 98 | 1 | 1 | 2% |

## IDs lost (0)
none

## IDs new (34)
BD-0292, BD-0293, BD-0294, BD-0295, BD-0296, BD-0297, BD-0298, BD-0299, BD-0300, BD-0301, BD-0302, BD-0303, BD-0304, BD-0305, BD-0306, BD-0307, BD-0308, BD-0309, BD-0310, BD-0311, BD-0312, BD-0313, BD-0314, BD-0315, BD-0316, BD-0317, BD-0318, BD-0319, GATE-FA, GATE-PLANTED-EXIT, GATE-PLANTED-TIMING, OPEN-INF-9, SRC-US-094, T-ASSET

## MULTI-DEF candidates outside registers (0)

## Sections >20 lines with no evidence label (0)
none

## 'reconcil*' lines needing manual ID-40 check (24)
- L9185: | GATE-CREW-1 (amended by R3 review C item 1) | Shortline-1 crew desk runs end to end with PO-CREW-1…9 green, including the company-run pay reconciliation (PO-C
- L9630: | YF1 Linear balance fit (was R1 "Linear reconciliation"; briefly F1) | Fit extensive quantities to identities with weighted constraints, nonnegativity, and exp
- L10003: **DESIGN** · Adapt Touchstone's `ReconciliationCertificate` and InvestigationCase workflow (mining §20.5–20.11,
- L10004: lines 4057–4207), with one stated deviation. Touchstone calls agreement with mined reality "reconciliation". Rail has no
- L10265: pub urcs_view: Option<UrcsView>,           // side view only; shown on the reconciliation line
- L10313: **Why separate types instead of a `level` field and a runtime check.** B5 §9.5 proposed a `CostModelLevel` field plus guards. A field can be ignored by a carele
- L10351: - **Escalation.** An unknown resource load, a reachable threshold crossing or a query outside the audited scope escalates to C3 or to an admitted DR-5 bound. St
- L10376: #### 22.4.4 The reconciliation line
- L10941: | Out | §24 Train Order | `DecisionCost`, contribution ladders, reconciliation lines, demand ranges and equilibrium status |
- L11950: pub reconciliation: Option<ReconciliationLine>,      // §22.4: decision cost vs certified actual vs URCS view
- L12028: pub struct ReconciliationLine { pub decision_cost: Money, pub certified_actual: Option<Money>, pub urcs_view: Option<Money>,
- L12168: | In | §22 Tariff | Decision costs by level, C3 surfaces, reconciliation lines, demand ranges and equilibrium status |
- L15109: fn query(&self, key: &ConnectorKey) -> SendOutcome;                     // reconcile by key (§29.7 step 7)
- L15966: | 3xx | Authority and walls | 7 | 301 desk not owned · 302 access-class breach · 303 cross-company wall · 304 missing or invalid human token · 305 delegation ca
- L15975: **Retry class (r4; fresh-eyes Cab #2).** Each registry row carries a default `retry` class, copied into the `Refusal` object: `exact` (resend the same request),
- L17531: reconciliation.
- L17550: support × vintage × evidence role (CF-05). They are never called reconciliation. The claim lint GATE-EPI-7 enforces this.
- L17555: **Why (DESIGN).** Mining's Touchstone used "reconciliation" for agreement with mined reality (mining:7177). Rail has no such
- L17556: record on public data: a public holdout is a different estimand with its own support, and calling it reconciliation would let a
- L17879: pub enum CheckKind { KnownAnswer, Parity, Holdout, Prospective, Reconciliation, Performance, Integrity, DecisionEvidence }
- L17898: (the public legs of `ValidatedScoped`), `Reconciliation` and `Performance`. `Integrity` and `DecisionEvidence` have no
- L20200: | — (new, r4) | Release outcome indeterminate: an effect may have been released; reconcile by key, never retry blindly | RC-314 | **RC-314** | 3xx; exit 9; retr
- L21341: | ID-16 | Refusal-code ranges (D8 vs D5) | Families: 1xx protocol, 2xx evidence and source, 3xx authority and capability, 4xx actor-visible safety and legality 
- L21355: | ID-30 | Kernel refusal codes (D5: RC-701…706, 521…524, 608, 241, 131, 132) vs D8's mapping | Apply the ID-16 families. D10a reconciles to one table in §31 (th
