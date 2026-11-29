# Validation: PLAN_round6b.md → PLAN_round7.md

Lines 21787 → 24337; ndiff +3085 / −535; overall churn 16.6%

| Section | prev | curr | +add | −del | churn |
|---|---:|---:|---:|---:|---:|
| # COMPREHENSIVE PLAN FOR FRANKEN_RAILROADS | 51 | 51 | 0 | 0 | 0% |
| # PART 0 — DOCUMENT CONTROL | 447 | 487 | 46 | 6 | 12% |
| # PART I — THESIS | 2 | 2 | 0 | 0 | 0% |
| ## 1. What freight-railroad software gets wrong, and what FrankenRailroads is | 301 | 303 | 3 | 1 | 1% |
| ## 2. Bets, each with its falsifier | 47 | 47 | 1 | 1 | 4% |
| ## 3. Readers and their questions | 28 | 28 | 0 | 0 | 0% |
| ## 4. Goals, non-goals and anti-goals | 74 | 89 | 20 | 5 | 34% |
| ## 5. North-Star scenarios (before → after; TARGETs) | 263 | 344 | 91 | 10 | 38% |
| # PART II — THE EPISTEMIC CORE (Gauge) | 2 | 2 | 0 | 0 | 0% |
| ## 6. Gauge: the semantic truth model | 216 | 216 | 2 | 2 | 2% |
| ## 7. Gauge: evidence classes, knowledge states and the no-laundering rules | 131 | 133 | 5 | 3 | 6% |
| ## 8. Gauge: the universal Claim | 359 | 446 | 92 | 5 | 27% |
| ## 9. Gauge: known knowns, known unknowns, unknown unknowns | 92 | 93 | 4 | 3 | 8% |
| ## 10. Gauge: the forecast and calibration ledger, and surprise | 198 | 200 | 3 | 1 | 2% |
| # PART III — THE RAILROAD, END TO END | 46 | 46 | 0 | 0 | 0% |
| ## 11. Waybill: the source registry, provenance and licence lanes (`frr-src`, `f | 693 | 760 | 76 | 9 | 12% |
| ## 12. Roadbed: the network and rights twin (`frr-net`, `frr-net-sa`) | 784 | 832 | 49 | 1 | 6% |
| ## 13. Fieldbook: hidden-infrastructure inference (`frr-infer`) | 506 | 594 | 113 | 25 | 27% |
| ## 14. Test Track: sealed synthetic railroads | 895 | 1077 | 191 | 9 | 22% |
| ## 15. Train Sheet: the simulation kernel | 1537 | 1674 | 161 | 24 | 12% |
| ## 16. Trip Plan: the operating plan (`frr-plan`) | 606 | 678 | 88 | 16 | 17% |
| ## 17. Hump: yards and terminals (`frr-yard`) | 428 | 477 | 57 | 8 | 15% |
| ## 18. Section Gang: assets, degradation, inspection and maintenance | 668 | 749 | 86 | 5 | 14% |
| ## 19. Rail Mill: materials, physics generators and the frankensim rail-v1 exten | 430 | 502 | 74 | 2 | 18% |
| ## 20. Extra Board: crews, hours of service and workforce (`frr-crew`) | 605 | 639 | 53 | 19 | 12% |
| ## 21. Yard Check: calibration, identifiability and the truth signal | 977 | 1018 | 45 | 4 | 5% |
| ## 22. Tariff: commercial — demand, pricing, cost and interchange | 906 | 1002 | 114 | 18 | 15% |
| ## 23. Paymaster: accounting through franken_accounting, the truth ledger and th | 827 | 964 | 145 | 8 | 19% |
| ## 24. Train Order: DecisionCards, the value of sample information and the scena | 375 | 552 | 193 | 16 | 56% |
| ## 25. AFE: the capital program as a set function | 465 | 546 | 96 | 15 | 24% |
| ## 26. Rule Book: regulation and operating rules as versioned data, compliance s | 634 | 691 | 63 | 6 | 11% |
| # PART IV — THE GYM AND THE AGENT (Roundhouse, Interlocking, Dispatcher, Cab) | 46 | 46 | 1 | 1 | 4% |
| ## 27. Roundhouse I: the environment (`frr-gym`, `frr-belief`) | 758 | 856 | 122 | 24 | 19% |
| ## 28. Roundhouse II: scoring, anti-reward-hacking and qualification (`frr-arena | 694 | 842 | 185 | 37 | 32% |
| ## 29. Interlocking: authority, effect classes and the ladder (`frr-authz`, `frr | 657 | 750 | 120 | 27 | 22% |
| ## 30. Dispatcher: the reference company agent (`frr-agent-ref`) | 365 | 401 | 44 | 8 | 14% |
| ## 31. Cab: surfaces and agent ergonomics (`frr-verbs`, `frr-cli` `frr`, `frr-da | 445 | 445 | 9 | 9 | 4% |
| # PART V — SUBSTRATE, SUITE AND ENGINEERING | 2 | 2 | 0 | 0 | 0% |
| ## 32. Units, money, time and coordinate reference systems | 384 | 451 | 75 | 8 | 22% |
| ## 33. Ballast: the runtime | 194 | 195 | 1 | 0 | 1% |
| ## 34. Suite consumption: what FrankenRailroads takes from its siblings, and how | 107 | 205 | 107 | 9 | 108% |
| ## 35. Workspace, crate map and budgets | 238 | 303 | 73 | 8 | 34% |
| ## 36. Numerics posture and determinism | 110 | 111 | 1 | 0 | 1% |
| ## 37. Security, confidentiality, safety and the exclusions | 143 | 143 | 3 | 3 | 4% |
| ## 38. Industry interoperability inside a closed universe | 98 | 98 | 0 | 0 | 0% |
| # PART VI — VERIFICATION, GATES, RISKS AND OPEN QUESTIONS | 8 | 8 | 0 | 0 | 0% |
| ## 39. Geometry Car: verification (`frr-harness`, `frr-bench`) | 261 | 308 | 48 | 1 | 19% |
| ## 40. The gate register | 597 | 621 | 41 | 17 | 10% |
| ## 41. Risks and the pre-mortem | 69 | 69 | 0 | 0 | 0% |
| ## 42. Open questions and the decision rule | 250 | 258 | 8 | 0 | 3% |
| # PART VII — DELIVERY | 4 | 4 | 0 | 0 | 0% |
| ## 43. Milestones M0–M6 (and Week 0, and the partner branch M-P) | 275 | 284 | 15 | 6 | 8% |
| ## 44. Work packages | 310 | 317 | 50 | 43 | 30% |
| ## 45. Seed beads | 555 | 668 | 189 | 76 | 48% |
| # APPENDICES | 2 | 2 | 0 | 0 | 0% |
| ## Appendix A · Glossary | 256 | 265 | 21 | 12 | 13% |
| ## Appendix B · Brenner verdict register and ID crosswalk | 188 | 215 | 28 | 1 | 15% |
| ## Appendix C · Idea-wizard: 30 → 5 → 15 | 46 | 46 | 0 | 0 | 0% |
| ## Appendix D · EV matrices and the galaxy-brain card index | 108 | 108 | 7 | 7 | 13% |
| ## Appendix E · Mathematics compendium | 221 | 237 | 19 | 3 | 10% |
| ## Appendix F · Upstream asks | 65 | 67 | 2 | 0 | 3% |
| ## Appendix G · Evidence register index | 69 | 69 | 0 | 0 | 0% |
| ## Appendix H · Fold-ins from the Brenner adjudication and the MOR audit | 105 | 105 | 0 | 0 | 0% |
| ## Appendix I · The deep research corpus | 54 | 54 | 1 | 1 | 4% |
| ## Appendix J · The free public data catalog (US, Canada, Mexico) | 254 | 254 | 6 | 6 | 5% |
| ## Appendix K · Process record | 158 | 189 | 31 | 0 | 20% |
| ## Appendix L · Binding rulings register (MF and ID) | 98 | 99 | 7 | 6 | 13% |

## IDs lost (0)
none

## IDs new (214)
A-01, A-02, A-03, A-04, A-05, A-06, A-07, A-08, A-AUTH-5, A-GYM-13, A-GYM-14, A-MAT-7, BD-0328, BD-0329, BD-0330, BD-0331, BD-0332, BD-0333, BD-0334, BD-0335, BD-0336, BD-0337, BD-0338, BD-0339, BD-0340, BD-0341, BD-0342, BD-0343, BD-0344, BD-0345, BD-0346, BD-0347, BD-0348, BD-0349, BD-0350, BD-0351, BD-0352, BD-0353, BD-0354, BD-0355, BD-0356, BD-0357, BD-0358, BD-0359, BD-0360, BD-0361, BD-0362, BD-0363, BD-0364, BD-0365, BD-0366, BD-0367, BD-0368, BD-0369, BD-0370, BD-0371, BD-0372, BD-0373, BD-0374, BD-0375, BD-0376, BD-0377, BD-0378, BD-0379, BD-0380, BD-0381, BD-0382, BD-0383, BD-0384, BD-0385, BD-0386, BD-0387, BD-0388, BD-0389, BD-0390, BD-0391, BD-0392, BD-0393, BD-0394, BD-0395, BD-0396, BD-0397, BD-0398, BD-0399, BD-0400, BD-0401, BD-0402, BD-0403, BD-0404, BD-0405, F-DR, FD-FA-RAIL-17, FD-FA-RAIL-18, G-DEC-12, G-DEC-13, G-ECON-11, G-FA-10, G-FA-11, G-REG-7, G-REG-8, GATE-ARENA-5, GATE-CAP-5, GATE-DEC-4, GATE-DEC-5, GATE-DEC-6, GATE-ECON-11, GATE-GEN-ADVERSARY, GATE-GYM-8, GATE-HARN-6, GATE-HARN-7, GATE-HARN-8, GATE-KERN-10, GATE-MAT-5, GATE-PLAN-6, GATE-SUITE-10, ID-58, KILL-ARENA-ATTRIB, KILL-CAP-3, KILL-DEC-2, KILL-ECON-4, KILL-GEN-3, KILL-GYM-ACTIVE, KILL-MAT-6, KILL-PLAN-SUIT, KILL-SUITE-3, NS-11, OPEN-CAP-5, OPEN-DEC-4, OPEN-GEN-5, OPEN-INF-10, OPEN-INF-11, OPEN-KERN-12, OPEN-MICRO-5, OPEN-SUITE-3, PO-ARENA-10, PO-ARENA-11, PO-ARENA-12, PO-ARENA-13, PO-ASSET-10, PO-AUTH-13, PO-AUTH-14, PO-CAP-10, PO-CAP-9, PO-CREW-10, PO-CREW-11, PO-DEC-10, PO-DEC-11, PO-DEC-12, PO-DEC-9, PO-DET-7, PO-DET-8, PO-DET-9, PO-ECON-14, PO-ECON-15, PO-FA-12, PO-FA-13, PO-FA-14, PO-FA-15, PO-GEN-7, PO-GYM-16, PO-GYM-17, PO-GYM-18, PO-INF-13, PO-INF-14, PO-INF-15, PO-KERN-21, PO-KERN-22, PO-KERN-23, PO-MAT-9, PO-MICRO-6, PO-MICRO-7, PO-PLAN-10, PO-PLAN-11, PO-PLAN-12, PO-REG-10, PO-REG-9, PO-SRC-13, PO-SUITE-2, PO-YARD-7, PO-YC-10, PO-YC-9, RC-140, RC-220, RC-221, RC-222, RC-320, RC-321, RC-322, RC-323, RC-410, RC-411, RC-412, RC-413, RC-414, RC-415, RC-416, RC-530, RC-531, RC-532, RC-533, RC-620, RC-621, RC-731, RC-732, RC-733, RC-734, RC-735, RC-850, RC-851, RC-852, T-ASSET-9, T-GYM-12, WP-66, WP-67

## MULTI-DEF candidates outside registers (0)

## Sections >20 lines with no evidence label (0)
none

## 'reconcil*' lines needing manual ID-40 check (26)
- L10452: | GATE-CREW-1 (amended by R3 review C item 1; r7, DR OP-10, OP-12) | Shortline-1 crew desk runs end to end with PO-CREW-1…11 green, including the company-run pa
- L10903: | YF1 Linear balance fit (was R1 "Linear reconciliation"; briefly F1) | Fit extensive quantities to identities with weighted constraints, nonnegativity, and exp
- L11312: **DESIGN** · Adapt Touchstone's `ReconciliationCertificate` and InvestigationCase workflow (mining §20.5–20.11,
- L11313: lines 4057–4207), with one stated deviation. Touchstone calls agreement with mined reality "reconciliation". Rail has no
- L11587: pub urcs_view: Option<UrcsView>,           // side view only; shown on the reconciliation line
- L11635: **Why separate types instead of a `level` field and a runtime check.** B5 §9.5 proposed a `CostModelLevel` field plus guards. A field can be ignored by a carele
- L11673: - **Escalation.** An unknown resource load, a reachable threshold crossing or a query outside the audited scope escalates to C3 or to an admitted DR-5 bound. St
- L11698: #### 22.4.4 The reconciliation line
- L12355: | Out | §24 Train Order | `DecisionCost`, contribution ladders, reconciliation lines, demand ranges and equilibrium status |
- L13026: - *Internally generated facts* (depreciation, internal capitalization, reserves, payroll) may use an independently controlled internal-record path: source-data 
- L13176: - **`LocalOnly`.** The local firm posts its own valid receivable or payable and reports a reconciled payment from its own evidence.
- L13514: pub reconciliation: Option<ReconciliationLine>,      // §22.4: decision cost vs certified actual vs URCS view
- L13639: pub struct ReconciliationLine { pub decision_cost: Money, pub certified_actual: Option<Money>, pub urcs_view: Option<Money>,
- L13899: | In | §22 Tariff | Decision costs by level, C3 surfaces, reconciliation lines, demand ranges and equilibrium status |
- L17334: fn query(&self, key: &ConnectorKey) -> SendOutcome;                     // reconcile by key (§29.7 step 7)
- L18285: **Retry class (r4; fresh-eyes Cab #2).** Each registry row carries a default `retry` class, copied into the `Refusal` object: `exact` (resend the same request),
- L18295: Bold codes are new in this part. **Round 7 (r7).** Codes 320–323, 620–621 and 850–852 are this part's new codes; 220–221 (D3), 410–415 and 731–734 (D5) and 530–
- L20117: reconciliation.
- L20136: support × vintage × evidence role (CF-05). They are never called reconciliation. The claim lint GATE-EPI-7 enforces this.
- L20149: **Why (DESIGN).** Mining's Touchstone used "reconciliation" for agreement with mined reality (mining:7177). Rail has no such
- L20150: record on public data: a public holdout is a different estimand with its own support, and calling it reconciliation would let a
- L20512: pub enum CheckKind { KnownAnswer, Parity, Holdout, Prospective, Reconciliation, Performance, Integrity, DecisionEvidence }
- L20531: (the public legs of `ValidatedScoped`), `Reconciliation` and `Performance`. `Integrity` and `DecisionEvidence` have no
- L23069: | — (new, r4) | Release outcome indeterminate: an effect may have been released; reconcile by key, never retry blindly | RC-314 | **RC-314** | 3xx; exit 9; retr
- L24291: | ID-16 | Refusal-code ranges (D8 vs D5) | Families: 1xx protocol, 2xx evidence and source, 3xx authority and capability, 4xx actor-visible safety and legality 
- L24305: | ID-30 | Kernel refusal codes (D5: RC-701…706, 521…524, 608, 241, 131, 132) vs D8's mapping | Apply the ID-16 families. D10a reconciles to one table in §31 (th
