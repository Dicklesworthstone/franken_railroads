# Validation: PLAN_round5.md → PLAN_round6.md

Lines 21387 → 21641; ndiff +723 / −469; overall churn 5.6%

| Section | prev | curr | +add | −del | churn |
|---|---:|---:|---:|---:|---:|
| # COMPREHENSIVE PLAN FOR FRANKEN_RAILROADS | 51 | 51 | 0 | 0 | 0% |
| # PART 0 — DOCUMENT CONTROL | 447 | 447 | 1 | 1 | 0% |
| # PART I — THESIS | 2 | 2 | 0 | 0 | 0% |
| ## 1. What freight-railroad software gets wrong, and what FrankenRailroads is | 301 | 301 | 0 | 0 | 0% |
| ## 2. Bets, each with its falsifier | 47 | 47 | 1 | 1 | 4% |
| ## 3. Readers and their questions | 28 | 28 | 0 | 0 | 0% |
| ## 4. Goals, non-goals and anti-goals | 74 | 74 | 0 | 0 | 0% |
| ## 5. North-Star scenarios (before → after; TARGETs) | 263 | 263 | 0 | 0 | 0% |
| # PART II — THE EPISTEMIC CORE (Gauge) | 2 | 2 | 0 | 0 | 0% |
| ## 6. Gauge: the semantic truth model | 216 | 216 | 6 | 6 | 6% |
| ## 7. Gauge: evidence classes, knowledge states and the no-laundering rules | 131 | 131 | 1 | 1 | 2% |
| ## 8. Gauge: the universal Claim | 359 | 359 | 7 | 7 | 4% |
| ## 9. Gauge: known knowns, known unknowns, unknown unknowns | 92 | 92 | 0 | 0 | 0% |
| ## 10. Gauge: the forecast and calibration ledger, and surprise | 198 | 198 | 3 | 3 | 3% |
| # PART III — THE RAILROAD, END TO END | 46 | 46 | 0 | 0 | 0% |
| ## 11. Waybill: the source registry, provenance and licence lanes (`frr-src`, `f | 668 | 673 | 12 | 7 | 3% |
| ## 12. Roadbed: the network and rights twin (`frr-net`, `frr-net-sa`) | 727 | 733 | 31 | 25 | 8% |
| ## 13. Fieldbook: hidden-infrastructure inference (`frr-infer`) | 506 | 506 | 7 | 7 | 3% |
| ## 14. Test Track: sealed synthetic railroads | 842 | 884 | 61 | 19 | 10% |
| ## 15. Train Sheet: the simulation kernel | 1507 | 1531 | 50 | 26 | 5% |
| ## 16. Trip Plan: the operating plan (`frr-plan`) | 586 | 598 | 31 | 19 | 9% |
| ## 17. Hump: yards and terminals (`frr-yard`) | 424 | 428 | 10 | 6 | 4% |
| ## 18. Section Gang: assets, degradation, inspection and maintenance | 664 | 668 | 10 | 6 | 2% |
| ## 19. Rail Mill: materials, physics generators and the frankensim rail-v1 exten | 428 | 430 | 5 | 3 | 2% |
| ## 20. Extra Board: crews, hours of service and workforce (`frr-crew`) | 593 | 605 | 27 | 15 | 7% |
| ## 21. Yard Check: calibration, identifiability and the truth signal | 963 | 974 | 18 | 7 | 3% |
| ## 22. Tariff: commercial — demand, pricing, cost and interchange | 902 | 906 | 14 | 10 | 3% |
| ## 23. Paymaster: accounting through franken_accounting, the truth ledger and th | 823 | 827 | 18 | 14 | 4% |
| ## 24. Train Order: DecisionCards, the value of sample information and the scena | 372 | 375 | 7 | 4 | 3% |
| ## 25. AFE: the capital program as a set function | 457 | 465 | 24 | 16 | 9% |
| ## 26. Rule Book: regulation and operating rules as versioned data, compliance s | 630 | 633 | 20 | 17 | 6% |
| # PART IV — THE GYM AND THE AGENT (Roundhouse, Interlocking, Dispatcher, Cab) | 46 | 46 | 0 | 0 | 0% |
| ## 27. Roundhouse I: the environment (`frr-gym`, `frr-belief`) | 756 | 757 | 29 | 28 | 8% |
| ## 28. Roundhouse II: scoring, anti-reward-hacking and qualification (`frr-arena | 675 | 694 | 37 | 18 | 8% |
| ## 29. Interlocking: authority, effect classes and the ladder (`frr-authz`, `frr | 638 | 644 | 10 | 4 | 2% |
| ## 30. Dispatcher: the reference company agent (`frr-agent-ref`) | 363 | 365 | 4 | 2 | 2% |
| ## 31. Cab: surfaces and agent ergonomics (`frr-verbs`, `frr-cli` `frr`, `frr-da | 439 | 445 | 14 | 8 | 5% |
| # PART V — SUBSTRATE, SUITE AND ENGINEERING | 2 | 2 | 0 | 0 | 0% |
| ## 32. Units, money, time and coordinate reference systems | 377 | 383 | 7 | 1 | 2% |
| ## 33. Ballast: the runtime | 194 | 194 | 2 | 2 | 2% |
| ## 34. Suite consumption: what FrankenRailroads takes from its siblings, and how | 107 | 107 | 0 | 0 | 0% |
| ## 35. Workspace, crate map and budgets | 207 | 236 | 34 | 5 | 19% |
| ## 36. Numerics posture and determinism | 110 | 110 | 1 | 1 | 2% |
| ## 37. Security, confidentiality, safety and the exclusions | 143 | 143 | 1 | 1 | 1% |
| ## 38. Industry interoperability inside a closed universe | 98 | 98 | 0 | 0 | 0% |
| # PART VI — VERIFICATION, GATES, RISKS AND OPEN QUESTIONS | 8 | 8 | 0 | 0 | 0% |
| ## 39. Geometry Car: verification (`frr-harness`, `frr-bench`) | 261 | 261 | 0 | 0 | 0% |
| ## 40. The gate register | 587 | 597 | 34 | 24 | 10% |
| ## 41. Risks and the pre-mortem | 69 | 69 | 0 | 0 | 0% |
| ## 42. Open questions and the decision rule | 250 | 250 | 3 | 3 | 2% |
| # PART VII — DELIVERY | 4 | 4 | 0 | 0 | 0% |
| ## 43. Milestones M0–M6 (and Week 0, and the partner branch M-P) | 275 | 275 | 3 | 3 | 2% |
| ## 44. Work packages | 291 | 301 | 59 | 49 | 37% |
| ## 45. Seed beads | 521 | 539 | 108 | 90 | 38% |
| # APPENDICES | 2 | 2 | 0 | 0 | 0% |
| ## Appendix A · Glossary | 256 | 256 | 2 | 2 | 2% |
| ## Appendix B · Brenner verdict register and ID crosswalk | 186 | 187 | 1 | 0 | 1% |
| ## Appendix C · Idea-wizard: 30 → 5 → 15 | 46 | 46 | 0 | 0 | 0% |
| ## Appendix D · EV matrices and the galaxy-brain card index | 108 | 108 | 0 | 0 | 0% |
| ## Appendix E · Mathematics compendium | 220 | 221 | 5 | 4 | 4% |
| ## Appendix F · Upstream asks | 65 | 65 | 0 | 0 | 0% |
| ## Appendix G · Evidence register index | 69 | 69 | 0 | 0 | 0% |
| ## Appendix H · Fold-ins from the Brenner adjudication and the MOR audit | 105 | 105 | 0 | 0 | 0% |
| ## Appendix I · The deep research corpus | 54 | 54 | 0 | 0 | 0% |
| ## Appendix J · The free public data catalog (US, Canada, Mexico) | 251 | 251 | 1 | 1 | 1% |
| ## Appendix K · Process record | 157 | 158 | 3 | 2 | 3% |
| ## Appendix L · Binding rulings register (MF and ID) | 98 | 98 | 1 | 1 | 2% |

## IDs lost (0)
none

## IDs new (6)
BD-0320, BD-0321, BD-0322, BD-0323, BD-0324, RC-722

## MULTI-DEF candidates outside registers (0)

## Sections >20 lines with no evidence label (0)
none

## 'reconcil*' lines needing manual ID-40 check (24)
- L9296: | GATE-CREW-1 (amended by R3 review C item 1) | Shortline-1 crew desk runs end to end with PO-CREW-1…9 green, including the company-run pay reconciliation (PO-C
- L9741: | YF1 Linear balance fit (was R1 "Linear reconciliation"; briefly F1) | Fit extensive quantities to identities with weighted constraints, nonnegativity, and exp
- L10114: **DESIGN** · Adapt Touchstone's `ReconciliationCertificate` and InvestigationCase workflow (mining §20.5–20.11,
- L10115: lines 4057–4207), with one stated deviation. Touchstone calls agreement with mined reality "reconciliation". Rail has no
- L10387: pub urcs_view: Option<UrcsView>,           // side view only; shown on the reconciliation line
- L10435: **Why separate types instead of a `level` field and a runtime check.** B5 §9.5 proposed a `CostModelLevel` field plus guards. A field can be ignored by a carele
- L10473: - **Escalation.** An unknown resource load, a reachable threshold crossing or a query outside the audited scope escalates to C3 or to an admitted DR-5 bound. St
- L10498: #### 22.4.4 The reconciliation line
- L11067: | Out | §24 Train Order | `DecisionCost`, contribution ladders, reconciliation lines, demand ranges and equilibrium status |
- L12080: pub reconciliation: Option<ReconciliationLine>,      // §22.4: decision cost vs certified actual vs URCS view
- L12160: pub struct ReconciliationLine { pub decision_cost: Money, pub certified_actual: Option<Money>, pub urcs_view: Option<Money>,
- L12301: | In | §22 Tariff | Decision costs by level, C3 surfaces, reconciliation lines, demand ranges and equilibrium status |
- L15277: fn query(&self, key: &ConnectorKey) -> SendOutcome;                     // reconcile by key (§29.7 step 7)
- L16138: | 3xx | Authority and walls | 7 | 301 desk not owned · 302 access-class breach · 303 cross-company wall · 304 missing or invalid human token · 305 delegation ca
- L16147: **Retry class (r4; fresh-eyes Cab #2).** Each registry row carries a default `retry` class, copied into the `Refusal` object: `exact` (resend the same request),
- L17744: reconciliation.
- L17763: support × vintage × evidence role (CF-05). They are never called reconciliation. The claim lint GATE-EPI-7 enforces this.
- L17768: **Why (DESIGN).** Mining's Touchstone used "reconciliation" for agreement with mined reality (mining:7177). Rail has no such
- L17769: record on public data: a public holdout is a different estimand with its own support, and calling it reconciliation would let a
- L18092: pub enum CheckKind { KnownAnswer, Parity, Holdout, Prospective, Reconciliation, Performance, Integrity, DecisionEvidence }
- L18111: (the public legs of `ValidatedScoped`), `Reconciliation` and `Performance`. `Integrity` and `DecisionEvidence` have no
- L20452: | — (new, r4) | Release outcome indeterminate: an effect may have been released; reconcile by key, never retry blindly | RC-314 | **RC-314** | 3xx; exit 9; retr
- L21596: | ID-16 | Refusal-code ranges (D8 vs D5) | Families: 1xx protocol, 2xx evidence and source, 3xx authority and capability, 4xx actor-visible safety and legality 
- L21610: | ID-30 | Kernel refusal codes (D5: RC-701…706, 521…524, 608, 241, 131, 132) vs D8's mapping | Apply the ID-16 families. D10a reconciles to one table in §31 (th
