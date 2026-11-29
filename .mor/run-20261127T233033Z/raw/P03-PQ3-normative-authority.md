RESULT_STATUS: MATERIAL_INCREMENT

# P03-PQ3 — Ethical / Legal / Normative: the authority envelope, licence rider, data ethics and value conflicts

Run `20261127T233033Z` · Assignment `P03-PQ3-normative-authority` · Operator: Ethical / Legal / Normative · Written 2026-11-27.

Disclosure: this analysis agent is an Anthropic model (Claude). The licence rider analysed in P03-N5 names Anthropic, PBC as a Restricted Party. My reading of the rider is a reading of its text. It is not legal advice and may look interested. Counsel and the copyright holder resolve it.

Labels used: **LEGAL FACT** means statutory or regulatory text I read today (URL given). **OWNER VALUE** means a verbatim owner statement (E001–E007). **DESIGN PRECEDENT** means a doctrine in a model-project plan. **ETHICAL JUDGMENT** means a normative position with its source named. **INFERENCE** and **HYPOTHESIS** are marked where they are used.

---

## WHAT I CHECKED

**Case and project sources (read directly)**
- `MOR_CASE.md` §0–§8, in full.
- `~/projects/asupersync/LICENSE`, in full.
- The LICENSE files of 11 more sibling repos: frankensim, franken_mining, fastmcp_rust, frankentui, frankensqlite, franken_accounting, frankensearch, franken_robotics, franken_networkx, frankenscipy and franken_numpy. I diffed each rider body against asupersync's.
- fastmcp_rust `LICENSE-MIT` and README §License (lines 3274–3278).
- asupersync `Cargo.toml` licence field.
- `git shortlog -sn --all` in asupersync, for authorship only.
- asupersync README §Contributing (line 3363).
- franken_railroads directory listing: there is no LICENSE file yet.
- `planning/research/R4_asupersync_suite_and_gym_survey.md`: §0.8 (line 18) and gym/sim-to-real lines 364–387.
- `planning/research/R2_mining_plan_template.md`: lines 467–483 (agent model) and 625–633 ("Notes for the railroad analogue").
- `planning/research/R5_free_rail_data_sources.md` §13 (lines 377–389), the exclusions list.
- The mining plan `~/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md`:
  - NONGOAL-001…008 (lines 425–432);
  - §26.1–26.2 authority cells (5808–5860);
  - §30.1–30.6, including §30.4 "agents prepare, humans authorize" and GATE-ROBOT-01 (6731–6876);
  - §31.0–31.6 security, OT safety and HumanAuthorityToken (6869–7075);
  - RISK-17 and OPEN-STRATA-6 (lines 2044, 7452, 7488).
- `deep-research-results-chatgpt.md` (DR):
  - line 192 (labour);
  - lines 266–276 (§16 regulation);
  - lines 278–282;
  - line 387 (restricted datasets);
  - line 418 (a dispatch-grade twin);
  - lines 435–455 (AI deployment cases, 30/60/90).

**Primary legal texts fetched 2026-11-27.** eCFR title 49 reported "up to date as of 2026-11-25". eCFR URLs take the form `https://www.ecfr.gov/api/versioner/v1/full/2026-11-25/title-49.xml?part=<P>&section=<S>`.

US federal regulations (eCFR):

| Citation | What it covers |
|---|---|
| 49 CFR 220.61 | Radio transmission of mandatory directives |
| 49 CFR 236.1005 | PTC system requirements |
| 49 CFR 236.1021 | PTC discontinuances and material modifications |
| 49 CFR 240.201 | Locomotive engineer certification |
| 49 CFR 242.101, 242.105 | Conductor certification |
| 49 CFR 218.123 | Two-person crew |
| 49 CFR 271 structure; 271.3, 271.109, 271.207 | Class I Risk Reduction Program, technology plan, labour consultation |

Two more sections were fetched and found to apply to passenger service only, so neither is relied on: 49 CFR 228.405 (passenger hours of service) and 270.103 (passenger system safety).

US statutes (Cornell LII):

| Citation | URL |
|---|---|
| 49 USC 11101 (common carrier) | https://www.law.cornell.edu/uscode/text/49/11101 |
| 49 USC 10903 (abandonment) | https://www.law.cornell.edu/uscode/text/49/10903 |
| 49 USC 10707 (market dominance) | https://www.law.cornell.edu/uscode/text/49/10707 |
| 49 USC 21103 (freight hours of service) | https://www.law.cornell.edu/uscode/text/49/21103 |
| 45 USC 152 Seventh (Railway Labor Act) | https://www.law.cornell.edu/uscode/text/45/152 |
| 15 USC 7001(h) (E-SIGN electronic agents) | https://www.law.cornell.edu/uscode/text/15/7001 |

Canada and Mexico:
- Canada Transportation Act s.113: https://laws-lois.justice.gc.ca/eng/acts/C-10.4/section-113.html
- Mexico, Ley Reglamentaria del Servicio Ferroviario (LRSF), "Última reforma DOF 14-11-2025", arts. 24, 40, 41, 46: https://www.diputados.gob.mx/LeyesBiblio/pdf/LRSF.pdf

**Not checked**
- Canadian crew-qualification and duty/rest regulations: I did not fetch their text. They appear only through DR line 272.
- Waiver procedure under 49 CFR 211.
- Personal-data statutes (PIPEDA, LFPDPPP, US state laws).
- AI providers' own terms of service.
- I did not read other agents' raw outputs or planning/brenner/B*.md, as instructed.

---

## CANDIDATE CLAIMS

### P03-N1 — Safety-critical real-world acts have a legal floor the owner cannot waive
- **Claim type:** observation (LEGAL FACT), with inference.
- **Statement.** Current US federal law, and Mexican law where checked, reserves the core acts of train movement to certified or licensed persons, or to systems a regulator has approved:
  - 49 CFR 240.201(d): "No railroad shall permit or require any person to operate a locomotive … unless that person has been certified as a qualified locomotive engineer".
  - 49 CFR 242.101/242.105: conductors serve only under a railroad certification program and a written designation.
  - 49 CFR 218.123(b): "each train shall be assigned a minimum of two crewmembers", with stricter rules for HHFT and RSSM trains in (c).
  - 49 CFR 220.61(b)(4): radio mandatory directives are issued under "the name of the employee designated by the railroad who is authorized to issue mandatory directives".
  - 49 CFR 236.1021(a): no change to a PTC implementation or development plan without an FRA-approved request for amendment. Under 236.1005(a)(2), PTC provides "safety-critical integration of all authorities".
  - 49 USC 21103(a): freight train employees may work at most 12 consecutive hours, need 10 hours off, and may not exceed 276 hours a month.
  - Mexico, LRSF art. 40: anyone who operates or assists in operating railway equipment must hold a *licencia federal ferroviaria*.
  - INFERENCE: no AI agent can lawfully be, in the real world, the locomotive operator, the conductor, the designated issuer of mandatory directives, or the modifier of a PTC system without FRA approval. Any agent-produced crew call must respect the 21103 limits.
  - This floor exists whatever the owner prefers. It also coincides with the case's own scope exclusion, "Real-time control of any real train" (MOR_CASE §0).
- **Scope, definitions, horizon.**
  - US federal text as of 2026-11-25, and Mexican LRSF as of DOF 14-11-2025.
  - Canada is NOT verified at regulation level. DR line 272 cites the revised CROR (effective 2026-11-17) and the freight duty/rest rules (2023-05-25) only.
  - "Safety-critical act" here means: movement authority, train control, locomotive and conductor operation, crew assignment against hours of service, and PTC configuration.
  - Horizon: the plan's 36 months, unless the law changes.
- **Evidence refs.** The eCFR and LII URLs above; MOR_CASE §0 scope; E096; DR lines 268 and 272.
- **Inference.** The real-world rung for these acts is the empty set: there is no conduit. This is the railroad analogue of mining INV-011 / NONGOAL-002 ("No write conduit to ISA-95 Levels 0–2 exists or will exist").
  - R2 line 633 already proposes railroad false flags: "no dispatch or PTC actuation, no FRA compliance claim, no track-safety sign-off".
  - The increment here is the legal basis. It separates what is law-fixed (not open to owner choice) from what is owner-choosable (P03-N2).
- **Assumptions.**
  - Under current text, an AI system is not a "person … certified" or an "employee designated" under these parts. This is a reading of ordinary terms that I judge to be strong. It is not a court holding.
- **Bounded alternative/defeater check.** I examined:
  - Crew-size exceptions: 218.123(c) cross-references 218.125–218.129, which I did not read.
  - FRA waivers (Part 211, not read).
  - Future automatic-train-operation rulemaking (no evidence in the corpus).
  - Each of these would change the law, not the owner's discretion. The defeater therefore narrows "never" to "never under current law and current scope". It does not reverse the claim.
- **Reversal condition.**
  - A regulator grants a waiver or makes a rule permitting automated operation for a specific use, AND the owner moves real-time control into scope.
  - Under either alone, the floor stands.
- **Materiality.** High. The authority model is "expensive to reverse" (§0 Changeability), and loss #1 is overclaiming authority.
- **Uncertainty basis.**
  - Text read directly, with high confidence in the quotations.
  - Medium-high confidence in the "AI is not a certified person or designated employee" reading.
  - Canada unverified.
  - Not legal advice.

### P03-N2 — The three normative inputs are different kinds of thing, and the real conflict is confined to non-safety real-world acts
- **Claim type:** value claim plus observation.
- **Statement.** The three inputs to the envelope have different standing:
  - (a) E002 is an OWNER VALUE: "manage entire railroad companies and assets end to end autonomously".
  - (b) E093/E096 and the P03-N1 texts are LEGAL FACTS, plus some ethical self-limits (see P03-N7).
  - (c) E011, "agents prepare, humans authorize", is a DESIGN PRECEDENT from the mining plan (§30.4, with the HumanAuthorityToken in §31.3). It is neither law nor a stated railroad-specific owner value.
  - For commercial acts, US law does not require a human per transaction. 15 USC 7001(h) says a contract "may not be denied legal effect … solely because its formation … involved the action of one or more electronic agents so long as the action of any such electronic agent is legally attributable to the person to be bound."
  - So for quotes, bids, demurrage disputes, car orders and similar acts, whether "humans authorize" each action is a governance and product choice for the owner or a deploying carrier.
  - E002 and E011 therefore conflict in three places only:
    - real-world, non-safety acts that law leaves to the firm's discretion (owner-choosable);
    - not inside the simulation, where E002 can be met in full;
    - not in safety-critical acts, where law decides (P03-N1).
- **Scope.** US federal e-commerce law, verified. Canadian and Mexican equivalents are not verified. Corporate-governance limits (board approvals, officer verification of regulatory filings) are not verified and are not asserted.
- **Evidence refs.**
  - E002; E011; mining plan §30.4 (line 6818) and §31.3;
  - 15 USC 7001(h);
  - MOR_CASE U03 ("Only the owner…" framing of the real-world envelope);
  - DR line 453: customs documents are "reviewed before filing … not autonomous legal classification", a DR author recommendation and not law.
- **Inference.** The plan should not present E011 as if law compelled it for commercial acts. It also should not present E002 as licence to cross P03-N1. The choosable band is the middle.
- **Assumptions.** Deploying carriers would also need their own legally attributable delegation. That is outside this project's control.
- **Bounded alternative/defeater check.**
  - Could E011 be read as the owner's settled railroad value, because the owner commissioned the mining plan? The case explicitly lists the real-world envelope as unknown U03.
  - NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for evidence that the owner has adopted E011 for rail.
- **Resolution condition.** The owner states a real-world ceiling (P03-Q1).
- **Materiality.** High. It decides which part of the authority model is open to owner choice and which is law-fixed.
- **Uncertainty basis.** E-SIGN text verified. Owner intent unknown (U03).

### P03-N3 — An autonomy ladder by act class, committed at type level now
- **Claim type:** design_option and recommendation.
- **Statement.** Key the authority envelope to *act class*, not to one global autonomy level. Each class has its own legal basis, default rung and maximum rung. Commit to the class tags and the no-conduit invariant now, because the authority model is expensive to reverse. Leave the maximum rung for class C to the owner (P03-Q1).

| Class | Examples | Binding basis (verified unless marked) | In-sim (gym) | Real-world default | Real-world maximum |
|---|---|---|---|---|---|
| S: safety-critical movement and control | movement authorities, dispatch, switch/PTC/wayside, locomotive operation, crew calls overriding hours of service | 49 CFR 240.201(d), 242.101, 218.123, 220.61, 236.1021; 49 USC 21103; LRSF art. 40; §0 scope | full agent autonomy | no conduit | no conduit (P03-N1) |
| R: regulatory acts | abandonment or discontinuance applications, rate publication and notices, STB/CTA/ATTRAPI submissions, FRA plans | 49 USC 10903(a)(1) ("may be carried out only as authorized"), 11101(b)–(c) (20-day notice); LRSF art. 46 (maximum tariffs registered with the agency) | full autonomy against *simulated* regulators | prepare only; human release | prepare only. The legal effect attaches to the carrier, and signatory rules are not verified. |
| L: labour-affecting | work-rule changes, staffing levels, crew-district redesign | 45 USC 152 Seventh (no change "except in the manner prescribed in such agreements or in section 156"); 49 CFR 218.123; 49 USC 21103 | full autonomy, with simulated agreements as constraints | prepare only | prepare only for agreement changes. Scheduling *within* agreement rules is a delegation candidate only after design-partner validation. |
| K: capital and asset disposition | line sale, abandonment, capex, Mexican concession assets | 10903; E071 (Mexican network is public property under concession) | full autonomy | prepare only (DecisionCard) | prepare only |
| C: commercial and administrative | quotes within approved bands, demurrage audits, invoice checks, car orders | 15 USC 7001(h); 11101(a) (service on reasonable request); 10707 (rate reasonableness where market-dominant); CTA s.113; LRSF arts. 24 and 46 | full autonomy | prepare only (E011) | **OPEN, owner decides:** a standing human-signed delegation with bounds (price band, counterparty class, value cap), audit, expiry and revocation |
| D: data and publication about real assets | public reports, exports, published rankings | E093 / R5 §13; ODbL (E083) | n/a | human release | human release (P03-N7) |

- **Scope.**
  - Real-world rungs apply only if and when anything leaves the gym: a public lane, design-partner pilots, or publication.
  - Under the case's data constraint ("Only free and public data unless a design partner appears"), M0–M1 real-world activity is limited to classes D and R-like public analysis.
- **Evidence refs.**
  - Mining §30.4 (per-agent calibration; "trust … is earned by track record") and §31.3 (HumanAuthorityToken bound to `{effect_digest, …, expires ≤ 15 min, single-use nonce}`, minted only through a non-MCP admin verb);
  - R2 line 633;
  - E002; E011; E068 ("Operator-grade ETA, maintenance and dispatch products should wait until a design partner provides transaction/telemetry history");
  - the statutes cited in the table.
- **Inference.**
  - The ladder serves E002 in full inside the gym.
  - It keeps the E011 default everywhere real.
  - It never crosses P03-N1.
  - It exposes exactly one owner choice that law leaves open: standing delegation for class C. Choosing it would depart from the mining doctrine's per-effect token, so the plan must record it as an owner decision, not adopt it silently.
- **Assumptions.**
  - Verb-registry machinery like mining §30.2 (`registries/verbs.toml` with kind and required capabilities) is carried over, so a `real_world_class` field costs little.
- **Bounded alternative/defeater check.**
  - (i) Strict E011 for every real-world class, with no delegation rung. This is simpler and safe, but it risks loss #5 (under-ambition) against E002.
  - (ii) Real-world autonomy wherever law permits. This is more ambitious, but with no calibrated twin and no design partner (E068, U05) it risks loss #1.
  - The ladder holds both as owner-selectable settings of the class C maximum, so neither defeats it.
  - Cost of the ladder: one enum on verbs, plus a lint that no class S verb has a real-world effect path.
- **Reversal condition.**
  - The owner sets the ceiling, and that ceiling is recorded in the plan.
  - If the owner declares the real-world envelope empty ("gym only"), classes R, L, K and C collapse to class D publication controls and the ladder reduces to the in-sim column.
- **Materiality.** High. This is the authority model itself.
- **Uncertainty basis.**
  - Class boundaries are a design judgment.
  - The legal anchors are verified.
  - Filing-signatory rules (STB, FRA) are not verified.

### P03-N4 — Inside the gym, model the law as world dynamics, not as reward penalties, and keep authority visible in the results
- **Claim type:** design_option and recommendation.
- **Statement.**
  - The gym's action verbs carry the same `real_world_class` tag as the real-world surface (P03-N3).
  - The handful of legally binding limits on the action space are part of the simulated world's dynamics and refusals: hours of service (21103), crew size (218.123), abandonment only via a regulator process (10903), service on reasonable request and rate notice (11101), rate-reasonableness exposure where market-dominant (10707), agreement-change procedure (RLA §2 Seventh), and LRSF arts. 24 and 46 for Mexican concessionaires.
  - They are not soft penalty terms that an optimizer can trade against money.
  - Each policy report breaks its return down by act class. It flags any share of return earned through actions whose real-world counterpart needs regulator, labour or human authorization.
  - The legal regime is a versioned scenario input. Current law is the default, and other regimes are labelled `counterfactual-regime`, so counterfactual policy study stays possible.
- **Scope.** The gym and digital twin, from the first scenario schema freeze. Identifier and schema freezes are expensive to reverse (§0).
- **Evidence refs.**
  - E046: `reality: no-claim`; perturbation flags against reward hacking; typed observation channels with access classes;
  - R4 lines 379 and 387;
  - E001 ("over the long term");
  - the statutes in P03-N1 and P03-N3;
  - loss function #1.
- **Inference.**
  - A policy trained in a world that lacks these rules can reach high return through acts that are legally unavailable in reality: abandoning a line without process, unilateral crew cuts, unnoticed rate rises.
  - That is a specific route to loss #1, separate from physical miscalibration.
  - The breakdown by act class makes the "end to end autonomous" result legible as to which parts would transfer to reality.
- **Assumptions.**
  - Only a small set of rules needs hard modelling at first. A full regulatory simulator is not proposed.
- **Bounded alternative/defeater check.**
  - Penalty-only modelling is cheaper, but it lets the optimizer buy violations. E046 already guards against reward hacking, which is the same concern.
  - Cost/delay (loss #6) is the defeater. It is bounded, because about seven rules cover the action classes above.
  - NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for a reason to leave the binding rules out of the sim altogether.
- **Reversal condition.** The owner wants a "law-free" sandbox regime for research. That is allowed as a labelled counterfactual, never as the default.
- **Materiality.** Medium-high. It affects transfer claims and the scenario schema.
- **Uncertainty basis.** It is a design judgment. The statute texts are verified. How faithfully the rules can be simulated (for example, STB timelines) is not assessed here.

### P03-N5 — What the licence rider implies for an AI-agent gym, and who can resolve it
- **Claim type:** observation (licence text), plus inference marked HYPOTHESIS where legal interpretation is needed.
- **Statement (text, observed).**
  - `~/projects/asupersync/LICENSE` is "MIT License (with OpenAI/Anthropic Rider)", Copyright (c) 2026 Jeffrey Emanuel. The rider body is byte-identical in all 11 siblings checked.
  - fastmcp_rust also has a `LICENSE-MIT`, but its README says it "is not an alternative license for this project".
  - asupersync's Cargo licence field is `LicenseRef-MIT-OpenAI-Anthropic-Rider`.
  - Operative clauses:
    - "no rights are granted to any Restricted Party … absent the express prior written permission of Jeffrey Emanuel";
    - "You may not provide, disclose, distribute, sublicense, sell, lease, lend, host, make available, or otherwise permit access to the Software or any derivative work … to or for any Restricted Party";
    - Restricted Parties include anyone "acting directly or indirectly on behalf of, for the benefit of, or under the direction of" OpenAI or Anthropic;
    - "use" includes "executing, benchmarking, testing … or incorporating … into any dataset, training corpus, evaluation harness, or pipeline for machine learning or other automated systems";
    - breach "automatically and immediately terminates" the licence;
    - distributions must carry the rider unmodified.
  - franken_railroads has no LICENSE file yet.
- **Implications, by actor.**
  1. **The copyright holder.** INFERENCE, high confidence: the rider is a condition on licensees, and a copyright holder does not need a licence to his own work, so it does not restrict the copyright holder. Observed practice (not a belief attributed to the owner):
     - asupersync's history includes commits authored "Claude" (34) and "Gemini" (5);
     - its README says submissions are reviewed by having "Claude or Codex review submissions via `gh`".
     - So owner-directed use of Anthropic and OpenAI agents on rider-licensed code is existing practice.
     - Caveat: this holds only for code the owner owns. Third-party crates in the dependency closure carry their own licences, and the rider does not touch them.
  2. **Third-party licensees** (design partners, researchers, any carrier that receives a distributed franken_railroads or its derivatives). The rider binds them.
     - HYPOTHESIS, needs counsel: a licensee that runs an Anthropic- or OpenAI-hosted model as the managing agent, sending source code or Derivative Works to that provider, plausibly "disclose[s] … or otherwise permit[s] access … to or for" a Restricted Party.
     - Two points are open: (a) whether runtime observations, trajectories or MCP tool outputs are "Derivative Works … as defined in applicable copyright law"; and (b) how far "for the benefit of" reaches.
     - If counsel reads them broadly, E002's "optimal … system for AI agents" would, for third parties, exclude agents from two named frontier providers.
  3. **Restricted Parties themselves.** On the text, they are barred from "benchmarking, testing" and from putting the software into "any … evaluation harness". A public cross-lab benchmark built on this gym is therefore unavailable without written permission.
  4. **Deployment topology changes who is bound.** INFERENCE:
     - In an owner-hosted service, the owner decides as copyright holder, and the partner may receive outputs and never be a licensee.
     - In a distributed build, every recipient is a licensee bound by the rider.
     - The authority model (P03-N3) and the distribution model therefore interact with the rider and should be decided together.
- **Who has authority to resolve it.**
  - The copyright holder named in each LICENSE, through "express prior written permission" or by choosing franken_railroads' own licence.
  - Counsel interprets questions (a) and (b).
  - Not implementation agents, not this MOR run, and not the plan's authors.
  - This matches mining's assignment, "Owner + counsel" (RISK-17, line 7452), and MOR_CASE U04 ("Only the owner can decide this").
- **Timing increment over mining.**
  - Mining set the trigger "before M2, and before the M2 agent slice opens" (line 7452).
  - For rail, the gym and the agent surface are the primary products (E002, E046). The decision should therefore come before the earliest of:
    - franken_railroads choosing its own LICENSE;
    - any distribution of gym code or artifacts to a third party;
    - any third party's agent connecting to a hosted gym or MCP surface;
    - any public benchmark announcement.
  - The owner's own internal gym runs with owner-chosen agents are not blocked by the rider (implication 1).
- **Evidence refs.**
  - The 12 LICENSE files; fastmcp_rust README lines 3274–3278; asupersync `Cargo.toml` line 26;
  - asupersync `git shortlog` and README line 3363;
  - R4 §0.8 (line 18); mining RISK-17, OPEN-STRATA-6 and §31.5;
  - E047; U04.
- **Assumptions.**
  - The owner is the copyright holder named in the LICENSE files, inferred from the workspace path and the commit authorship. The owner should confirm.
  - asupersync's README states that outside contributions are not merged directly. One commit carries a non-owner name ("IndigoChapel"), which I judge immaterial but did not examine.
- **Bounded alternative/defeater check.**
  - Alternative 1: counsel may read the rider narrowly, finding that hosted inference over observations does not "permit access to the Software". Implication 2 would then shrink. This is why it is marked HYPOTHESIS.
  - Alternative 2: the owner can simply grant written permission, or license franken_railroads without the rider. That resolves the conflict and confirms who holds authority.
  - I deliberately do NOT propose licence workarounds, such as calling a process boundary a "clean room". That would be inventing a legal conclusion.
- **Resolution condition.** A written owner decision on P03-Q2, with counsel's interpretation of questions (a) and (b) attached.
- **Materiality.** High. It can directly narrow who may use the system E002 describes, and anything published is expensive to reverse (§0).
- **Uncertainty basis.**
  - The licence text is verified exactly.
  - The legal reach of "disclose/permit access", "for the benefit of" and "Derivative Works" for runtime data is uncertain.
  - The author of this analysis is an Anthropic model (see disclosure).

### P03-N6 — Data-ethics limits: legal refusals, contractual limits, and one ethical self-limit that the agents themselves could breach
- **Claim type:** observation, plus design_option.
- **Statement.** E093 / R5 §13 mixes three kinds of limit, and the plan should keep them apart:
  - (a) **LEGAL**:
    - intercepted ATCS/PTC/EOT/voice radio (47 USC 605; ECPA, as cited by R5 and not re-fetched);
    - self-deployed AEI readers (FCC licensing; R5 cites a 2016 fine, not re-verified);
    - SSI (49 CFR 15/1520, 172.820, 174.312);
    - the confidential waybill (49 CFR 1244, per R5) and the FRA MGT layer;
    - trespass and FAA rules for right-of-way and drone collection.
  - (b) **CONTRACTUAL/PROPRIETARY**: Railinc/UMLER, customer-portal scraping, leaked timetables and track charts, and GCOR/NORAC/AREMA text (E025, E096).
  - (c) **ETHICAL SELF-LIMIT**, which R5 labels "Ethical self-limit": "do not publish combined analyses that rank vulnerable bridges or chokepoints by hazmat exposure".
  - Classes (a) and (b) are enforced at *ingest*, as refusal classes in the source registry.
  - Class (c) is different. The project's own agents can *produce* it from lawful public inputs. A continental twin plus agents searching for "network disconnect" risk (DR line 280: "preventing a low-frequency network disconnect") is close to a criticality-ranking engine.
  - So class (c) needs an *output-side* control. Any ranking or criticality product about real named assets derived from the real-geometry twin gets publication class `internal`. Leaving that class needs a human release (class D in P03-N3).
  - Synthetic worlds (the `fmine-gen` analogue, E015) are unaffected.
- **Scope.** All real-geometry outputs, including agent-generated ones, from M0 on. Ingest refusals apply from the first source registry.
- **Evidence refs.** E093; R5 §13 lines 377–389; DR line 280; E015; E083; loss #4.
- **Inference.**
  - Ingest-only controls cannot catch a harm created by combining lawful data, so the self-limit binds agents' outputs, not just inputs.
  - HYPOTHESIS: such derived rankings are not themselves SSI, because SSI covers designated records, but they sit inside the self-limit R5 drew. Whether they are SSI is for counsel, not this analysis.
- **Assumptions.** The owner adopts R5's self-limit (P03-Q3). Today it is a research recommendation, not an owner statement.
- **Bounded alternative/defeater check.**
  - Defeater: internal capital-prioritization studies need exactly these rankings (DR line 451, capital planning case). The control does not ban computing them. It only governs publication, so the defeater does not apply.
  - NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for a reason that ingest controls alone suffice.
- **Resolution condition.** The owner decides P03-Q3. Counsel answers the SSI-status question before any external release of a real-asset criticality product.
- **Materiality.** Medium. Publication is expensive to reverse, but the default is cheap.
- **Uncertainty basis.**
  - The class (a) statutes are carried from R5 and were not re-fetched today.
  - Whether derived rankings are SSI is unknown.
  - Personal-data law for crew records is not checked. It becomes material only once a design partner supplies crew or hours-of-service records (U05). Until then it is a conditional note, not a claim.

### P03-N7 — E001 versus obligations: represent them, do not optimize them away, and do not moralize
- **Claim type:** value claims (attributed), plus a recommendation.
- **Statement.**
  - E001, "make the most productive use and money over the long term of these rail assets", is a legitimate OWNER VALUE. "Over the long term" already internalizes some obligations, such as shipper retention and regulatory exposure.
  - The remaining gap has two parts, and they need different treatment:
  - (1) **Legal obligations bound the action space** (LEGAL FACT, verified):
    - US: service "on reasonable request" (49 USC 11101(a)); 20-day notice before raising common-carrier rates (11101(c)); abandonment "only as authorized" (10903(a)(1)); rate-reasonableness exposure for market-dominant traffic (10707(b)–(c)).
    - Canada: the level-of-service duty "without delay, and with due care and diligence, receive, carry and deliver the traffic" (CTA s.113(1)(c)).
    - Mexico: service "a todos los usuarios solicitantes de manera permanente, uniforme y en condiciones equitativas en cuanto a oportunidad, calidad y precio" (LRSF art. 24), and maximum tariffs registered with the agency (art. 46).
    - Labour: no unilateral change to agreement-embodied working conditions (45 USC 152 Seventh); the 2026–2029 national agreements (DR line 192); crew size and hours of service (P03-N1).
    - Treatment: hard constraints and simulated institutions (P03-N4).
  - (2) **Value trade-offs that law leaves open** (ETHICAL JUDGMENT, attributed):
    - (i) Pricing captive or market-dominant traffic inside the legal maximum. The DR author's view: a pricing model "must not learn from historical negotiated price alone because that can perpetuate stale segmentation and hidden discrimination" (DR line 447).
    - (ii) Utilization versus resilience. Higher utilization lowers unit cost but reduces resilience, and the cost of a disruption lands on shippers and communities, not only the carrier (E063, E065; DR line 276 on blocked crossings, noise and hazmat).
    - (iii) Workforce levels inside the agreements.
    - Treatment: report these as separate components beside money in every scorecard, with no hidden composite (the precedent is mining NONGOAL-008, "Components are shown, never a composite"). Any weights are the owner's.
- **Stakeholders actually affected.** These are not invented. Each is named in the evidence:
  - shippers, captive and competitive (E065; DR line 13);
  - employees and unions (DR line 192);
  - communities at crossings and on hazmat routes (DR line 276);
  - US, Canadian and Mexican regulators (DR lines 266–274);
  - the Mexican state as owner of the network (E071);
  - connecting and short-line carriers (E060);
  - passenger operators on shared track (§0 scope).
- **Scope.** The gym's default reward and scorecard, plus any real-world DecisionCard.
- **Evidence refs.** The statutes above; E001; E063; E065; E071; DR lines 13, 192, 266–276 and 447; mining line 432 (NONGOAL-008).
- **Inference.** If obligations are only implicit, a money-maximizing agent will optimize against them. Legal ones then produce non-transferable policies (loss #1), and non-legal ones produce trade-offs the owner never saw.
- **Assumptions.** None beyond the attributed sources. I do not claim the owner holds any particular view on (2)(i)–(iii).
- **Bounded alternative/defeater check.**
  - Alternative: a pure-money scalar reward for research clarity. This stays compatible with the recommendation, as long as (1) is modelled as world constraints and the (2) components are reported. The recommendation does not override E001.
  - I checked whether "long term" fully dissolves the conflict. It does not for (2)(i): pricing inside the legal ceiling can raise long-run money while transferring surplus from captive shippers. That is a distributional choice, not an error.
- **Resolution condition.** The owner answers P03-Q4.
- **Materiality.** Medium-high. It sets the reward and scorecard schema, and the owner asked that the plan represent these conflicts, not suppress them.
- **Uncertainty basis.** Statutes verified. The size of the trade-offs is unquantified.

### P03-N8 — Conditional: for a Class I design partner, agent outputs that affect operations enter that partner's Risk Reduction Program
- **Claim type:** design_option, HYPOTHESIS on applicability.
- **Statement.**
  - Part 271 applies to "Class I railroads" (271.3(a)(1)). A railroad with a Risk Reduction Program "shall analyze the safety impact, feasibility, and costs and benefits of implementing technologies that will mitigate or eliminate hazards" (271.109(b)). It must also consult "in good faith … with … all of its directly affected employees, including any non-profit labor organization" on the plan's contents (271.207(a)(1)).
  - HYPOTHESIS: an agent system whose prepared recommendations affect a Class I partner's operations falls within that partner's hazard management and technology analysis.
  - The ladder's design-partner rung should therefore emit artifacts the partner can use there: a hazard log per verb class, validation evidence, and a refusal catalogue.
- **Scope.** Only if a Class I design partner appears (U05). Short lines are outside Part 271 unless they are designated or volunteer (271.3(a)(2)–(3)).
- **Evidence refs.** The eCFR texts of 271.3, 271.109 and 271.207; E068; U05.
- **Bounded alternative/defeater check.** Part 271 may treat advisory, non-safety tools as outside its scope. I did not read 271.103 or 271.211. This is why the claim is HYPOTHESIS. With no partner, it does not affect M0–M1.
- **Resolution condition.** A partner's safety function, or counsel, confirms whether Part 271 applies when a partner is engaged.
- **Materiality.** Low to medium now. It rises to medium-high once a Class I partner exists.
- **Uncertainty basis.** Applicability is inferred from general text.

### Owner-only questions (claim type: question)

- **P03-Q1 (U03).** What is the real-world ceiling for "manage … end to end autonomously"? The options are:
  - (i) gym only;
  - (ii) real-world prepare-only for classes R, L, K, C and D (the E011 default);
  - (iii) as (ii), plus standing bounded delegation for class C.
  - Class S is fixed at "no conduit" by P03-N1 and the §0 scope, so it is not offered. Default if unanswered: (ii).
- **P03-Q2 (U04, E047).** Five licence decisions:
  - (a) Which licence franken_railroads ships under.
  - (b) Whether third parties may run Anthropic- or OpenAI-hosted agents against a distributed or hosted franken_railroads. Counsel must first read "disclose/permit access", "for the benefit of" and "Derivative Works" for runtime data.
  - (c) Whether the gym may serve as a benchmark for Restricted Parties.
  - (d) Owner-hosted versus distributed deployment.
  - (e) The trigger date, set before the first of the events in P03-N5.
  - Only the copyright holder grants permission. Counsel interprets.
- **P03-Q3.** Should R5's ethical self-limit (no published rankings of vulnerable real assets by hazmat exposure) be adopted as an owner rule, with the output-class default `internal`?
- **P03-Q4.** Should the default scorecard report shipper, labour, community and safety components beside money? Are there owner-imposed constraints beyond law, such as a pricing policy for captive traffic? Weights, if any, are the owner's.

---

## NULL OR BLOCKED RESULT (lens-level checks)

- **Generic "AI ethics" or job-displacement concerns.** Checked: not material beyond P03-N1 (crew size, certification, hours of service), P03-N3 class L (RLA) and the reported labour component (P03-N7). Saying more would be moralizing against a legitimate owner value. I add no claim.
- **Legitimacy of the owner's ambition (E002).** Checked: no basis to call it illegitimate. It is fully achievable in the gym, and P03-N3 gives it a lawful real-world path.
- **ODbL share-alike.** Owner-known (E083, R5 line 120). No increment from this lens.
- **Canadian crew-qualification and duty/rest regulations.** Narrowly BLOCKED: I did not fetch the text, so P03-N1's Canadian row rests on DR line 272 only. This does not change the class S conclusion, because the §0 scope excludes real-time control everywhere.
- **Personal-data law** (PIPEDA, LFPDPPP, US state laws). Not material until a design partner supplies person-level crew data (U05). Not checked. It is noted conditionally in P03-N6.
- **Corporate-governance and filing-signatory requirements** (board approvals, officer verification of STB or FRA filings). Not checked. P03-N3 class R relies only on 10903 and 11101, and states the signatory gap.
