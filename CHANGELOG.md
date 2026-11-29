# Changelog

This is a synthesized, agent-facing changelog for the full history of `franken_railroads`.

Scope window: project inception on 2026-11-25 (the deep-research brief) through the close of beads polish round 4 on 2026-11-29.

**Evidence.** The project was planned outside git, so this history comes from its dated artifacts, in this order:
- file modification times;
- the round-by-round records in `planning/rounds/`;
- the tracker phase log in [`planning/beads/STATE.md`](planning/beads/STATE.md);
- the timestamped tracker snapshots in `planning/beads/snapshots/`;
- the operator rulings and per-scope logs in `planning/beads/polish/`.

Git history begins with the initial import commit, [`a624e79`](https://github.com/Dicklesworthstone/franken_railroads/commit/a624e792b80a7536b3dee96295b36accbd7aea07), which brings in all of the above at once.

**There are no releases or version tags.** The project is at the planning stage, and no `frr-*` code exists. The timeline below lists dated planning milestones. None of them is a tag.

## Unreleased

- **Beads polish round 5** is prepared but not yet run. It is a narrow, cross-model pass covering:
  - the OR5 text rulings;
  - per-group type-home worklists;
  - full reads of the beads that round 4 checked only by script.

  The files are in [`planning/beads/polish/round-5/`](planning/beads/polish/round-5/), and its baseline snapshot is kept locally.
- **Week 0 is the first implementation deadline.** The EP 724 archive path (BD-0001, then BD-0007 to BD-0011) must be filed **before 2026-12-31**. It can start in parallel with polishing.

---

## Version Timeline

`Kind` says what each row is. Every row is a dated planning milestone, not a git tag and not a GitHub Release.

| Milestone | Kind | Date | Summary |
|---|---|---|---|
| Deep research | Planning milestone | 2026-11-25 | Industry deep-research prompt and results |
| Research and analysis | Planning milestone | 2026-11-27 | Surveys R1–R5, Brenner B1–B7, the idea wizard, and the modes-of-reasoning case and claims |
| Plan round 0 / round 1 | Planning milestone | 2026-11-27 | First full plan drafts, review panels A–F, integrations I1–I6 and fresh-eyes validation |
| Spine, drafts and plan r2–r7 | Planning milestone | 2026-11-28 | Binding spine, ten parallel drafts, the B8 verdict register, and review rounds R2–R7 ending at plan **r7** |
| Beads conversion | Planning milestone | 2026-11-28 → 2026-11-29 | Seed import, elaboration in 12 slices, rulings and full coverage; snapshot `s1_conversion_complete` |
| Polish round 1 | Planning milestone | 2026-11-29 | 32.3% description churn; snapshot `s3_polish_r1` |
| Polish round 2 | Planning milestone | 2026-11-29 | 11.0% churn; snapshot `s4_polish_r2_agents` |
| Polish round 3 | Planning milestone | 2026-11-29 | 7.8% churn; snapshot `s5_polish_r3` |
| Polish round 4 | Planning milestone | 2026-11-29 | 3.6% churn and 850 edges added; snapshot `s6b_polish_r4_close` |

---

## 1) Research foundations (2026-11-25 → 2026-11-27)

The project began from a single deep-research pass on North American freight railroading. That pass was followed by targeted surveys of the substrates the system would be built on and of the free public data it would draw from.

### Delivered capability

- **Deep research:** an industry brief and its results ([`deep_research_prompt.md`](deep_research_prompt.md), [`deep-research-results-chatgpt.md`](deep-research-results-chatgpt.md)). The plan cites figures from it as `FACT[U]` until they are verified against primary sources.
- **[`planning/research/`](planning/research/)** holds five surveys:
  - R1, the frankensim survey and crate table;
  - R2, the mining-plan template, using the franken_mining plan as the worked example;
  - R3, the fit of franken_accounting;
  - R4, the asupersync suite and existing gyms;
  - R5, free rail data sources.

### Closed workstreams

- Research inputs R1–R5, cited throughout the plan as E-numbered evidence.

---

## 2) Adversarial analysis before planning (2026-11-27 → 2026-11-28)

Three independent methods stress-tested the idea before any plan text was binding.

### Delivered capability

- **[`planning/brenner/`](planning/brenner/):** Brenner-style hypothesis rounds B1–B7. They cover:
  - the network twin;
  - the simulation kernel;
  - the gym and agent authority surface;
  - data calibration and the truth signal;
  - commercial, capital and finance;
  - assets and degradation;
  - a cross-family attack.

  [`B8_adjudication_and_verdict_register.md`](planning/brenner/B8_adjudication_and_verdict_register.md) adjudicates them. It binds the plan and wins over the spine.
- **Modes-of-reasoning analysis:** [`MOR_CASE.md`](MOR_CASE.md), the audited claims in [`MOR_CLAIMS.jsonl`](MOR_CLAIMS.jsonl), and the [report](MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md). They were folded into the plan as rulings MF-1…MF-18 ([`planning/MOR_FOLD_IN.md`](planning/MOR_FOLD_IN.md)).
- **Idea winnowing:** 30 ideas cut to 5, then expanded to 15 ([`planning/idea_wizard/IW_codex_30_5_15.md`](planning/idea_wizard/IW_codex_30_5_15.md)).

---

## 3) The comprehensive plan, r0 → r7 (2026-11-27 → 2026-11-28)

The plan was written as ten parallel drafts against one binding spine, then refined through seven review and integration rounds. Each round recorded its reviews, integrations and validation in `planning/rounds/`.

### Delivered capability

- **[`planning/PLAN_SPINE.md`](planning/PLAN_SPINE.md):** the binding spine.
- **[`planning/INTEGRATION_DECISIONS.md`](planning/INTEGRATION_DECISIONS.md):** rulings ID-1…ID-57, including explicit supersessions.
- **[`planning/drafts/`](planning/drafts/):** drafts D1–D10 cover Parts 0–VII and the appendices; D11 holds the Appendix L rulings. They come with the drafter brief, notes and the cross-draft ID index.
- **[`planning/rounds/`](planning/rounds/):** round-0 and round-1 full plans, review panels A–F, integrations I1–I6, carryover notes for R2–R4, and validation reports, through round 7's contract and validation.
- **[`COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md`](COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md):** the published plan at revision **r7**.
  - Parts 0–VII cover document control, the thesis, the Gauge epistemic core, the railroad end to end, the gym and agent, the substrate, verification and delivery.
  - Appendices A–L include the generated register of binding rulings.
  - The plan ends in the §44/§45 work-package and bead seed.

---

## 4) Conversion of the plan into beads (2026-11-28 → 2026-11-29)

The r7 plan's §44/§45 seed graph was converted into a self-contained `br` task graph. Every bead carries enough background, design detail and tests that implementers never need to reopen the plan.

### Delivered capability

- **Seed import:** 67 work-package epics, 404 plan beads and 938 blocking edges from the seed. This is phase 1 in [`STATE.md`](planning/beads/STATE.md).
- **Elaboration in 12 parallel slices**, each written against [`ELAB_BRIEF.md`](planning/beads/ELAB_BRIEF.md) and validated by `check_elab.py` before being applied idempotently by `apply_elab.py`.
- **Operator rulings and conventions.** Rulings on the slice proposals were applied with `apply_rulings.py`. [`CONVENTIONS.md`](planning/beads/CONVENTIONS.md) holds CV-1 onward. Among them:
  - CV-13: direct use takes a direct edge;
  - CV-14: one declarer for each type;
  - CV-15: a gate's e2e is artifact-only.
- **Coverage check.** `coverage_check.py` confirms that every implementable plan ID (PO, GATE, KILL, RC, T, FX, GB, FD, OPEN, A, NL, ADR, ARH, EC) appears in at least one bead: 1087 of 1087.
- **Conversion result:** 1,064 issues (snapshot `s1_conversion_complete`).

---

## 5) Beads polish rounds 1–4 (2026-11-29)

Each round ran fresh agents over partitioned scopes against the standard polish prompt ([`POLISH_BRIEF.md`](planning/beads/POLISH_BRIEF.md)). Between rounds, the operator ruled on proposals and scripted checks enforced:
- no dependency cycles;
- milestone order (W0 < M0 < … < M6);
- §44.4's cutoff and isolation rules;
- seed fidelity;
- coverage;
- no dropped epistemic labels.

### Delivered capability

| Round | Line churn | What it did |
|---|---|---|
| 1 | 32.3% | Full read of every bead. Introduced conventions CV-8 and CV-9 |
| 2 | 11.0% | Conventions applied tracker-wide. Kill and gate key files, one per gate (OR2/OR3) |
| 3 | 7.8% | About 1,060 new edges; family records filed by gate beads (OR3-06) |
| 4 | 3.6% | Proposal backlog cleared. Type homes now follow the graph (OR4-03, OR4-04); every exit review judges every standing kill (OR4-11) |

The round-4 close ([`polish/round-4/`](planning/beads/polish/round-4/)) also added the operator's **type-index batch** (OR4-18). Each bead gets a direct CV-13 edge to the single bead that declares each type it names: 454 such edges were already reached through existing paths, and 43 opened new ones. 61 more were refused by the cycle and rule-34 guards; those 61 are type-home defects and became round 5's worklist.

[`planning/PLAN_ERRATA_R7C.md`](planning/PLAN_ERRATA_R7C.md) compiles 83 plan errata (E-01…E-83) found during conversion and polish.

**Final state after round 4:**
- 1,144 issues: 543 tasks, 265 tests, 239 epics, 89 gates, 5 docs and 3 spikes;
- 3,742 blocking edges, with no cycles;
- check_tracker reports 0 errors, the seed check passes, and coverage is 1087/1087.

### Closed workstreams

- Polish rounds 1–4. Each has a per-scope log, operator rulings and an applied-rulings report under [`planning/beads/polish/`](planning/beads/polish/).
- Operator rulings OR2-xx, OR3-01…OR3-08, OR4-01…OR4-18 and OR5-01…OR5-13 (the last set applied or queued for round 5).

### Representative commits

- [`a624e79`](https://github.com/Dicklesworthstone/franken_railroads/commit/a624e792b80a7536b3dee96295b36accbd7aea07) Initial import: the whole planning record, plan r7, and the tracker state after polish round 4 described above.

---

## Notes for Agents

- **Chronology:** read the Version Timeline above. For the tracker's exact phase-by-phase record, read [`planning/beads/STATE.md`](planning/beads/STATE.md).
- **Why a bead looks the way it does:** search the polish logs and the `_operator_rulings.md` files for its key (for example `BD-0320`), from the newest round back.
- **Ground truth:**
  - for the plan, `COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md` together with `planning/PLAN_ERRATA_R7C.md`;
  - for the work, `.beads/issues.jsonl`. When the plan and a polished bead disagree, the bead wins, because polish rounds record their corrections as errata.
- **Labels:** the epistemic labels (FACT, FACT[U], DESIGN, TARGET, HYPOTHESIS) are load-bearing. Never drop one when editing a bead.
