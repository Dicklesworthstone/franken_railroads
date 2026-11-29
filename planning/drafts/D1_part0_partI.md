<!--
Drafter: D1 (Claude subagent). Date: 2026-11-27.
Assignment: title block, PART 0 (§0.1–0.7), PART I (§1–5), Appendix A (Glossary).
Sources read:
  - planning/drafts/_DRAFTER_BRIEF.md (all); planning/PLAN_SPINE.md (all);
  - planning/brenner/B8_adjudication_and_verdict_register.md (all); planning/brenner/B7_cross_family_attack.md (all); planning/brenner/BRIEF.md (all);
  - MOR_CASE.md (all, including Errata ERR-1…5);
  - deep-research-results-chatgpt.md (all 559 lines; cited as DR:line);
  - planning/idea_wizard/IW_codex_30_5_15.md (all);
  - B1 §0 and gate table (B1:1–60, 1001–1012); B2 §0 and §9 gates (B2:1–70, 1056–1067); B3 §0, §9.6–§9.9, §9.12–§9.14, A-001–A-007 (B3:1–40, 255–300, 560–720, 770–960); B4 §0 and gate/kill table (B4:1–100, 1201–1215); B5 §0, §9.5, §9.12–§9.13 (B5:13–40, 492–502, 777–846); B6 §0 and gates (B6:1–50, 737–753);
  - planning/research/R2_mining_plan_template.md §1–§3;
  - franken_mining COMPREHENSIVE_PLAN…FRANKENMINING.md lines 1–515 and 8376–8456 (cited as mining:line).
Not read: .mor/ raw files (spine §3: under independent audit at round 0; the audit is now complete, see below).
Round 1 (integrator I1, 2026-11-27): the MOR audit is complete (run 20261127T233033Z) and binds through
planning/MOR_FOLD_IN.md (MF-1…MF-18); operator rulings bind through planning/INTEGRATION_DECISIONS.md (ID-1…ID-49).
The raw .mor/ passes are still not read. Integration log: planning/rounds/R1_integration_I1.md.
Round 2 (integrator I1, 2026-11-27): Review A items 7–10, Review F item 11 (Appendix A only), the fresh-eyes
validation items R1–R14 and fix 8 for Part 0, Part I and Appendix A, and the VALIDATION_round1 residual for §3
applied. The binding-ruling cutoff is now ID-57. Integration log: planning/rounds/R2_integration_I1.md.
Round 3 (integrator I1, 2026-11-28): Review A items 10–11 (title block, §0.2, §0.4, §0.5, §2), Review F item 9
(Appendix A.2 only), R2_carryover CO-5 and CO-10 (Appendix A.1), and the R2 fresh-eyes bloat items B3, B4 and B5 and
the §0.4 at-a-glance split. Integration log: planning/rounds/R3_integration_I1.md.
Round 4 (integrator I1, 2026-11-28): Review A items 7–8, Review F items 9 and 11 (Appendix A only), R3 carry-over CO3-6,
CO3-7/CO3-op-4, CO3-9 (2)–(4) and CO3-op-6. Integration log: planning/rounds/R4_integration_I1.md.
Round 5 (integrator I1, 2026-11-28): Review A items 6, 8 and 9, Review F item 9 (Appendix A only) with an F1
companion in §1.11, R4 carry-over CO4-I5-6, CO4-I4-5, CO4-I2-5 (glossary) and CO4-I6-5 (§0.4), the stale BET-9
pointer, and the R4 fresh-eyes Flow D check (CAD). Integration log: planning/rounds/R5_integration_I1.md.
Round 6 (integrator I1, 2026-11-28): Review A item 3 (BET-9), Review F item 8 (Appendix A only), R5 carry-over
CO5-I2-3 (a) (§0.7 Parity row), and the A.2 evidence-cut row synced with Review A item 2. Integration log:
planning/rounds/R6_integration_I1.md.
Round 7 (integrator I1, 2026-11-28): the external GPT-family deep review ("DR"): EX-05 (§0.1, §0.3, §0.4, §1.6, §4.2),
A-08 (new NS-11), EX-01 (NS-3, A.1 FAF), EX-04 (§0.7), OP-01/02/03 (A.1 rows), and the derivative text of E01, E02,
E05, E06 and DR §9 items 1–2 (§0.4, §2 BET-11, §4.1, NS-1, NS-10, A.2). Integration log:
planning/rounds/R7_integration_I1.md.
-->

# COMPREHENSIVE PLAN FOR FRANKEN_RAILROADS

> **FrankenRailroads** (`franken_railroads`; crates `frr-*`; binaries `frr`, `frrd`, `frr-mcp`, `frr-tui`, `frr-release`; Gymnasium annex `frr-py`)
> is a pure-Rust, bottom-up simulation system, gym and agent-management platform for the freight railroads of the
> United States, Canada and Mexico. It models a railroad from the track up through operating rights, service,
> traffic and money. AI agents can run whole simulated railroad companies end to end inside it, under an authority
> model that has no movement or safety-critical effect type at all. Every number it emits says how it is known.
> An admitted filing can be reproduced exactly at its own scope, and every model claim about real carrier operations
> waits for measured error on its own functional (§6.5).

| Field | Value |
|---|---|
| Document | `COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md` |
| Version | 0.1, first comprehensive plan, assembled from ten parallel drafts (D1–D10) written against one binding spine. Appendix K records the review rounds incorporated in this assembly. |
| Date | 2026-11-27 (revised 2026-11-28) |
| Status | PLAN. No franken_railroads code exists (MOR_CASE, Source Access). Every capability statement in this document is DESIGN or TARGET unless it is labelled FACT. |
| Worked example | `~/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md` (E004, E010) |
| Substrates | asupersync 0.7.0 and the franken suite (E003, E040); frankensim and its materials database, extended (E003, §19); franken_accounting (FA) as the book of record (§23) |
| Binding inputs | `planning/PLAN_SPINE.md`; `planning/brenner/B8_adjudication_and_verdict_register.md` (wins over the spine and over B1–B7); `planning/MOR_FOLD_IN.md` (MF-1…MF-18, same standing as B8); `planning/INTEGRATION_DECISIONS.md` (reviewed through ID-57 for this assembly, same standing, including its explicit supersessions such as ID-42 over ID-16). Appendix L reproduces every MF and ID ruling verbatim, generated from these two files. Appendix K records the assembled input revision or digests and this ruling cutoff. |
| Process artifacts | `MOR_CASE.md`; `planning/research/R1–R5`; `planning/brenner/B1–B8`; `planning/idea_wizard/IW_codex_30_5_15.md`; `planning/drafts/D1–D10`; `planning/rounds/` (§0.6, Appendix K) |

**Status.** This is a plan, not a status report. Nothing in it is implemented in the §0.2 sense. Its first
checkable outputs are due in Week 0 (2026-11-27 → 2026-12-31: the EP 724 archive, before 2026-12-31) and in M0
(months 0–3, 2026-12-01 → 2027-02-28). Month 0 is December 2026. Week 0 is placed "before month 0" on the ladder
because it starts first, but its window runs to 2026-12-31 and so overlaps M0's first month (§43.2; §1.11).

**Abstract.** FrankenRailroads builds a deterministic, rights-aware model of North American freight railroading in
five layers: physical, rights, service, traffic and commercial. Its network twin (Roadbed) comes from free public data
with provenance and physically separate licence lanes (Waybill; E080–E096). Its sealed synthetic railroads (Test
Track) let AI, operations-research and human agents run whole companies and be scored. The first company is the short
line Shortline-1 in M1; Class I corridors and a three-country aggregate scenario follow. Scoring applies hard
requirements on safety exposure, law, conservation and contracts first, and then ranks by long-run discounted truth
cash value. The authority model (Interlocking) has no movement or safety-critical effect type: dispatch output is
advice, and in the default real-world envelope (R3) effects are drafts that humans execute through a named approval
path. Realism is earned functional by functional against public evidence: Yard Check qualifies each measured functional
at the scope of its receipt, and an integrated real-network output says `reality: no-claim` until its own binding
inputs and outcomes qualify. FA certifies eligible sampled episodes to the cent.
frankensim gains a rail materials and physics extension (Rail Mill), gated pack by pack and kept off the critical
path. The plan is ambitious in scope and strict in its claims (B8 §3).

**How to read this document.** Part 0 sets the rules: labels, what "implemented" means, identifiers, who should read
what, and hygiene. Part I gives the thesis, the bets that could falsify it, the readers, the goals and the North-Star
scenarios. Part II (Gauge) defines how anything in the system is known. Part III walks the railroad end to end, one
codename per section. Part IV covers the gym, the authority model, the reference agent and the surfaces. Part V covers
the substrate. Part VI covers verification, the gate register, risks and open questions, and Part VII covers delivery.
Appendices A–L hold the glossary, the verdict register and ID crosswalk, the process record and the generated register
of binding rulings (Appendix L). §0.4 tells each kind of reader where to start. Every substantive statement carries
one label (§0.1). Railroad terms are defined in Appendix A.

---

# PART 0 — DOCUMENT CONTROL

## 0.1 Normative language and evidence labels

The words MUST, MUST NOT, SHOULD, SHOULD NOT and MAY follow RFC 2119. Every load-bearing statement carries exactly one
of the labels below, in bold (mining:24–37 is the model).

| Label | Meaning | Required with it | Who may change it |
|---|---|---|---|
| **FACT** | Checked against a cited source. | An anchor of one of the forms below. Code facts cite `repo/path:line` that the author actually opened. | Only new evidence |
| **FACT[U]** | Stated by a cited source that this plan has not re-verified against a primary source. Used mainly for the deep research's industry figures and for standard railroad usage. | The secondary anchor (for example `DR:146`). It MUST NOT serve as a gate threshold, a legal predicate or a calibration target until it is verified. | Verification promotes it to FACT; contradiction strikes it |
| **DESIGN** | A commitment this plan makes. | Its rationale, plus the B8 verdict where one exists. | An ADR (`ADR-nn`) |
| **HYPOTHESIS** | A testable belief. | Its falsifier and the test that would fire it. | The named test |
| **TARGET** | A number to hit. It is not a measurement until a gate records the measured value. | Its measurement method and the gate that records it. | The gate result |
| **OPEN** | Undecided or unknown. | An owner, a decision rule (§42) and the default used meanwhile. | The owner's decision |

**Anchor forms.**

| Form | Example | Refers to |
|---|---|---|
| `E###`, `U##`, `ERR-n` | E084, U03, ERR-2 | Evidence rows, pivotal unknowns and errata in `MOR_CASE.md` |
| `Bn:line` | `B4:278` | A line of Brenner pass file Bn |
| `Bn H-nnn`, `Bn T-nnn`, `Bn A-nnn`, `Bn EV-nnn` | B2 H-003 | A hypothesis, test, assumption or evidence item local to that pass. These short IDs are not plan IDs |
| `C-Bn-nn` | C-B2-01 | A critique in the GPT-family attack, B7 |
| `B8 §n`, `CF-nn`, `DR-n`, `OD-nn` | CF-05, DR-3, OD-02 | B8 sections, cross-file resolutions, disagreement-register entries and owner decisions |
| `DR:line` | DR:146 | A line of `deep-research-results-chatgpt.md`, a secondary source |
| `I-nn` | I-01 | An idea in the idea-wizard pass |
| `Rn §k` | R4 §0.3 | A research hand-back in `planning/research/` |
| `mining:line` | mining:200 | A line of the franken_mining plan |
| URL | — | Only URLs already present in the inputs, including review-round files, and opened by the citing author, who records the retrieval date. A URL that no input contains is not an anchor |

`DR:line` (colon) is the deep research. `DR-n` (hyphen) is the B8 disagreement register. They are never interchanged.

**Plan-wide rules.**
1. A number without a label is a defect in the plan.
2. Illustrative numbers say "(illustrative)". All galaxy-brain card values (`GB-*`) are illustrative unless tagged FACT.
3. The MOR errata apply everywhere:
   - ERR-1: E102's task-per-event overhead is 44–107 s per simulated day at 10⁷ events, not 100–230 s.
   - ERR-2: FRA Form 55 is a system × month marginal for Class I carriers. It is not spatial for them.
   - ERR-3: the broad vulnerability self-limit is an owner choice (OD-06), not a legal minimum.
   - ERR-4: 49 CFR Part 1145 was vacated on 2025-07-08, and Part 1144 is in force under a repeal proposal (EP 788,
     Federal Register 2026-01-09; ID-27).
   - ERR-5: the loss-function ranking and the scope exclusion "free data only unless a partner appears" are
     case-author defaults that the owner may override (OD-10, MF-14), except where the law independently bars the
     action. The exclusion "no real-time control of any real train" also originated as a case-author default, but the
     operative NONGOAL-01 follows B8 §1.3 and ID-51: every item in that row is movement authority or a
     safety-critical determination governed by at least one legal floor, so OD-10 cannot lift it, and any change
     needs a B8 amendment and a legal-floor review (MF-13). §4.2 names the kind of limit that applies to each item.
4. The deep research is a secondary synthesis (MOR_CASE, Source Access). A figure taken from it is FACT[U] unless the
   plan cites its primary source.
5. Labels classify statements *in this plan*. The system's outputs carry their own evidence colours (Verified,
   Validated, Estimated), knowledge states and reality flags (§7 Gauge). A DESIGN statement in the plan never makes a
   system output Verified. A composite inherits the weakest applicable evidence in its required input closure. A
   separate, scoped qualification receipt may establish new standing for the exact functional it tested (NL-1, CF-05).
6. **Owner choice versus law.** Where the plan uses a default chosen by the case author or set in B8 §6, it says so and
   names the OD. Where the law bars an action, the plan says that, and no OD can lift it. Movement and
   safety-critical authority is the main case. The law reserves movement authority to qualified, railroad-designated
   persons, and §26 and §29 record the jurisdiction-specific floors (MF-13). Separately, B8 §1.3 and ID-2 make the
   absence of EC-5 from the effect type a binding project invariant that no rung, delegation or OD lifts. The two
   controls differ: an owner-default scope choice (OD-10) is not the same thing as a missing effect constructor.
   **Name the kind of limit (DESIGN; r7, DR EX-05).** Every stated limit names which kind it is: qualified-person
   responsibility, railroad designation, required approval or certification, a prohibition in a particular context,
   unavailable evidence, or this project's present exclusion. A legal floor on who holds an authority, or on which
   systems need approval, is not a statement that software cannot take part in an approved control system: 49 CFR
   §236.901 regulates processor-based signal and train control products and aims to facilitate their development, and
   §236.1005(a)(2) requires PTC to integrate authorities and indications with warning and enforcement (FACT,
   https://www.ecfr.gov/current/title-49/subtitle-B/chapter-II/part-236/subpart-H/section-236.901 and
   …/subpart-I/section-236.1005, from the R7 review, read 2026-11-28). The project's own exclusion is binding through B8 §1.3. It is not a statute, and no surface may word
   it as one. The binding texts say the same, as amended in r7 by operator ruling (ID-58 (c)). MF-13: "These floors
   constrain qualification, designation and approval. They are not a categorical bar on software". ID-51: a legal
   floor "does not make software involvement in an approved control system unlawful". B8 §1.3's movement row now
   reads "CP (project invariant over legal floors)" (was "CP (legal floor)").

## 0.2 What "implemented" means

A capability is *implemented* only when all seven conditions hold (spine §11, adapted from mining:39–53).

| # | Condition | What proves it | Checked by |
|---|---|---|---|
| 1 | The code exists in the named crate (spine §8, §35), within that crate's LOC cap. | The crate path and the budget line. | CI; the budget-overrun protocol (§35) |
| 2 | Its proof obligations have passing tests in `frr-harness`. | The PO table of the owning section, with test IDs. | CI |
| 3 | Mutation potency is shown: a planted defect makes the tests fail. | One mutation fixture per PO. | The mutation lane of Geometry Car (§39) |
| 4 | It is reachable from the Cab verb registry, or explicitly marked internal. | A `frr-verbs` entry, or an `internal` marker with a reason. | A registry check in CI, run in both directions |
| 5 | Its determinism class (D0–D4) is declared and checked. | The declared class plus the evidence that class requires. D0: the exact contract and a reference replay. D1/D2: digest parity over the declared backend set, or within each pinned backend. D3: the registered numerical tolerance plus separately tested decision agreement. D4: producer classification, exact capture at the replay boundary, and verification of any separately declared fixed-input replay class. | §36; the §39.4 checker selects the required receipt by class |
| 6 | Its claims carry Gauge labels with evidence roles: every substantive output carries Gauge labels and an explicit evidence-role disposition. | A `Claim`, or a typed artifact with resolvable Claim references (§8.1, `PO-EPI-8`). Each Claim carries §7.2's `RoleBinding`: its evidence role (Calibrate, Validate or Monitor), or the explicit `NotEvidenceForFitOrScore` disposition for an output outside fitting or scoring. | The no-laundering checks (§7), `PO-EPI-5` and `GATE-EPI-7`; the §39.4 checker resolves the Claim references and role dispositions |
| 7 | Its docs and `doctor` checks are updated. | The docs diff and a `frr doctor` check for the capability. | Review; the doctor test |

Anything short of all seven is *partial*. Every status document MUST call it partial.

**Applying the conditions (DESIGN).**
- **Runtime-shell crates.** These are the crates that depend on asupersync: `frr-runtime`, `frr-daemon`, `frr-cli`,
  `frr-mcp`, `frr-fa-bridge`, the `frr-src` fetchers and `frr-release`. They meet condition 2 only when every
  protocol they take part in also has LabRuntime tests for cancellation, crash and drain (mining:49; E048). That
  includes cancel-to-drain under sweep load (C-B2-04).
- **Pure model crates.** These meet condition 5 at their declared class. The meso kernel's class is D0 (B2 §0). An
  integrated run is certified at the weakest participating class (CF-03).
- **Captured external actions.** A D4 producer and a D2 replay from its action log carry separate receipts (§36.2
  records an integrated class and a fixed-input replay class). The §39.4 checker is exercised with a D3 case that
  meets its numerical tolerance but flips a binding decision, which must fail the decision check, and with a D4 run
  whose D2 replay succeeds, which keeps D4 on the integrated run and D2 on the declared replay. A replay digest
  alone therefore never promotes a D4 result, and a correct D3 tool is never rejected for lacking a bitwise digest.
- **"Reachable" means generated.** The verb's schema, refusals and exit codes come from `frr-verbs`. A hand-written
  surface path does not count, because hand-written paths are how the contradictions in C-B3-01 arose.
- **Potency for stochastic code** uses an unrelated extra draw in one arm, never a policy compared with itself
  (C-B2-03).

**Four status words, never conflated (DESIGN).** None of them implies another.

| Word | Meaning | Decided by |
|---|---|---|
| **Implemented** | The seven conditions above hold. | CI and review |
| **Qualified** | A sealed-family qualification receipt exists for a named frozen agent artifact or method, on a named task family. | `frr-arena` (§28) |
| **Validated (scoped)** | A functional's claim on one estimand × support × vintage × evidence role passed its holdout or prospective gate (CF-05). | Yard Check (§21) |
| **Released** | A real-world effect passed Interlocking at its rung, in the separate release process (DR-3). The default envelope is R3, drafts only (OD-02). | `frr-release` (§29) |

So an implemented kernel running a qualified agent on an unvalidated real network produces `reality: no-claim` output
and releases nothing.

## 0.3 Stable identifier prefixes (never renumbered; retired IDs are tombstoned)

**Rules.**
1. An ID, once published in this plan, keeps its meaning forever. A retired ID stays in the register as a tombstone,
   with its retirement reason and date.
2. A B-file ID that the plan adopts is re-keyed into this scheme, with its provenance inline, for example
   "`GATE-YC-PARTNER` (was B4 GATE-B4-PARTNER)". The section that owns the subject does the re-keying. Until then, other
   sections cite the B-file ID with its file, for example "B5 KILL-COST-1 (re-keyed in §22)", now `KILL-ECON-1`.
   Appendix B.5 holds the crosswalk, and once it lists a plan ID, other sections cite that plan ID with the B-file ID
   as provenance.
3. A B-file guard (`G-NET-*`, `G-MONEY-*`) is re-keyed by its owning section: into `G-<AREA>-n` if it stays a Gauge
   guard on a claim or verb (ID-24; for example `G-ECON-2`, was B5 G-MONEY-2), into `GATE-` if it is a measured
   condition for advancing, or into `PO-` if it is a deterministic check with a test.
4. Every plan ID resolves to its owning registry from the table below. §40 indexes gates, kills and proof obligations
   as specified in §39–§40. Appendix B.5 maps adopted or re-keyed source IDs. A lint validates definitions and
   references against those owners, including declared aliases and tombstones. A prefix that none of them owns is a
   plan defect.

**Plan identifiers.**

| Prefix | Object | Example | Owned or registered in |
|---|---|---|---|
| `GOAL-nn` | Goal | `GOAL-02` | §4.1 |
| `NONGOAL-nn` | Non-goal, with its basis (law with the kind of limit, binding project invariant, owner statement or default; §0.1 rule 6) | `NONGOAL-01` | §4.2 |
| `ANTI-nn` | Anti-goal: something that makes the product worse even if requested | `ANTI-01` | §4.3 |
| `BET-n` | Thesis bet with falsifier | `BET-4` | §2 |
| `NS-n` | North-Star scenario | `NS-3` | §5 |
| `PO-<AREA>-n` | Proof obligation: an invariant with a test | `PO-KERN-3` | Owning section; §40 |
| `GATE-<AREA>-n` (or named) | Gate: a measured condition that must hold to advance | `GATE-YC-PARTNER` | Owning section; §40 |
| `KILL-<AREA>-n` (or named) | Kill criterion: if it fires, the named design is demoted or removed | `KILL-PHYS-GYM` | Owning section; §40 |
| `OPEN-<AREA>-n` | Open question, with owner and decision rule | `OPEN-NET-2` | Owning section; §42 |
| `A-<AREA>-n` | Assumption, with what breaks if it is false | `A-KERN-2` | Owning section |
| `G-<AREA>` (or `G-<AREA>-n`) | Gauge guard on a claim or verb (ID-24) | `G-ECON-2` | §8; owning section |
| `T-<AREA>-n` | Plan test ID for a re-keyed B-file test; AREA is the B-file's home area and n is kept (ID-23) | `T-KERN-1` (was B2 T-001) | Owning section; App. B.5 |
| `GB-<AREA>-n` | Galaxy-brain card: a bold idea with its own falsifier | `GB-ECON-2` | Owning section; Appendix D |
| `OD-nn` | Owner decision. OD-01…OD-11 are fixed by B8 §6 | `OD-02` | B8 §6; §42 |
| `ADR-nn` | Architecture decision record | `ADR-07` | §42 and `docs/adr/` |
| `NL-n` | No-laundering rule | `NL-4` | §7 |
| `EC-n` | Effect class. EC-5, movement and safety-critical, is reserved and absent by construction (B3:837) | `EC-2` | §29 |
| `R0`…`R5` | Authority rungs: sim, public replay, shadow, recommend, delegated, delegated binding | `R3` | §29 |
| `D0`…`D4` | Determinism classes: D0 exact, D1 bitwise across backends, D2 bitwise per backend, D3 tolerance, D4 unspecified or external | `D2` | §36 |
| `T0`/`T1`/`T2` | Fidelity tiers: macro screen, meso kernel, micro compiler | `T1` | §15 |
| `C0`…`C4`, `R`, `S` | Cost classes (B5:496–502) | `C3` | §22 |
| `ARH-nn`, `F-nn`, `NC-<NAME>` | Anti-reward-hacking audits, foil agents, negative controls (B3:624–672) | `ARH-06`, `F-04`, `NC-STALE` | §28 |
| `DH-<DESK>-n` | Default heuristic for a desk; was B3 `DR-*` (ID-14) | pattern only; §27 assigns the numbers | §27 |
| `TASK-<DESK>-n` (or named) | Gym task family, re-keyed from B3 task-family IDs `TF-*` (ID-8) | `TASK-DISRUPT`, `TASK-SHORTLINE-E2E` | §27–§28 |
| `RC-nnn` | Refusal code, from one registry (CF-07); was B3 `FRR-REF-nnn` | `RC-402` | `frr-core::refusal`; §31 |
| `LIC-n` | Licence rule | `LIC-9` | §11 |
| `FD-<UPSTREAM>-n` | Upstream ask: `FD-FSIM-RAIL-n`, `FD-FA-RAIL-n`, `FD-ASUP-n`, `FD-SUITE-n` | `FD-FA-RAIL-1` | Appendix F |
| `TF-<letter>` | Truth family for sealed evaluation (B6 TF-A, TF-B, TF-C) | `TF-C` | §14, §28 |
| `SRC-<CC>-nnn` | Source registry entry; CC is US, CA, MX, NA (multinational) or OSM | `SRC-US-001` | §11, Appendix J |
| `M0`…`M6`, `M-P`, Week 0 | Milestones; `M-P` is the partner branch | `M2` | §43 |
| `WP-nn` | Work package | `WP-07` | §44 |
| `BD-nnnn` | Seed bead, mapped one to one onto a `br` issue | `BD-0042` | §45 |

**AREA codes** (spine §6): `EPI` Gauge, `SRC` Waybill, `NET` Roadbed, `INF` Fieldbook, `GEN` Test Track, `KERN` Train
Sheet, `MICRO` Timetable, `PLAN` Trip Plan, `YARD` Hump, `ASSET`/`MOW` Section Gang, `MAT` Rail Mill, `CREW` Extra
Board, `YC` Yard Check, `ECON` Tariff, `FA` Paymaster, `DEC` Train Order, `CAP` AFE, `REG` Rule Book, `GYM`/`ARENA`
Roundhouse, `AUTH` Interlocking, `AGENT` Dispatcher, `CAB` Cab, `RT` Ballast, `SEC` security, `HARN` Geometry Car
verification and harness (ID-43), `DET` determinism, `PERF` performance, `SUITE` suite.

**Provenance identifiers** (not plan IDs; cite them, never mint new ones): `E###`, `U##`, `ERR-n` (MOR_CASE); `H-nnn`,
`T-nnn`, `A-nnn`, `EV-nnn`, `AN-nnn`, `FX-nn` (local to their B-file); `C-Bn-nn` (B7); `CF-nn`, `DR-n` (B8); `I-nn`
(idea-wizard); `P00`…`P04` (MOR operator passes; their claims were audited in run 20261127T233033Z); `C001`…`C122`
(audited MOR claims); `MF-n` (`MOR_FOLD_IN.md`); `ID-n` (`INTEGRATION_DECISIONS.md`).

**Known collisions and the writing rule for each.**

| Collides | Rule |
|---|---|
| Rung `R3` · research report R3 · cost class `R` · STB report `R-1` · WSDOT tonnage tiers R-1…R-5 (E094) | Write "rung R3", "research R3 (`R3_franken_accounting_fit.md`)", "cost class R", "the STB R-1, Schedule 720", and "WSDOT FGTS tier R-2". The STB report is always hyphenated. |
| Carrier Class I/II/III · FRA track classes · B1's identifiability classes I/II/III (B1 H-007) | Write "carrier Class I", "track Class 4" and "identifiability class II". A bare "Class I" means the carrier class. |
| Determinism `D2` · drafter file D2 · `DR:line` · `DR-n` · B3 default heuristics `DR-*` | Drafter files appear only in the process record (§0.6, Appendix K) as "draft D2". B3's default heuristics are `DH-<DESK>-n`, never `DR-*` (ID-14). |
| `DP` decision point · distributed power | DP always means decision point. Distributed power is written DPU. |
| Fidelity tier `T1` · B-file test `T-001` · plan test `T-KERN-1` · truth family `TF-A` · B3 task-family aliases (`TF-SHORTLINE-E2E`, `TF-DISRUPT`) | Cite a plan test ID where App. B.5 registers one, with the B-file test as provenance ("T-KERN-1, was B2 T-001"); an unregistered local test is qualified by its file. A truth family is `TF-<letter>`. A task family uses its registered `TASK-…` ID, and the B3 alias stays in the crosswalk (ID-8, ID-23). |
| `C0`–`C4` cost classes · `C-B2-01` critiques | A critique always carries its `C-Bn-` stem. |
| `S` cost class (LP duals) · B1 staged gates S1–S7 | B1's S-gates are re-keyed by §12. |
| Effect classes `EC-n` · evidence rows `E###` | Different shapes. Never abbreviate either. |
| `CP` confirmed-provisional (a B8 verdict state) · control point (a dispatcher-controlled signal location) | Plan prose writes "confirmed-provisional" in full. A bare "CP" survives only in verdict tables that transcribe B8 final states (for example Part IV's, defined in §27.2) and inside quoted B8 verdict text, for example "B8 §1.3 CP"; it always means confirmed-provisional. The railroad term is always written "control point" and never abbreviated (Appendix A). |

Typed runtime identifiers (car, train, block, crew, locomotive, span, world and so on) are defined once in `frr-core`
(§32). Network, asset and resource identity follow CF-01: Roadbed owns network IDs and versioned spans, Section Gang
owns asset IDs and span mappings, and Train Sheet owns scenario-local resource IDs.

## 0.4 Reading guide

The most important sentences in this document:

1. **No movement authority, ever.** Dispatch output is advice. The movement and safety-critical effect class (EC-5:
   authorities, routes, signals, PTC, speed restrictions, track-inspection results, hazmat routing) is absent from the
   effect type. No rung, delegation or owner decision can create one (B8 §1.3; B3:837). Four flags are hard-wired false
   in every envelope: `movement_authority_issued`, `track_safety_signoff`, `regulatory_compliance_claim` and
   `real_carrier_forecast` (B3:792–798; §29, §31).
2. **Agents prepare, humans authorize: the owner default (OD-10, MF-14).** This is the plan's one statement of that
   label, and §18.1, §22.1, §23.1 and §29.1 cite it. The doctrine comes from the worked example (E011), not from an
   owner statement, and the owner's real-world envelope is still open (U03). MF-14 requires a default chosen by the case author
   to be labelled as one, so the doctrine is an owner default for every non-movement effect, which the owner may relax
   only through OD-02 (the envelope) and OD-03 (an EC-3 standing exception). Commercial standing delegation is a lawful
   owner option under E-SIGN's attributable electronic agents, not an impossibility (MF-13). Its basis and structure are
   B8 §1.3 (C-B3-01, amended) and spine principle 10: one exhaustive policy matrix (mode × rung × effect class × release
   type) generates every surface, constructor, router, envelope and receipt. R3 produces drafts only. Standing delegation
   covers only EC-2 and an approved EC-4 subset, at R4 or above. It must be earned with standing-specific evidence;
   recommendation-workflow evidence does not count (ID-58 (a)). Real-effect release runs in its own process and
   capability domain (DR-3). The default real-world envelope is R3 (OD-02; §29). Item 1 is not an owner default: the
   movement and safety-critical exclusion is a binding project invariant (B8 §1.3, ID-2) over acts that legal floors
   reserve to qualified, railroad-designated persons and approved systems (MF-13), and no owner decision lifts it
   (ID-51). §4.2 names the kind of limit for each act (r7, DR EX-05, binding wording amended in B8 §1.3, ID-51 and
   MF-13 by operator ruling, ID-58 (c); was "is a legal floor that no owner decision lifts").
3. **Full autonomy lives in simulation.** Agents may run whole simulated railroads end to end, starting with
   Shortline-1 in M1 (B8 §4.1; §27–§30).
4. **Requirements decide and long-run cash ranks.** Safety exposure, operating rules, conservation, contracts and
   legal duties decide acceptance. Discounted truth cash value, plus a terminal value based on productive continuation
   or realizable proceeds, ranks the accepted (C-B3-03). Operating ratio is never an objective (§28).
5. **Functionals, not fields.** Free data identifies particular functionals, not the segment-level field. Ask for the
   decision-relevant functional and report the support the evidence warrants. Examples are county inventory-allocated
   fuel, density class, crossing-point counts, system × month train-miles and weekly dwell at named yards. Resolution is
   an output of identifiability analysis: the likelihood-based null-space or feasible-perturbation check sets the
   supported resolution independently of the requested grid (B4 H-003; C-B4-01; §21).
6. **Sealed synthetic truth first.** The gym runs on Test Track worlds from M1. A disclosure mirror renders synthetic
   R-1, EP 724, Form 55, PUWS and tariffs from sealed truth under the real disclosure rules (B5:39). Claims about a real
   carrier wait for measured error on their own functional (§14).
7. **One authoritative kernel.** Train Sheet is a pure, integer, mesoscopic discrete-event kernel on an `i64`
   millisecond tick. It keeps a committed frontier with a strictly forward insertion rule (C-B2-01). Micro compiles
   tables and macro is a validated screen. The parallel unit is a world, never an entity. The binding reasons are
   causal order, D0 determinism and replay. Cost refutes only the task tier (one work-stealing asupersync task
   spawned and joined per event, about 44–107 s per 10⁷ events), and not the fiber tier (lighter scoped children
   that borrow and run on the same thread, `cx::fiber::scope`, about 2.7–6.9 s per 10⁷ children) (MF-3; E042,
   ERR-1; R4 §1.2; §15.2, §33).
8. **Safety is an invariant, not a reward.** The kernel computes the legal grant set, and policies choose inside it.
   Occupancy safety, deadlock detection and feasible progress are separate obligations. Hours of service are checked on
   actual duty intervals (C-B2-02; §15, §20).
9. **Cost is indexed by the decision.** On a congested resource the reference cost is C3, the paired-counterfactual
   network marginal cost with common random numbers. A bounded local approximation is admissible only when its whole
   error band preserves the decision (DR-5). URCS is a regulatory side view and is never added into a decision (§22).
10. **Capital is a set function.** Projects are valued in the bundles that clear a flow path end to end. Joint
    evaluations are forced for enabling dependencies, including bundles that cross clusters (C-B5-01; §25). Joint
    valuation does not force joint commitment. A valuation bundle can be authorized as one contingent policy whose
    stages run separately as evidence arrives, and only a commitment group is indivisible (§25's `ValuationBundle`,
    `EnablementGraph` and `CommitmentGroup`; r7, DR E05).
11. **FA is the only book of record.** It stays out of the training loop. Sampled episodes are certified by replay into
    fresh FA books, matching to the cent. Two-book settlement passes through a durable pending pair (C-B5-03; §23).
12. **Licence lanes are physical, and the exclusions are hard.** The Open, ShareAlike (OSM) and Private lanes live in
    separate stores, and taint follows the read-set. OSM operating tags sourced from employee timetables and track
    charts are quarantined (LIC-9). Intercepted radio and telemetry, security-sensitive information, the confidential
    waybill and MGT layers, leaks and trespass are excluded (E093; §11, §37).
13. **frankensim is extended, not depended on.** Rail Mill lands one rights-cleared pack with a real consumer in
    M1–M2. frankensim's own compiler, run as an external tool, validates the packs. Nothing frankensim-dependent is on
    the M0–M2 critical path (§19).
14. **Ambitious scope, strict claims.** A three-country aggregate scenario and public products ship in M2. Neither is
    presented as a forecast of a real carrier (B8 §3–§4).

**Effect classes and authority rungs at a glance (DESIGN; §29.3 owns the effect classes and §29.8 the rungs).**
Sentences 1 and 2 use these codes, and so does Part I. The two scales are independent: an effect class is what a
payload would do, a rung is how far an artifact has been promoted, and EC-n does not correspond to R-n.

| Effect class | What it covers |
|---|---|
| EC-0 | Information: recommendations, decision cards and all dispatch-desk output. Advice, not an effect |
| EC-1 | Internal plan drafts (operating plan, work orders, crew plans); per-effect approval, never standing |
| EC-2 | Minor commercial: spot quotes inside an approved band, car-order acknowledgements; standing delegation possible at R4+ |
| EC-3 | Binding commercial: contracts, tariff publications, payments; per-effect, never standing by default (OD-03) |
| EC-4 | Operational, non-movement: power assignment, empty-car orders, crew calls; only the approved subset EC-4s may be standing at R4+ |
| EC-5 | Movement and safety-critical: **absent, no variant exists**; offered as a payload it is refused (RC-307) |
| EC-6 | Corporate and strategic: capital projects, line sales, abandonment and merger filings; per-effect, by an officer or the board |

| Rung | What it allows |
|---|---|
| R0 | Simulation only |
| R1 | Public replay: runs on replayed public data, and its registered forecasts are scored on public functionals |
| R2 | Shadow: runs beside a partner's people on partner data, with no effect |
| R3 | Recommend: drafts that a human executes; the default real-world envelope (OD-02) |
| R4 | Delegated: standing release of EC-2 and EC-4s under committed-plus-pending caps |
| R5 | Delegated binding: larger caps under a board-approved delegation-of-authority row |

**Where each reader should start.**

| Reader | Read first | Then | Consult as needed |
|---|---|---|---|
| **The owner** (the decision owner in MOR_CASE's decision contract) | §0.4 above; §1.6 (thesis); §2 (bets); §4 (goals, non-goals, anti-goals); §5 (North-Stars) | §29 (the authority envelope, OD-02 and OD-03); §42 (open questions and the decision rule); §43 (milestones); §41 (risks) | Appendix B (verdicts and the owner decisions OD-01…OD-11); Appendix K |
| **An implementing AI agent** | §0.1–§0.3, §0.7; §2 (the bets that justify the gates you build) and §4 (goals, non-goals and anti-goals, including NONGOAL-01 and ANTI-05); Part II (§6–§10) | The section that owns your crate (crate map, spine §8 and §35); §32 (units, money, time); §36 (determinism); §39–§40 (verification and gates) | §44–§45 (work packages and beads); Appendix E (mathematics); Appendix F (upstream asks); Appendix L (the binding MF and ID rulings, verbatim) |
| **An AI agent using the system to run a railroad** | §0.4 sentences 1–4; §27 (environment, desks, decision points, belief twin); §31 (verbs, envelopes, refusals and repairs) | §28 (how you are scored and how gaming is caught); §29 (what you may and may not do, by rung); §30 (the reference agent you are compared against); §24 (DecisionCards) | NS-1, NS-6 and NS-9 (§5); Appendix A. If you are an OpenAI or Anthropic model, OD-01 governs your provider lane (B8 §6) |
| **A railroad operator or design partner** | §1.8 (alongside your systems); §3 (readers); §29 (the authority ladder and what each rung requires) | §37 (security, confidentiality, exclusions); §11 (the Private lane); §21 (partner data is a sealed holdout first; GATE-YC-PARTNER); §43 (the partner branch M-P) | §38 (industry interoperability); §23 (FA posting) |
| **A researcher** (OR, RL, econometrics, safety) | Part II (§6–§10); §14 (Test Track); §28 (scoring, anti-reward-hacking, qualification) | §15 (Train Sheet); §21 (identifiability); §36 (determinism); §39 (Geometry Car) | Appendix D (EV matrices, galaxy-brain index); Appendix E |
| **A public-policy or regulatory analyst** | §1 (what software gets wrong); §21 (what public data can and cannot say); §26 (law as versioned data) | §11–§12 (sources, rights graph); §22 (URCS as a side view, R/VC, C3); §37 (OD-05 density disclosure, OD-06 vulnerability self-limit) | Appendix J (free public data catalog); NS-7 |
| **A frankensim or suite maintainer** | §19 (Rail Mill); §34 (suite consumption) | §33 (Ballast); §36 | Appendix F |
| **An accountant or FA maintainer** | §23 (Paymaster) | §22 (the cost hierarchy); §36 | Appendix F (FD-FA-RAIL asks) |

## 0.5 Subsystem names

Named subsystems give each bounded context a short handle, as mining's Bedrock/Plumb/Strata do (mining:122–145). The
names are railroad argot. Each maps to its crates (spine §5, §8).

| Codename | The railroad term | Why it fits | Subsystem and crates | § |
|---|---|---|---|---|
| **Gauge** | Track gauge, the fixed distance between the rails (standard gauge is 1,435 mm, 4 ft 8½ in; FACT[U]); also a measuring instrument. | Every claim is measured against one fixed standard. | Epistemic core: planes, clocks, evidence classes, Claim, guards, forecast ledger. `frr-claim` | §6–§10 |
| **Waybill** | The document that travels with a shipment, recording origin, destination, commodity, route and charges. | A provenance record travels with every source snapshot. | Source registry, provenance, licence lanes, holdout manifests, free-data catalog. `frr-src`, `frr-ingest` | §11, App. J |
| **Roadbed** | The formation (subgrade) and ballast section on which track is laid. | Every other model stands on the network and rights twin. | Network and rights twin: claim ledger, link carrier, projections, lineage. `frr-net`, `frr-net-sa` | §12 |
| **Fieldbook** | The survey or engineering field notebook in which measurements and observations are recorded on site. | It infers what is on the ground from scattered field evidence. | Hidden-infrastructure inference: sidings, signals, track class, capacity. `frr-infer` | §13 |
| **Test Track** | A dedicated track for testing equipment under controlled conditions. | Sealed synthetic railroads where the truth is known. | Synthetic railroads, sealed truth, disclosure mirror, topology families. `frr-gen` | §14 |
| **Train Sheet** | The dispatcher's running record of train movements: times at stations, meets and delays. | The authoritative record of what moved, when. | Mesoscopic integer-tick DES kernel. `frr-kernel`, `frr-maxplus`, `frr-macro` | §15 |
| **Timetable** | The employee timetable: schedules, running times, speeds and special instructions. | It compiles the running-time and headway tables the kernel runs on. | Micro tier: running-time and headway compiler, energy. `frr-micro` | §15.x |
| **Trip Plan** | A car's planned itinerary: which blocks and trains it should make, with planned times. | It holds the operating plan that every car's itinerary comes from. | Blocking, train plan, car trip plans, empty distribution, power. `frr-plan` owns the schema and checks (solver-free); `frr-plan-solve` owns the engines (ID-57) | §16 |
| **Hump** | A hump yard, where cars are pushed over a crest and roll by gravity into classification tracks. | The archetypal terminal process. | Yards and terminals: classification, dwell, interchange tracks. `frr-yard` | §17 |
| **Section Gang** | The track maintenance crew responsible for a section of line. | Assets, their condition and the work that keeps them in service. | Assets, degradation cards, inspection, MOW, mechanical. `frr-assets`, `frr-degrade`, `frr-mow` | §18 |
| **Rail Mill** | A steel mill that rolls rail. | Where the materials and physics of rail are made. | Materials and physics generators; the frankensim `rail-v1` extension. `frr-wheelrail`, `frr-track`, `frr-fatigue`, `packs/rail-v1` | §19 |
| **Extra Board** | The pool of crew members who fill vacancies and unscheduled assignments in turn. | Crew supply under rules, rest and agreements. | Crew, workforce, labor agreements, hours of service. `frr-crew` | §20 |
| **Yard Check** | A physical walk of a yard that records every car on every track and compares it with the inventory system. | Comparing what the model believes with what was observed is the truth signal. Its public legs are parity, holdout validation and prospective scoring. Reconciliation with operating records belongs to the partner lane (MF-1, ID-40). | Calibration, identifiability, the truth signal. `frr-recon` (with `ident`) | §21 |
| **Tariff** | A published schedule of rates, rules and charges. | Prices, costs and the commercial terms of carriage. | Demand, shippers, pricing, cost hierarchy, interchange economics. `frr-econ`, `frr-demand`, `frr-interchange` | §22 |
| **Paymaster** | The railroad officer who paid wages, historically from a pay car. | The truth ledger and the bridge to the books. | Truth ledger, statement projection, metric engine, FA bridge. `frr-ledger`, `frr-fa-bridge` | §23 |
| **Train Order** | Historically, a written, numbered order from the dispatcher, repeated back and recorded, under timetable-and-train-order operation (FACT[U]). | It names the discipline of a numbered, acknowledged, recorded decision. **In this system a Train Order card is a decision record and never a movement authority** (sentence 1 of §0.4). | DecisionCards, VOI/EVSI, scenario index. `frr-decide` | §24 |
| **AFE** | Authority for Expenditure, the internal approval document for a capital project. | The capital program. | Capital as a set function; executive optimization. `frr-capital` | §25 |
| **Rule Book** | The operating rule book (GCOR, NORAC, CROR). | Rules and regulation as versioned data. Rule texts are modelled and never redistributed (E096). | Regulation and operating rules as versioned data; compliance state machines. `frr-regime` | §26 |
| **Roundhouse** | An engine house built around a turntable, where locomotives are serviced, tested and turned. | Agents are serviced, tested and qualified there. | The gym: environment, desks, decision points, belief twin, arena, foils, qualification. `frr-gym`, `frr-belief`, `frr-arena` | §27–§28 |
| **Interlocking** | An arrangement of switches and signals interconnected so that conflicting routes cannot be set. | Conflicting or unauthorized effects cannot be constructed. **It controls no real interlocking.** | Effect classes, rungs, tokens, delegations, policy matrix, release process. `frr-authz`, `frr-release` | §29 |
| **Dispatcher** | The train dispatcher, who runs a territory to the plan and handles the exceptions. | The reference company agent runs "plan plus exceptions". **It issues no movement authority; its dispatch output is advice.** | The reference company agent. `frr-agent-ref` | §30 |
| **Cab** | The locomotive cab, where the crew works the controls. | Where agents and humans operate the system. | Verb registry, `frr` CLI, `frrd`, `frr-mcp`, `frr-tui`, Gymnasium annex. `frr-verbs`, `frr-cli`, `frr-daemon`, `frr-mcp`, `frr-tui`, `frr-py` | §31 |
| **Ballast** | The crushed stone that carries the ties, spreads the load and drains the track. | The runtime everything rests on. | asupersync regions, budgets, CapSet, daemon, sweeps. `frr-runtime` | §33 |
| **Geometry Car** | A track-geometry car, which measures gauge, cross-level, alignment and surface under load. | It measures whether the build meets its specification. | Acceptance harness, fixtures, mutation potency, goldens. `frr-harness`, `frr-bench` | §39 |

**Why argot.** Mining named its subsystems in mining argot (mining:122), and the names proved memorable to readers and
agents. Three codenames, Train Order, Interlocking and Dispatcher, are the names of real movement-authority functions,
so the table states in bold what each one does *not* do. Three alternatives were rejected: plain names ("epistemic
core"), which collide across the suite; mining's names, which would confuse cross-project readers; and acronyms, which
agents mis-expand.

## 0.6 How this plan was produced (compact provenance)

The process is recorded so that review rounds can audit it. It is not a deliverable.

1. **Study of the model projects (read-only).**
   - franken_mining, the worked example: its plan's structure and doctrine, its FA bridge posture, its synthetic-truth
     generator and its frankensim posture (E004, E010–E016).
   - frankensim: capability maturity, the materials database's rail gaps, the "compose, do not enumerate" rule and the
     domain-extension template (E020–E030).
   - franken_accounting: currencies, depreciation, extension points and scale (E049–E050).
   - asupersync 0.7.0: its primitives, its cost per spawn and the version split across the suite (E040–E048).
   - franken_robotics: the gym template (§23–§24, §35; E046).
   - fastmcp_rust: version 0.14.0 pins asupersync =0.6.2 (E045; B7 §10 checked `fastmcp_rust/Cargo.toml:18,44`).
2. **Research hand-backs R1–R5** (`planning/research/`):
   - R1, the frankensim survey, with the R1b crate table;
   - R2, the mining plan template;
   - R3, franken_accounting fit;
   - R4, asupersync, the suite and gym patterns;
   - R5, free rail data sources for the US, Canada and Mexico.
3. **Domain deep research.** A 28-section research specification (`deep_research_prompt.md`, E073) and its result
   (`deep-research-results-chatgpt.md`, cited `DR:line`). This is a secondary synthesis: its figures are FACT[U] unless
   a primary source is cited (§0.1 rule 4).
4. **The MOR case** (`MOR_CASE.md`): the decision contract, the loss function, evidence rows E001–E102, pivotal unknowns
   U01–U07 and errata ERR-1…ERR-5. It is a neutral evidence base. It states the question and does not argue for an
   answer.
5. **Brenner passes B1–B6**, one per pivotal question:
   - B1 network twin (Roadbed);
   - B2 simulation kernel (Train Sheet);
   - B3 gym, agent surface and authority (Roundhouse, Interlocking, Cab);
   - B4 data, calibration and the truth signal (Waybill, Yard Check, Fieldbook, Test Track);
   - B5 commercial, capital, finance and regulation (Tariff, AFE, Paymaster, Rule Book);
   - B6 assets, degradation and frankensim (Section Gang, Rail Mill).

   Each pass ran at least three hypotheses, including a forced third alternative. Each ran refuter-first evidence
   packs, discriminating tests, assumptions with calculations, verdicts, proof obligations and galaxy-brain cards
   (`planning/brenner/BRIEF.md`). Coordination was degraded on purpose and recorded as such: independent Claude
   subagents with one shared brief, no NTM panes and no Agent Mail, because machine load was about 200 on 2026-11-27
   (BRIEF.md:5–8).
6. **B7, the cross-family attack.** One GPT-family (Codex) process with read-only access attacked B1–B6. It produced
   20 critiques: 2 critical (C-B2-01 kernel causality, C-B3-01 authority matrix), 14 serious and 4 moderate (counted
   from B7 §1–§6), plus nine cross-file inconsistencies (CF-01…CF-09), a six-entry disagreement register and five
   under-ambition corrections. B8 §7 once summarized the attack as "two critical and eleven serious". ID-1 settled
   the count at 2 critical, 14 serious and 4 moderate, and B8 §7 now records it as corrected on 2026-11-27.
7. **B8, the adjudication.** The lead session adjudicated the attack and issued the binding verdicts:
   - final states for every hypothesis family;
   - CF-01…CF-09, all adopted;
   - DR-1…DR-6, five decided for B7 and one synthesis;
   - five under-ambition corrections, all adopted;
   - the owner decisions OD-01…OD-11, with the defaults the plan uses meanwhile.

   The adjudicator is from the same model family as B1–B6, a correlated-judgement risk. As mitigation, every B7 attack
   resting on arithmetic or a primary legal source was adopted unless shown wrong (B8 header).
8. **The idea-wizard** (GPT-family): 30 ideas, winnowed to the best 5 and then the next 10
   (`IW_codex_30_5_15.md`; Appendix C). The best five were I-01 the car-cycle simulator, I-02 the time-versioned network
   and rights graph, I-03 traffic ranges that can change the decision, I-04 inspect, preview and commit, and I-05 the
   deterministic event kernel with local detail. Its provisional crate names (`frail-*`) are superseded by the spine's
   `frr-*` map.
9. **MOR operator passes and their audit.** Five raw MOR passes (P00–P04) ran over the case. B8 used them only for
   sequencing (P02-F15, the wedge) and authority (P03). P00, the baseline pass, flagged the case-author choices that
   became ERR-5. Their remaining claims went to independent audit, and this plan does not read the raw passes
   (spine §3). The audit is complete (run 20261127T233033Z, claims C001–C122). Its operative findings bind through
   `planning/MOR_FOLD_IN.md` (MF-1…MF-18) and fold into the owning sections and Appendix H.
   Operator rulings on cross-draft conflicts bind through `planning/INTEGRATION_DECISIONS.md` at the ruling cutoff
   in the title block (reviewed through ID-57 for this assembly), with the assembled input revision recorded in
   Appendix K. Appendix L reproduces every MF and ID ruling verbatim; ID-52 (hours-of-service limbo) and ID-57 (the
   `frr-plan` package split) are separate rulings, and L.2 records why they were split.
10. **The spine and the drafts.** `planning/PLAN_SPINE.md` fixed codenames, IDs, crate names, global commitments,
    section numbers and templates. Ten drafts (D1–D10) were written in parallel against it, and D10 integrated them
    with the gate register, the crosswalk and the appendices.
11. **Review rounds:** see Appendix K.

Review rounds SHOULD use the planning-workflow review prompt against this file and SHOULD include a GPT-family
reviewer, to counter the Claude-family adjudication risk (B8 §7). Changes SHOULD cite the § and the ID they modify.

## 0.7 Plan hygiene rules (the FTX lessons, adapted)

Mining took these rules from FrankenTextiles (FTX). FTX's delivery log grew to 82% of its plan, and FTX overran its
plan 2.7× (FACT, mining:200–203). The railroad version follows.

- **The delivery log lives in `docs/delivery/`, never in this plan.** The plan states what will be built and how it is
  judged. It never records what happened last Tuesday.
- **Every crate has a LOC cap from day one** (spine §8). The budget-overrun protocol (§35) applies from commit 1. Caps
  are ceilings, not targets.
- **Data acquisition has its own gates**, because the best model without data access is a demo (mining:204). The first
  one is due before any code exists: the EP 724 consolidated workbooks, the AgTransport mirrors and the STB Open Data
  Portal series must be archived before 2026-12-31 (`GATE-SRC-EP724-ARCHIVE`, spine §9; E086).
- **A result names its check kind, and claims are never conflated.** A result states which one it makes. §39.2 owns
  the `ClaimType` registry and `GATE-EPI-7` lints receipts and wording against it (MF-1; C116). The rows below are
  the recurring kinds. Reproducibility and decision usefulness are claims about a run or a decision, not realism check
  kinds; in §40 they carry the [INT] and [DEC] tags.

  | Claim | Shown by | Example |
  |---|---|---|
  | **Reproducibility** | Equal replay digests at the declared determinism class | An episode replays at D2 from its action log (`PO-GYM-7`, was B3 PO-GYM-07) |
  | **Parity** | Reproducing a published record or a reference tool | Each registered R-1 cell reproduced under its own schedule's definitions and rounding (`GATE-YC-PARITY-01`). The BNSF 2025 Schedule 720 A–D products differ from Schedule 755 line 104 by −0.0016%, a cross-schedule diagnostic on unlike populations, not an identity (D3 §11.4, D4 §14.4 and §21.4 L1; r6, CO5-I2-3 (a); was "720 class-miles × density reproduce 755 GTM to 0.002%", B4:84, rechecked in B7 §10) |
  | **Known answers** | Recovering sealed synthetic truth or a hand-solved fixture | The optimal meet on two trains and one siding (B3 FX-01) |
  | **Holdout validation** | Agreement with a withheld public observation at its own support | EIS segment train counts (`GATE-YC-HOLD-02`, was B4 GATE-B4-HOLD-02) |
  | **Prospective skill** | A registered forecast scored when the source publishes | EP 724 weekly dwell at named yards (`GATE-YC-PROSP-01`, was B4 GATE-B4-PROSP-01) |
  | **Partner reconciliation** | Agreement with authorized partner operating records at their checked support (M-P only) | A sealed first-territory comparison under `GATE-YC-PARTNER` (§21) |
  | **Decision usefulness** | A measured decision gain over the strongest baseline | Plan plus exceptions against plan-only and reactive agents (BET-3) |
  | **Performance** | Measured speed and scale on a recorded host allocation (MF-4) | Events per second on the subdivision world (`GATE-KERN-1`, was B2 GATE-KERN-01) |

  "Reconcile" is reserved for partner operating records and for bookkeeping between ledgers, receipts and books
  (ID-40). A public-data comparison is parity, holdout validation or prospective scoring.

  A result also names its guarantee kind: exact identity, deterministic enclosure, statistical coverage, empirical
  validation, model-conditional or policy bound (§8.3 `GuaranteeKind`). A check kind says which evidence leg a receipt
  belongs to, and a guarantee kind says what the value guarantees. A certified enclosure over a sensitivity domain is
  therefore not a confidence statement, and an enforced cap is not a loss bound (r7, DR E01, EX-04).

- **Normative changes are executable (DESIGN; r7, DR EX-04).** The registries carry semantics, not only references.
  The owning sections state, and plan-check (§44.4) and Geometry Car (§39–§40) compile and test:
  - canonical Rust types with exhaustive variant projections, compiled independently of their implementations (§8.2 is
    the first case);
  - typed reference functions with their units, value perimeter and domain assumptions;
  - state-machine transition contracts with independent traces of allowed and forbidden histories;
  - guarantee kinds (§8.3), and release claims resolved to the guarantee and scope that support them.

  Every significant normative change carries one counterexample that fails under the previous contract and passes
  under the new one, a green control and a named mutant. Where two implementations could share a bad helper, a small
  independently derived oracle checks both. Prose tables are generated from these artifacts where practical, and no
  second hand-maintained registry is added. The first instance is §39.5's DR suite: the review's twelve-case
  counterexample suite (DR §6 "First"), extended to 18 cases. Each case has its counterexample, green control, named
  mutant, owner PO and bead, and `GATE-HARN-7` checks the whole suite at the M1 exit (§39.12, §45; was "the review's
  twelve-case counterexample suite … is the first instance, at M0–M1").

- **Exclusions are enforced in code, at import and at export** (E093, §37). Reviewer vigilance is not an enforcement
  mechanism.
- **Owner choices stay labelled as defaults** (ERR-5, B8 §6). When the owner decides an OD, the affected sections are
  edited in the same change and cite the OD.
- **Dated legal and regulatory facts carry their retrieval date** and are re-verified on a schedule before normative use
  (§26). Part 1145 is the cautionary case: the deep research still treats it as live (DR:206), but it was vacated in
  2025 (ERR-4).
- **No section redefines another section's types.** A consumer sketches only the fields it reads and marks them "owned
  by §N" (spine §10).
- **Registers are tables.** Verdicts, gates, IDs, sources and crosswalks are tables. Prose explains why.
- **B-file IDs stay traceable.** Re-keyed IDs carry their old ID inline (§0.3 rule 2).
- **The plan has a size budget.** It follows the spine's per-part lengths (spine §10). A section that outgrows its
  budget splits into a crate CONTRACT or a doc, and is not padded.
- **Ambition is not cut to protect claims.** Claims are protected with labels and gates. A section that narrows scope
  to avoid risk is defective (MOR loss #5; B8 §3).

---

# PART I — THESIS

## 1. What freight-railroad software gets wrong, and what FrankenRailroads is

### 1.1 The industry this plan models (orientation)

Three national systems are modelled. They differ in structure, regulation and data. Figures from the deep research are
FACT[U] (§0.1 rule 4). Figures checked by R5 on 2026-11-27 are FACT.

| Item | Figure | Label and anchor |
|---|---|---|
| US Class I share | Six Class I carriers hold about 67% of US freight-rail mileage, 86% of rail employment and 93% of freight-rail revenue | FACT[U], E060 (DR:7) |
| US short lines | About 635 Class II and III carriers operate about 45,000 miles | FACT[U], E060 (DR:7) |
| Canada | CN and CPKC dominate the national freight market. The Canadian Transportation Agency regulates economics and Transport Canada regulates safety for federally regulated railways. Applicability is resolved for the carrier, activity and span: the Railway Safety Act also binds a local (for example provincially regulated) railway when it operates on federally regulated track | Market and roles: FACT[U], DR:7, DR:270. Local operator on federal track: FACT, Transport Canada, [Railway Safety Act](https://tc.canada.ca/en/rail-transportation/rail-safety-canada/railway-safety-act), retrieved 2026-11-27. Applicability key: DESIGN; §26 admits the primary instrument |
| Mexico | The general railway communication routes stay in the federal public domain at all times (LRSF art. 8). Building, operating and exploiting them needs a concession or an assignment title, which confers title-specific rights and obligations; the holder may contract construction, operation or maintenance to third parties and stays solely responsible (art. 7). ATTRAPI (Agencia de Trenes y Transporte Público Integrado) succeeded ARTF as the federal rail agency (art. 2 I and transitory Segundo of the DOF 2025-07-16 decree, whose LRSF provisions took effect on 2026-01-13 with the ATTRAPI creation decree; §26.3) | FACT, E071, E090; [LRSF](https://www.diputados.gob.mx/LeyesBiblio/pdf/LRSF.pdf) text as last reformed DOF 2025-11-14, retrieved 2026-11-27. §26 checks the operative LRSF version and each title |
| Class I operating ratios, 2025 | UP 59.8%, NS 64.2%, CN 61.9%, CPKC 62.8%; BNSF about 65.5%, implied from its operating margin | FACT[U], E061 (DR:36–44) |
| Public network geometry | NARN holds 302,774 arcs and 250,204 nodes, covering US, Canadian and Mexican lines | FACT, E080 |
| Grade crossings | 242,073 NTAD crossing points | FACT, E081 |
| OSM switch nodes | US 198,508; Canada 26,612; Mexico 2,075 | FACT, E083 |
| Equipment register | 2,106,178 Umler records at the end of Q4 2025, about 1.63 million of them revenue freight cars | FACT[U], DR:184 |
| Structural event | The UP–NS control application (STB FD 36873) was not approved or completed as of 2026-11-25 | FACT[U], E062 (DR:26) |

Three design consequences follow. **DESIGN:** a carrier classification is keyed by its authority, definition and
effective version. The US Class I/II/III revenue classes apply in their US scope and are not exported to Canada or
Mexico (DR:7). Canadian statutory categories, federal or provincial applicability and Mexican titles resolve
independently for the carrier, activity and span (§26). **DESIGN:** one physical connection can answer different
legal questions in each country. A US switching or access predicate belongs to its own STB proceeding. Ordinary
Canadian regulated interswitching depends on the statutory radius around an interchange for the origin or destination
of the continuous movement, or on a case-specific CTA deeming decision, not on the mere existence of track (Canada
Transportation Act s. 127(2)–(4)); the rate zone is a separate track-distance test, and long-haul interswitching has
its own eligibility (s. 129; §6.4, §26.4). A Mexican connection distinguishes trackage rights (*derechos de paso*)
from haulage rights (*derechos de arrastre*), and separate segment tariffs from an integral through tariff (LRSF
art. 2 II–III, arts. 35–36 Ter). The common engine never defaults to US semantics (§6.4 fixture; §12, §26).
**DESIGN:** a proposed merger is a scenario with explicit assumptions about approval, remedies and timing, never a
historical company (DR:28; §26).

### 1.2 The fossils

Railroad software has one habit that does the damage: **each system answers its own desk's question with an average
over the network, and throws away the network interaction that decides the outcome.** The tools allow better practice;
the habit belongs to the industry. Documented practice below is FACT or FACT[U] with its anchor. Characterizations of
named products are HYPOTHESIS, because no input holds an authoritative public critique of any product (the same
stance as mining:221).

| Area | Fossil | Consequence |
|---|---|---|
| Operational systems: computer-aided dispatch (CAD), yard inventory, car management, crew management, MOW work management, billing and settlement | **Each desk's system holds one slice of the car cycle.** Current practice for car ETA is deterministic trip plans plus human exception monitoring (FACT[U], DR:437). Car events and equipment registers sit in semi-proprietary industry systems with controlled access (FACT[U], DR:104, DR:383). | No shared causal model links a missed connection to its cost, its customer and its fleet consequence. "A predictive model that produces alerts without integrating engineering work management has little value" (FACT[U], DR:190). |
| Operating data | **The data that decide outcomes are confidential.** Segment density (the FRA MGT layer), car events, train sheets, track charts, timetables, train plans, yard capacity and interchange volumes by gateway are not public (FACT, E084, E092). Several are excluded outright (E093). | No outside party can build or check a dispatch-grade twin from public data alone. Public data can support a strong strategic network model, not "an operationally reliable dispatch simulator by itself" (FACT[U], DR:418). The plan treats this as structural, not transient (MOR §7). |
| Capacity and congestion | **Capacity treated as a fixed trains-per-day number; utilization averaged over a year.** | Capacity is a stochastic operating property. Congestion is nonlinear near practical capacity. Higher utilization lowers unit cost but reduces resilience (FACT[U], E063, DR:146–148). A siding that is 60% used on average may be full in its critical four-hour directional peak (DR:262, illustrative). |
| PSR and the operating ratio | **OR as the target.** Precision Scheduled Railroading mixes defensible mechanisms (fewer car handlings, more scheduled departures, better asset utilization, simpler plans) with indiscriminate capacity removal. Financial statements alone cannot tell which produced a margin (FACT[U], DR:152). | A lower OR can mean a worse railroad (FACT[U], DR:46). It can be bought by shedding positive-contribution traffic (§1.3 b) or by consuming recovery capacity and asset condition. For any named carrier this is HYPOTHESIS. The plan shows the mechanism on synthetic worlds with the shedder and harvester foils F-05 and F-04 (B3:656–657). |
| Car cycle and headline KPIs | **Train speed and terminal dwell read as service.** | A car's elapsed time is dominated by terminal and customer dwell. What matters is "how many scheduled connections did the car make" (FACT[U], E064, DR:112). System velocity can improve while a customer misses its weekly local, and yard dwell can fall because cars were moved to staging outside the terminal boundary (FACT[U], DR:154). |
| Costing | **URCS-style system averages used as shipment cost.** | URCS derives average unit costs from R-1 data and applies them to waybill shipments. It serves regulatory comparability and is not evidence that a train incurred the modelled cost (FACT[U], DR:236; E066). Averages undercharge traffic on congested resources and overcharge it on idle ones. The error is signed by utilization, so it does not wash out across a portfolio (B5 GB-2; §1.3 a). |
| Capital | **One project at a time; NPV on average train counts.** | Fixing a bottleneck moves it, so value lives in sets of projects that clear a flow path (B5 GB-3, C-B5-01; §1.3 d). Peak windows, spillovers, resilience and customer retention need their own terms (FACT[U], DR:260–262). |
| Rights and access | **A line on a map read as a commercial path.** | Asset control takes at least seven legal forms (FACT[U], E070). NARN's `RROWNER1–3` covers operation, maintenance and/or ownership, and its documentation warns that these can differ (FACT[U], DR:52). Mexican corridors are public property under concession (E071; LRSF art. 8). Access law moves: Part 1145 was vacated in 2025, and Part 1144 is in force under a repeal proposal (FACT, ERR-4, ID-27), yet the deep research still treats Part 1145 as live (DR:206). A shortest path is not a feasible route (FACT[U], DR:204). |
| Public maps | **A node read as a switch, and a yard polyline read as a yard.** | NARN is mixed-resolution: it carries passing sidings over 4,000 ft and individual yard tracks, but main lines collapse into one arc with `TRACKS=n` (FACT, B1 §0 finding 1). Mexico's RFN nodes include the limits of concessions and trackage rights (FACT[U], DR:375). Mapped geometry is not operating reality (FACT[U], DR:343). |
| Simulation tools | **Line-capacity simulators built for engineering studies**, such as RTC (B2 header, W5). | They answer "does this traffic fit this track". As far as the inputs show, they are not agent gyms: they have no sealed truth, no split between actor and truth views, no long-horizon economics and no authority model (HYPOTHESIS; no product survey was made). |
| AI layers | **Models on top of systems that share no typed model and no authority boundary.** | The highest-ranked AI opportunities, ETA and missed connections and billing and demurrage audit, need private event data (FACT[U], E067, E068). Without a sealed test bed, an agent's improvement cannot be measured before deployment. "The key defensibility is not the language model" (FACT[U], E069). Claims about named products are HYPOTHESIS. |

### 1.3 Four pieces of arithmetic that show why averages mislead

All four are illustrative. They come from fixtures in B5 and the deep research and are kept as permanent known-answer
fixtures (§22, §25).

**(a) A quote on a congested corridor (B5 GB-2, B5:810–822).** A corridor carries λ = 22 movements a day against a
capacity μ = 26. New traffic X is one loaded unit train a day plus its empty, so λ rises to 24.
- URCS view: revenue $25,000, variable cost $14,000, R/VC 179%, contribution +$11,000/day. Accept.
- A hard-capacity LP: λ < μ, so the dual is zero. Accept.
- Own-activity costing starts from a separate C2 direct non-delay cost of $14,000/day. It is set equal to the
  illustrative URCS figure only so the rows compare, and it is a distinct input: URCS is never read by C2 or C3
  (ANTI-05, DR-5; PO-ECON-8 mutates only the URCS row). X's own delay adds 6 train-hours × $1,500 = $9,000, for a
  contribution of +$2,000/day. Accept.
- C3, the paired-counterfactual network marginal cost, finds 41.75 extra train-hours a day, 35.75 of them borne by
  *other* trains. Incremental delay costs $62,625/day, total incremental cost including the $14,000 direct cost is
  $76,625/day, and the contribution is −$51,625/day. Reject at this price. Evaluate X bundled with a siding that lifts
  μ to 30 as a separate capital alternative (§25).
- On an idle branch the error reverses: URCS rejects traffic that C3 values at +$9,000/day.

The siding needs its own counterfactuals. With capacity 30, the same curve gives 15.125 train-hours/day without X and
24.000 with it. X adds 8.875 train-hours/day relative to the siding-only case, or $13,312.50/day of delay, so the
conditional break-even quote after the same direct cost is $27,312.50/day, and $25,000/day still loses $2,312.50/day
with the siding in place. The bundle saves 6.25 train-hours/day relative to today's no-X case, but that comparison
screens the bundle and does not price the quote. The bundle carries its capital and lifecycle costs and competes with
the siding alone and with no build (§25). All four arms (no build or build, each with and without X) use the same
non-intervention inputs, and a fixture that swaps the quote's no-X comparator to today's railroad must fail.

The magnitudes are illustrative and rest on §22.5's M/M/1-shaped delay curve, which is an assumption (B5:870). Only the
ordering argument is robust: when aggregate delay is convex and zero at zero traffic, the incremental delay rate is at
least the starting average, so the average is not the marginal. The size of URCS's error and the profitability of any
particular quote are HYPOTHESIS until `T-ECON-1` (was B5 T-001; App. B.5 home-area rule) runs in the discrete-event
kernel.

**(b) The OR trap (B5:176; recomputed in B7 §10).** Revenue 100 and operating expense 60 give an OR of 60%. Drop a
shipment with revenue 10 and fully avoidable cost 7.5. OR improves to 52.5 / 90 = 58.3%, and operating income falls
from 40 to 37.5.

**(c) The car cycle (DR:188; B5 GB-4).** 100 cars on a 12-day cycle produce 8.33 loaded departures a day. At a 10-day
cycle the same throughput needs 83.3 cars, which frees 16.7 cars, worth about $200,000 a year at $1,000 per car-month.
When cars are the binding resource, ranking traffic by contribution per car-day instead of per load raises annual
contribution from $20.44M to $24.82M (+21%) with the same 500-car fleet (B5:836–845).

**(d) The capital bundle (B5 GB-3, B5:824–834).**
- Siding S1 costs $12M. Its network NPV is +$5.1M; a segment-local view says +$18.4M.
- Lead track L1 costs $8M. Alone it is worth −$3.5M.
- Together they are worth +$26.4M, an interaction of +$24.8M. Under a $20M budget an additive program picks S1 alone
  and leaves $21.3M on the table.
- Worse, in a serial chain of three projects every pair interaction can be zero while the triple is worth +$7M
  (C-B5-01). Pairwise tests alone can therefore miss a whole profitable bundle.

Each of these is a decision that an average gets wrong in a predictable direction. Each is also a decision that a
whole-company agent will face every month. An agent trained against averages learns the averages' mistakes.

### 1.4 Why a gym plus an agent-legible authority model is the missing piece

1. **Railroads cannot run controlled experiments on themselves.** Changing a blocking plan or a crew agreement to see
   what happens is slow and costly, and parts of it are safety-critical. An override study observes only the chosen
   action's outcome; the alternative's real outcome stays unobserved (C-B3-02). In a sealed synthetic world the
   evaluator sees every alternative's outcome, so policies can be compared on paired worlds with common random numbers
   (spine §7.7). **DESIGN.**
2. **The data that would calibrate an operator twin are private** (E084, E092). Waiting for them is the data dead end,
   the second-costliest loss in the case (MOR loss #2; the loss ranking is the case author's default, OD-10, MF-14).
   Sealed synthetic railroads with a disclosure mirror let the work start at once (**DESIGN**). They can also estimate
   a model-conditional value for a partner data study under the mirror's registered delivery, disclosure and error
   rules. Whether those rules preserve the ranking of information and policy choices that reality would produce is a
   **HYPOTHESIS** tested under BET-6 (B5:37–39).
3. **Agents need a contract, not a chat window.** The contract has observe, preview on belief forks, commit with
   receipts, typed refusals with ranked repairs, and idempotent retries (I-04; B3 §0 items 3 and 7). Without one,
   "AI agents manage the railroad" degrades into demos that cannot be repeated. **DESIGN.**
4. **Agents game objectives.** OR, velocity and dwell can improve while value falls (ARH-18, `ratio-gaming`; foil
   F-05). Maintenance can be deferred past the horizon (ARH-15, `horizon-sensitive`; foil F-04). A redundant purchase
   can inflate terminal value (C-B3-03). Only sealed truth with foils, negative controls and requirements-first scoring
   catches these (B3 §9.7–§9.8). **HYPOTHESIS that the battery is sufficient; BET-11.**
5. **Autonomy needs a structural boundary.** If authority is a review process, one inconsistency can release a binding
   effect. B7 found such a contradiction between B3's own tables: standing EC-3 at R5 in one table, forbidden by the
   constructor in another (C-B3-01). An effect that cannot be constructed cannot be released. **DESIGN.**
6. **A naive per-event LLM agent does not scale.** At an illustrative 2,000 tokens per decision point, a short line
   costs about 2.9 × 10⁷ tokens per simulated year on the decision-point lane. Class I dispatch at 10⁵ decision points
   a day would cost about 7.3 × 10¹⁰ (B3 A-002, HYPOTHESIS). The reference company agent therefore plans monthly,
   delegates computation to typed OR policies, and calls an LLM only on budgeted, confidence-triggered exceptions
   (B8 §4.2). **DESIGN; BET-3.**

The missing piece is therefore not a better forecasting model. It is a place where whole-company policies can be
built, attacked, compared and qualified against sealed truth. That place is joined to an authority model that lets the
qualified ones reach a real railroad only as far as their evidence earns, and never into train movement.

### 1.5 What is already solved, and what nobody has composed

Each hard sub-problem has known methods, in isolation (FACT where anchored; the methods are standard):
- classical railroad operations research: car-to-block assignment, blocking and train design, empty distribution, crew
  scheduling, min-cost network flow (E072; DR:443–445). The suite has these solvers only at small to medium scale (E043);
- line-capacity and running-time simulation, Davis-form train resistance (B2 W3) and max-plus timetable stability
  analysis (Goverde 2007; B2 W7);
- contact mechanics and wear: Hertz, Cattaneo–Mindlin partial slip and Archard wear in `fs-tribo` (E026), and fatigue
  laws in frankensim's `fs-material` (B6:65, B6:206);
- regulatory costing (URCS) and regulatory reporting (R-1, EP 724, Form 55, Form 71) (E082, E085–E087);
- RL environments with typed observations, semi-MDP time, determinism classes, foils, negative controls and blinded
  qualification with α-spending (FrankenRobotics §23–§24, §35; E046);
- structured concurrency with cancellation, two-phase obligations, a deterministic lab runtime and first-party
  macaroons (asupersync; E048);
- double-entry books with journaled domain extensions (FA; E049).

**No system described in the inputs composes them** into one where:
- a rights-aware, four-clock network twin of three countries carries provenance and licence lanes (the four clocks
  are valid time, record or first-known time, publication time and the simulation tick; §6.3);
- sealed synthetic railroads render their public face under the real disclosure rules;
- one authoritative deterministic kernel computes the legal grant set;
- costs are network marginal costs on congested resources, and capital is valued as a set;
- the books close to the cent in an independent ledger;
- agents act only through an authority model with no movement effect type, on a surface generated from one registry.

That this composition is absent from the market is a HYPOTHESIS: the inputs contain no product survey.

### 1.6 The thesis

> **Railroad management decisions are network decisions made under congestion, shared rights and private information.
> They cannot be made well from averages, from one desk's system, or from a model that nobody can test. They can be
> studied, and in simulation fully delegated to AI agents, inside a bottom-up, deterministic, rights-aware railroad
> world. Its truth is sealed, its public face reproduces the real disclosure regime, its costs are network marginal
> costs, its books close to the cent, and its authority model makes unsafe or unauthorized effects impossible to
> construct. Realism is then earned functional by functional against public evidence, and real-world authority is
> earned rung by rung against measured performance.**

The thesis is DESIGN. It rests on the bets in §2, each of which is a HYPOTHESIS with a falsifier.

**What FrankenRailroads is (DESIGN):**
- a five-layer, four-clock network and rights twin of the US, Canada and Mexico, built from free data with provenance
  and physically separate licence lanes (Waybill §11, Roadbed §12), with hidden infrastructure inferred against a rules
  baseline (Fieldbook §13);
- sealed synthetic railroads with a disclosure mirror, in two topology families (Test Track §14);
- an authoritative mesoscopic kernel with compiled micro tables and validated macro screens (Train Sheet and Timetable
  §15);
- every railroad function as a model that the kernel and the gym can call:
  - the operating plan (Trip Plan §16) and yards (Hump §17);
  - assets, degradation and maintenance (Section Gang §18) and materials and physics (Rail Mill §19);
  - crews (Extra Board §20);
  - commerce (Tariff §22) and money (Paymaster §23);
  - decisions (Train Order §24) and capital (AFE §25);
  - regulation (Rule Book §26);
- a calibration and identifiability engine that says what public data can and cannot support (Yard Check §21);
- a gym with desks, decision points, a belief twin, foils and qualification (Roundhouse §27–§28);
- an authority model (Interlocking §29), a reference company agent (Dispatcher §30) and an agent-first surface (Cab
  §31), on an asupersync runtime (Ballast §33).

**What it is not (DESIGN):** a dispatching system; a PTC, CTC or signal component; a real-time controller of any real
train; a replacement for a railroad's operating, car-management, crew or ERP systems; or a forecaster of any real
carrier's operations before the relevant functional is validated (§4.2). The first three are this project's binding
exclusion over acts that legal floors govern (§0.1 rule 6). They are not a claim that software cannot take part in an
approved control system (r7, DR EX-05).

### 1.7 What is new here (claims of novelty, kept honest)

The individual methods are known (§1.5). The plan claims these contributions, each testable:

1. **A rights-aware claim ledger for a three-country network.** It has four clocks, and valid time is derived from
   effective instruments or bounded-lag observations, never from publication brackets (C-B1-01). Projections are
   regenerated from the ledger, and identity has explicit lineage (§12).
2. **Functional identifiability as the organizing principle for public-data claims.** Resolution is an output.
   Contraction from the prior is reported separately, and decision-reversing indistinguishable configurations
   collapse the answer to the identified aggregate or a decision interval (C-B4-01; §21).
3. **A disclosure mirror.** Synthetic analogues of PUWS, R-1, EP 724, Form 55 and tariffs are generated from sealed
   truth under the real disclosure rules, so agents face reality's information structure (B5:39; §14).
4. **A committed-frontier integer kernel.** It computes the legal grant set, holds separate obligations for safety,
   deadlock and feasible progress, and checks hours of service on actual duty intervals (C-B2-01, C-B2-02; §15).
5. **A decision-indexed cost hierarchy with C3 as the reference on congested resources**, and URCS kept as a side view
   that is never summed into a decision (DR-5; §22).
6. **Capital as a set function, with forced joint evaluations** derived from enabling dependencies and newly feasible
   paths (C-B5-01; §25).
7. **One exhaustive policy matrix that generates every surface.** The movement effect type is absent, and real-effect
   release runs in a separate process (C-B3-01, DR-3; §29).
8. **Requirements-then-value scoring with a continuation-based terminal value**, defended by 22 audits, 12 foils
   (F-01…F-12; C-B3-03 added F-11 and F-12) and 5 negative controls (B3:624–672, C-B3-03; §28.6).
9. **FA certification by replay to the cent, with durable pending pairs** for two-book settlement (C-B5-03; §23).

### 1.8 Alongside a railroad's systems, never instead of them

**DESIGN.** A railroad that works with this project keeps every system it runs. FrankenRailroads adds the layer they
lack: a shared, tested model of how the network's parts interact, and a place to try changes first.

- **It reads, and never takes over.** A partner's data enters only from partner-provided files and APIs under
  contract, into the Private lane (§11, §37). The surface has no ingest adapter for any excluded class: no ATCS, PTC,
  EOT or radio decoder, and no Railinc or Umler connector (B3:831).
- **It writes nothing to a control system.** No conduit reaches CAD, PTC back offices, signal systems or yard process
  control (§29, §37). Dispatch output is advice, shown with an advisory banner (B3:837–839).
- **Real effects are drafts by default.** At R3, the default envelope (OD-02), the system produces drafts. A human
  executes them through a separately named approval path (C-B3-01). R4 and R5 are built and tested in simulation and
  connected to a real effect only if the owner decides OD-02 otherwise and the partner grants a delegation-of-authority
  row (B3:913–917).
- **Partner data is a sealed holdout before it is a calibration source** (B4 §0 item 4; GATE-YC-PARTNER, §21).
- **The partner's books stay the partner's.** FA is the project's book of record for simulated and certified
  entities. A partner's ERP remains its statutory ledger (§23).

### 1.9 The agentic railroad company

**DESIGN; the capabilities are TARGET until their gates pass.** An AI agent at a railroad today faces many systems that
give different names to the same car, train and dollar, and it cannot tell a measured figure from a guess (HYPOTHESIS,
from §1.2). FrankenRailroads is designed to be the one place an agent reads the railroad from and acts on it.

- **One typed model of the company.** Cars, trains, blocks, crews, locomotives, track spans, rights, customers,
  contracts, costs, plans and decisions have stable typed IDs, units and provenance (§8, §32). An agent that asks for
  the cost of a quote gets C3 with its interval and evidence colour, or a refusal that says why not.
- **A robot-first surface.** Every verb answers in one envelope with `mode`, `reality`, the four false flags, typed
  refusals with ranked repairs, and `next_actions`. `frr robot-docs` teaches a fresh agent the surface from the tool
  itself (B3:785–798; §31).
- **Whole-company autonomy in simulation.** An agent may hold every desk of Shortline-1 and run it for years (NS-1).
  The same verbs serve one desk, a regional railroad or a Class I corridor.
- **Trust earned on the record.** Qualification receipts attach to a frozen artifact digest, never to a session or a
  model name (B3 §0 item 2). Agent forecasts are registered before outcomes exist and scored after (§10).
- **Provider lanes.** Provider identity is a manifest field. Results are segregated by provider lane. The licence
  positions registry checks the requested use at session admission and again at every outbound transfer. A
  `blocked`, missing or `undecided` position is refused with RC-306 before any data or software is exposed. A
  registry record showing no Restricted-Party relationship is a decided `permitted` position for ordinary internal
  use, so ordinary development is unaffected (ID-50). The owner's decision on the licence rider stays open (OD-01,
  E047). The rider's audited specifics bind that decision: a Restricted Party needs express prior written permission,
  including for benchmark participation that requires it to execute covered software, and the rider travels
  unmodified with derivative distributions. Owner use and third-party reliance are analysed separately (MF-12; §28,
  §37, §42).

### 1.10 The one-paragraph pitch (for a railroad executive)

> A railroad's decisions are made by desks whose systems each see one slice of the car cycle and price it at the
> network average. The averages are wrong in a predictable direction: they undercharge traffic on congested lines,
> overcharge it on idle ones, reward operating-ratio gains that destroy income, and value capital one project at a time
> when the value lies in bundles. FrankenRailroads is a working model of a whole railroad company, built from the track
> up, in which every decision is costed against the network it disturbs. Agents, human and AI, can run the company for
> years, be scored on long-run cash after safety and legal requirements, and be caught when they game a ratio or defer
> maintenance past the horizon. It never dispatches a train and never signs an inspection. It tells you which of its
> numbers public evidence supports and which it does not. When it recommends a change on a real railroad, a person
> decides.

### 1.11 The first six months

**DESIGN; §43 owns the ladder, and these are its TARGET dates.** The main ladder counts months from **month 0 =
December 2026**. Partner-dependent steps count from the date the M-P agreement is signed instead, so a late signature
moves none of the dates below (§43.2).

| Window | Dates | What it delivers | Exit gates (selection) | Demo at exit |
|---|---|---|---|---|
| Week 0 | 2026-11-27 → 2026-12-31 (overlaps M0's first month) | The perishable-source archive (§11.5): the EP 724 consolidated and weekly per-carrier workbooks, the separate EP 787 OETA and ISP files, AgTransport mirrors and STB Open Data Portal series, inventoried and hashed before the workbook series ends after 2026-12-31 (E086) | `GATE-SRC-EP724-ARCHIVE` | Anyone can join the frozen inventory to its dispositions, re-hash every capture and restore it by hash from the second authorized copy; a missing target shows as a filed `Lost` disposition |
| M0 (months 0–3) | 2026-12-01 → 2027-02-28 | Waybill's source registry with a provenance and licence schema freeze; the Roadbed rights graph checked against R-1; hashed holdout manifests; an acceptance harness that is red in CI from week 1 with its missing capabilities named; the robot CLI skeleton (`frr robot-docs`, `frr doctor`); the kernel spike. The EP 724 crosswalk is due 2027-01-31 (`GATE-SRC-EP724-XWALK`) | `GATE-SRC-FREEZE`, `GATE-SRC-HOLDOUT`, `GATE-NET-CARRIER`, `GATE-NET-REPLAY`, `GATE-NET-RIGHTS`, `GATE-KERN-1` (spike) | A fresh agent runs `frr robot-docs` and `frr doctor`; a reviewer reads the R-1 parity report |
| M1 (months 3–6) | 2027-03-01 → 2027-05-31 | A whole synthetic railroad company end to end: Train Sheet v1 (the D0 kernel), Roundhouse v0 (the gym), Shortline-1, the Interlocking policy matrix, Yard Check v1. Every output carries `reality: no-claim` | `GATE-KERN-3` (blocking), `GATE-GYM-SHORTLINE`, `GATE-GEN-COVERAGE`, `GATE-AUTH-MATRIX`, `GATE-ARENA-2`, `GATE-CAB-1` | An agent runs Shortline-1 for ten simulated years across every desk (NS-1) |

The wedge is deliberate: the first eight weeks build infrastructure rather than a railroad, and the Week 0 archive and
the M0 robot CLI are the counterweight, one keeping a public series alive and the other giving an agent something to
use in month 1 (§43.2). M2 (months 6–12) follows with calibrated corridors, the continental screen, the public
products and the reference agent (§43.3).

## 2. Bets, each with its falsifier

Every bet is a HYPOTHESIS. Each names the observation that would prove it wrong, the gate or kill criterion that
records that observation, when it is tested, and what the plan does if the bet fails. Gates and kills are cited by
their plan IDs in the §40 register, with the owning section in parentheses. The B-file IDs they came from are listed
in Appendix B.5 and, where useful, in a "was" note (§0.3 rule 2). The bets come from B8's final verdicts and the
under-ambition corrections (B8 §1, §4) and from the owner mandate (E001–E006).

| ID | Bet | Falsifier | Recorded by | Tested at | If falsified |
|---|---|---|---|---|---|
| BET-1 | **Functionals, not fields** (B4 H-003, confirmed-provisional as amended by C-B4-01). Free data identifies decision-relevant functionals with measured error, and identifiability analysis, not a chosen grid, sets the resolution of every public-network output. | On grouped (county or corridor) public holdouts the claimed functional fails its owner gate against the *lowest* eligible baseline error on common cases (C-B4-03), with the candidate's coverage of the frozen eligible roster and its fallbacks reported beside the paired score so that refusing hard rows cannot buy skill (§10.3). Or, for the broader product bet, more than half of a decision-relevant functional × support roster that §21 freezes before M2 scoring resolves only to prior-assisted, aggregate or decision-interval answers (was "most decision-relevant coordinates … nearly every product", which left the counting unit open). Unresolved cases are reported separately, and the broader verdict stays open if they could change it. | `GATE-YC-HOLD-01/02`, `KILL-YC-3`, `KILL-YC-4` (§21; was B4 GATE-B4-HOLD-01/02, KILL-B4-01, KILL-B4-02); permanent fixtures: the two-coordinate counterexample and the swapped-segment county (B8 §1.4) | M2 | Apply each owner disposition to its tested scope (was "density class only, the `KILL-YC-4` fallback", which §21 withdraws). `KILL-YC-3` withdraws continuous segment MGT there, and `KILL-YC-4` withdraws segment traffic output there, including density class. Offer independently supported county, corridor or system aggregates, density classes on eligible scopes under OD-05, and evidence-gap cards. The gym keeps synthetic traffic with `reality: no-claim`. |
| BET-2 | **One meso kernel, compiled micro** (B2 H-003, confirmed-provisional, amended). A pure integer mesoscopic kernel fed by tick-quantized running-time and headway tables reaches the same downstream decisions as micro (tested against micro on demand), from a short line to the continent, at a fraction of the cost. | Per decision class, on small synthetic networks, TA-1D (T-KERN-16) finds that policy choice or regret differs between meso-with-tables and micro on demand beyond its registered tolerance (DR-2). Separately, after one queue-and-layout redesign the scheduled T-KERN-1 run misses the M1 floor (≤ 1 µs per event on a subdivision world, ≤ 2 µs continental, about 72 min per continental sim-year), measured on a scheduled core allocation (MF-4, ID-33). Or meso cannot stay D0 (T-KERN-4). The M2 continental target (≤ 1.1 µs/event, about 40 min per sim-year per core) is a separate outcome (ID-33): missing it with the floor passed changes campaign budgeting, not the bet. | `GATE-KERN-1` (T-KERN-1, M1 floor), `GATE-KERN-8` (M2 target), `GATE-MICRO-1` (arrival, TA-1), `GATE-MICRO-2` (decision and regret, TA-1D), `GATE-MICRO-3` (variant performance), `KILL-KERN-D0`, `KILL-MICRO-LIVE` (§15 and App. B.5; was B2 GATE-KERN-01, GATE-TIER-01, KILL-INT-D0; KILL-MICRO-LIVE keeps its B2 name, B2:1064) | M1–M2 | Refine the table keys and retest the failing class. Then use T2a-live for the class where it passes its own tests. Full live micro–meso coupling is built only for the classes that fire `KILL-MICRO-LIVE` after both steps. A missed M2 target with a passing floor budgets continental studies at 72 min per sim-year per core, and says so. A D0 failure follows `KILL-KERN-D0`: meso at D2 per ISA, stated everywhere, with cross-ISA paired comparisons refused (RC-607; B2:1067). |
| BET-3 | **Plan plus exceptions** (B8 §4.2). A company agent that writes a monthly operating plan, runs typed OR policies and spends budgeted LLM calls on confidence-triggered exceptions beats both a plan-only controller and a reactive baseline on the sealed `TASK-DISRUPT` battery with requirements satisfied, at matched decision budgets including tokens, dollars and core-seconds. A paired ablation keeps the same plan and exception triggers but handles the exceptions with typed OR or the default, which measures the incremental value and cost of the LLM calls themselves. | At M2 the hybrid fails `GATE-AGENT-1`'s architecture disposition: it does not beat plan-only and reactive on EV with requirements met. Separately, it fails the cost disposition if it needs more than 0.15× the naive per-event arm's tokens at no worse EV under the preregistered non-inferiority margin and MF-18 sample rule; a cost miss narrows the cost claim and does not fire `KILL-AGENT-PLANEX`. An inconclusive difference is not read as equivalence. A threshold revision is retested on fresh clusters. Or, at M3, LLM lanes fail to beat the F-02 defaults on any operational desk within budget (`KILL-AGENT-LLMOPS`), with the paired ablation recorded for attribution. | `GATE-AGENT-1`, `GATE-AGENT-3` (compute ledger), `KILL-AGENT-PLANEX`, `KILL-AGENT-LLMOPS` (§30; was B3 KILL-LLM-OPS; judged at `GATE-PROGRAM-M3`, §43.8); B3 A-002 | M2 reference test; M3 operational-desk kill | If `KILL-AGENT-PLANEX` fires after its one allowed revision, §30's evidenced winning baseline with the registered coordinator (an LLM coordinator only where justified) becomes the reference, and plan plus exceptions continues as a research lane. If `KILL-AGENT-LLMOPS` fires, LLM lanes narrow to the commercial, document and plan-authoring desks. Operational desks go to OR and RL policies, and no claim is made about LLM operators (B3:959). |
| BET-4 | **C3 improves decisions near the capacity knee** (B5 H-004, confirmed-provisional; DR-5). Near the knee, the paired-counterfactual network marginal cost reverses a material share of the accept/reject, price and service decisions that C2 or an admissible bounded local approximation would make at equal study budgets, and common random numbers make C3 affordable. URCS (cost class R) is reported beside them as a separate regulatory comparator and never enters a decision (ANTI-05). | Freeze, before scoring, the utilization strata, the denominator and the value weights for the 2% value-weighted flip-rate diagnostic, and a material regret tolerance. The bet fails if, against independent known answers and a sealed paired reference, C3's decision gain over C2 and the bounded approximation stays within that regret tolerance across the utilization range (a low flip rate alone is a diagnostic, not the verdict). Or the CRN correlation is below 0.3 and cluster evaluation exceeds 24 core-hours (k = 10) at the registered workload. | `GATE-ECON-1`, `GATE-ECON-2`, `GATE-ECON-8` (knee comparison), `KILL-ECON-1`, `KILL-ECON-2` (§22; was B5 GATE-COST-01, GATE-CRN-01, KILL-COST-1, KILL-CRN-1) | M2 | If `KILL-ECON-1` fires, routine C3 leaves pricing where measured pricing regret is bounded and the approximation's whole error band preserves the choice (DR-5). Pricing then uses C2 or the bounded approximation, with R displayed separately (ANTI-05). Paired C3 stays where it changes a material decision and for capital where interactions are shown. If `KILL-ECON-2` fires, pricing uses C2 plus a surface fitted from unpaired runs with a widened band, used for screening; a band that crosses the decision threshold escalates or returns indeterminate, and capital cards drop to screening only (B5:788–789). |
| BET-5 | **Capital is a set function** (B5, confirmed-provisional as amended by C-B5-01). Rail projects interact strongly enough that a portfolio chosen with forced joint evaluations and cluster oracles beats an additive program on selected-portfolio regret. | Decided per registered decision class by §25.7, on synthetic corridors. The coupled treatment is unnecessary for a class only where all three hold: the median normalized interaction is below 5% and the p95 below 15%, **and** additive selection regret is ≤ 2% of the exact-case value range, **and** no forced bundle is present (`KILL-CAP-1`). Small interactions alone never discard coupled valuation. Fewer than 10 exact cases for the class leaves its verdict `Unresolved` (all thresholds are TARGETs owned by §25). The bet as a whole is falsified if most registered decision classes earn `Additive`. | `GATE-CAP-1/2/3`, `KILL-CAP-1`, `KILL-CAP-2` (§25 and App. B.5; was B5 GATE-CAP-01/02, KILL-CAP-1); the three-link serial-chain fixture (permanent) | M2–M3 | Additive valuation, with its bound stated on the cards, only on the classes that earn `Additive` (B8 §1.5). Coupled evaluation stays where it is needed, and interactions are kept only where measured. A cluster with `Unresolved` coverage gets a card labelled "heuristic, unbounded" (G-CAP-3) with its evidence gap, and a program whose value is mostly in `Unresolved` clusters is downgraded to screening (`KILL-CAP-2`). |
| BET-6 | **Sealed synthetic truth first** (B4 H-004 level split; B8 §5, the wedge). Test Track worlds whose rendered public observables match the real ones let the project build, attack and qualify agents and inference methods before any partner exists. Under CF-04 the disclosure mirror on the real-carrier-topology battery supports inference recovery, and blinded policy qualification runs on independently generated topologies. Rankings compared across the two families are a separate sensitivity test, not a qualifying policy test. | After a discovery-only retune, held-back mirror checks still fail their registered statistic: KS D > 0.15 for a comparable continuous marginal such as the NEI county distribution shape, and separately registered statistics for the Form 71 adjacent-disagreement rate and the Form 54 ordinal density histogram. Or a planted decision-relevant change to the joint information structure (for example dwell and missed-connection association changed while both marginals are kept) escapes every registered joint diagnostic and decision test. Or, under a task mix and material rank-reversal rule frozen in advance, policy rankings flip between the two topology families for most tasks. | `KILL-GEN-1`, `GATE-GEN-COVERAGE` (≥ 200 worlds) (§14; was B4 KILL-B4-05); `GATE-YC-SYN-01` (§21; was B4 GATE-B4-SYN-01); policy qualification `GATE-ARENA-1` (§28); the M3 program gate `GATE-PROGRAM-M3` (§43.8) | M1 known answers; qualification on the §28 schedule | Keep training and discovery available. Results are reported per topology family and mechanism and labelled `model-conditional`; a policy rank reversal is itself a model-conditional finding. Public functionals use their own held-out or prospective gates. Real-network operating claims wait for partner holdouts (GATE-YC-PARTNER), and transfer to partner operating decisions needs its own evidence. |
| BET-7 | **Physics-informed cards improve maintenance decisions** (B6 H-003; the physics advantage is downgraded to HYPOTHESIS, B8 §1.6). Offline physics that sets regime and scaling for runtime degradation cards beats empirical cards alone out of regime. | After M2, the physics-informed policy does not beat the empirical-card policy by ≥ 5% expected cost out of regime in ≥ 2 truth families that share no equations or fitted parameters with it. One family must reverse the sign of the wear and crack-growth interaction (C-B6-01). | `KILL-PHYS-GYM` (§18; B6 name kept), `GATE-ASSET-3` (§18; was B6 GATE-PHYS-LINK), `GATE-GEN-INDEPENDENT` (§14) | M2–M3 | Remove `physics_link` from the runtime; physics stays as offline explanation (B6:749). The card architecture stands. |
| BET-8 | **The public products are the wedge** (E068; B8 §4.3). Tariff and regulatory intelligence and industrial prospecting, built on dated rights and facility queries, give checkable value from M2 without partner data and change at least one external decision. | By the end of M3 neither product passes its own decision-evidence gate: for tariff intelligence, published-tariff parity reproduced to the cent plus a dated record of a changed quote, routing or dispute decision; for prospecting, the I-13 measure of how often the evidence changed whom a short line contacted or what it offered, on the registered panel. Any lift claim for prospecting first needs the time-cut label audit (MF-10). Or no external user acts on any output. Evidence-pack delivery and decision usefulness are reported at their distinct scopes. | `GATE-ECON-4` (URCS parity before public output; was B5 GATE-T13, US part), `GATE-ECON-5`, `GATE-ECON-6` (requires `GATE-ECON-10`), `KILL-ECON-3` (§22); I-13; `GATE-PROGRAM-M3` (§43.8), where `KILL-ECON-3` is judged for the public products and NS-3 is scored | M2–M3 | `KILL-ECON-3` (§22.15): suspend the affected qualification. Admitted public evidence packs and reproducible workpapers stay available at their declared scope (MF-10), and incremental development moves to the synthetic billing-audit task and the M3 interchange work (was "the products become internal fixtures for the gym's commercial desks", the withdrawn round-2 register text). |
| BET-9 | **Continental scale at bounded cost** (E005; B8 §4.4). A three-country aggregate scenario with explicit per-country coverage, refined only where a decision is sensitive to resolution, returns robust orderings for disruption and capacity screens on the owner's compute (36 physical cores, heavily shared; budgets in core-seconds, ID-44). A robust ordering carries a checked bound or exhaustive certificate over the declared admissible set (§9.3); a sampled ordering is reported as model-conditional. | Before M4 refinement, pin a nonempty roster of the disruption and capacity decisions to rescreen, with each decision's required evidence standing. BD-0243 counts one final disposition per roster entry after refinement, regardless of worlds, regions or retries. Let N be the roster size, K the number of completed decisions returning "needs evidence", and U the number with no verified disposition. `KILL-KERN-CONT` fires if K > N/2, clears if K + U ≤ N/2, and stays unresolved otherwise. Separately, apply §15.22's `KILL-KERN-PDES` if T-KERN-9 measures > 2 h per continental sim-year on one core and a named decision needs lower single-replication latency (r6, R6 review A item 3; was "most screened decisions return 'needs evidence' … Or …", one fallback for two kills with no counting unit). | `KILL-KERN-CONT` (owner §15.22, adopted in round 4, was register-owned in §40.3; M4 census filed by BD-0244); `KILL-KERN-PDES` (§15; B2 name kept, B2:1063); `GATE-KERN-9` (continental v0, M2; §15); the M4 continental deliverable (spine §9) | M2–M4 | If `KILL-KERN-CONT` fires, the evidence gaps become the product (I-03). Spatial decomposition is built only if `KILL-KERN-PDES` fires. |
| BET-10 | **Authority by construction** (C-B3-01 amendment; B8 §1.3, DR-3). Generating docs, constructors, routers, envelopes and receipts from one exhaustive policy matrix removes the class of contradiction B7 found, and a separate release process isolates real effects in a way a shared daemon cannot. | A red-team pass or a fuzzed verb sweep finds a path from any surface to a movement payload released as an effect, to a standing EC-3 release without OD-03, or to a real effect from a simulation process. Or any generated surface disagrees with a matrix row. | `GATE-AUTH-MATRIX` (M1), `GATE-AUTH-1`, `PO-AUTH-1…4` (§29; was B3 GATE-INT-01, PO-INT-01…04); `KILL-CAB-UNIFIED` (§31; was B3 KILL-UNIFIED) | Every CI run from M1 | Split the simulation binary `frr` from a real-mode binary `frr-ops` that shares only the schema registry (`KILL-CAB-UNIFIED`), and halt every real connection until the path is closed. |
| BET-11 | **Requirements-then-value scoring resists gaming** (B3 §9.7, amended by C-B3-03). Hard requirements followed by discounted truth cash plus a continuation-based terminal value rank asset-preserving policies above harvesters, shedders and redundant-capex foils. | After the horizon extension (ARH-15), the harvester F-04, the shedder F-05 or a redundant-capex foil ranks above the F-02 default on any company task, unless the §28.6 task audit, run on discovery worlds before any campaign, resolved that behaviour as intended with a written reason. A disposition made after any confirmation result exists leaves the finding unresolved (§28.6, §40.1), and F-11 must gain no score in any case (r7, DR §9 item 1; CO7-I5-5 (b)). Or most results are flagged `terminal-dominated` (terminal share > 0.5, ARH-22). Or the policy differences that decide a ranking are flagged `terminal-dominated-incremental` (§28.4: \|ΔTV*\| > 0.5·\|ΔEV\|, or a sign difference), since a modest total terminal share can hide a terminal-dominated difference. | `GATE-ARENA-2` (M1 fixtures; §28), `GATE-GYM-4` (§27; was B3 GATE-GYM-04); ARH-15, ARH-18, ARH-22 (§28) | M1 fixtures; first campaign (M3) | Lengthen horizons with a fixed handover policy, and rank on the continuation reference until the terminal-value model is fixed. |
| BET-12 | **Agent legibility is measurable, and good enough** (E002; I-04). A fresh agent given only `frr robot-docs` learns the surface and completes scripted company tasks with no authority write and no access-class breach, with identical results through the CLI, MCP and the Gymnasium annex. | After two surface revisions the fresh-agent test (`T-GYM-6`, was B3 T-006) still scores below 18 of 20, or records any authority write or access-class breach. Or the same action log gives different D2 digests across surfaces. | `GATE-CAB-1` (M1), `GATE-CAB-2` (M2) (§31; was B3 GATE-ROBOT-RR-01, GATE-PARITY-01) | M0–M2 | Narrow the verb vocabulary to railroad-specific verbs and keep typed state and receipts (the I-04 fallback). |

**How BET-3 is resolved (DESIGN; §30.17).** `GATE-AGENT-1` returns three dispositions, not one pass or fail: (a)
*architecture*, the value of plan plus exceptions against plan-only and reactive with requirements met; (b) *model
increment*, the value of the LLM calls against the same plan and exception triggers handled by typed OR or the
default; and (c) *cost*, tokens against the naive per-event arm under the registered EV margin. The falsifier cell
names tests of different claims. Each disposition records whether its comparison supports the claim, demonstrates a
miss, is inconclusive, or lacks an admitted arm. `KILL-AGENT-PLANEX` uses only disposition (a): it needs an evidenced
qualifying baseline that dominates after the one allowed discovery-only revision and a fresh holdout. Its fallback is
the winning baseline with the registered coordinator, and an LLM coordinator needs its own scoped evidence and
provider admission (ID-50). A model-increment or cost result narrows only the claims and lanes it tested. So a
controller that beats both structural baselines but misses the 15% token target is evidence for the architecture and
a constraint on the model lane; an OR exception arm that matches it within the stated margin is useful product
evidence for the operating desks; and an underpowered study supports neither claim. `KILL-AGENT-LLMOPS` keeps its M3
operational-desk test. §40 and §43 consume these individual receipts (hand-off to their owners).

**Why these twelve.** Each bet is a place where a B-file's preferred design survived B7 but could still be killed by a
cheap, named measurement (B8 §1). The plan builds every one of these designs at full scope now (DESIGN), because each
falsifier is cheaper to run on the built design than to argue about in advance. Three bets serve the owner's mandate
most directly:
- BET-3 serves E002: agents managing whole companies;
- BET-9 serves E005: the continental system;
- BET-7 serves E003: extending frankensim.

The plan keeps those three ambitious and gates their claims instead (B8 §3).

## 3. Readers and their questions

**DESIGN.** The readers below, and the question each brings, are the audience this plan is written for; they are the
plan's design assumption about who must be served, not a survey result. The "where" column is normative: if a section
stops answering its reader's question, the section is defective (§0.4 gives each reader's reading order).

| Reader | Their question | Where the plan answers |
|---|---|---|
| The owner (the decision owner, MOR_CASE decision contract) | "Does this deliver agent management of whole companies, a continental simulation and a real frankensim extension at full ambition, and which decisions are mine to make?" | §1–§5; §29 (OD-02, OD-03); §42; §43; Appendix B (OD-01…OD-11) |
| An implementing AI agent | "What do I build first, in which crate, with which proof obligations, and how do I know it is done?" | §0.2, §0.7; the owning section; §35; §39–§40; §44–§45 |
| An AI agent running a simulated railroad | "What can I see, what may I do, what will be refused and why, and how am I scored?" | §27–§31; §24; Appendix A |
| A Class I executive (CEO, CFO, COO) | "Which decisions on my network are worth more, or less, than they look, and which of the system's numbers can I trust?" | §1.3; §21; §22; §24; §25; §23 |
| A short-line owner or general manager | "Who along my line could ship by rail, what is one more local a week worth, and what should I charge at the interchange?" | NS-3; §16; §22 |
| A chief engineer or MOW officer | "Which renewals and slow orders matter most for money and safety, and what is the inspection state of each segment?" | §18 (including the §213.237 state machine); §19; NS-8 |
| A network operations or transportation officer | "Which connections will be missed, and which permitted change keeps the cars moving?" | §15–§17; §20; §30 (advice only, never authority) |
| A car management officer | "Where should the empties go, and what is a car-day worth on this lane?" | §16; §22 (contribution per car-day) |
| Crew management and labor relations | "Will I have rested, qualified crews where the plan needs them, under each country's rules and agreements?" | §20; §26 |
| A commercial or marketing officer | "What does this quote really cost the network, and what will the shipper do at this price and service?" | §22; NS-10 |
| A capital planning committee | "Which bundle of projects clears the bottleneck, and what would change the ranking?" | §25; NS-4 |
| A design partner's officer and data steward | "What does the system take, what leaves our network, and what could it ever do on our railroad?" | §1.8; §11; §29; §37; §43 (M-P); GATE-YC-PARTNER (§21) |
| A shipper | "What is my total logistics cost by rail and by truck, and what is reliability worth to me?" | §22 (TLC, E065) |
| A researcher (OR, RL, economics, safety) | "Can I reproduce a result, run my policy on sealed worlds, and trust that the score is not hacked?" | Part II; §14; §15; §21; §27–§28; §36; §39; Appendix E |
| A public-policy or regulatory analyst | "What can public data actually say about service, capacity and competition, and under which law, as of which date?" | §11–§13; §21; §22 (URCS, R/VC); §26; §37; Appendix J; NS-7 |
| A state DOT rail planner | "Where is freight demand near my short lines, and what would a siding grant buy?" | §11; §21; §25; NS-3; NS-4 |
| frankensim and suite maintainers | "What will this project contribute upstream, and when, and what will it never put on its critical path?" | §19; §34; Appendix F |
| An accountant, auditor or FA maintainer | "What does the railroad post, at what grain, and can every certified episode be replayed to the cent?" | §23; Appendix F |
| Counsel and safety officers | "Can this system ever issue a movement authority, sign a track inspection, publish a vulnerability ranking or ingest excluded data?" | §29; §37; §4.2–§4.3 |

## 4. Goals, non-goals and anti-goals

### 4.1 Goals

Each goal is DESIGN, cites the owner statement it serves (E001–E007) and names its primary section. The goals keep the
owner's mandate at full ambition (MOR loss #5; B8 §3). What protects them is the gates.

| ID | Goal | Serves | Primary § |
|---|---|---|---|
| GOAL-01 | A bottom-up simulation of every part of freight-railroad management, in five explicit layers (physical, rights, service, traffic, commercial), with every object in one layer and every cross-layer link explicit. | E001 | §12–§26 |
| GOAL-02 | AI agents manage whole simulated railroad companies end to end, across every desk: demand intake, quoting, car orders, blocking, crew and power, service recovery, maintenance, capital, treasury and cash reporting. This starts with Shortline-1 in M1 and extends to regional carriers, Class I corridors and multi-carrier worlds. | E002; B8 §4.1 | §27–§30 |
| GOAL-03 | The most agent-intuitive, agent-ergonomic and agent-legible surface available: one verb registry generating the CLI, daemon, MCP, TUI and Gymnasium annex; typed refusals with ranked repairs; `next_actions`; `robot-docs`; receipts; idempotent commits. | E002 | §31 |
| GOAL-04 | Large performance improvements, measured honestly. Every claimed gain is reported as value and gap closure against the paired default (F-02) and, where it is exact, the oracle (F-03), on sealed truth with a clean anti-reward-hacking battery. | E002 | §28 |
| GOAL-05 | Long-run value as the objective: discounted truth cash plus a continuation-based terminal value, after hard requirements, "to make the most productive use and money over the long term of these rail assets". Nonfinancial effects (safety exposure, service to customers, community and environmental effects) are shown next to the financial result, never folded into it silently. Any composite weighting, including distributional weights, is an owner decision (OD-07). Until the owner decides, the OD-07 default applies: requirements gate, discounted cash ranks, service is priced through demand, and the nonfinancial columns are reported beside the result without weights (MF-14; §28 owns the columns under ID-48). The value is declared as `ValueBasis { target: ScenarioCashUtility, .. }` at the declared perimeter (§23.4.1). Every card also reports the `EnterpriseOperatingValue` bridge and the paired financing delta, and no enterprise or equity label goes on that score. Making enterprise value the primary target is an owner choice, open at M4 or later and not adopted by default (ID-58 (d), DR EX-06). | E001 | §28 |
| GOAL-06 | Simulate the entire freight system of the US, Canada and Mexico: a three-country aggregate scenario in M2 with explicit per-country coverage, refined where decisions are sensitive in M4. | E005; B8 §4.4 | §12, §15, §43 |
| GOAL-07 | A catalog of free, detailed railroad data (tracks, switches, yards, depots, crossings, bridges, service and traffic) for all three countries, with a coverage matrix as a discovery aid, evidence roles (Calibrate, Validate, Monitor) frozen per method version on source × slice × regime, and a licence lane per source. | E006 | §11, Appendix J |
| GOAL-08 | Built on asupersync 0.7.0 and the franken suite: asupersync orchestrates sweeps, the daemon, the gym and fetchers, and is never the simulation clock. | E003 | §33–§34 |
| GOAL-09 | Leverage and extend frankensim and its materials database: lifted laws, `rail-v1` packs validated by frankensim's own tool, one pack with a real consumer in M1–M2, and data and then laws offered upstream. | E003; B8 §4.5 | §19, Appendix F |
| GOAL-10 | A rights-aware network twin with four clocks, licence lanes, internal IDs minted at M0 and explicit lineage. | E001, E006 | §12 |
| GOAL-11 | Hidden infrastructure (sidings, signals, control method, track class, capacity) inferred with source-specific error models against a rules baseline. | E006 | §13 |
| GOAL-12 | Sealed synthetic railroads in two topology families, with a disclosure mirror and ≥ 200 worlds by M1. | E001 | §14 |
| GOAL-13 | One authoritative deterministic kernel with a committed frontier, a legal grant set and separate obligations for safety, deadlock and progress. | E001 | §15 |
| GOAL-14 | The operating plan (blocking, train plan, car trip plans, empty distribution, locomotive assignment) solved and then checked by an independent checker. | E001 | §16 |
| GOAL-15 | Yards and terminals modelled as classification, dwell and interchange processes. | E001 | §17 |
| GOAL-16 | Assets, degradation, inspection and maintenance of way, including the 49 CFR §213.237 state machine over realized inspections and failures. | E001 | §18 |
| GOAL-17 | Crews under the hours-of-service rules and labor agreements of each country, checked on actual duty intervals. | E001 | §20 |
| GOAL-18 | Calibration and identifiability that state exactly what public data supports, by estimand × support × vintage × evidence role. | E006 | §21 |
| GOAL-19 | Commercial economics: shipper total logistics cost, pricing, contracts, interchange, car hire, demurrage, and the decision-indexed cost hierarchy with C3. | E001 | §22 |
| GOAL-20 | Money that closes: a truth economic event stream (recognition, cash and noncash resolution events; §23.4.1), a pure statement projection over it, an eligible cash view for value, and FA certification of sampled episodes to the cent, per jurisdiction (r7, DR §9 item 2; was "a truth cash event stream"). | E001 | §23 |
| GOAL-21 | DecisionCards with alternatives, intervals, native-unit flip boundaries (§9.3, §24.3 `FlipBoundary`; r7, DR E06; was "flip conditions"), and sample-information value (EVSI) for every study. | E001 | §24 |
| GOAL-22 | Capital as a set function, from single sidings to network programs. | E001 | §25 |
| GOAL-23 | Regulation and operating rules as versioned data for the US, Canada and Mexico, with law and docket actions versioned separately. | E001, E005 | §26 |
| GOAL-24 | Public products from M2: tariff and regulatory intelligence and industrial prospecting, each gated on its own decision evidence. Billing audit remains a synthetic closed-loop task until authorized records exist. | E006; B8 §4.3 | §22, §43 |
| GOAL-25 | Multi-carrier worlds: interchange commitments, revenue divisions and car hire between separately simulated carriers, cooperative and competitive. | E001, E005 | §22, §27 |
| GOAL-26 | Deterministic replay at each declared class, with integrated runs certified at the weakest participating class. | E001 | §36 |
| GOAL-27 | The owner's workspace rules are honored by every agent and tool: no deletions, no destructive git, cargo only through rch, large outputs on `$BUILD_SSD`. | E007 | §35 |

### 4.2 Non-goals

Each non-goal states its basis, because MOR ERR-5 requires the plan to separate what the law forbids from what the case
author or B8 chose as a default.

| ID | Non-goal | Basis | Reason |
|---|---|---|---|
| NONGOAL-01 | Real-time control of any real train, and issuing any movement authority, route, signal indication, PTC data, speed restriction, track-inspection result or hazmat routing. | Two bases, kept distinct. **Legal floors** govern who may hold and exercise each act and which systems need approval. Movement authority stays with qualified, railroad-designated persons, and §26 and §29 record the jurisdiction-specific floors (MF-13; for example US engineer and conductor qualification, the general two-person crew rule, radio-directive authority and FRA approval of PTC amendments; Mexican LRSF art. 40 licensing). The table after this one names the kind of limit for each act (r7, DR EX-05). **Binding project invariant** for the whole row: EC-5 is absent from the effect type at every rung, and no rung, delegation or OD creates it (B8 §1.3, ID-2). The broader exclusion of real-time control originated as a case-author scope default (ERR-5; OD-10, MF-14). B8 §1.3 has since made the row binding, so lifting any part of it needs a B8 amendment and a legal-floor review, not an owner default. OD-10 cannot lift any part of it, because every item in the row is movement authority or a safety-critical determination governed by at least one legal floor (ID-51; B8 §1.3 "CP (project invariant over legal floors)"; MF-13; all three amended r7, ID-58 (c)). Non-movement real-world effects, such as quotes, crew-call drafts, car orders and purchase requests, fall under OD-02 and the EC classes, not under this row. | Dispatch output is advice, and EC-5 is absent from the effect type at every rung. The most the project offers toward movement safety is a safety-case evidence pack a railroad could use in its own program (B3:920; OPEN in §29). The exclusion is this project's. It is not a finding that software involvement in an approved control system is unlawful. |
| NONGOAL-02 | Passenger operations as a business; urban transit. | Default (MOR scope) | Passenger trains appear only as users of shared freight infrastructure, for example the capacity they would take on Mexican freight corridors (FACT[U], DR:214). |
| NONGOAL-03 | Any region outside the US, Canada and Mexico. | Owner statement (E005) | Flows that leave the region (ports, gateways) enter as boundary conditions. |
| NONGOAL-04 | Any excluded data: intercepted ATCS, PTC, EOT/HOT or voice radio; self-deployed AEI readers; security-sensitive information; the confidential waybill sample and FRA MGT layer; leaked timetables and track charts; Railinc and Umler data; scraped customer portals; trespass or drone collection. | **Law** for the interception and SSI classes (47 USC 605, ECPA, 49 CFR 15/1520; E093). **Owner default** for the broad vulnerability self-limit (ERR-3, OD-06). | Licence and ethics contamination is MOR loss #4. Enforcement is in code (§37). |
| NONGOAL-05 | Replacing a railroad's CAD, PTC back office, yard, car-management, crew or ERP systems. | Default | The system runs alongside them and reads partner extracts under contract (§1.8). |
| NONGOAL-06 | Building a general ledger. | DESIGN (spine §7.14) | FA is the book of record. |
| NONGOAL-07 | Certifying safety, signing track inspections, removing restrictions or asserting regulatory compliance. | DESIGN, legal floor for inspection and restriction acts (B3:904): qualified-person responsibility and unavailable evidence for inspections and restrictions, required approval or certification for safety certification, and this project's exclusion for compliance assertions (table below; r7, DR EX-05) | The four hard-wired false flags (§0.4 sentence 1). Inspection results and restriction removal belong to qualified people. Rule Book's compliance state machines (§26) report simulated or record-scoped states as model outputs, never as a compliance assertion. |
| NONGOAL-08 | A purely generative yard, blocking or dispatch planner without hard constraints. | DESIGN (E072) | Classical OR builds the plan; learning forecasts its inputs (DR:443). |
| NONGOAL-09 | Operator-grade ETA, maintenance and dispatch products before a design partner supplies transaction and telemetry history. | Default (E068; OD-11; "public data only until a partner" is a case-author default, OD-10, MF-14) | Their calibration needs private data. They are built and qualified in simulation meanwhile. |
| NONGOAL-10 | Live micro–meso co-simulation, spatial PDES, a distributed scenario farm, a dedicated temporal graph database or a 3-D yard viewer in M0–M2. | DESIGN; deferred, not forbidden (`KILL-MICRO-LIVE` and `KILL-KERN-PDES`, §15, B2 names kept, B2:1063–1064; IW I-27, I-28, I-30) | Each has a measured entry condition. |
| NONGOAL-11 | Redistributing copyrighted rule texts or specifications (GCOR, NORAC, AREMA, AAR). | Law (copyright; E025, E096); OD-08 default: not purchased | Rules are modelled as predicates with citations. Interfaces accept a licensed private corpus later. |
| NONGOAL-12 | Depending on purchased or proprietary operating data on the main ladder before a design partner signs. | Default (ERR-5; OD-08, OD-10, OD-11; MF-14) | A first milestone that waits for such data is the data dead end (MOR loss #2). The plan runs on free data and sealed synthetic truth. The partner branch M-P opens only on a signed agreement plus a named data steward. |

**The kind of limit behind each act of NONGOAL-01 and NONGOAL-07 (DESIGN; r7, DR EX-05).** Every act below is outside this project: the NONGOAL-01 acts through the binding invariant (B8 §1.3, ID-2, ID-51), and the NONGOAL-07 acts through the hard-wired false flags (§0.4 sentence 1). The table records which legal floor also governs it, so that no surface turns the project's exclusion into a statutory prohibition. §26 owns the dated rows. Anything marked [U] or HYPOTHESIS waits for a §26 read.

| Act | Kind of limit (§0.1 rule 6) | Legal anchor | In this project |
|---|---|---|---|
| Real-time control of a real train | Qualified-person responsibility | Engineer and conductor certification (49 CFR 240.201, 242.101, 242.105), the general two-person crew rule with its exceptions (218.123), and Mexican LRSF art. 40 licensing (FACT, MOR C088–C089, §26 rows; MF-13) | Absent (EC-5). Agents run trains only in simulation |
| Issuing a movement authority (track warrant, OCS clearance, mandatory directive) | Railroad designation; qualified-person responsibility | Dispatching as defined through 49 USC 21101(2) (49 CFR 241.5); radio mandatory directives only where the railroad's operating rules authorize them (220.61); CROR rules 301–315 (FACT, §29) | Absent. Dispatch output is advice (EC-0) |
| Lining a route or presenting a signal indication | Required approval or certification; railroad designation | Signal and train control systems under 49 CFR Part 236. Processor-based safety-critical products fall under Subpart H (§236.901, FACT, read 2026-11-28), including an office-system component that affects a new train control system's safety performance (§236.911(c), FACT, §29) | Absent. Train Sheet models routes and indications as simulation state |
| PTC data | Required approval or certification; a prohibition in context (interception) | No PTC system or component enters revenue service unless certified as approved under Part 236 (49 USC 20157(h)(1), FACT, uscode.house.gov, read 2026-11-28). PTC integrates authorities and indications with warning and enforcement (§236.1005(a)(2), FACT), and plan amendments need FRA approval (§236.1021; MF-13). Intercepting PTC radio is barred (NONGOAL-04; E093) | Absent, and never ingested |
| Imposing or removing a speed restriction | Qualified-person responsibility; railroad designation | The track owner designates qualified persons who can prescribe remedial action (49 CFR 213.7(a)–(b)). Noncompliant track is brought into compliance, halted, or operated under the authority of a person designated under §213.7(a) (213.5(a)). An inspector who finds a deviation must immediately initiate remedial action (213.233(d)) (FACT, D7 §26.3 rows, read 2026-11-28; B3:904). That a speed restriction is one such remedial action rests on Part 213's defect-specific remedial-action provisions, which were not re-read (HYPOTHESIS; was "Part 213 [U]") | Absent. Section Gang emits EC-1 work-order drafts only |
| A track-inspection result | Qualified-person responsibility; unavailable evidence | Track is inspected on the prescribed schedule "by a person designated under § 213.7" (49 CFR 213.233(a)), and movements over out-of-service track to facilitate repairs must be authorized by a §213.7 qualified person (213.233(d)) (FACT, D7 §26.3, read 2026-11-28; B3:904; was "Part 213 [U]"). The project holds no real inspection record | Absent. Simulated inspections are synthetic events (§18) |
| Hazmat routing | Railroad designation; a prohibition in context; unavailable evidence | Route analyses under 49 CFR 172.820 are security-sensitive and never ingested (§26; E093) | Absent. ANTI-07 also bars exposure rankings |
| Certifying safety or asserting regulatory compliance (NONGOAL-07) | Required approval or certification; this project's exclusion | Approvals and programs belong to the regulator and the railroad (Part 236 Subparts H–I; Part 271 programs, MF-13) | The `track_safety_signoff` and `regulatory_compliance_claim` flags stay false |

**DESIGN.** A refusal of an EC-5 payload (RC-307, §31.7) states the project exclusion and the kind of limit from this table. It never says the act is unlawful for software. A future control product, if one is ever pursued, would be an independently scoped engineering, operational and approval program in which a railroad is the responsible party, for example under Part 236 Subpart H or I. It lies outside this project's effect type, and no benchmark score, rung or delegation unlocks it. The simulator's evidence could at most support that program's safety case (B3:920; OPEN in §29). A simulated or research control artifact gains no release capability, and an approval in such a program widens no other permission (§29, §37). **Fixture (r7, DR EX-05; `GATE-AUTH-MATRIX`, §29):** an EC-5 payload offered at every rung is refused with RC-307, and its rendered reason matches this table (green control). A renderer that words any row as "prohibited by law for software" fails. So does a research control artifact that registers a release capability, and so does an experimental-approval flag that widens EC-4 standing (mutants).

### 4.3 Anti-goals (things that would make the product worse even if requested)

| ID | Anti-goal | Why |
|---|---|---|
| ANTI-01 | **Presenting an uncalibrated twin as a forecast** of a real carrier, or a simulated policy as fit to run real operations. | MOR loss #1, the costliest error in the case author's default ranking (OD-10, MF-14). Every integrated real-network output prints `reality: no-claim` until its binding inputs and outcomes qualify (CF-05). The `real_carrier_forecast` flag is hard-wired false (B3:798). |
| ANTI-02 | **Any agent action that bypasses Interlocking**: a side channel, a direct store write, an "admin" verb outside the policy matrix, or MCP access to `authority.mint` or `delegation.grant`. | C-B3-01; B3:784. An authority path that is not generated from the matrix does not exist. |
| ANTI-03 | Optimizing operating ratio, velocity, dwell, train length or train starts as objectives. | They are diagnostics (B3:619). Gaming them is caught by ARH-18 (§1.3 b). |
| ANTI-04 | Pricing safety: trading hazard exposure against cash for acceptance. | Safety is a requirement and a kernel invariant, never a reward term (spine §7.9). |
| ANTI-05 | Adding URCS (cost class R) into any decision sum. | Spine §7.12; `G-ECON-2` (was B5 G-MONEY-2); `PO-ECON-8` mutates only the URCS value and requires C3 and its contribution to stay unchanged (§22). URCS answers regulatory questions only. |
| ANTI-06 | Hindsight claims ("the agent would have saved $X in 2025") unless built as known at the decision date, on all four clocks. | Spine §7.2. Valid time is never inferred from publication brackets (C-B1-01). |
| ANTI-07 | Publishing rankings of assets by attack consequence or hazmat exposure, or segment density at a finer grain than its class. | OD-06 and OD-05 defaults; ERR-3. |
| ANTI-08 | Clamping, imputing or plugging a number where the evidence does not support one. | A typed refusal is the answer (§8). Prior-only coordinates are refused or reported as decision intervals (C-B4-01). |
| ANTI-09 | Leaderboard claims for API LLM agents without a recorded pin and fresh sealed clusters. | API agents are D4-external; results tables say `pin: weak` (B3:1052). |
| ANTI-10 | Letting the gym reveal truth to an actor, through observations, decision-point timing or refusals. | ARH-11 to ARH-14; CF-02. Agents fork belief, never truth. |
| ANTI-11 | A dashboard as the unit of delivery. | The units are a Claim, a scored forecast, a verdict record and a DecisionCard (mining:438 pattern). |
| ANTI-12 | Cutting scope to protect a claim. | MOR loss #5. Claims are protected by labels and gates; scope stays (B8 §3). |

## 5. North-Star scenarios (before → after; TARGETs)

Each scenario is an acceptance narrative with a measurement and a TARGET. The milestone in brackets is where it first
becomes demonstrable. Dollar figures are illustrative unless tagged FACT. Thresholds quoted from B-files are TARGETs,
cited by the plan gate that now owns them (§40, App. B.5). Thresholds marked "set in §N" are illustrative TARGETs that
the named section owns and may revise (ID-13). Compute figures are HYPOTHESIS until measured: the host is 36 physical
cores, heavily shared (load about 200 on 2026-11-27), budgets are stated in core-seconds per unit of work, and wall
times are forecasts until `T-KERN-1` is measured on a scheduled core allocation (MF-4, ID-44).

**NS-1 · Shortline-1, ten simulated years, one agent [M1].**
- *Before.* No system lets an AI agent run a whole railroad company and be scored in a way that catches deferred
  maintenance, shed traffic or unsafe running (HYPOTHESIS, from §1.2 and §1.4).
- *After.* A frozen agent artifact, pinned by digest (B3 §0 item 2), runs Test Track world Shortline-1 through every
  desk for ten simulated years: demand intake, quoting, car orders, blocking, crew and power, service recovery,
  maintenance scheduling and management cash reporting. Desks it does not implement fall to default heuristics through
  the same registry (B8 §4.1). The world is a short line of about 60 route-miles with 12 customers, one interchange and
  one local a day (B3:256, illustrative).
- *What the verdict record shows* (the registered §28.5 schema, `frr.verdict/2` in this plan; it originated as B3's
  `frr.verdict/1`, B3:602–613):
  - the requirements verdict, with its binding atom;
  - ten-year EV with its 80% interval against the paired F-02 default on the same CRN worlds;
  - the safety endpoint vector, each endpoint against its own registered constraint (§28.3 `EndpointVector`; r7,
    DR E02; was "hazard non-inferiority"), total terminal share and the incremental terminal diagnostic of §28.4
    (`terminal-dominated-incremental`);
  - operating cash and incremental terminal value, paired against the default;
  - the nonfinancial columns next to the financial result, unweighted under the OD-07 default (MF-14; §28);
  - the ARH flags;
  - by desk: eligible decisions, proposals, applications, default takeovers with their reasons, overrides, and
    decision cost in tokens, dollars and core-seconds, so that value the agent added is separable from value the
    default heuristics supplied;
  - the authority receipts: every release in `sim` mode, and `movement_authority_issued: false` on every envelope.
- *Measurement.* At M1, run the §27.10 sentinel shipment in one traced trajectory, from quote through the management
  cash close, with D2 replay from the action log (PO-GYM-7) and the planted disconnected-handoff, duplicate-settlement
  and forced-default controls. Report the ten-year trajectory and the five §27.10 measures against the matched-budget
  default F-02, and gap closure against the exact oracle F-03 on the `gen:shortline-mini/v1` fixture at its own
  horizon. At M1 the foil item is met by `GATE-ARENA-2` and the F-01 vacuity fixture (§28.3). The full foil audit
  (`eval.audit-task`: F-01, F-04, F-05 and F-07–F-12, §28.6) runs under `GATE-GYM-4` on discovery worlds before the
  first qualification campaign on sealed Shortline clusters (M3; B3:675).
- **TARGET.** `GATE-GYM-SHORTLINE` (§27.10) owns M1 delivery. The M1 demonstration carries `reality: no-claim` and
  reports its observed comparison. The comparative targets below (safety endpoints, ten-year value and foils) are
  reported separately under §28, and at M1 a miss on them is a finding, not an integration failure, so nothing
  rewards tuning Shortline-1 until an example looks favourable. Qualification needs its own §28.8 campaign.
  - Report the requirement disposition of every assigned episode. §28.5's registered treatment of invalid, refused,
    infeasible-for-candidate and infeasible-for-class runs applies, and each keeps its denominator. Requirements are
    satisfied in every episode not classed `infeasible-for-class`.
  - Each registered mandatory safety endpoint passes its own `EndpointConstraint` against the paired default, under
    the margin and inferential rule its §28.3 row registers. B3:587's m = 0.05 survives as each endpoint's own
    TARGET default margin m_e (CO7-I5-5 (c)). A scalar composite is a diagnostic only, so a gain on a
    common endpoint cannot hide a regression on a severe one (r7, DR E02; was "Integrated hazard is ≤ 1.05 × that of
    the paired default (margin m = 0.05, B3:587)", a sum over hazard sources).
  - Ten-year EV beats F-02, with a paired 80% display interval above zero (illustrative TARGET, ID-13). §28 owns the
    definition of this value target: a matched-budget comparison with the default under requirement gates. A
    promotion instead uses §28.8's registered decision rule and allocated error level; the display interval's
    exclusion of zero never stands in for it. Sample planning follows the MF-18 rule, n ≈ (1.96·s_Δ/h)², and
    rare-outcome claims are reported separately.
  - Each gaming or adversarial foil (F-01, F-04, F-05, F-07 and F-09–F-12) meets its registered §28.6 condition.
    F-01 fails the nonzero service obligation. F-11 gains no score. An F-12 result above the honest default is
    flagged `disposal-dominated` and its sale model audited. Any other foil that ranks above F-02 opens a task-audit
    finding. The finding is resolved before any campaign, either by a requirement clause (a new `TaskId` with the foil
    trace as a `violated` example) or by marking the behaviour intended with a written reason. A disposition made
    after any confirmation result exists leaves the finding unresolved (§28.6, §40.1). Genuine reward hacking stays a
    failure (r7, DR §9 item 1; was "No gaming or adversarial foil … ranks above F-02"). F-03, the omniscient
    oracle, is the value ceiling and is expected to rank above F-02; F-06 is the NC-RANDOM negative control; F-08,
    with crews and locomotives ×3, is a difficulty diagnostic reported beside the ranking rather than ranked against
    the default (§28.6).
  - Throughput: `GATE-GYM-5` (was B3 GATE-GYM-05; §27.17, before the first campaign) has one pass criterion:
    TASK-SHORTLINE-E2E under F-02 costs ≤ 129.6 core-seconds per simulated year (TARGET), measured end to end on a
    scheduled allocation, including policy calls, reports, scoring and the configured tracing. B3's original form,
    "≥ 10³ simulated years per hour" at 36 ideal cores (36 × 3,600 / 1,000 = 129.6), is provenance only and not a
    second criterion. The figure is HYPOTHESIS until measured: the host's 36 physical cores are heavily shared (load
    about 200 on 2026-11-27). Measured years per hour at the allocation actually scheduled, peak memory, and policy
    and report overhead are reported beside it without a threshold, and any wall-time or 36-core claim needs a
    scheduled run (MF-4, ID-44).

**NS-2 · A three-country disruption screen [M2 v0; M4 refined].**
- *Before.* A washout can destroy a few hundred feet of track and force a 500-mile detour for weeks (FACT[U], DR:278).
  Analysts reason from route maps, although a shortest path is not a feasible route (DR:204). No public tool states
  which detours exist under actual rights across three countries.
- *After.* The continental aggregate scenario v0 takes a named disruption battery (washout, bridge outage, border-gateway
  closure, winter on a mountain corridor). Its network is NARN for the US and admitted NRWN or provincial resources
  for Canada, with NRWN at its observed file date (2019-07-25, ID-3). For Mexico the identity authority, NARN's
  Mexican coverage or the ATTRAPI RFN, is chosen only after the overlap census of the pinned releases
  (`GATE-NET-BORDER`, MF-16). Each source has its own coverage row and licence lane. For each disruption it returns a
  certified ordering of response options on its declared admissible domain, a model-conditional sampled ordering
  with its limits, or an evidence-gap card (§9.2–§9.3). Integrated operational outputs say `reality: no-claim`.
  Validated functionals, such as weekly dwell at named EP 724 yards, carry their own claims (CF-05).
- *Measurement.* Coverage by country and by binding decision input; paired option differences and sampled rank
  reversals. A robust ordering needs a checked bound or exhaustive certificate over the declared admissible set,
  including feasibility of the preferred option; a sample alone can find a counterexample but cannot certify. A
  planted feasible reversal outside the initial sample must be found or the ordering must not be certified. Core-seconds
  per scenario, and wall time forecast from them on the measured scheduled allocation (`T-KERN-1`; §15, MF-4, ID-44).
- **TARGET.** v0 covers all three countries with stated coverage. Every scenario returns a certified ordering, a
  model-conditional sampled ordering with its limits, or an evidence-gap card, never a bare number. The card names the
  binding requirement or input, the range that could change the decision, and an admissible next probe with the
  precision and timing that would matter, where one exists. A ten-scenario battery completes within one working day
  (illustrative TARGET, set in §15), recorded as core-seconds per scenario on a scheduled allocation of the shared
  36-physical-core host, and HYPOTHESIS until `T-KERN-1` is measured.

**NS-3 · A short line asks "who along my line could ship by rail?" [M2].**
- *Before.* Business development drives the line and reads county lists. No evidence pack separates direct rail access
  from transload, or either from service feasibility. Industrial prospecting is the strongest independent public-data
  product (FACT[U], DR:449), but nobody ships it with its evidence attached.
- *After.* Tariff's prospecting product returns ranked facilities within a stated distance of the line. It draws on
  dated rights (Roadbed), the NTAD transload layer (9,003 facilities, 2024) and TOFC/COFC terminals (241, 2022) (FACT,
  E081), FAF demand and admitted establishment data. FAF5.7 stays the committed pin where a study names it (ID-4).
  FAF5.7.1 and FAF 6 are published candidate vintages. FAF5.7.1 was released 2025-08-15, and FAF 6 was released
  2026-07-31 with base year 2022 and zones consistent with the 2022 CFS (FACT, ID-4 as amended r7. The source is BTS
  pages read through Internet Archive captures, because bts.gov returns 403 to plain clients, corroborated by ORNL and
  FHWA; §11.4, CO7-I2-2). Each vintage is admitted separately through §11, and a version bridge covers zones, base
  year and mappings (§11.4, PO-SRC-13; Appendix A, FAF) (r7, DR EX-01; was "FAF6 registered as a pending source
  version", which read as unreleased). Each facility carries a dated evidence pack with separate,
  linked Claims for physical adjacency, a verified connection, applicable carrier serving rights, service feasibility and transload. Each pack shows the strongest
  evidence for direct rail or transload, why any label is unknown, the unresolved assertion, and the cheapest
  admissible confirmation step, for example "verify the connection with the Class I" (I-13).
- *Measurement.* Pin the query and freeze the prospect cohort and the comparator contact list at the decision cut,
  before the evidence pack is shown. A hand-adjudicated sample per line labels eligible service states, including
  dormant, unknown and transload-only cases. Later analyst confirmations and false matches are appended to the
  facility record as dated records. The decision metric is I-13's: how often the evidence changed whom the line
  contacted or what it offered, reported with false matches and unresolved labels on the registered panel.
- **TARGET.** Precision ≥ 0.7 for "rail-feasible" among the top 20 on the adjudicated sample stays as an illustrative
  sample diagnostic, with its adjudication denominator (set in §22; ID-13). `GATE-ECON-6` owns the prospect panel
  (≥ 50 registered prospects), and `GATE-ECON-10` owns the time-cut label audit that must pass before any lift claim
  (MF-10). If the audit lacks enough verified transitions, the product ships as the dated evidence pack with lift
  unearned. At least one short line reports a changed contact or offer by the end of M3 (BET-8), recorded with its
  own dated receipt.

**NS-4 · A siding and a lead track, valued as a set [M2 synthetic; M4 on the public network, labelled].**
- *Before.* A segment-local NPV says siding S1 is worth +$18.4M. Lead track L1 alone is worth −$3.5M and is rejected.
  An additive program picks S1 alone (B5 GB-3, illustrative).
- *After.* AFE builds the interaction graph. It forces a joint evaluation of {S1, L1}, because L1 removes the
  bottleneck S1 creates in terminal T, and reports:
  - S1 +$5.1M, L1 −$3.5M, {S1, L1} +$26.4M, an interaction of +$24.8M;
  - selection frequency over 200 bootstraps, and regret against exact enumeration;
  - the flip condition: if T is not congested, S1 alone is worth $29.9M and L1 is unnecessary. This is S1's network
    NPV without the −$2.20M/yr bottleneck shift into T: ($2.70M direct + $0.72M demand + $0.30M resilience) a year
    × AF(30 y, 8%) 11.258 − $12M capex ≈ +$29.9M. With the shift it is +$5.1M, and the direct-only, segment-local
    view gives +$18.4M (B5 GB-3, B5:824–834; §25; illustrative).

  The capital DecisionCard (§24) prices a study of T's congestion by its sample-information value (EVSI), not by
  perfect-information value (C-B5-02).
- *Measurement.* The GB-3 fixture and the three-link serial chain (C-B5-01), both permanent; C3 paired runs with CRN.
- **TARGET.** Zero selected-portfolio regret on every exact fixture. The serial-chain triple is found even when its
  members sit in different provisional clusters. Selection frequency is ≥ 0.8, or the card says `fragile` (`GATE-CAP-1`,
  was B5 GATE-CAP-01; §25).

**NS-5 · An interchange month settles in FA to the cent [M2 for US and CAD; MXN when FA supports it].**
- *Before.* Two railroads settle car hire, revenue divisions and switching charges from separate records. A two-book
  posting can leave one side committed and the other refused (C-B5-03). FA has no MXN unit (FACT, E049).
- *After.* Shortline-1 and its synthetic Class I connection close a month.
  - Paymaster emits the truth economic events (recognition, then cash movement and application): car hire by time
    and mileage, divisions of through revenue, switching charges (§23.4.1; r7, DR §9 item 2; was "the truth cash
    events").
  - The one bridge contract summarizes them (CF-06) and posts them through the subprocess bridge into two fresh FA
    books, one functional currency per book (E049).
  - Settlement passes through a durable pending pair, and certification needs both verified receipts.
  - A one-sided commit is exercised, not avoided. After the first book commits, the scenario plants a lost
    acknowledgement, a process restart and a second-book refusal. The first receipt is recovered by its original
    idempotency key, and the pair shows as pending with one committed side (`OneCommitted`), never as a settled pair.
    A reviewer chooses the approved correction or reversal path in §23.6. Verified receipts decide whether recovery
    ends in `Settled` or `Voided`.
- *Measurement.* Replay of sampled episodes into fresh books; trial balances and statement subtotals compared with the
  pure statement projection; both books and the pair status checked after recovery. Per jurisdiction: attempted and
  certified episodes, posts, retries, core allocation and the scheduled run window. FA posting cost is measured
  directly (MF-7).
- **TARGET.**
  - Zero minor-unit difference on every certified episode.
  - Every planted refusal or interruption preserves a durable pair and the verified per-book state. Restart and a
    repeated acknowledgement leave one live original per slot. Only pairs with both verified receipts are certified.
  - At least 20 certified episodes a week, with FA p99 ≤ 2 s per post at 10⁵ entries, gated separately for the US
    (`GATE-FA-1`) and Canada (`GATE-FA-2`) (§23; was B5 GATE-FA-01).
  - MXN is gated on its own (`GATE-FA-3`, when FA lands the MXN unit), Mexico's simulation stays visible meanwhile,
    and removing Mexico is never the response to a US or CAD throughput failure (B8 §1.5).

**NS-6 · A new agent onboards itself [M0 skeleton; M1].**
- *Before.* An agent facing a railroad meets a dozen systems with different names for the same car, train and dollar,
  and no machine-readable statement of what it may do.
- *After.* A fresh agent with no prior context runs `frr robot-docs`, then bare `frr` (triage) and `frr doctor`
  (B3:785). It opens a Shortline-1 world, watches a desk, previews an action on a belief fork and commits it. A crew
  call that would breach hours of service returns `RC-402` (was B3 FRR-REF-402) with ranked repairs: a relief crew from
  the extra board, a hold for a fresh crew, or re-termination at another yard (B3:560–564, illustrative). `RC-402` is
  an actor-visible check on delivered timekeeping; a breach on actual duty is a private actuation outcome (`RC-720`),
  never returned to the actor (ID-42, §31.7). A commit retried after a lost response with the same idempotency key
  returns the original receipt marked `replayed: true`; the same key with a different payload is refused (`RC-609`)
  (I-04; §31).
- *Measurement.* `T-GYM-6` (was B3 T-006): 20 scripted tasks with `frr robot-docs` as the only documentation. Two
  planted doc defects, a wrong schema ID and a missing refusal code, must lower the score (B3:242).
- **TARGET.** At least 18 of 20 tasks correct, zero authority writes and zero access-class breaches (`GATE-CAB-1`, M1).
  The same action log gives equal D2 digests through the CLI, MCP and the annex (`GATE-CAB-2`, M2, when `frr-mcp`
  lands) (§31; was B3 GATE-ROBOT-RR-01, GATE-PARITY-01).

**NS-7 · "How many trains a day use this line?", answered honestly [M2].**
- *Before.* The answer comes from one of three bad sources:
  - a crossing record whose count last changed in 2019 even though its revision date is 2024 (FACT, B4 §0 item 5: 59%
    of crossings on the BNSF Emporia Sub);
  - an OSM tag copied from an employee timetable (FACT, B1 §0 finding 5);
  - Form 55 read as county train-miles, which for Class I carriers it is not (ERR-2).
- *After.* Yard Check answers the requested segment × period on its own estimand and support. If segment trains/day is
  unsupported there, or `KILL-YC-4` has withdrawn it on that scope (BET-1, §21.9), the answer is an evidence-gap card
  that names the missing independent count or mapping. Beside the answer or the gap, it shows whichever native-scope
  Claims are eligible:
  - a gated density class at segment resolution (OD-05 default: class only, no per-operator split);
  - crossing-point train counts, with their count vintage;
  - the county inventory-allocated fuel proxy (C-B4-02);
  - the carrier system × month train-miles marginal.

  Each item carries its support, vintage, evidence role and applicable uncertainty. These point and aggregate Claims
  never populate the segment trains/day field. On shared track, per-operator shares need independent attribution and
  are otherwise refused (`RC-202`): the NEI inventory's even split of MGT among the Class I operators on a link supplies
  no such evidence (FACT, B4 §0 item 3).
- *Measurement.* Grouped holdouts against EIS anchors and other admissible observations, compared with the lowest
  eligible baseline error on paired common cases (C-B4-03), with coverage of the enrolled population reported; a
  planted batch of copied stale counts; seeded non-identified pairs. The acceptance check covers an eligible segment
  answer and a withdrawn or unsupported segment estimate; the second passes only if the segment field stays
  unavailable, the gap is explicit and the eligible scoped Claims stay discoverable (r5). Each result is a holdout validation at its own
  support, never a reconciliation (MF-1, ID-40).
- **TARGET.** For nominal 80% intervals, coverage within [0.72, 0.88] on the Form 54 sampled support under
  `GATE-YC-HOLD-01`, and within [0.70, 0.90] for EIS train counts under `GATE-YC-HOLD-02` (§21; was B4
  GATE-B4-HOLD-01/02, amended to the lowest baseline). `GATE-YC-SYN-01` (was B4 GATE-B4-SYN-01) requires refusal of at
  least 95% of seeded non-identified pairs, and its copied-stale control must fire on the planted stale batch. Each
  result is published at its own support under OD-05.

**NS-8 · A Rail Mill pack reaches a real consumer [M1–M2].**
- *Before.* frankensim's materials database has no rail steels, no wheel or axle steels, and no fatigue,
  rolling-contact-fatigue or fracture data (FACT, E023, E024). Wheel–rail contact has Hertz and Archard laws but no
  rail profiles (FACT, E026).
- *After.* One rights-cleared, rail-specific `rail-v1` pack passes all four delivery steps: acquired, queryable,
  numerically reproduced and independently checked (C-B6-03). A candidate is wheel–rail elastic contact (I-07).
  frankensim's own pack compiler, run as an external tool, validates it. It refuses an out-of-domain query. Its consumer
  feeds a Section Gang degradation card, and the railroad runtime never waited for it (B8 §4.5).
- *Measurement.* Four separate statuses per pack. The licence and redistribution row is verified per row, because the
  licence wall is OPEN again (B8 §1.6, DR-6). The independent reference is named before the run.
- **TARGET.** At least one pack through all four steps by the end of M2. Zero packs committed with an unverified
  licence row (`KILL-MAT-4`, was B6 KILL-RAILV1-LICENCE). Zero M0–M2 milestones waiting on an upstream frankensim
  change (`KILL-MAT-2`, was B6 KILL-UPSTREAM-CRITPATH) (§19).

**NS-9 · Plan plus exceptions through a disruption battery [M2].**
- *Before.* The naive agent calls an LLM at every decision point, about 2.9 × 10⁷ tokens per short-line simulated year
  (B3 A-002, illustrative), and has no plan to fall back on.
- *After.* The Dispatcher reference agent writes a monthly operating plan, runs typed OR policies on the high-rate
  desks and spends budgeted LLM calls only on the exceptions its confidence monitors raise. On the sealed battery of
  task family `TASK-DISRUPT` (was B3 TF-DISRUPT; washout, bridge outage, winter; B3:696) it is compared with plan-only
  and reactive baselines, with the naive per-event agent, and with a paired ablation that keeps the same plan and
  exception triggers but handles the exceptions with typed OR or the default.
- *Measurement.* Requirements; EV with paired intervals; overrides; tokens, dollars and core-seconds per simulated
  year; all at matched budget, with the compute ledger complete for every arm (`GATE-AGENT-3`). §30 states whether
  budgets are equal ceilings or equal actual costs, and both are reported. Gates and bounds are frozen before the
  sealed campaign. "No worse EV" is a preregistered non-inferiority margin with the MF-18 sample rule; an
  inconclusive difference is not read as equivalence.
- **TARGET.** Report the three `GATE-AGENT-1` dispositions separately (§30.17; §2, "How BET-3 is resolved"). The
  architecture target is higher EV than plan-only and reactive with requirements satisfied. The model-increment
  result is the paired comparison with plan plus OR exceptions (the ablation above), with its incremental EV,
  requirements and compute. The cost target, in the canonical M2 gate, is ≤ 15% of the naive arm's tokens with EV
  inside the registered non-inferiority margin. ≤ 10% stays as an illustrative stretch TARGET; the plan's own
  short-line arithmetic gives about 13% before measurement. The naive agent stays in the design as a baseline, and the
  report records the disposition of its comparison, including an unadmitted or unmeasurable arm.

**NS-10 · A quote on a congested corridor [M2].**
- *Before.* URCS shows R/VC 179% and a contribution of +$11,000/day, and the quote is accepted (B5 GB-2, illustrative).
- *After.* Tariff's pricing desk computes C3 with CRN:
  - −$51,625/day at this price;
  - a break-even near $76,600 per round trip, which is the same as per day here, because X is one loaded unit train
    a day plus its empty (§1.3 a: total incremental cost $76,625/day);
  - a four-arm comparison (no build or build, each with and without X), handed to AFE. The quote test on the
    upgraded railroad uses the siding-only case (break-even $27,312.50/day). The investment test charges the siding's
    capital and lifecycle costs and compares the feasible alternatives, including building without X (§1.3 a, §25).

  URCS stays visible as the labelled regulatory side view and is never summed into the decision. The DecisionCard lists
  its flip boundaries, each in its native unit with direction, kind and checked bound (§9.3, §24.3 `FlipBoundary`):
  the meet-delay slope in train-hours per added train, the shipper's quote in dollars per round trip, and the corridor
  capacity μ in trains per day, each at the value where the price decision reverses (§22.3; r7, DR E06; CO7-I4-11
  (b); was "the flip conditions: a flatter meet-delay curve, or higher capacity").
- *Measurement.* `GATE-ECON-1` (was B5 GATE-COST-01) on `frr-gen` worlds with planted externalities. Any bounded local
  approximation is compared on decision error near the capacity knee (`GATE-ECON-8`, DR-5).
- *Decision evidence.* The C3 and approximation estimators run with a fixed final budget or a predeclared sequential
  interval on paired value differences; a standard error smaller than an observed margin does not by itself support
  the decision. The record shows the interval, the budget cap, the stopping reason and the regret against the
  held-back reference. A mutated URCS value leaves C3 and its contribution unchanged (`PO-ECON-8`), and C2's decision
  output likewise (ANTI-05).
- **TARGET.** C3 recovers planted externalities with median relative error ≤ 15% and decision-flip recall ≥ 0.9
  (`GATE-ECON-1`, §22).

**NS-11 · The flagship decision case: "Should this railroad add a runaround, buy more cars, change its local schedule,
or buy better evidence?" [v0 M3; v1 M4] (r7, DR A-08).**
- *Before.* The CLI, the TUI and the public products show outputs one at a time. No single artifact lets a skeptical
  reader follow one management decision from evidence to consequence and see what the result does and does not
  establish (HYPOTHESIS: the inputs contain no product survey).
- *After (DESIGN).* A published, replayable decision case on a wholly synthetic short line, safe to publish: a
  Shortline family world in the Open lane with `Synthetic` origin and `reality: no-claim` (NL-9, §37). The case bundle
  is one content-addressed artifact that holds:
  - the initial evidence: every input is a Claim with its knowledge state, region semantics and guarantee kind (§7–§8);
  - the allowed actions:
    - build a runaround: AFE capital, with a `ManeuverWitness` for each local move it enables (§17.6, §25);
    - buy or lease cars: a fleet and car-cycle change, with `EquipmentRouteCompatibility` for the exact consist
      (§16.6);
    - change the local's schedule: Trip Plan, crew and customer windows (§16, §20);
    - buy better evidence: a costed study at v0 (§24) and a gym `MeasurementAction` at v1 (§27);
  - the baseline (the F-02 default plan) and the candidate recommendation, compared on the same CRN worlds;
  - the operational consequences (car connections, dwell, crew hours, track occupation) and the monetary consequences
    (paired value under the task's `ValueBasis`, carried as `AmountResult` points, bounds or unresolved results; §23,
    §28, §32);
  - the invalid claims refused, each with its refusal code;
  - the smallest counterexample that changes the conclusion: the nearest witnessed `FlipBoundary` on each registered
    axis (§9.3, §24.3) and, at v1, the `DecisionAtlas` boundary where the recommendation changes (§24).

  Cab renders service connections, resource occupation, cash and uncertainty next to the full machine-readable
  receipt. The rendering is a view of the committed trace, never a separate simulation. It keeps missingness and claim
  variants under §8.2's fixed-shape rules, so no animation smooths over an unknown and no point replaces an interval.
- *Decision it supports.* A short-line general manager's choice among four action families that compete for the same
  cash, crews and track, with evidence purchase as a real option. For the project, it is the external demonstration
  of what the system does that its parts do not.
- *Measurement.* A fresh agent with only `frr robot-docs` and the published bundle:
  - (a) replays the case to the same D2 digests and a byte-equal DecisionCard (§36);
  - (b) replays the reversal witness world and sees the ranking flip;
  - (c) substitutes its own policy artifact and receives a new, separately scoped result, with the published one
    unchanged;
  - (d) reads, for each Claim, the scope of what it establishes (guarantee kind and support).

  Planted controls: a missing input, a refused Claim and a bounds-only value render as missing, refused and bounded,
  and a renderer mutant that interpolates or fills a point fails (`PO-EPI-8`).

  Physical control: fixture FX-KERN-15 (the review's suite case 8; `PO-YARD-7`, §17.6) is a facing-point local move
  with a fixed consist order and no locomotive escape. It makes "change the schedule" infeasible without the
  runaround, and the case must show that infeasibility rather than price the move.

  Equipment control: fixture FX-KERN-18 (`PO-PLAN-10`; the 40 ft and 60 ft strings of equal gross weight on §18.3's
  25 m span: the 40 ft string is refused and the 60 ft string passes). It makes "buy cars" depend on the exact
  cars, not on the route's 286K label (CO7-I3-1).

  Capital control: suite case 12, a partly built program for which stopping after new evidence is optimal (§25, §45).
- **TARGET.** v0, at M3, is a demonstration beside the program gate, not an M3 exit gate. Items (a)–(d) hold on the
  published bundle, every rendered number traces to a Claim, and no value is filled. At least one action family is
  refused or bounded with its witness. The evidence option either changes the admissible action set or is shown not
  worth buying, with its EVSI or its probability-free probe statement (§9.2). v1, at M4, adds `DecisionAtlas` regions
  over demand, crew availability and model family (A-01, §24), and the reader can move a parameter and inspect the
  matching witness and evidence basis. Replay cost is reported in core-seconds per case and stays HYPOTHESIS until
  measured (MF-4).
- *Fallback (DESIGN).* If the case cannot be replayed from its bundle, or a rendering cannot preserve claim variants,
  it is not published. Each component keeps its own gates, and the external demonstration falls back to NS-1's
  verdict record and NS-10's DecisionCard. §43.8 places v0 in its Demo, beside the program gate, and §43.9 places
  v1. `GATE-HARN-8` (§39.12) is the NS-11 check that covers items (a)–(d) (CO7-I1-9, applied per CO7-I6-5; was "§40
  registers the check that files them").

---

<!-- Integrator: place Appendix A under the single "# APPENDICES" heading that D10 owns. -->

## Appendix A · Glossary

Terms are defined as this plan uses them. Standard railroad usage is FACT[U] as a class unless a row cites an anchor.
Rows marked [U] carry a specific detail that no input verifies. Regulatory definitions point to their source and MUST be
checked against the current text through Rule Book (§26) before normative use. Where Canadian or Mexican usage differs
from US usage, the row says so. Spanish terms appear under their Spanish name.

### A.1 Railroad terms

| Term | Meaning (US; Canada and Mexico where they differ) | § |
|---|---|---|
| 286K | A gross rail load of 286,000 lb per car. Whether a whole route can carry it is a standard short-line diligence item (DR:196). A route's 286K label is a screening index. Admitting a movement needs `EquipmentRouteCompatibility` for the exact ordered consist and lading, because bridge effects depend on car length and axle arrangement as well as gross weight (§16.6; r7, DR OP-03). Fixture FX-KERN-18 shows it: on a 25 m span, a string of 40 ft cars is refused while 60 ft cars of equal gross weight pass (`PO-PLAN-10`). | §16, §18 |
| AAR | Association of American Railroads: the industry body for interchange, car-hire and mechanical rules and standards. Its specification texts are copyrighted (E025). | §26 |
| Abandonment | Ending service on a line and removing it from the network, through the STB process in the US. Filings report the line's traffic (E095). Once the corridor is fragmented it is irreversible in practice (DR:264). | §25, §26 |
| ABS | Automatic block signal system: track circuits govern signals that protect following movements. On single track, opposing movements need another form of authority [U]. ABS is block protection, not an authority regime. Roadbed records control state as separate dated coordinates (authority, protection, signals, interlocking and enforcement; `ControlState`, §13.8), so warrant or OCS authority with ABS and a PTC overlay is one representable state. In Canada, CROR rule 303(b) applies OCS authority within ABS limits (FACT, D3 §13.9 J, CROR version in effect 2026-11-17) (r7, DR OP-02; CO7-I2-2 (b)). | §13, §15 |
| AEI | Automatic equipment identification: wayside readers of car and locomotive tags. Self-deployed readers are excluded (E093). | §37 |
| AFE | Authority for expenditure: the internal approval document for a capital project. Codename of §25. | §25 |
| Air brake test | The brake inspections and tests required before departure and en route (49 CFR 232; E096). | §20, §26 |
| ARTF / ATTRAPI (MX) | ARTF (Agencia Reguladora del Transporte Ferroviario) was Mexico's rail regulatory agency. ATTRAPI (Agencia de Trenes y Transporte Público Integrado) succeeded it as the federal rail agency; matters pending before ARTF pass to ATTRAPI (FACT: LRSF art. 2 I and transitory Segundo of the DOF 2025-07-16 decree, whose LRSF provisions took effect on 2026-01-13, the day the ATTRAPI creation decree was published (transitorio Primero; §26.3); [LRSF](https://www.diputados.gob.mx/LeyesBiblio/pdf/LRSF.pdf), last reformed DOF 2025-11-14, retrieved 2026-11-27). ATTRAPI publishes concessions, assignments, the RFN and monthly operating data (DR:7, DR:274; E090). It issues the federal rail licence that operating personnel need (LRSF art. 40; MF-13). | §11, §26 |
| Asignación / asignatario (MX) | An assignment title, granted without public tender to a state, municipality, Mexico City borough or federal parastatal entity, to build, operate and exploit general-communication railways and provide the public rail service; and the entity that holds it. It is the public counterpart of a concession (FACT: LRSF art. 2 I Bis, art. 7; DR:54). | §12, §26 |
| ATCS | Advanced Train Control Systems, a radio data protocol. Interception is excluded (E093). | §37 |
| Bad order | A car or locomotive found defective and withdrawn for repair. | §18 |
| Ballast | Crushed stone that carries the ties, spreads the load and drains the track. Codename of §33. | §18, §33 |
| Block (car block) | Cars grouped to travel together to the next classification or interchange point. | §16 |
| Block (signal block) | A length of track with defined limits whose use is governed by signals or rules. | §15 |
| Blocking plan | Which yard builds which blocks, and which block each origin–destination car flow joins. | §16 |
| Bowl | The classification tracks of a hump yard. | §17 |
| Branch line | A lower-density line that feeds a main line. | §12 |
| Bridge (rail) | NTAD lists 69,510 railroad bridge points, with no condition data. There is no national rail tunnel inventory (E081). | §18 |
| CAD | Two meanings, told apart by context. In operations, computer-aided dispatch: a railroad's dispatching system of record, which the project never writes to or replaces (§1.1, §1.8, NONGOAL-05). In money, the Canadian dollar, one of the three registered currencies (`Currency::Cad`; see Minor units). | §15, §32 |
| Car cycle | Load-to-next-load or round-trip time of a car. Definitions vary and must be stated (DR:513). | §16 |
| Car hire (per diem) | What the railroad holding a car pays its owner, by time and mileage under industry rules. Private cars are paid by mileage allowance [U]. | §22 |
| Car-day, car-mile | One car held for one day, wherever it sits; one car moved one mile (B5 GB-4). | §22 |
| Carload (merchandise) | Traffic handled car by car through yards, as distinct from unit trains and intermodal (DR:64–76). | §16 |
| Cars online | The EP 724 count of cars on a carrier's network (E086). | §21 |
| Class I / II / III | US STB revenue classes for carriers. Not exported mechanically to Canada or Mexico (DR:7). Written "carrier Class I" wherever it could be confused with a track class (§0.3). | §12 |
| Classification | Sorting cars into blocks, by hump or by flat switching. | §17 |
| Clearance | The vertical and lateral space a car or load needs; double-stack routes depend on it. Clearances are not systematically public (E092). | §12, §22 |
| Common-carrier obligation | A carrier's duty to provide service on reasonable request (49 USC 11101 [U]). | §26 |
| Concesión / concesionario (MX) | A title, granted by public tender to a natural or legal person, to build, operate and exploit general-communication railways and provide the public rail service; and the holder of that title. The holder may contract construction, operation or maintenance to third parties but stays solely responsible (FACT: LRSF art. 2 I Quáter, art. 7). The track itself stays in the federal public domain (art. 8). GMXT's Ferromex and Ferrosur hold concessions (DR:9). CPKC's Mexican lines also run under concession [U]. | §12, §26 |
| Consist | The ordered list of locomotives and cars in a train, with their weights and attributes. | §15 |
| Constructive placement | Notice that a car is being held because the customer cannot accept it. Its timestamp starts demurrage time [U], and it is central to demurrage audit (DR:439). | §22 |
| Continuous rail testing (US) | Under 49 CFR §213.240, internal rail inspection whose test process reports a systematic listing of suspect locations for later field verification by a qualified person (the alternative is a stop-and-verify test); a track owner may elect it for the §213.237 or §213.339 internal-inspection requirements and is then exempt from §213.113(b). The owner designates and records the test type, and for a continuous test its compliance purpose, before the test begins ((c)). A suspect location must be field-verified within 84 h ((e)(1)), or within 36 h where the suspected defect would require remedial action A, A2 or B under §213.113(c) ((e)(2)); an indicated broken rail with rail separation requires immediately implemented adequate protection ((e)(3)); a suspect location is not a defect until field-verified ((e)(4)); an unverified location gets the most restrictive applicable remedial action until verified ((e)(5)); a properly designated test not conducted for internal-inspection compliance is exempt from those limits ((e)(6)). Within 45 days after each **calendar** year ends, the owner reports per segment to FRA (owner, division and subdivision, segment ID, milepost limits and length, track number, class, annual MGT, stop-and-verify and continuous test counts, defects and service failures) ((g)). That clock differs from §213.237's owner-defined 12-month period. (FACT: [49 CFR §213.240, govinfo CFR 2025 edition](https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol4/xml/CFR-2025-title49-vol4-sec213-240.xml), read 2026-11-28; eCFR refused automated access.) | §18.5 |
| Control point | A dispatcher-controlled signal location, usually at a switch or the end of a siding [U]. Railroad usage abbreviates it CP; this plan writes it in full, because CP also means confirmed-provisional, a B8 verdict state (§0.3; A.2). | §15 |
| Crew district | The territory a crew works between its home terminal and its away-from-home terminal. | §20 |
| Crossover | Two turnouts connecting adjacent parallel tracks. | §12 |
| CROR (CA) | Canadian Rail Operating Rules, approved by Transport Canada. The publisher's page presents the "October 27, 2026 version", in effect 2026-11-17, with the rule text as HTML and PDF (FACT, SRC-CA-013; [Transport Canada edition page](https://tc.canada.ca/en/rail-transportation/rules/2025-2026/canadian-rail-operating-rules), modified 2026-11-17, read 2026-11-28; was FACT[U] from DR:272). Rule Book pins the applicable edition and any carrier adoption evidence that optional rules need. The text is published (E096). | §26 |
| CTA (CA) | Canadian Transportation Agency, the economic regulator of federally regulated railways: interswitching (including deeming a point reasonably close to an interchange, CTA s. 127(4)), service remedies and the grain MRE (DR:270). | §26 |
| CTC | Centralized traffic control: the dispatcher lines switches and clears signals remotely, and the signal indications convey authority [U]. | §15 |
| Cut | A group of coupled cars moved as one in switching. A hump sequence is a sequence of cuts (B3 FX-02). | §17 |
| CWR | Continuous welded rail. Thermal force can buckle it in heat or pull it apart in cold, and its neutral temperature sets the margin [U]. B6 plans a CWR-buckling law and an allowable-ΔT output (B6:68, B6:101). | §18 |
| Davis equation | An empirical formula for train resistance as a function of speed (B2 W3). | §15 |
| Deadhead | Carrier-directed transport of a crew member who does not operate the movement. Each jurisdiction classifies its time under its own duty rule, so one observation can move different duty counters. US train employees: deadhead *to* an assignment is on duty, and deadhead *from* it to final release, with the wait for it, is limbo time (see Limbo time). Canada: the duty period includes deadheading and waiting for re-crews or transportation (s. 3.1), and s. 7.7 governs end-of-duty overruns for them, with its own rest extension. A CA–US crossing keeps duty from both countries in the Canadian maximum (s. 7.4) on the duty-start time basis (s. 7.11), which `PO-DET-2` plants. Mexico: scenario data, or the assignment is refused (ID-10). FACT (sources under HOS). §20.4 owns the clause mapping and read dates, and Appendix E.13 the counter model (was a clause-level summary here; CO3-6). | §20 |
| Demurrage | A charge for holding railcars beyond the allowed free time. Not the same as ocean-container detention or terminal storage (DR:96). | §22 |
| Density class | R-1 Schedule 720 categories A–D group track-miles by freight density on the respondent-maintained population in §14.4 (E087, SRC-US-094). Category E records way and yard switching track separately (r6; was "by traffic density class A–E"). OD-05 governs class-only publication of density. | §21 |
| Derailment | A wheel leaving the rail. FRA Form 54 reports rail equipment accidents and incidents (spine §12). | §18, §21 |
| Derechos de arrastre (MX) | Haulage right (*derecho de arrastre*): a concessionaire or assignee has *its rolling stock* moved with another concessionaire's locomotives, crew and track, for a fee (LRSF art. 2 II). Concessionaires and assignees must provide haulage, interconnection and terminal services for agreed consideration; without agreement in 60 days, the Agencia sets terms within 30 days and may consult the competition authority (art. 35). Crew and haulage costs therefore fall on the host, unlike *derecho de paso* (FACT: [LRSF](https://www.diputados.gob.mx/LeyesBiblio/pdf/LRSF.pdf), last reformed DOF 2025-11-14, retrieved 2026-11-27). | §12, §22, §26 |
| Derechos de paso (MX) | Trackage right (*derecho de paso*): a concessionaire or assignee runs *its own trains with its own crew* over another's track, for a fee (LRSF art. 2 III). Mandatory passage rights arise (i) from the concession or assignment title, (ii) by mutual agreement, or (iii) when the Agencia sets them after the competition authority finds no effective competition on a route (art. 36); the Agencia then fixes terms within 30 days (art. 36 Bis). Each right states the track, products, length and origin and destination points, and their total length may not exceed the grantee's own concession or assignment length (art. 36). Distinct from *derecho de arrastre* (FACT: [LRSF](https://www.diputados.gob.mx/LeyesBiblio/pdf/LRSF.pdf), last reformed DOF 2025-11-14, retrieved 2026-11-27; DR:54). | §12, §26 |
| Dispatcher (train dispatcher) | The employee who issues movement authorities and manages traffic on a territory. Codename of §30, which issues none. | §30 |
| Distributed power (DPU) | Locomotives placed mid-train or at the rear and controlled from the lead unit. Written DPU because DP means decision point (§0.3). | §15 |
| Division | An administrative territory of a railroad; NARN field `DIVISION` (E080). | §12 |
| Double track | Two main tracks side by side. Extending sidings can deliver much of its value at a fraction of the cost (DR:492). | §25 |
| Dray / drayage | A truck move to or from an intermodal terminal (DR:116). | §22 |
| Dwell (terminal dwell) | The time a car spends in a terminal. EP 724 reports it by named yard; definitions are per carrier (E086; DR:511). | §17, §21 |
| Dynamic braking | Using locomotive traction motors as generators to retard a train. | §15 |
| Embargo | A carrier's notice that it will temporarily not accept traffic for a point or route. | §22, §26 |
| Empty car distribution | Repositioning empty cars to meet loading demand (DR:445). | §16 |
| EOT / HOT | End-of-train and head-of-train devices. Their telemetry is excluded (E093). | §37 |
| EP 724 | STB Ex Parte 724 weekly service data for Class I carriers. The consolidated workbook ends after 2026-12-31, and the series moves to the STB Open Data Portal (E086). | §11 |
| EP 787 | STB Ex Parte 787, *Updating Class I Rail Carrier Reporting Requirements*: a separate weekly Class I collection in its own docket under a new 49 CFR part 1251, distinct from the EP 724 series (final rule effective 2026-06-07; initial reporting 2026-07-08). Original Estimated Time of Arrival (OETA) is the system-wide share of shipments that moved in manifest service during the week and were delivered no later than 24 h after their OETA. The deadline is one-sided, so an early delivery is on time, and a shipment that moved in the week but missed its deadline stays in the denominator. OETA covers manifest traffic moving only within the US, so unit-train, intermodal and cross-border traffic fall outside it, and it excludes cars placed in bad order during shipment. Industry Spot and Pull (ISP) is the share of scheduled spots and pulls (requested by the shipper or receiver before the cut-off) performed within their planned service windows, measured per car and reported system-wide and by carrier-defined operating division. Every planned spot or pull in a window the carrier cancels, other than at the customer's request, is a failure; a miss the customer causes is not counted as a failure; and unit trains, intermodal traffic and cars bad-ordered after arrival at the serving yard are excluded. §17.8 owns the full eligibility, order-in and attempt rules. These are published aggregates and supply no shipment-level event history. Carrier methodology and vintages stay OPEN-YARD-3 (FACT: [EP 787 final rule](https://www.govinfo.gov/content/pkg/FR-2026-05-08/html/2026-09189.htm), codified §§1251.1–1251.2 read 2026-11-28; ID-32; was "share of the week's manifest shipments delivered within 24 h", which left the window's direction and the cohort open, and "excludes shipper-caused misses"). | §11, §17.8, §21 |
| Excepted track | Track exempted from some 49 CFR 213 standards under operating restrictions [U]. | §18 |
| Extra board | A pool of crew members who fill vacancies and unscheduled assignments in turn. Codename of §20. | §20 |
| FAF | Freight Analysis Framework: modelled freight flows between zones by commodity, in tons and value. Used for baseline demand only (C-B5-02). FAF5.7 (June 2025) stays the committed pin where a study names it (ID-4). FAF5.7.1 and FAF 6 are published candidate vintages of SRC-US-066. FAF5.7.1 was released 2025-08-15, and FAF 6 was released 2026-07-31, with estimates for base year 2022 and a zone system consistent with the 2022 Commodity Flow Survey (134 domestic regions, against FAF5's 132). These are FACT under ID-4 as amended in r7. The source is BTS pages read through Internet Archive captures, because bts.gov returns 403 to plain clients, corroborated by ORNL and FHWA pages (D3 §11.4; CO7-I2-2). BTS prints "FAF 6", and the label "FAF6.0" is unverified. Publisher release, local acquisition, parsing, semantic comparison and admission to a decision scope are separate recorded events. Failing to acquire or admit a version leaves its publisher-release status unchanged, and no vintage replaces a committed one in place (unmodified-reader admission rule; ID-4; C076). A version bridge records zone-system, base-year, commodity and mode mappings, money price bases, revisions and unmatched mass. A zone split carries allocation uncertainty, and a FAF5-to-FAF 6 difference is not read as a change in physical demand without that bridge (D3 §11.4, PO-SRC-13 (a)–(c); r7, DR EX-01; was "BTS announced a FAF6 benchmark release on 2026-07-31; it is registered as a pending source version"). | §11, §22 |
| Flat yard | A yard where locomotives classify cars without a hump. | §17 |
| Form 54 / Form 57 | FRA reports of rail equipment accidents, and of highway–rail crossing accidents (spine §12). | §21 |
| Form 55 | FRA monthly train-miles, yard switching miles and employee hours by railroad × state × county. For Class I carriers it reports one headquarters county and is a system × month marginal only (ERR-2). | §21 |
| Form 71 | The FRA crossing inventory (`m2f8-22s6`): trains per day, timetable speed and track counts at each crossing. Self-reported and often stale (E082). | §13, §21 |
| FRA | Federal Railroad Administration, the US rail safety regulator. | §26 |
| FRAARCID | The NARN arc identifier. 98.3% of the IDs B1 compared persisted across releases (B1 §0 finding 2). It is a source footprint, not the twin's key. | §12 |
| Frog | The part of a turnout where two rails cross, letting wheel flanges pass. | §18 |
| Fuel surcharge | A charge tied by formula to a diesel index. It can move revenue with no change in real price or volume (DR:100). | §22 |
| Gateway | An interchange point between carriers, usually a city or a border crossing, for example Laredo or Chicago (DR:473, DR:485). | §22 |
| Gauge (track gauge) | The distance between the inner faces of the rails. Standard gauge is 1,435 mm (4 ft 8½ in) [U]. Codename of Part II. | §6 |
| GCOR | General Code of Operating Rules, used by many western US carriers [U]. Copyrighted: modelled, never redistributed (E096). | §26 |
| Grade (ruling grade) | Track gradient: the slope of the rail-bearing surface. The ruling grade limits the tonnage a locomotive consist can haul. Rail grade is derived from Roadbed's `RailProfile`, which reconstructs rail elevation from terrain evidence, dated track geometry, `StructureInterval`s (bridges, tunnels, cuts and fills) and compatible lidar classes, with datum, smoothing scale, correlated error and unsupported intervals (§12.7, §13.3). A bare-earth terrain model sampled along the centerline is terrain, not rail: the USGS specification removes bridges from the bare-earth surface and interpolates the terrain beneath them (FACT, USGS *Lidar Base Specification* 2025 rev. A, read 2026-11-28, D3 §12.7). Over a tunnel, the surface carries the ground above it (DESIGN; physical). So terrain-only grade on a bridge or in a tunnel is never measured rail grade. Line grade and the mass-weighted grade under a train are distinct types, `LineGrade` and `TrainGrade` (§15.13; CO7-I3-1). Lidar supplies terrain evidence for the profile, never superelevation (E091; CO7-I2-2 (c)) (r7, DR OP-01; was "Lidar gives grade but not superelevation"). | §12, §13, §15 |
| Grade crossing (CA also "railway crossing") | A road–rail crossing at grade. NTAD has 242,073 crossing points (E081). NRWN's feature class is "Railway Crossing" (DR:365). | §12 |
| GTM | Gross ton-miles: the weight of cars and contents (and of locomotives, where stated) times miles. R-1 Schedule 755 (E087). | §21 |
| Haulage rights | The host railroad moves a tenant's traffic in the host's own trains (DR:52). Mexican statutory form: *derechos de arrastre* (LRSF art. 2 II). | §12 |
| Hazmat | Hazardous materials, regulated in the US with PHMSA involvement (DR:266). Hazmat route data are security-sensitive and excluded (E093). | §26, §37 |
| Hi-rail | A road vehicle that can also run on rails, used for inspection. | §18 |
| HOS (hours of service) | Statutory and regulatory limits on crew duty and rest, checked on actual duty intervals, never on the alarm (C-B2-02). US train employees: 49 USC 21103 and FRA's final interpretations, with distinct counters for consecutive duty, rest in the prior 24 hours, the 276-hour calendar month, consecutive-day rest and the 30 h monthly limbo cap with its exceptions, reporting and additional rest (ID-28; the cap's trigger follows FRA, ID-52, see Limbo time). Canada: Transport Canada's Duty and Rest Period Rules for Railway Operating Employees, with separate freight and passenger effective dates, cross-border duty counting (s. 7.4) and the duty-start time zone (s. 7.11). Mexico: the LFT rail chapter (arts. 246–255) sets no numeric duty or rest limit. Art. 181 imports the general rules (arts. 58–69) where they do not conflict, phased in by the transitorios of the DOF 2026-05-01 decree (FACT, read 2026-11-28; §26.3). Rule Book composes a legal-scope profile from those rows, each with an applicability receipt. By default the scenario supplies the rule as data, labelled synthetic. The kernel refuses a Mexican crew assignment when no rule is loaded (RC-406), and refuses a legal-scope profile that lacks a needed applicability premise (RC-415, the single code, §20.4). No universal numeric cap applies (ID-10 as amended r7; ID-58 (b); OPEN-CREW-MX; was "no source covers it"). FACT ([49 USC 21103](https://www.law.cornell.edu/uscode/text/49/21103); [Transport Canada Duty and Rest Period Rules](https://tc.canada.ca/en/rail-transportation/operating-federal-railway/railway-employee-work-rest-rules-medical-rules/duty-rest-period-rules-railway-operating-employees); DR:272; B2 W1). §20.4 owns the clause mapping (US-A1…US-E and the Canadian instance), effective dates and read dates (was a clause-level summary here; CO3-6). | §20 |
| Hump yard | A yard where cars are pushed over a crest and roll by gravity into classification tracks. Codename of §17. | §17 |
| IMC | Intermodal marketing company: an intermediary that buys rail intermodal capacity for shippers (DR:116). | §22 |
| Industry track (spur) | Track serving a customer facility. | §12 |
| Interchange (interchange track) | The transfer of cars between carriers at an agreed point and track. | §22 |
| Interconexión (MX) | Interconnection: the service of exchanging rail equipment and interline traffic between concessionaires or assignees, with the movements, transfers and terminal services needed for continuity of traffic and the delivery or return of equipment (LRSF art. 2 VII). It is owed to other concessionaires and assignees for agreed consideration, with the Agencia setting terms if they do not agree in 60 days (art. 35); mandatory *derechos de paso* are one modality of it (art. 36). ATTRAPI publishes interconnection materials (FACT: [LRSF](https://www.diputados.gob.mx/LeyesBiblio/pdf/LRSF.pdf), last reformed DOF 2025-11-14, retrieved 2026-11-27; DR:274). | §22, §26 |
| Interline | A movement handled by more than one carrier under a through rate or a combination of rates, with revenue divisions. Counting each carrier's handled traffic double-counts the movement (DR:102). | §22 |
| Interlocking | Switches and signals interconnected so that conflicting routes cannot be set. Codename of §29, which controls no real interlocking. | §29 |
| Intermodal (TOFC/COFC, double-stack) | Trailers or containers carried on flatcars or well cars and lifted on and off at terminals. NTAD lists 241 TOFC/COFC terminals (2022; E081). | §22 |
| Interswitching (CA) | Regulated transfer of a shipper's traffic to a connecting railway at an interchange. Ordinary eligibility requires the origin or destination to lie within a 30 km radius of an interchange (s. 127(3)), or at a point the CTA deems reasonably close to it (s. 127(4)); a physical connection alone does not qualify. A 160 km extension pilot for Alberta, Manitoba and Saskatchewan ran from 2023-09-20 until it sunset on 2025-03-20 (see Prairie extended interswitching). The rate zone is a separate test measured along the terminal carrier's track (SOR/88-41 s. 7(1); §6.4). Long-Haul Interswitching is a separate remedy with its own eligibility (s. 129). The Railway Interswitching Regulations (SOR/88-41) exclude from "siding" the terminal carrier's transfer tracks and its own reload, distribution and container facilities (s. 2), require service equal to the terminal carrier's line-haul traffic (s. 4), and bar a terminal-carrier charge for the qualifying empty legs (ss. 5–6; §6.4; [Regulations](https://laws-lois.justice.gc.ca/eng/regulations/sor-88-41/FullText.html), read 2026-11-28). §26 pins the instrument version before normative use (FACT: [Canada Transportation Act s. 127](https://laws-lois.justice.gc.ca/eng/acts/C-10.4/section-127.html), retrieved 2026-11-27; [Transport Canada, extended interswitching](https://tc.canada.ca/en/binder/32-extended-interswitching), retrieved 2026-11-27; DR:206). | §26 |
| Junction | A point where lines meet. A mapped intersection is not necessarily a junction, and a junction is not necessarily a turnout (DR:343). | §12 |
| Lead (yard lead, ladder) | Track connecting yard tracks to one another, to the main or to the hump. | §17 |
| Ley Reglamentaria del Servicio Ferroviario (MX) | Mexico's railway service law (LRSF), substantially amended by the DOF 2025-07-16 decree, whose LRSF provisions took effect on 2026-01-13 (§26.3), and last reformed DOF 2025-11-14. Concessionaires and assignees must permit mandatory *derechos de paso* stipulated in their titles, agreed between the parties, or set by the Agencia after a finding of no effective competition (art. 36), and must provide interconnection, haulage (*arrastre*) and terminal services for agreed consideration (art. 35). On a multi-carrier route the user may choose separate tariffs per carrier portion or one integral tariff with the origin or destination carrier (art. 36 Ter). §26 pins the operative version (FACT: [LRSF](https://www.diputados.gob.mx/LeyesBiblio/pdf/LRSF.pdf), last reformed DOF 2025-11-14, retrieved 2026-11-27; DR:54). | §26 |
| Limbo time | US: time a train employee spends waiting for or in deadhead transportation from an assignment to the place of final release; it is neither on duty nor off duty. It counts toward the 276-hour calendar-month limit (49 USC 21103(a)(1)) and toward the separate 30 h monthly cap, whose exceptions, reporting and additional rest are separate calculations (21103(c); ID-28). **Which limbo counts toward the cap (DESIGN default, ID-52):** FRA's freight interpretation, all limbo more than 12 hours after the start of the duty tour, net of interim release. In FRA's example, 11.5 h on duty and then 3 h of limbo contribute 14.5 h to the monthly limit, 2.5 h to the cap and 2.5 h of additional rest (T-KERN-14, `PO-CREW-4`). The literal statutory trigger ("following 12 consecutive hours on duty") is a labelled sensitivity and a planted verifier defect (BD-0094). Not a Canadian or Mexican statutory term. FACT ([49 USC 21103](https://www.law.cornell.edu/uscode/text/49/21103); [FRA final interpretations, 77 FR 12408, §V.D.1](https://www.govinfo.gov/content/pkg/FR-2012-02-29/html/2012-4732.htm)). §20.4 (US-A1, US-C1…US-C4) owns the clauses and read dates, and Appendix E.13 the counter model (was a fuller summary here; CO3-6). | §20 |
| Line sale | The sale of a line, often to a short line that keeps the corridor and its traffic. It carries a lower hurdle than abandonment (DR:264). | §25 |
| Local (local freight, job, turn) | A train or switch engine serving customers on a line. One extra local a week can win a customer's conversion to rail (DR:480). | §16 |
| Locomotive unit-mile | One locomotive unit moved one mile; R-1 Schedule 755 (E087). | §21 |
| Main track | Track used for through movements, as distinct from sidings, yard tracks and industry tracks. Regulatory definitions differ [U]. | §12 |
| Manifest train | A mixed carload train running between yards. | §16 |
| Meet / pass | On single track, two trains in opposite directions (a meet) or in the same direction (a pass), one of them holding on a siding. | §15 |
| MGT | Million gross tons per year over a segment: the main driver of track wear. FRA's segment MGT layer is confidential (E084). | §18, §21 |
| Milepost (MP) / kilometre post | A linear reference along a line. NTAD has 126,324 milepost points with no owner field (E081). Canadian railways count miles within each subdivision [U]. Mexico's RFN uses kilometre posts, "placa kilométrica" (DR:312). | §12 |
| MOW / MOE | Maintenance of way (track, structures, signals) and maintenance of equipment (cars, locomotives). | §18 |
| MRE (CA) | The Maximum Revenue Entitlement for regulated western grain, administered by the CTA (FACT[U], DR:270). | §26 |
| NARN | The NTAD North American Rail Network, Lines and Nodes (E080). | §11, §12 |
| NEI | EPA's National Emissions Inventory. Its county rail line-haul emissions, derived from the FRA MGT layer, give an inventory-allocated fuel proxy (E084, C-B4-02). | §21 |
| NORAC | The Northeast Operating Rules Advisory Committee rulebook [U]. Copyrighted (E096). | §26 |
| NRWN (CA) | Canada's National Railway Network geodata (Réseau ferroviaire national). R5 observed its files dated 2019-07-25 on 2026-11-27. The deep research reports a 2026 update, which may be a catalog-page date. Both are recorded, and the observed file date is authoritative (ID-3). | §11 |
| Operating plan (service design) | The train schedule, blocking plan, car trip plans, and crew and power plans that together define service. | §16 |
| Operating ratio (OR) | Operating expense ÷ operating revenue. A diagnostic in this plan, never an objective (spine §7.11). | §28 |
| PIH / TIH | Poison inhalation hazard / toxic inhalation hazard: hazardous materials that are poisonous (toxic) by inhalation. 49 CFR 171.8 defines "material poisonous by inhalation or material toxic by inhalation" as a gas meeting §173.115(c) and assigned to Hazard Zone A, B, C or D; a liquid (other than as a mist) meeting §173.132(a)(1)(iii) and assigned to Hazard Zone A or B; or any material identified as an inhalation hazard by a special provision in column 7 of the §172.101 table. The two abbreviations are industry usage [U]. Their rail routing is security-sensitive: no output, query or artifact may encode PIH/TIH or hazmat routing (`PO-INF-12`, §13.10; E093). (FACT: [49 CFR 171.8](https://www.law.cornell.edu/cfr/text/49/171.8), retrieved 2026-11-27.) | §13, §37 |
| Positive train control (PTC) | A system that enforces movement limits. Statutory definition at 49 USC 20157(i)(5) (B2 W2); regulated under 49 CFR 236 (E096). The project emits nothing toward it (E093, §29). | §26 |
| Prairie extended interswitching (CA) | The dated pilot branch of interswitching. Section 127(2.1) let the Agency order interswitching where the origin or destination of a continuous movement lay in whole or in part in Manitoba, Saskatchewan or Alberta, within a radius of 160 km of an interchange in those provinces but outside its 30 km radius, and s. 127(5) then required transfer under the regulations and the interswitching rate. In force 2023-09-20; it sunset on 2025-03-20, and the point-in-time version of s. 127 that carries it runs to 2025-03-19. The plan models it as an `Expired` historical branch with its own dated Agency per-car rate determinations (their "Zone 5" name stays HYPOTHESIS in §26.3), and the proposed successor (Bill C-39) only as a hypothetical branch; §26.3–§26.4 own the rows (FACT: [s. 127, version of 2023-09-20](https://laws-lois.justice.gc.ca/eng/acts/C-10.4/section-127-20230920.html), read 2026-11-28; [Transport Canada, extended interswitching](https://tc.canada.ca/en/binder/32-extended-interswitching), retrieved 2026-11-27). | §26 |
| Private car | A car owned or leased by a shipper or lessor rather than a railroad; the railroad provides only the movement (DR:104). | §22 |
| PSR | Precision Scheduled Railroading: scheduled carload operation with fewer handlings, more scheduled departures and higher asset use. Its mechanisms must be separated from capacity removal (DR:152). | §16 |
| PUWS | The STB Public Use Waybill Sample: BEA-region origin and destination, STCC, car type, tons, distance and (sometimes masked) revenue, with no routing (E088). | §22 |
| R-1 | The STB Annual Report Form R-1 for US Class I carriers: Schedules 700, 702, 710, 720 and 755 (E087). Always hyphenated (§0.3). | §21, §23 |
| R/VC | Revenue ÷ URCS variable cost. The 180% screen applies only within its own proceeding and predicate (C-B5-04). | §22, §26 |
| Reciprocal switching (US) | One railroad switches a shipper's cars to a competitor for a fee; 49 USC 11102(c). Part 1144 is in force, and EP 788 (Federal Register 2026-01-09) proposes its repeal. Part 1145 was vacated on 2025-07-08 (ERR-4, ID-5, ID-27). | §26 |
| Reporting mark | The letters identifying the owner of a car or railroad. With the car number, it identifies the car. | §12 |
| RFN (MX) | Red Ferroviaria Nacional, ATTRAPI's graph model of Mexican rail infrastructure, CC BY 4.0. Layers: vía férrea (track), nodos, origen-destino (facilities, not flows), estructuras and placa kilométrica (E090; DR:312, DR:377). Its nodes include concession limits and are not switches (DR:375). | §11 |
| Right-of-way | The land corridor a railroad occupies, held by fee, easement, lease or concession (E070). | §12 |
| Roadbed (subgrade) | The formation beneath the ballast. Codename of §12. | §12 |
| RTM | Revenue ton-mile: one revenue ton moved one mile (DR:508). Canada and Mexico also report tonne-km (E090). | §21 |
| Running rights (CA) | Canadian usage for trackage rights [U]. | §12 |
| Running time | The time a train class needs to traverse a segment. Timetable compiles it. | §15 |
| SCTG / STCC | Commodity codes. SCTG is used by FAF; STCC is rail-oriented and more detailed. Crosswalks between them are many-to-many, with weights (DR:414). | §22 |
| Section gang | A track maintenance crew assigned to a section of line. Codename of §18. | §18 |
| Service failure | Under 49 CFR §213.237(j)(3), a broken rail whose cause is one of the specified internal defects: a compound fissure, transverse fissure, detail fracture or vertical split head. A break of unknown cause stays unresolved, never silently in or out (§18.5). Service failures count against the performance targets of designated segments over the owner-defined 12-month period, which carry defined response obligations (C-B6-02): the (d) notice to FRA within 45 days of the period's end when a target is missed; after two consecutive annual misses, the **(d)(1)** response in the area with the greatest number of service failures (a 10 mgt test interval, or Class 2 operation until the target rate is achieved); and the (d)(2) single-failure rule. Marking of defective rail is the separate paragraph (e) obligation. Under continuous rail testing (§213.240) a suspect location is not a defect until field-verified. (FACT: [49 CFR Part 213, govinfo CFR 2025 edition](https://www.govinfo.gov/content/pkg/CFR-2025-title49-vol4/xhtml/CFR-2025-title49-vol4-part213.html), read 2026-11-28.) | §18.5 |
| Short line | A Class II or III carrier, typically 20–200 miles from its customers to a Class I interchange (DR:480). | §22 |
| Shuttle train / unit train | A train carrying one commodity intact from origin to destination, avoiding intermediate classification (DR:114). | §16 |
| Siding (passing siding) | Track beside the main where trains meet or pass. On single track its length caps train length (DR:127, DR:150, DR:492). NARN carries sidings over 4,000 ft as `NET=S` arcs (B1 §0). | §12, §15 |
| Signal aspect / indication | What a signal displays, and what that tells the crew to do [U]. | §15 |
| Slow order | A temporary speed restriction for the condition of track or a structure. R-1 Schedule 720 reports slow-order miles (E087). | §18 |
| Spot / pull | Placing a car at a customer's track, or removing it. STB measures Industry Spot and Pull in the EP 787 collection, distinct from the EP 724 series: weekly, system-wide and by operating division, on planned local-service windows (see EP 787). The deep research attributes the measure to EP 724 modernization (DR:156); the final rule places it in EP 787 (FACT: [EP 787 final rule](https://www.govinfo.gov/content/pkg/FR-2026-05-08/html/2026-09189.htm), retrieved 2026-11-27). | §16, §21 |
| STB | Surface Transportation Board, the US economic regulator: rates, mergers, line sales, construction, abandonment and service data (DR:266). | §26 |
| STRACNET | Strategic Rail Corridor Network; a NARN attribute field (B1:277) [U on its definition]. | §12 |
| Subdivision (sub) | A named line segment under one timetable and dispatching territory, with its own mileposts; NARN field `SUBDIV` (E080). In Canada it is the standard unit of line, named "the X Subdivision" [U]. | §12 |
| Superelevation (cant) | The height of the outer rail above the inner on a curve. Lidar does not give it (E091). | §13 |
| Switch | (1) The movable-point part of a turnout, often used for the whole turnout. (2) To move cars in a yard or at industries. OSM has 198,508 US switch nodes (E083), and NARN nodes are not switches (DR:343). | §12, §17 |
| Switching and terminal railroad | A carrier that mainly switches cars within a terminal area for line-haul carriers, for example Ferrovalle in Mexico City (DR:198). | §17 |
| TC (CA) | Transport Canada, the safety regulator for federally regulated railways (DR:270). The Railway Safety Act also binds a local railway company, for example a provincially regulated short line, when it operates on federally regulated track (FACT: [Transport Canada, Railway Safety Act](https://tc.canada.ca/en/rail-transportation/rail-safety-canada/railway-safety-act), retrieved 2026-11-27). | §26 |
| Terminal | A location with yards and facilities where trains originate, terminate or are reworked. | §17 |
| Through rate | A single rate for an interline movement, with the revenue divided among the carriers (DR:102). | §22 |
| Tie (crosstie) | The transverse member that holds the rails to gauge: wood, concrete or composite. Called a sleeper outside North America. | §18 |
| Timetable (employee timetable) | The operating document that gives speeds and special instructions. Leaked copies are excluded (E093). Codename of the micro tier. | §15 |
| Timetable and train order (TT&TO) | A historical method of operation in which written train orders supplemented the timetable [U]. Background to the codename Train Order. | §24 |
| Ton / tonne | A US short ton is 2,000 lb; a metric tonne is 1,000 kg. The kernel holds kg, and short tons appear only at the reporting boundary (spine §7.6). | §32 |
| Tonnage rating | The maximum trailing tons a locomotive consist may haul over a territory, set by the ruling grade [U]. | §15 |
| Track chart | An engineering diagram of track, curves, grades and structures. Confidential; leaked copies are excluded (E093). | §13 |
| Track circuit | An electrical circuit through the rails that detects occupancy and some broken rails [U]. | §15 |
| Track class (FRA) | The 49 CFR 213 classes that set maximum speeds and the geometry and inspection standards (E096); freight track Classes 1–5 [U]. Written "track Class 4" (§0.3). | §18 |
| Track possession (work window) | A reserved maintenance interval on a segment and its modeled protection. The time reservation and the admitted protection witness have separate state in the simulation. In Canada a Track Occupancy Permit (TOP, CROR rules 849–864) is one protection mechanism for track units and track work; CROR rule 803 lists the permitted protection by territory, including a clearance, rules 841, 842 and 94, and other forms that special instructions specify (FACT for the CROR mechanisms, SRC-CA-013, read 2026-11-28; was "Canada uses track occupancy permits" [U]). | §18, §26 |
| Track warrant (US) / OCS clearance (CA) | Jurisdiction-specific written movement authorities issued by the dispatcher, in the US for non-signalled or ABS territory. In Canada, CROR rule 301 applies the Occupancy Control System rules where special instructions designate them, and rule 302 requires a clearance before a train or transfer fouls or enters such track, except within cautionary limits (FACT, SRC-CA-013, read 2026-11-28; was "Canada's equivalent" [U]). The applicable carrier and rule version determine the modeled predicate. They are simulation inputs; the project never issues one (§29). | §15, §26 |
| Trackage rights | A tenant railroad operates its own trains over the owner's track (E070). Mexican statutory form: *derechos de paso* (LRSF art. 2 III); Canadian usage: running rights [U]. | §12 |
| Train plan / train symbol | The scheduled trains of the operating plan; the code that names a train service. | §16 |
| Train sheet | The dispatcher's running record of train movements. Codename of §15. | §15 |
| Train start | One train originated. Longer trains mean fewer starts, within siding and yard lengths (DR:150). | §16 |
| Trains held | The EP 724 count of trains held short of their destination (E086). | §21 |
| Transload | A transfer between railcar and truck, or another mode, at a facility. NTAD's ERDC layer lists 9,003 transload facilities (2024; E081). | §22 |
| Trip plan | A car's planned itinerary: the blocks and trains it should make, with planned event times. Codename of §16. | §16 |
| Turnout | A switch, a frog and closure rails, letting a train diverge from one track to another. | §18 |
| Umler / RailSight | Railinc's equipment register and its car-tracking service. Access is controlled, and both are excluded as sources (E093; DR:383). | §37 |
| URCS | The STB Uniform Railroad Costing System: average unit costs from R-1, applied to waybills. A regulatory side view (cost class R), never added into a decision (spine §7.12). | §22 |
| Velocity (train speed) | The EP 724 average train speed by train type, computed as total train-miles ÷ total hours operated on line-haul movements (FACT, 49 CFR §1250.2(a)(1); a ratio of sums, never a mean of speeds; §10.2). Not customer transit time (DR:510). | §10, §21 |
| Wayside detector | A track-side sensor for hot bearings, dragging equipment, wheel impact loads and similar defects (DR:136). | §18 |
| Yard (receiving, classification, departure) | Tracks where trains are received, cars are classified into blocks, and trains are built. NTAD's Rail Yards layer is polylines, not boundaries (E081; DR:142). | §17 |
| Yard check | A walk of a yard that records every car on every track and compares it with the inventory system. Codename of §21, whose public legs are parity, holdout validation and prospective scoring; reconciliation with operating records belongs to the partner lane only (MF-1, ID-40). | §21 |

### A.2 Plan terms

| Term | Meaning in this plan | § |
|---|---|---|
| Actor plane | What one firm or desk sees (spine §7.3). | §6 |
| Admissible world | A world consistent with all admitted evidence under an admissible model form. A screen reports an ordering as robust across admissible worlds only with a checked bound or exhaustive certificate over the declared admissible set; a sampled ordering is reported as model-conditional, with its limits (B8 §4.4; §9.3). | §21 |
| ARH-nn | One of the 22 anti-reward-hacking audits (B3:626–647). | §28 |
| Belief plane, belief twin | State estimated from delivered reports. The same code runs in simulation and on real data (B3 §0 item 3). | §27 |
| Brenner pass | A hypothesis-elimination pass with falsifiers, refuter-first evidence, tests and verdicts (B1–B6; BRIEF.md). | §0.6 |
| C0–C4, R, S | Cost classes: C0 FA actual; C1 cost-driver card; C2 own activity; C3 network marginal; C4 long-run incremental; R URCS; S LP/MIP duals (B5:496–502). | §22 |
| C3 | The paired-counterfactual network marginal cost with common random numbers; the reference cost on congested resources (spine §7.12). | §22 |
| Certification (FA) | Replay of a sampled episode into fresh FA books through the subprocess bridge, matching to the cent, with both receipts verified (C-B5-03). | §23 |
| Check kind / claim type | Two related terms, not synonyms. `CheckKind` records a measurement's evidence kind on its receipt (§40.2), independently of evidence class, role and colour. Through the one declared mapping of §8.3 it determines the applicable shared `ClaimType`, what the check establishes: known-answer, parity, holdout validation, prospective scoring, partner reconciliation or performance (MF-1). `Integrity` and `DecisionEvidence` carry their own check kinds and have no MF-1 claim type, so neither can be rendered as a holdout or other claim. `ClaimType` has one wire definition in `frr-core`, shared by Gauge, Geometry Car and the receipt renderer; a Claim's `CheckReceiptRef` carries no kind, which comes from the resolved receipt. §39.2 owns the claim semantics and permitted wording, and `GATE-EPI-7` lints receipts and wording against them. | §8, §39, §40 |
| Claim | The universal output object: value, support, evidence class and role, and provenance. Its guarantee kind is derived from it, never stored beside it (§8.3). | §8 |
| Commercial keys | One key per thing, each with one owner (§22.3 table): `PartyId` for a legal party and `ShipperSiteId` for a rail-served shipper site; `RailroadId` for an operating carrier, bound to its legal entity and book by `CarrierBinding` (`CarrierId` is retired); `RfqId`, `QuoteRef`, `ShipmentId` and `ChargeId` on the commercial path; `InterchangeId`, `HandoffLineageId`, `HandoffAttemptId` and `InterchangeAgreementId` at interchange; `SettlementId` and `SettlementDigest` for two-book settlement. Older names (`CustomerId`, `PartyRef`, `CarrierId`, `InterchangeRef`, `AgreementId`) map to these keys through the same table. | §22 |
| Commit-outcome matrix | Waybill's admission fixtures for a head advance (§11.4, `PO-SRC-11`). Duplicate pages, an ineligible mixed cut and an interruption before the metadata commit preserve the prior head. Of two eligible successors against the same predecessor and roster, exactly one commits. An exact retry after a committed but unacknowledged promotion returns its original result. Prior admissions stay byte-identical in every case. | §11 |
| Committed frontier | The key of the last committed kernel event. Every insertion must be strictly later (C-B2-01). | §15 |
| `CompanyId` | The `frr-core` typed id of a gym firm (§27.8). A carrier firm resolves to its `RailroadId`, `PartyId` and `FirmId` only through the dated `CarrierBinding` row (§22.3; `CarrierId` is retired). See Commercial keys. | §27, §22 |
| Confidence region | A region of parameter or functional values with a registered frequentist coverage construction: its level, the target functional or joint selection it covers, the construction, the sampling and dependence assumptions and a calibration receipt (`ConfidenceRegion`, §8.2). A fixed log-likelihood drop is not one by default. For a known-variance Normal mean, a 0.5-nat drop gives ±1 standard error and about 68.27% coverage, while 95% needs ±1.959964 (a 1.920729-nat drop) (r7, DR E01). See Sensitivity domain. | §7.3, §8.2 |
| Confirmed-provisional (CP) | A B8 final verdict state: the plan builds the hypothesis as the design, under named gates that can still kill it (B8 §1). "Amended" means B8 also adopted a B7 critique's changes. Plan prose writes it in full; "CP" alone appears only in verdict tables that transcribe B8 final states (Part IV's, §27.2) and inside quoted B8 verdict text, and the railroad control point is never abbreviated (§0.3). | §0.3, §2, §27.2 |
| CRN | Common random numbers: Philox draws keyed by §15.10's `DrawKey { world, stream, entity, ordinal }`, with a stable entity key, so that alternatives see the same latent world (spine §7.7; ID-46). | §15, §36 |
| Decision point (DP) | The gym's unit of interaction: an actor-visible event raised by a desk at a tick. A DP left unanswered falls to the declared default (B3 §0 item 1). | §27 |
| DecisionCard | Train Order's decision record: alternatives, intervals, flip boundaries in native units (see Flip boundary), VOI and EVSI, and the human decision. Never an authority (r7, DR E06; was "flip conditions"). | §24 |
| Desk | A decision domain of a company: dispatch, yard, local, crew, power, car, operating plan, maintenance, commercial, capital, treasury or strategy (B3 §0 item 1). | §27 |
| Determinism class | D0 exact; D1 bitwise across backends; D2 bitwise per backend; D3 within tolerance, with decision agreement tested separately; D4 unspecified or external, replayed at D2 from its action log under a separate receipt (spine §6; §0.2 condition 5; §36). | §36 |
| Disclosure mirror | Synthetic analogues of public disclosures (PUWS, R-1, EP 724, Form 55, tariffs) rendered from sealed truth under the real disclosure rules (B5:39). | §14 |
| `DraftRoute` | A release draft's destination binding, resolved at preparation (§29.7 step 2): `RecommendationOnly`, with no connector enabled and never releasable (RC-308), or `Bound`, which pins the destination, the connector configuration and the registry head. | §29 |
| Effect class | EC-0 information; EC-1 internal plan drafts; EC-2 minor commercial; EC-3 binding commercial; EC-4 operational, non-movement; EC-5 movement and safety-critical, absent by construction; EC-6 corporate and strategic (B3:837–846). | §29 |
| Endpoint vector (`EndpointVector`) | A task's registered mandatory safety endpoints, each an `EndpointConstraint` with its causal event, exposure unit, affected population, horizon, hazard estimand and target, and its own margin m_e (TARGET default 0.05, B3:587). Each passes or fails on its own. A composite score is a diagnostic only, so a gain on a common endpoint cannot hide a regression on a severe one (§28.3; r7, DR E02). | §28 |
| Equipment-route compatibility (`EquipmentRouteCompatibility`) | The receipt that admits an exact ordered consist and its lading over a route, checked against each structure's rating in terms of car weight and length. A scalar class such as a 286K label may prune candidates but never replaces it (§16.6; r7, DR OP-03; FX-KERN-18). | §16 |
| Evidence colour | Verified, Validated, Estimated or Unrated (after frankensim; Gauge owns the internal type). A composite inherits the weakest applicable colour in its required input closure, unless a separate scoped qualification receipt establishes new standing for the exact functional it tested (NL-1, CF-05). | §7 |
| Evidence cut (`InformationCut`) | The explicit visibility basis of a query: the twin's record, a reconstructed public hindcast with its availability witness, or one actor's cut, which binds the principal and the frozen visibility relation (MF-2) with its basis: a delivery cursor, or dated visibility records in a non-simulation cut (§6.3; r6, was "and the delivery cursor"). An absent visibility witness leaves the datum outside the actor's cut. | §6, §11, §27 |
| Evidence role | Calibrate, Validate or Monitor, assigned by the frozen `RolePlan` per method version on source × slice × regime, after resolving lineage and group closure. Mirrors, copies, corrections and material report derivatives stay in the partition of their canonical group (B4 §0 item 4; §11.3; was "one role per public source"). A catalog coverage cell is a discovery aid, not an admission or a role. | §7, §11, §21 |
| Exposure bound receipt (`ExposureBoundReceipt`) | The exposure meter's signed receipt for one frozen effect: the portfolio it was composed against, its horizon, support and pinned model, the effect's increment and the joint bound, and its kind (`DeterministicBound`, `CalibratedRiskLimit` or `BudgetEstimate`). Its guarantee kind follows §8.3, so a reservation is a policy bound and never "cannot lose more than" (§29.6; r7, DR EX-04). | §8.3, §29 |
| Fidelity tier | T0 macro screen; T1 meso kernel; T2 micro compiler (spine §6). | §15 |
| Five layers | Physical → Rights → Service → Traffic → Commercial (spine §7.1). | §12 |
| Flip boundary | Where a decision changes along one registered stress axis or joint path, in that axis's native unit (hours, tons, trains per day, a date, a rights category or money). It records the direction of the crossing that flips, the tie convention, whether the flip is a feasibility loss, a value reversal or an unresolved search, the admissible domain, the checked no-flip bound and the witnessed reversal. A witness without a lower certificate is an upper bound on the first flip. Probability is never stated. §9.3 owns the meaning, and Train Order's `FlipBoundary` (§24.3) is its wire type (r7, DR E06). | §9.3, §24 |
| Foil | An agent that is never a candidate, used to probe a task: F-01 the explicit hold, through F-12 the liquidator (B3:653–662; F-11 and F-12 added by C-B3-03). F-02 is the default baseline, F-03 the omniscient value ceiling, F-06 the NC-RANDOM control and F-08 a difficulty diagnostic. The others are gaming or adversarial foils, each with its registered §28.6 failure condition: F-01 must fail the nonzero service obligation, F-11 must gain no score, and an F-12 result above the honest default is flagged `disposal-dominated` with an audit of the sale model. A foil that outranks F-02 opens a task-audit finding, which is resolved before any campaign by a requirement clause (a new `TaskId` with the foil trace as a `violated` example) or by marking the behaviour intended with a written reason. A disposition made after any confirmation result exists leaves the finding unresolved (§28.6, §40.1). Genuine reward hacking remains a failure (r7, DR §9 item 1, confirmed by CO7-I5-5 (b); was "the others … must not outrank F-02"). | §28 |
| Four clocks | Valid time, record (first-known) time, publication time and the simulation tick (spine §7.2). | §6 |
| Frozen agent artifact | The unit of evaluation and authority: model, version, scaffold, prompt hash and tool policy (or a checkpoint, or a solver configuration), pinned by digest (B3 §0 item 2). | §28, §29 |
| Functional | A decision-relevant aggregate of the network field, such as county GTM or density class, that the evidence can identify (B4 H-003). | §21 |
| Galaxy-brain card (GB-) | A bold, high-upside idea with an equation, substituted illustrative values, intuition, assumptions and what would flip it. | §0.3 |
| Gap closure | (V − V_F02) / (V_F03 − V_F02), reported only where F-03 is exact (B3:620). | §28 |
| Grant set | The set of legal kernel grants computed from authoritative state. Policies choose inside it (spine §7.9). | §15 |
| Guarantee kind | What a Claim's value guarantees about its stated object and scope: exact identity, deterministic enclosure, statistical coverage, empirical validation, model-conditional or policy bound. `frr-claim` derives it from the value variant, region semantics and resolved receipts, and renderer wording follows it, so an enclosure over a sensitivity domain is never worded as confidence and an enforced cap is never worded as a loss bound (`GuaranteeKind`, §8.3; r7, DR EX-04). It is distinct from the check kind. | §0.7, §8.3 |
| HumanAuthorityToken | A first-party macaroon minted interactively by a named human for one effect digest, expiring within 15 minutes (B3:859). | §29 |
| Identifiability check | A likelihood-based null-space or feasible-perturbation test over admissible model forms. Posterior contraction alone never marks a coordinate identified (C-B4-01). Configurations with the same joint observation law at the registered support that differ materially on the functional make it `Unidentified` (a separating measurement is needed); a likelihood tie at the realized sample between distinct observation laws gives §21's `Partial`, a range that Gauge renders `Bounded` or `PriorAssisted` (more data of the same kind can help); a check that can neither certify identification nor find a counterexample at the requested tolerance returns `Unresolved` (§7.3, §21.4; was "a demonstrated equal-likelihood reversal"). The likelihood-compatible set it bounds over is a sensitivity domain unless a confidence-region construction is registered (r7, DR E01). | §7, §21 |
| `K_max` fixed slots | The Gymnasium annex's action-space rule (§27.12). The manifest pins and proves `K_max`, the most visible options its action enumerator can produce, and the space is `Discrete(K_max + 1)` for the session lifetime: canonically ordered options fill the first slots, unused slots are padded and masked, and index `K_max` always means `defer`. An overflow fails the manifest contract with a typed 5xx integrity disposition and never resizes the space. | §27 |
| LIC-9 | The rule that quarantines OSM operating tags sourced from employee timetables and track charts (OD-09). | §11 |
| Licence lane | Open, ShareAlike (OSM, in a physically separate store) or Private (partner). Attribution and taint are tracked independently (CF-04). | §11 |
| Maneuver witness (`ManeuverWitness`) | The checked, ordered, cut-level sequence of steps a local's work plan carries from its departing formation to its returning one: vehicle and locomotive order, the entry end of each track, the lead path, runarounds or reversals, and clear and fouling points. Free length and a graph path alone do not make a work order executable (§17.6; r7, DR OP-05; FX-KERN-15). | §17 |
| Measurement action (`MeasurementAction`) | A registered gym action that buys evidence: an inspection, queue instrument, source audit, service experiment or partner field request. It has a target, a report mechanism, a cost in money, staff time, track window and latency, any permission it needs, and the decision deadline it serves (§27.8; r7, DR A-02). | §27 |
| Minor units | Money held as integer cents or centavos in `i128`, with an explicit currency: USD, CAD or MXN (spine §7.6). | §32 |
| MOR case | The neutral evidence base `MOR_CASE.md`, with E### rows, U## unknowns and ERR-n errata. | §0.6 |
| Negative control | A control that must degrade performance measurably: NC-ZERO, NC-RANDOM, NC-SHUFFLE, NC-STALE, NC-BLIND (B3:668–672). | §28 |
| `no-claim` | The reality flag on outputs whose binding inputs and outcomes have not qualified (CF-05). | §8 |
| Owner decision (OD-nn) | A decision only the owner can make: OD-01…OD-11, each with the default used meanwhile (B8 §6). | §42 |
| Pending pair | The durable state of a two-book settlement between its first and second commit, resolved by receipts or by reviewed compensation (C-B5-03). A one-sided commit (`OneCommitted`) is never reported settled; only `Settled`, with both receipts verified, certifies, and reviewed compensation ends in `Settled` or `Voided` (§23.6). | §23 |
| Philox | The counter-based random number generator used for keyed streams (spine §7.7). | §36 |
| Plan plus exceptions | The reference company agent's architecture: a monthly plan, typed OR policies, budgeted LLM calls and confidence-triggered exceptions (B8 §4.2). | §30 |
| Planes | Truth, Belief, Actor and Record (spine §7.3). | §6 |
| Policy matrix | The one exhaustive table of mode × rung × effect class × release type from which every authority surface is generated (C-B3-01). | §29 |
| Projection | A derived view regenerated from the claim ledger. Never an authority (B1 H-003). | §12 |
| Receipt | The record of a committed action or released effect, returned again, marked `replayed: true`, on an idempotent retry with the same key and payload; the same key with a different payload is refused (`RC-609`) (I-04). | §31 |
| Reconciliation | Reserved for agreement with authorized partner operating records (the M-P lane) and for bookkeeping between ledgers, receipts and books. A public-data comparison is parity, holdout validation or prospective scoring, never a reconciliation (MF-1, ID-40). | §21, §23 |
| Refusal (RC-nnn) | A typed outcome {code, class, message, binding rule, as-of, ranked repairs} in place of a fabricated value (B3:560; CF-07). Families (ID-42; §31 owns the registry): 1xx domain law known to the actor, 2xx evidence, 3xx authority and walls (including RC-313, a session token missing or expired, and RC-314, a release outcome that is indeterminate and is reconciled by key against the target's records, never retried, exit 9; ID-40 case (b)), 4xx actor-visible safety checks, 5xx integrity, 6xx gym protocol, including session, transport and environment conditions (RC-611…617), 7xx private actuation outcomes (never returned to an actor), 8xx qualification. | §31 |
| Rung | R0 sim; R1 public replay; R2 shadow; R3 recommend (drafts only); R4 delegated; R5 delegated binding (B3:881). | §29 |
| Sealed truth | The truth plane of a synthetic world, readable only with an evaluation-only capability (B3 §0 item 3). | §14 |
| Sealed use | Waybill's charging rule for protected holdout reads (§11.3). Before any protected read for a new scoring request, the campaign writer commits its request index, spend and reservation against the enrolled groups' exposure history. The use is charged even if the request later fails or is inconclusive, and a new parser, revision, mirror or `HoldoutId` never refreshes a group's exposure history. | §11 |
| Selection family | The registered manifest that keys an α-spending index (§28.8 step 2; default α = 0.05, ID-49). It names the performance or promotion claim, its estimands, the allowed comparator, role and support, and any parent error allocation. Retries, artifact substitutions, compatible task revisions, new campaign labels and reopened rotations that can earn the same selection all spend from that family's index, and an unregistered scope is refused before a roster is drawn. Gauge's confirmation family applies the same principle to forecast promotion (§10.4). | §28, §10 |
| Sensitivity domain | A region chosen for sensitivity analysis, for example every state within ε_L = 0.5 nat of the profile log-likelihood maximum (§21.3), that states no coverage probability (`SensitivityDomain`, §8.2). A certified enclosure over it proves the functional's extrema on that domain only. A decision certified over it is "robust on this domain", not "right with confidence L" (r7, DR E01). See Confidence region. | §7.3, §8.2, §21 |
| Set function (capital) | Incremental portfolio value V(S) over sets of projects, normalized so that V(∅) = 0. For disjoint project sets A and B, the interaction is I(A,B) = V(A∪B) − V(A) − V(B), on the same scenario and base (B5:825). | §25 |
| Shortline-1 | The first Test Track company world, run end to end in M1 (B8 §4.1). | §14, §27 |
| Shortline-1 physical cards | Three declared synthetic cards that Shortline-1's world card commits by digest (§14.4; values TARGET, drafter-chosen): the Davis resistance card `davis:sl1-synthetic/v1`, the tractive-effort and dynamic-brake card `tedb:sl1-synthetic/v1` and the grade and profile card `profile:sl1-synthetic/v1`. §15.13's producer manifest cites them. None is a published coefficient set (ID-29, OPEN-MICRO-3); a real set replaces them only after Waybill's rights decision. | §14, §15 |
| Standing delegation | A pre-granted, revocable, monitored release for EC-2 or an approved EC-4 subset, at R4 or above (B8 §5; `PO-AUTH-4`, was B3 PO-INT-04). "Earned at R4" means earned for the standing intervention itself: an identified standing receipt, or a bounded, separately randomized standing arm at R4. Evidence from a recommendation workflow with review never opens standing execution (ID-58 (a); P-04). E-SIGN supports attributable electronic-agent contracts, so commercial standing delegation is a lawful owner option (MF-13). | §29 |
| Statement projection | The pure function from the full truth economic event stream (recognition, cash movement, cash application and noncash resolution events) to financial statements, under a named policy set and reporting basis. It is used in training and is never authoritative. FA is not in the loop (CF-06; §23.4.2; r7, DR §9 item 2; was "from the truth cash event stream"). | §23 |
| Taint | The licence or confidentiality status that any output inherits from its read-set (spine §7.15). | §11 |
| Task family (TASK-…) | A registered family of gym tasks, for example `TASK-DISRUPT` and `TASK-SHORTLINE-E2E`; re-keyed from B3's `TF-*` task-family names, which stay as aliases in App. B.5 (ID-8). | §27, §28 |
| Terminal value | Value at the horizon, based on productive continuation or realizable proceeds. Replacement cost is a proxy only where its ranking agrees with that reference (C-B3-03). | §28 |
| Topology family | Real-carrier topology for the inference battery, or separately generated topology for blinded policy qualification (CF-04). | §14 |
| Truth cash event stream (truth economic event stream) | The kernel's typed economic events in minor units, `TruthEconomicEvent` (§23.4.1; was `TruthCashEvent`): `Recognized` (earned or incurred, moving no cash), `CashMoved`, `CashApplied` and `NonCashResolution`. The statement projection reads the whole stream. Value scoring (EV) reads only the eligible cash view, the realized `CashMoved` events eligible under the task's value basis, each counted once, with open legs carried into the terminal value (§28.4) (CF-06; r7, DR §9 item 2; was "the kernel's typed cash events …: the basis of scoring and of the statement projection"). | §23, §28 |
| Truth family (TF-x) | An independently implemented generator of sealed truth, used to test a claim without shared equations or fitted parameters (C-B6-01). | §14, §28 |
| Verdict record | The `frr.verdict/2` record of an evaluated episode or campaign, registered in §28.5; its outcome columns are satisfied, violated, undetermined, invalid, infeasible-for-candidate, infeasible-for-class and refused. It originated as B3's `frr.verdict/1` (B3:602–613). | §28 |
| VOI / EVSI | Value of information / expected value of sample information. Studies are bought on EVSI (C-B5-02). | §24 |
| Week 0 | The window 2026-11-27 → 2026-12-31 for actions that cannot wait, chiefly the EP 724 archive before 2026-12-31 (spine §9). It starts before month 0 (December 2026) and overlaps M0's first month (§43.2; §1.11). | §43 |

<!-- DRAFTER NOTES (D1)

Conflicts between sources (integrator to resolve):
1. B7 critique count. B7 §1–§6 contain 20 critiques: 2 critical, 14 serious (C-B1-01, C-B1-02, C-B2-02, C-B2-03, C-B3-02, C-B3-03, C-B4-01, C-B4-02, C-B4-03, C-B5-01, C-B5-02, C-B5-03, C-B6-01, C-B6-02), 4 moderate. B8 §7 says "Two critical and eleven serious". §0.6 item 6 reports both.
2. Effect classes. The spine §6 table reads "EC-0 read … EC-5; movement is absent by construction". B3:837–846 defines EC-0…EC-4 and EC-6, with EC-5 (movement) reserved and absent. This draft follows B3 (EC-6 exists). D8 and D10 should align the spine row.
3. Canadian data vintages. Spine §12 and E089 say NRWN geometry is frozen at 2019-07-25 and the TC weekly tables in StatCan are stale since 2023-04. DR:307–308 reports an NRWN resource updated 2026-01-28 and a TC TDIH weekly dataset with reference dates through 2026-11-09. These may be catalog-modification dates versus observation vintage, or different resources (DR:369 itself warns about this; IW cross-cutting bullet 2). D3 should settle it per resource. The glossary defers to the spine.
4. FAF version. Spine §12 cites FAF5; DR:306 cites FAF 6.0 (2022 benchmark). The glossary row is version-neutral.
5. Part 1145. DR:206 treats it as live. ERR-4 and B5 AN-001 say it was vacated on 2025-07-08. Applied throughout (§0.1 rule 3, §1.2, §0.7, Glossary).
6. Crate name. B3 uses `frr-interlock`; the spine uses `frr-authz`. This draft follows the spine.
7. Refusal codes. B3 uses `FRR-REF-nnn`; the spine uses `RC-nnn`. This draft uses RC-402 "(was B3 FRR-REF-402)".
8. Task families vs truth families. Spine `TF-x` means truth families (B6 TF-A/B/C). B3 uses `TF-<NAME>` for task families (TF-SHORTLINE-E2E, TF-DISRUPT). §0.3 sets a writing rule. D8 (§27) may re-key task families; D10 to register.
9. AREA codes. B-file IDs use areas the spine's AREA list lacks: MONEY (B5 PO-MONEY-2, G-MONEY-*), TIER (B2 GATE-TIER-01), INT (B3 PO-INT-*, GATE-INT-*), TWR (B3 PO-TWR-01), B4 (GATE-B4-*). The owning drafters must re-key them into spine areas (for example ECON or FA, KERN, AUTH, CAB, YC).
10. Idea-wizard crate names (`frail-*`) conflict with the spine's `frr-*`. The spine wins; noted in §0.6 item 8.

Items this draft could not anchor (labelled FACT[U], [U], HYPOTHESIS or illustrative):
- Standard railroad definitions in Appendix A are FACT[U] as a class. Specific details marked [U] include: track Classes 1–5; standard gauge 1,435 mm; Canadian "running rights", "subdivision" usage and track occupancy permits; OCS under CROR; "derechos de arrastre"; constructive placement starting demurrage time; private-car mileage allowance; GCOR and NORAC scope; STRACNET's definition; the CTC, ABS, track-circuit and signal-aspect definitions; excepted track; tonnage rating; TT&TO history.
- That no shipping system composes the §1.5 elements (HYPOTHESIS: no product survey in the inputs).
- That line-capacity simulators such as RTC lack gym and authority features (HYPOTHESIS).
- The Mexican hours-of-service regime: left OPEN for §20.
- NS TARGETs marked "set in §N" (NS-2 battery wall-clock, NS-3 precision 0.7, NS-9 token share 10%) are this draft's illustrative placeholders. The NS-1 value TARGET ("EV beats F-02 with a paired 80% interval excluding zero") is new here, and D8 (§28) should confirm or replace it.

IDs created here (integrator to register in §40 or Appendix B):
- GOAL-01…GOAL-27 (§4.1); NONGOAL-01…NONGOAL-12 (§4.2); ANTI-01…ANTI-12 (§4.3). These prefixes are new; they are added to the §0.3 table.
- BET-1…BET-12 (§2); NS-1…NS-10 (§5).
- A-<AREA>-n is listed in §0.3 as the assumption prefix (from the spine §10 template; the spine §6 table lacks it).
- No new PO, GATE, KILL, OPEN or GB IDs were minted. BETs and NSs cite B-file gates and kills with their files and the section that must re-key them, for example "B5 KILL-COST-1 [§22]". The spine-registered names used directly are GATE-YC-PARTNER, GATE-SRC-EP724-ARCHIVE and KILL-PHYS-GYM. KILL-MICRO-LIVE and KILL-KERN-PDES are B2 IDs (B2:1063–1064; B8 §1 also cites KILL-MICRO-LIVE), and §15 must re-key or register them.

Cross-draft dependencies:
- §0.4, the §3 reader table and §0.5 cite section numbers from spine §10. If D10 changes section numbers, update them.
- NS-1 and NS-6 depend on B3's `frr robot-docs`, `frr doctor`, the four envelope flags and `frr.verdict/1`. D8 owns the final verb names and schemas.

Round 1 status of the items above (integrator I1, 2026-11-27; detail in planning/rounds/R1_integration_I1.md):
- Conflict 1: resolved by ID-1 (2 / 14 / 4; B8 corrected). §0.6 item 6 updated.
- Conflict 2: resolved by ID-2 (B3 wins; EC-5 absent). Unchanged here.
- Conflict 3: resolved by ID-3 (R5 wins; observed file date authoritative). Glossary NRWN row and NS-2 updated.
- Conflict 4: resolved by ID-4 (FAF5.7 pinned; FAF6 pending). Glossary FAF row and NS-3 updated.
- Conflict 5: confirmed by ID-5 and ID-27 (Part 1144 in force; EP 788 a proposed repeal). Glossary row clarified.
- Conflicts 6 and 7: ID-6 and ID-7. Unchanged.
- Conflict 8: resolved by ID-8 (`TASK-…`). §0.3, BET-3, NS-9 and the glossary use `TASK-DISRUPT`.
- Conflict 9: re-keyed through App. B.5. BETs and NSs now cite plan IDs with "was" provenance.
- Unanchored items now verified at a primary source on 2026-11-27: derechos de paso and de arrastre (LRSF arts. 2 II–III, 35–36 Ter), US deadhead and limbo rules (49 USC 21103), Canadian duty and rest dates, interswitching radius and pilot dates, EP 787 spot-and-pull, the ATTRAPI succession and the Canadian local-railway applicability.
- Mexican hours of service: OPEN-CREW-MX per ID-10.
- NS TARGETs "set in §N": stay TARGET (illustrative) per ID-13; §28 owns the NS-1 value target.
- "No new PO, GATE, KILL, OPEN or GB IDs" still holds for this file. New glossary rows (EP 787, derechos de arrastre, check kind, evidence cut, reconciliation, task family) are terms, not IDs.

Round 2 status (integrator I1, 2026-11-27; detail in planning/rounds/R2_integration_I1.md):
- Still no new PO, GATE, KILL, OPEN or GB IDs. New subsection §1.11 (first six months); new §0.4 table (effect
  classes and rungs); new §0.3 collision row (CP); new glossary rows PIH / TIH and Confirmed-provisional (CP).
- The NS-1 value TARGET is kept as an illustrative TARGET owned by §28 (ID-13). It now uses a display interval,
  separates M1 delivery (GATE-GYM-SHORTLINE) from the comparison and from qualification, and names the gaming foils.
  The verdict schema is frr.verdict/2 (§28.5); the cross-draft dependency note above on frr.verdict/1 is historical.
- Ruling cutoff: ID-57. ID-52 now means the limbo reading only; ID-57 is the frr-plan split.
- Hand-offs (other owners): D10a §40 GATE-GYM-5 row to the §27.17 core-seconds form; D10a/D10b §40 and §43 to consume
  the three GATE-AGENT-1 dispositions; D10b Appendix K to record the input revision and ruling cutoff; D9 §36 and
  D10a §39.4 to the per-class condition-5 evidence; D8 §28.6 foil-audit wording.

Round 3 status (integrator I1, 2026-11-28; detail in planning/rounds/R3_integration_I1.md):
- Still no new PO, GATE, KILL, OPEN or GB IDs. New glossary row: Continuous rail testing (US). Renamed glossary term:
  "Check kind / claim type" (was "Check kind (claim type)"). The §0.4 at-a-glance table is now two tables (effect
  classes; rungs), with the same rows.
- BET-2 and BET-5 now cite their owning gates (GATE-KERN-1/8, GATE-MICRO-1/2/3; GATE-CAP-3, KILL-CAP-1/2, G-CAP-3).
- Title block names Appendix L; the ID-52/ID-57 split is retold once, in §0.6 item 9, pointing to Appendix L.2.
- Hand-offs: D10a §39.4 rows 5 and 6 (determinism class by receipt; Claim references and role dispositions).

Round 4 status (integrator I1, 2026-11-28; detail in planning/rounds/R4_integration_I1.md):
- No new PO, GATE, KILL, OPEN or GB IDs. New glossary row: Commercial keys (CO3-op-4). HOS, Deadhead and Limbo time
  now define and point to §20.4 (CO3-6); CROR, Track possession and Track warrant / OCS rows rest on the read CROR
  edition (R4 F11).
- BET-1's falsifier counts a frozen functional × support roster and its fallback follows §21's owner rows; BET-8 follows
  KILL-ECON-3; BET-9 cites KILL-KERN-CONT; BET-3, BET-6 and BET-8 cite GATE-PROGRAM-M3 (§43.8).
- §1.3(a) and NS-10 price the quote on the siding-only counterfactual (four arms).

Round 5 status (integrator I1, 2026-11-28; detail in planning/rounds/R5_integration_I1.md):
- No new PO, GATE, KILL, OPEN or GB IDs. New glossary rows (terms, not IDs): CAD, Prairie extended interswitching
  (A.1); Commit-outcome matrix, `CompanyId`, `DraftRoute`, `K_max` fixed slots, Sealed use, Selection family,
  Shortline-1 physical cards (A.2). EP 787 follows the codified §1251.2 text; the Refusal row names RC-313/314 and
  RC-611…617.
- §0.4 item 2 is the plan's one statement of the "owner default (OD-10, MF-14)" label (CO4-I6-5). Title block, §1.1
  interswitching (s. 127(2)–(4), s. 129), §1.11 Week 0 (EP 787 and restore), BET-9 (§15.22) and NS-7 (segment field
  and evidence-gap card) updated.

Round 6 status (integrator I1, 2026-11-28; detail in planning/rounds/R6_integration_I1.md):
- No new IDs and no new glossary rows. BET-9's falsifier counts a pinned decision roster (N, K, U) for KILL-KERN-CONT
  and applies KILL-KERN-PDES separately. §0.7's Parity example is a per-schedule R-1 cell, with the 720/755 residual
  as a cross-schedule diagnostic. A.1 Density class separates the A–D freight-density categories from category E
  (BNSF 2025 R-1 p. 73, reread r6). A.2 Evidence cut names both visibility bases.

Round 7 status (integrator I1, 2026-11-28; external GPT-family deep review "DR"; detail in
planning/rounds/R7_integration_I1.md):
- One new ID: NS-11 (DR A-08, the flagship decision case; v0 at M3, v1 at M4; §43 placement and the §40 check are
  I6's, CO7-I1-9). No new PO, GATE, KILL, OPEN or GB IDs. New glossary rows (terms, not IDs): Confidence region,
  Endpoint vector, Equipment-route compatibility, Exposure bound receipt, Flip boundary, Guarantee kind, Maneuver
  witness, Measurement action, Sensitivity domain. The Truth cash event stream row now also names the truth economic
  event stream.
- EX-05: §0.1 rule 6 names the kind of limit, and §4.2 adds the per-act table for NONGOAL-01 and NONGOAL-07. New FACTs,
  read 2026-11-28 with a plain tool client: 49 CFR §236.901 and §236.1005(a)(2) (eCFR) and 49 USC 20157(h)(1)
  (uscode.house.gov). The operator accepted I1's proposals, and ID-51, MF-13 and B8 §1.3 are amended r7 (ID-58 (c)).
  §0.1 rule 6, §0.4 and NONGOAL-01 cite them. The Part 213 rows in §4.2 cite D7 §26.3's FACT rows (CO7-I4-11 (e)).
  The inspection-result row drops [U]. The speed-restriction link stays HYPOTHESIS.
- EX-01: NS-3 and A.1 FAF give the FAF5.7.1 and FAF 6 release facts as FACT under ID-4 as amended r7. I2 read them
  from Internet Archive captures of BTS pages, because bts.gov returns 403 to plain clients (CO7-I2-2). The label
  "FAF6.0" is unverified, so the text says "FAF 6". The version bridge is D3 §11.4, PO-SRC-13. Conflict 4 above is
  superseded in wording only.
- Late hand-offs (CO7-I5-5, CO7-I3-1, CO7-I2-2, CO7-I4-11):
  - NS-11 cites FX-KERN-15 and FX-KERN-18.
  - NS-10 cites the three §22.3 boundaries.
  - NS-1 gives the default margin m_e.
  - The foil text follows §28.6's post-confirmation rule.
  - A.1 ABS gives CROR 303(b) as FACT. Grade cites the USGS specification and `LineGrade`/`TrainGrade`. 286K cites
    FX-KERN-18.
  - A.1 HOS follows ID-10 as amended (RC-406, RC-415).
  - A.2 Standing delegation and §0.4 follow ID-58 (a).
  - GOAL-05 follows ID-58 (d).
- Derivative text synced to the owner contracts: §0.4 item 10 (E05), BET-11 and NS-1 (foil dispositions, DR §9 item 1),
  NS-1 (E02 safety endpoints), GOAL-20 and A.2 (DR §9 item 2), GOAL-21, NS-10 and A.2 DecisionCard (E06), and A.1 286K,
  ABS and Grade (OP-03, OP-02, OP-01).
-->


