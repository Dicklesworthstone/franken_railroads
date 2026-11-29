# Brenner pass brief — franken_railroads (session RS-20261127-franken-railroads)

> Binding brief for every Brenner pass B1–B6. Mode: `fresh-question`, tier T4 (high stakes: it shapes a 36-month plan).
>
> Coordination is degraded on purpose and recorded as such:
> - Each pane is an independent subagent with its own context. There are no live NTM panes, because machine load was about 200 on 2026-11-27, and Agent Mail is not used.
> - The ledger is the markdown file each pass writes, not `br` beads.
> - Cross-family attack (Phase 5/7) runs afterwards as a separate GPT-family pass (codex) over all B files, followed by a fresh Claude adjudicator.

## The One Rule
A pass is a machine for deleting hypothesis space cheaply. Every hypothesis has a crisp falsifier. Refuting evidence is sought before supporting evidence. Kills are recorded with what killed them.

## Inputs (read before writing)
1. `/Users/jemanuel/projects/franken_railroads/MOR_CASE.md`: the neutral evidence base. Cite its IDs (E001…E102, U01…U07).
2. `/Users/jemanuel/projects/franken_railroads/planning/research/`:
   - R1: frankensim survey (R1b is its crate table).
   - R2: mining plan template extraction.
   - R3: franken_accounting fit.
   - R4: asupersync, suite and gym survey.
   - R5: free rail data sources.
3. `/Users/jemanuel/projects/franken_railroads/deep-research-results-chatgpt.md` and `deep_research_prompt.md`: domain research.
4. Model projects, read-only, only where your question needs them:
   - `~/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md` (9,496 lines; use grep and offsets);
   - `~/projects/franken_mining/planning/brenner/B*.md` (prior Brenner passes, good for format and depth);
   - `~/projects/frankensim/` (plans, CONTRACT.md files, `data/matdb/`);
   - `~/projects/asupersync/`;
   - `~/projects/franken_accounting/`;
   - `~/projects/franken_robotics/COMPREHENSIVE_PLAN_FOR_FRANKEN_ROBOTICS.md` (gym, §23–24 and §35).

## Hard rules
- **Write exactly one file:** `planning/brenner/B<N>_<slug>.md`. Modify or delete nothing else, anywhere.
- **No builds, no cargo, no tests.** Analysis only.
- **Never delete files.** Scratch, if needed, goes in `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-railroads/111f2fd7-1af3-4a38-8bbd-563bd176667e/scratchpad/` under a subdirectory named for your pass.
- **Web use is allowed but sparing.** Only to verify a load-bearing external fact (a published model, a regulation, a dataset field). Record the URL and what you verified. Never put the owner's name, email or project details into a search.
- **Excluded data stays excluded (E093).** Do not design around intercepted radio or telemetry, security-sensitive information, leaked documents or right-of-way trespass.
- **Label every non-trivial statement:**
  - FACT (cite E### or file:line or URL);
  - DESIGN;
  - HYPOTHESIS;
  - TARGET (a number we aim for, not a measurement);
  - OPEN.
- **Values in examples are illustrative and must say so.**

## Required structure of each B file
1. **Question of record (Q-001):**
   - question;
   - why it is pivotal (what plan decision changes);
   - **falsifier** (what observation would show the question is mis-posed);
   - scope and out-of-scope.
2. **Hypothesis slate:** at least 3 hypotheses H-001…, including at least one `origin: third_alternative` ("both obvious answers are wrong"). Each has:
   - claim;
   - mechanism;
   - **falsifier**;
   - expected_evidence (what you would see if true);
   - category;
   - origin;
   - prior confidence.
   Also apply ⊘ level-split: are two hypotheses really answers at different levels?
3. **Opportunity matrix:** score each H and each candidate test with (Mind × Falsify × Option)/(Cost × Ambig × Infra). Advance those ≥ 2.0.
4. **Evidence pack, refuter-first:** EV-001… Each has:
   - source anchor (E###, file:line, URL);
   - a verbatim excerpt where a source is quoted;
   - supports[] and refutes[] lists of H ids.
   At least one refutation attempt per hypothesis.
5. **Tests (T-###):** discriminating tests the project itself could run in its first months, each with:
   - `discriminates_between`;
   - expected signal under each H;
   - **potency check** (how we would know the test could have detected the effect);
   - cost estimate.
6. **Assumptions (A-###):** every `scale_physics` assumption carries a `calculation:` block with units.
7. **Anomalies (AN-###):** facts that fit no hypothesis.
8. **Adjudication:** for each H, a state (active / refuted / superseded / confirmed-provisional / deferred) with `refuted_by:` or `supported_by:` IDs. Kill what failed. Do not keep a hypothesis alive for balance.
9. **Verdict for the plan.** This is what the plan should commit to, written as DESIGN statements an implementation agent can act on. Include:
   - data model or type sketches where relevant (Rust-ish pseudocode is fine);
   - proof obligations (PO-…), gates (GATE-…) and kill criteria (KILL-…) with measurable thresholds;
   - 2–4 "galaxy-brain cards": Equation → Substituted (illustrative values) → Intuition → Assumptions → What would flip it;
   - OPEN items with the cheapest resolving step.
10. **Residual risk and self-critique:** where you are least sure, and what a hostile reviewer from a different model family would attack first.

Length is what the question needs. Past passes ran 600–1,000 lines. Do not pad. A crisp kill is worth more than a page of survey.

## Session-wide vocabulary (use it; propose changes in your verdict, do not silently diverge)
- **Five-layer network model** (E073, research spec):
  - Physical: track, structures, nodes.
  - Rights: ownership, operation, dispatch, maintenance, trackage and haulage rights, concessions.
  - Service: operating plan, trains, blocks, crews, locomotives.
  - Traffic: shipments, cars, flows.
  - Commercial: customers, contracts, prices, revenue, cost.
- **Evidence colours** (frankensim): Verified / Validated / Estimated. A composite is never stronger than its weakest input.
- **Determinism classes:** D0 exact … D4 unspecified (FrankenRobotics).
- **Project crate prefix:** `frr-` (DESIGN, provisional). The CLI binary is `frr`.
- **Doctrine inherited from mining unless your pass refutes it:**
  - agents prepare, humans authorize real-world effects;
  - pure deterministic event kernel with time and seeds as inputs;
  - lift-only frankensim posture until re-convergence;
  - FA as the only book of record, reached through a subprocess bridge.
