RESULT_STATUS: MATERIAL_INCREMENT

# P00-BASELINE — decision map for MOR_CASE §0

Run `20261127T233033Z` · Assignment `P00-BASELINE` · Mode: baseline mapping (neither critic nor advocate).

**Read.**
- `MOR_CASE.md` (whole).
- `planning/research/R1`, `R2`, `R3`, `R4` and `R5` (whole).
- `deep-research-results-chatgpt.md` (DR): lines 1–160 and 210–240 read in full, lines 400–470 read, the rest searched by keyword.
- `deep_research_prompt.md`: header read, rest searched by keyword.

**Read-only checks in model projects.**
- `~/projects/asupersync/LICENSE` and `README.md:1218–1239`.
- The asupersync pins in `~/projects/fastmcp_rust/Cargo.toml` and `~/projects/frankensearch/Cargo.toml`.
- `~/projects/franken_mining/planning/mor/MOR_CASE.md:1–80`.
- Searches of the mining plan for the Appendix K findings.

**Not read.** Other agents' `.mor/run-*/raw/` files and `planning/brenner/B*.md` (including `BRIEF.md`).

**Provenance caveat.** R1–R5 are subagent surveys that were "spot-checked, not independently audited" (R1:3, R3:3, R4:3, R5:3). I re-verified E041 (two pins), E042, E047 and the mining M0 audit against source files. Every other E-item rests on those surveys or on DR's web citations.

---

## DECISION MODEL

Belief, value and action are kept separate here. Nothing below is a recommendation.

### A. Load-bearing factual propositions (belief)

| # | Proposition | Evidence | Status |
|---|---|---|---|
| F1 | frankensim has no discrete-event simulation, queueing, shortest path, network flow, general LP/MIP or money. | E027, E029, R1 §3 | Survey [V] |
| F2 | frankensim's rail-relevant strengths are contact/tribology, FEM and fatigue *laws*. Its materials DB lacks rail and wheel steels, fatigue/RCF/fracture data, soils and ballast. Delivery requires a validated physical consumer. | E023, E024, E026, E030, R1 §3 | Survey [V] |
| F3 | frankensim cannot be a Cargo dependency today. Lifting and upstream contribution are both proven paths. | E012, E013, E021 | Survey [V] |
| F4 | Free data supports a strategic network model, not a dispatch-grade twin. Segment density, signals, train plans and car events are not free. | DR:418, E080–E092 | DR + survey |
| F5 | Free data constrains segment flows at several supports: crossing points, county-month, state tier, the per-carrier density-class distribution, and spot EIS figures. | E082, E084, E085, E087, E094, E095 | Survey; see P00-B10 |
| F6 | OSM is the only bulk free source of switch-level topology, and it is ODbL. | E083, E101, R5:118–120 | Survey [V] |
| F7 | asupersync spawn+join from a task costs 4.4–10.7 µs (12–23× tokio). A `fiber::scope` fan-out child costs 0.27–0.69 µs (about 0.7–1.5× tokio). | asupersync `README.md:1232,1238–1239` | **Verified** |
| F8 | fastmcp_rust pins asupersync `=0.6.2` and frankensearch pins `0.6.2`, while the owner mandates 0.7.0. | `fastmcp_rust/Cargo.toml:44`, `frankensearch/Cargo.toml:72`, E041 | **Verified** |
| F9 | FA has no MXN unit, no cross-book consolidation, no group depreciation and no leases. Per-post cost is O(n), and each book has one writer. | E049, E050, R3 §1.5–1.7, §3.7 | Survey [CODE] |
| F10 | Real-world train operation sits under mandatory human-crew and certification rules: the two-person crew rule, hours of service, and engineer/conductor certification. | DR:192, DR:268, E096 | DR (not re-verified) |
| F11 | The template project's own public-data M0 attributed stand-in figures to a real issuer, with silent fallback. | mining plan L9263–9264, L7467, L8033 | **Verified**; see P00-B3 |

### B. Attributed values, constraints and loss asymmetries (value)

**Owner, verbatim (E001–E007).**
- A bottom-up simulation and gym for "all aspects" of railroad management, aimed at productive use and money "over the long term of these rail assets" (E001).
- Agents that manage companies "end to end autonomously" and "unlock massive performance improvements" (E002).
- Built on asupersync and the suite; "really leverage and expand on frankensim" and its materials DB (E003).
- Mining as the worked example (E004).
- Continental simulation, limited to US, Canada and Mexico (E005).
- Attention to free data sources (E006).
- Workspace rules (E007).

**Case author, not owner-attributed** (P00-B4):
- the six-level loss ranking (MOR_CASE:38–45);
- the out-of-scope exclusion of "real-time control of any real train" (MOR_CASE:29);
- "Only free and public data unless a design partner appears" (MOR_CASE:49);
- the success criterion (MOR_CASE:32–36).

**Survey-agent recommendations, not owner values:**
- the "ethical self-limit" on chokepoint rankings (R5:389; P00-B12);
- "pick 0.7.0 and require fastmcp_rust and frankensearch to bump" (R4 §1.4 item 10).

**Loss asymmetry structure.** The two items that are both high-loss and expensive to reverse dominate early commitments whatever the ranking order:
- the authority model (tied to loss #1);
- licence segregation and identifier freezes (tied to loss #4).

Milestone order and the crate map are cheap to reverse (MOR_CASE:54–60). So a different owner ranking would mainly move the authority model, not the cheap choices.

### C. Unknowns capable of reversing the answer (ranked by reversal capacity × cost of reversal)

1. **U03, the real-world authority envelope.** Reverses the authority model, which is expensive to reverse.
   - Narrowed by P00-B5 (the mining doctrine came from a brief with no autonomy ask) and P00-B6 (regulatory and labour bounds).
   - P00-B7 shows it need not block in-gym autonomy.
   - Owner-only.
2. **The owner's loss ranking** (P00-B4). It is the tie-breaker for item 1 and for sequencing breadth. Owner-only.
3. **U04, the licence rider.** Reverses which agents can be qualified on the gym and the terms of any public distribution. The licence text gives a resolution path (P00-B13). Owner or counsel.
4. **U01, free-data calibration of segment flows.** Reverses whether real-network claims beyond topology and system totals can appear in early milestones. It can be tested without a partner (P00-B10).
5. **Admissible rail-materials data** (P00-B9; not in the case's U-list). Reverses how much of the frankensim materials strand (E003) can actually deliver.
6. **U02, compute.** Unbounded by the evidence for the design that survives (P00-B1, P00-B2, P00-B16). Reverses whether continental dispatch-tier worlds are feasible. A microbenchmark resolves it cheaply.
7. **U05, a design partner.** Raises the ceiling. It reverses early milestones only if they depend on proprietary data (loss #2).
8. **U06 and U07, substrate convergence.** Low capacity to reverse early sequencing if the fallback postures are the default:
   - frankensim lift-only plus upstream contribution (E012, E013);
   - FA through a subprocess, posting summaries only (E014; P00-B17).

   U06 reverses only the option of calling frankensim solvers directly. U07 reverses only milestones that claim consolidated multi-currency books.
9. **Minor: whether NARN contains Mexican lines.** E080 says it does, but R5 confirms only Canada, and even that as "probably" (R5:140). This affects de-duplication against ATTRAPI's RFN and the cross-border identifier scheme (DR:412). Cheapest check: query NARN for Mexican state FIPS or country codes.

---

## CANDIDATE CLAIMS

### P00-B1 · observation
- **Statement.** MOR_CASE E102 misquotes E042's per-operation cost.
  - E102 uses "10–23 µs per spawn+join". The source gives 4.4–10.7 µs; "12–23×" is the ratio to tokio.
  - Recomputed: 10⁷ tasks per simulated day × 4.4–10.7 µs = **44–107 s** of overhead, not 100–230 s.
- **Scope.** The E102 derivation only. Benchmark from 2026-10-08 at commit `791a2e356`, p50 at n = 1,000 on three shared hosts.
- **Evidence.** MOR_CASE:136 (E042), MOR_CASE:282 (E102), R4:13, `~/projects/asupersync/README.md:1221–1232`.
- **Inferential bridge.** Direct table read and multiplication.
- **Assumptions.** The 10⁷ events per day assumed by E102; serial accumulation of overhead.
- **Alternative/defeater check.** NONE_IDENTIFIED_AFTER_BOUNDED_CHECK. No row in README:1229–1239 reaches 10–23 µs; the maximum is 10.7 µs.
- **Reversal condition.** A newer asupersync benchmark showing spawn+join p50 of 10 µs or more.
- **Materiality.** Low for direction: the task-per-event design is still costly. Medium for evidence integrity, because downstream agents will cite E102.
- **Uncertainty.** Low.

### P00-B2 · observation
- **Statement.** MOR_CASE §8 says "each simulated entity as an asupersync task" was "refuted on cost". That cost basis covers only the task tier. asupersync's `fiber::scope` tier benchmarks near tokio parity.
  - A fan-out child costs 0.27–0.69 µs.
  - 10⁷ × that ≈ 2.7–6.9 s per simulated day.
- **Scope.** The stated grounds of the §8 refutation. This is not a claim that fiber-per-entity is a good design.
- **Evidence.** `asupersync/README.md:1238–1239`; R4:41–42 (fibers borrow, run on the same thread, and cost about the same as a tokio task); MOR_CASE:310; E042.
- **Inferential bridge.** The same arithmetic as P00-B1, using the fiber row.
- **Assumptions.** HYPOTHESIS: the fan-out-child benchmark is representative of long-lived entities with repeated suspensions at 10⁵–10⁶ live entities. This is unmeasured. Fibers on one thread also give up parallelism within a world.
- **Alternative/defeater check.** The pure-kernel preference also rests on non-cost grounds:
  - determinism by construction: no ambient TIME, RANDOM or IO, an integer tick and a total-order event key (R4 §1.4 item 1);
  - replay classes D0–D4 (E046).

  So the architectural conclusion probably survives; only its stated rationale is incomplete.
- **Reversal condition.** A fiber-per-entity microbenchmark at 10⁵ or more live entities showing per-event cost at or above the task tier would restore the cost-only refutation.
- **Materiality.** Low to medium. It matters only if someone proposes actor- or fiber-per-train designs for agent legibility.
- **Uncertainty.** Medium.

### P00-B3 · observation
- **Statement.** The template project's public-data M0 slice produced the same class of failure as the railroad's loss #1, and MOR_CASE §8 does not record it.
  - Every figure that `fmine assure public --issuer barrick` attributed to the issuer came from an in-code stand-in workbook or from literals.
  - Missing registered files silently fell back to the stand-in, per file, with exit 0.
  - Changing an input cell left the output and state root byte-identical.
  - Several figures labelled as the issuer's were wrong.
  - All of this happened under a plan that already enforced FACT/HYPOTHESIS labels and "no naked numbers".
- **Scope.** franken_mining's M0, as of the round-7 audit. Transfer to railroads is inference.
- **Evidence.** mining plan L9263 (K.2 finding 1), L9264 (finding 2), L7467 (RISK-32: "the unpushed M0 slice did this"), L8033 (BD-321 fix); R2:22–43 and 47–57 (label doctrine); R2:567; R2:614–627.
- **Inferential bridge.** The railroad's loss #1 explicitly includes "simulated results presented as forecasts of a real carrier" (MOR_CASE:39), which is the same failure class. Its DR-derived first products are public-data products (E068), the same milestone type as mining's M0. Every countermeasure mining adopted is execution-level rather than label-level (L7467, L8033):
  - a typed refusal when a registered file is missing;
  - `synthetic` printed on fixture output;
  - a synthetic lane that cannot count toward gates;
  - an executable uncited-number check with a seeded negative control.
- **Assumptions.** The fallback mechanism is domain-agnostic, not specific to the workbook format. This is plausible.
- **Alternative/defeater check.** The template's own audit layer (a MOR round with real-binary reruns) caught the failure before push. So the narrowed claim is: label discipline alone was insufficient, and execution audits caught the failure.
- **Reversal condition.** Not applicable to the observation. Its relevance falls if the first milestone attributes nothing to real entities.
- **Materiality.** High for the "evidence discipline" component of the §0 question.
- **Uncertainty.** Low on the facts (read directly); medium on transfer.

### P00-B4 · observation
- **Statement.** Several items in the §0 decision contract carry no attribution to the owner, and none of them appears in E001–E007:
  - the loss ranking;
  - the exclusion of "real-time control of any real train";
  - the free-data-only rule.

  E002 asks for autonomous end-to-end management, and E005 for literal continental simulation.
- **Scope.** The case file as written on 2026-11-27.
- **Evidence.** MOR_CASE:25–30, 38–45, 49 and 64–75.
- **Inferential bridge.** The ranking puts under-ambition (#5) below data dead end (#2) and substrate stall (#3). Used as a tie-breaker, it favours a conservative authority model and narrow early scope. A different owner ranking applied to the same evidence could favour different choices.
- **Assumptions.** There are no owner statements beyond E001–E007. I have no access to any.
- **Alternative/defeater check.** The owner's preferences may be revealed by precedent. The owner accepted a mining plan whose case put "false-certainty number reaching a reserve disclosure…" first (mining MOR_CASE:10–15). That is weak evidence the owner accepts a ranking with overclaiming first, but it comes from a domain and brief with no autonomy ask (P00-B5).
- **Reversal condition.** The owner confirms the ranking and exclusions, which dissolves the claim's materiality, or reorders them.
- **Materiality.** High. The ranking is the tie-breaker for the authority model, which is expensive to reverse.
- **Uncertainty.** Low that these items are unattributed; the owner's actual ranking is unknown.

### P00-B5 · observation
- **Statement.** The doctrine "agents prepare, humans authorize" (E011) was adopted for a brief with no agent-autonomy ask, so it is not owner-endorsed precedent for E002.
  - The mining decision contract's primary question asks for no autonomy.
  - It lists the constraint "Software never signs reserves or geotechnical sign-offs".
  - Its only "autonom*" hit concerns autonomous haulage trucks.
- **Scope.** The provenance of E011 as precedent. This says nothing about whether E011 is right for railroads.
- **Evidence.** `franken_mining/planning/mor/MOR_CASE.md:7`, `:20` and `:303`; R2:47–48 and 467–475; E011; E002.
- **Inferential bridge.** Carrying E011 over unchanged would choose a value the owner has not stated for this project. The railroad brief states the opposite aspiration.
- **Assumptions.** The mining MOR_CASE reflects the mining brief. I did not see the mining owner's original message, and the "never signs" constraint could be the lead agent's.
- **Alternative/defeater check.** The owner accepted E011 in mining, which is revealed tolerance of human-authorization doctrines. The domain facts differ: reserve sign-off by QPs/CPs there, versus FRA rules for movement here.
- **Reversal condition.** The owner states the real-world envelope (U03).
- **Materiality.** High.
- **Uncertainty.** Medium, because of the attribution of the mining constraint.

### P00-B6 · observation
- **Statement.** Two regulatory and labour facts bound real-world autonomy in operational functions. Both are in DR but missing from the case's E-list:
  - FRA's 2024 final rule generally requires two crew members (with exceptions), and the Eleventh Circuit rejected petitions against it on 2026-08-11 (DR:268);
  - the workforce is heavily unionized, with national agreements running to 2029-12-31 and crew productivity bounded by hours-of-service, crew districts and work rules (DR:192).

  E096 (49 CFR 228, 236 and 240/242) complements both.
- **Scope.** Train movement and crew functions within the 36-month horizon. It does not cover pricing, capital, procurement or billing.
- **Evidence.** DR:192, DR:268, E096, MOR_CASE:29.
- **Inferential bridge.** Any real-world "autonomous" management of movement or crew functions would run inside mandated human crews and certified-crew rules. Non-operational functions are not bounded by these particular rules.
- **Assumptions.** DR's citations are accurate. I did not re-verify them.
- **Alternative/defeater check.** The rule has exceptions (DR:268), and rules can change. The agreements cover most of the horizon.
- **Reversal condition.** The crew rule is vacated or modified, or the owner's envelope excludes operational functions anyway.
- **Materiality.** Medium to high. It narrows what U03 can mean.
- **Uncertainty.** Medium, because these are secondary-source legal facts.

### P00-B7 · design_option
- **Statement.** The authority model could be frozen as two envelopes joined by a typed boundary, so that no in-gym action type is executable against a real system:
  - **(i) in-gym authority** over simulated companies, which may be fully autonomous (consistent with E002), with outputs labelled `reality: no-claim` until calibrated (E046);
  - **(ii) real-world authority,** decided by the owner under U03, with a fail-closed default until then (mining practice).
- **Scope.** The expensive-to-reverse authority model.
- **Evidence.** E002, E011, E046; MOR_CASE:57; R2:111–117 (the effect plane is "never actuated"); R2:483 (no write conduit to OT levels 0–2); R2:522–526 (OPENs get fail-closed defaults).
- **Inferential bridge.** U03 bears on (ii) and on gym qualification requirements. It does not bear on whether gym agents may act autonomously inside simulation.
- **Assumptions.** E002 is at least partly satisfied inside simulation.
- **Alternative/defeater check.**
  - If the owner wants real-world autonomy for some functions, (ii) needs graded action classes per function. The gym would then have to produce deployment-grade qualification evidence (calibrated twins, blinded qualification, E046), which puts U01 and U05 on the critical path.
  - A labelled boundary reduces, but does not remove, the risk of humans copying sim-trained outputs into real decisions (loss #1).
- **Reversal condition.** Rejected as sufficient if the owner requires real-world operational autonomy within the horizon. Collapses to "(ii) = none" if the owner rules the real world out entirely.
- **Materiality.** High.
- **Uncertainty.** Medium.

### P00-B8 · deductive
- **Statement.** The E003 mandate to "really leverage and expand frankensim" and the value-weighted core of E001 fall mostly on different layers.
  - frankensim's rail-relevant physics and materials serve asset-degradation and component-physics decisions.
  - DR identifies terminal dwell and connections, nonlinear congestion and traffic density as dominant (E063, E064). It ranks ETA/missed connections, billing audit, prospecting, equipment repositioning and blocking at #1, #2, #3, #5 and #6 (E067).
  - Those need DES, queueing, network flow, LP/MIP and money, which frankensim lacks (E027, E029).
  - frankensim reaches the ops and commercial core only through conventions and liftable stochastic and evidence crates: `fs-tropical`, `fs-rand`, `fs-uq`, `fs-eproc`, `fs-voi` and `fs-robust`.
- **Scope.** The 36-month allocation between the frankensim-extension strand and the ops/commercial strand.
- **Evidence.** E022–E030, E063, E064, E067; R1 §3 table, §5.3 and §1.1 (frankensim's mission is physics-driven geometry synthesis).
- **Inferential bridge.** Matching capability inventories against decision needs.
- **Assumptions.** DR's value ranking approximates the owner's E001 value weights.
- **Alternative/defeater check.**
  - (a) The kitchen precedent put flow modules inside frankensim core crates (`fs-mbd/src/kitchen_flow.rs`, R1 §3 and §4.4). So ops-layer code could land upstream if frankensim's owner widens its scope. That collides with the "Compose, do not enumerate" ratchet (E022) and the frankensim mission.
  - (b) Opportunities #4 (maintenance prioritization) and #8 (capital bottlenecks) do draw on degradation physics, so the layers are not fully disjoint.
- **Reversal condition.**
  - Reverses if frankensim gains DES, network or LP capability within the horizon.
  - Its materiality falls if the owner says E003 is satisfied by conventions plus upstream rail-materials and physics work.
- **Materiality.** High, both for compliance with E003 and for where the effort goes.
- **Uncertainty.** Low on the capability facts; medium on the value weighting.

### P00-B9 · question
- **Statement.** Do licence-admissible sources exist for the rail-material classes frankensim lacks, sufficient to pass all four delivery steps (E030) within the horizon? The classes are rail and wheel steels, fatigue/RCF/fracture data, ballast and subgrade. The evidence does not settle this.
- **Scope.** The materials-expansion strand of E003.
- **Evidence.**
  - E024 and E025: AREMA, AAR, EN and ASTM values are likely inadmissible to the public seed.
  - E030 step 3, and R1 §4.4 and §5.2 item 5: soil and aggregate data fail without a granular or porous constitutive consumer.
  - R5 §9: FRA eLibrary and ROSAP hold track-buckling and wheel/rail reports [V-S], but nobody checked their licence or whether property rows can be extracted.
- **Inferential bridge.** If no admissible source exists, the strand reduces to sealed private corpora (which need U05) or to sparse open-paper data.
- **Assumptions.** None beyond the cited facts.
- **Alternative/defeater check.** Mining physics did land upstream from public sources (E013: NBS, USGS and JANAF packs), so public-domain government sources can work for some classes.
- **Resolution condition.** A bounded census. For each missing class, list candidate public-domain or CC documents with:
  - a licence row;
  - extractable property rows with units and validity;
  - a named frankensim consumer and an independent reference.
- **Materiality.** Medium to high for the E003 strand; low for the ops core.
- **Uncertainty.** High. It has not been examined.

### P00-B10 · deductive
- **Statement.** U01 can be tested without a design partner. Free data constrains segment-level flows at several partly independent supports, so a flow-assignment model fitted on some supports can be scored on held-out others. The supports are:
  - crossing-point trains per day (Form 71, E082);
  - county-month train-miles (Form 55, E085);
  - a county gross-ton-mile proxy (NEI, E084);
  - state-level tonnage tiers (WSDOT FGTS, E094);
  - each Class I's distribution of track-miles across density classes A–E (R-1 Schedule 720, E087);
  - spot segment trains per day from EIS dockets (E095 [U]);
  - system totals (R-1 Schedule 755, E087);
  - yard dwell by named yard (EP 724, E086).
- **Scope.** The "truth signal" half of U01, for a public-data network twin.
- **Evidence.** The E-items above; R5:155 ("enough to interpolate segment-level train counts… cross-check against EP 724 and Form 55"); R5:166 (density classes); DR:416 (FAF tonnage cannot be shown to traverse a segment without waybill or modelled assignment with uncertainty).
- **Inferential bridge.** Several measurements at different supports of one latent flow field make held-out cross-validation possible. This is the public-lane analogue of mining's "reconciliation is the truth signal" (R2:52).
- **Assumptions.** The supports can be joined spatially and temporally: crossing snapping to NARN (DR:416) and milepost linear referencing (R5 §2).
- **Alternative/defeater check.**
  - All these sources are railroad-reported, or derived from railroad reports (NEI from confidential MGT). Shared-origin errors such as staleness (E082) or reporting conventions would go undetected.
  - Validation happens at the supports of the held-out sources (points, counties, states), never at true segment level.
  - WSDOT covers one state.
- **Resolution condition.** A held-out hindcast that reports error at each held-out support. U01 resolves negatively if errors at the decision-relevant support exceed the decision's flip margin.
- **Materiality.** High. It decides whether real-network claims beyond topology and system totals can leave `reality: no-claim` in early milestones.
- **Uncertainty.** Medium. It is constructible, but how large the errors will be is unknown.

### P00-B11 · deductive
- **Statement.** At continental scale, the only free bulk source of switch- and siding-level topology is OSM. Imagery digitization is public domain but manual (R5 §4).
  - A publicly used derivative database that merges OSM with NARN must be ODbL.
  - So whether track-level real-network worlds use OSM, and the identifier separation that goes with it, fixes the licence of public layers.
  - Because identifier freezes are expensive to reverse, that decision has to be made before the first OSM ingest.
- **Scope.** Licence segregation and identifiers for the real-network layers.
- **Evidence.** E083, E101; R5:118–120; MOR_CASE:57–60.
- **Inferential bridge.** Share-alike attaches to the derivative database. Separating identifiers keeps the NARN-only layers public domain (R5:120).
- **Assumptions.** Some track-level real-network layer will be published at some point.
- **Alternative/defeater check.** If no track-level real-network database is ever used publicly, the obligation shrinks to attribution on produced works. That legal nuance is [U] and needs counsel. Track-level gym worlds can also be synthetic and avoid OSM.
- **Reversal condition.** The owner decides that real-network track-level layers will never be published, or that all such layers are synthetic.
- **Materiality.** Medium to high (loss #4; expensive to reverse).
- **Uncertainty.** Low on the facts; medium on the legal reach.

### P00-B12 · observation
- **Statement.** E093's bullet "publishing rankings of vulnerable bridges or chokepoints" is broader than its source and is not a legal exclusion or an owner instruction.
  - The source, R5:389, is labelled "Ethical self-limit" by the survey agent.
  - It reads "do not publish combined analyses that rank vulnerable bridges or chokepoints **by hazmat exposure**".
  - Separately, three in-scope work streams naturally produce chokepoint rankings on real geometry:
    - capital bottleneck prioritization (E067 #8);
    - resilience under nonlinear congestion (E063);
    - perturbation and foil testing (E046).
- **Scope.** Publication controls for derived outputs.
- **Evidence.** MOR_CASE:273; R5:389; E046, E063, E067.
- **Inferential bridge.** If the self-limit is adopted, it must apply to outputs as well as inputs, and its scope (hazmat-specific or general) needs an owner decision.
- **Assumptions.** Some gym or analysis outputs on real geometry will be published.
- **Alternative/defeater check.** If outputs on real geometry stay private, the issue is limited to internal handling. NONE further identified after checking R5 §13 and MOR_CASE §4.
- **Reversal condition.** The owner adopts a specific scope, or declares no external publication of real-geometry analyses.
- **Materiality.** Medium (loss #4; external publication is expensive to reverse).
- **Uncertainty.** Low.

### P00-B13 · observation
- **Statement.** The licence rider (E047) contains its own resolution path.
  - It names an individual licensor (`asupersync/LICENSE:3`).
  - Any permission to a Restricted Party is void "absent the express prior written permission" of that licensor (`:24–27`).
  - "Use" includes "executing, benchmarking, testing… or incorporating… into any… evaluation harness" (`:34–38`).
  - Distributions of derivative works "must include this rider provision unmodified" (`:44`).
  - If the licensor is the decision owner (an inference I have not confirmed), U04 is within the owner's own authority, not an external constraint.
- **Scope.** U04, covering both owner-run and public or third-party use of a gym built on rider-licensed crates.
- **Evidence.** `~/projects/asupersync/LICENSE:3,18,24–27,34–38,44`; R4:18; E047.
- **Inferential bridge.**
  - The owner's own workflow already applies an Anthropic-model agent to rider-licensed material: this run reads asupersync files.
  - That suggests the owner does not treat commissioning such agents as barred.
  - It does not settle whether third parties, or a published gym, may use Anthropic or OpenAI agents. That turns on "for the benefit of" (`:18–21`).
- **Assumptions.** The licensor is the owner. Rider-licensed code reaches the railroad's Cargo graph, which follows from the asupersync mandate (E003).
- **Alternative/defeater check.** The legal reading of "acting… for the benefit of" and of what counts as a Derivative Work is outside my competence; it is a HYPOTHESIS for counsel. Other sibling crates may carry different licences; I checked only asupersync.
- **Reversal condition.** The owner issues written permission or a licence choice for franken_railroads, which resolves the question, or states that Anthropic and OpenAI agents are out of scope for the gym.
- **Materiality.** High for goal (b) if the intended agents include those vendors' models.
- **Uncertainty.** Medium (licensor identity and legal reach).

### P00-B14 · observation
- **Statement.** Under the asupersync 0.7.0 constraint and a one-package-id gate (E041), an MCP surface inside the same graph depends on an upstream bump or a process-boundary posture.
  - fastmcp_rust 0.14.0 pins asupersync `=0.6.2`. Its manifest notes that "a Cx from one asupersync version is not a Cx of another".
  - frankensearch pins `0.6.2`.
  - A robot-CLI agent surface does not depend on fastmcp: mining's GATE-ROBOT-01 is tested through `robot-docs`.
- **Scope.** The sequencing of goal (b)'s MCP surface.
- **Evidence.** `fastmcp_rust/Cargo.toml:43–44`; `frankensearch/Cargo.toml:72`; E041, E045; R2:467–475; R4 §1.4 item 10.
- **Inferential bridge.** Cargo links two copies, and their `Cx` types are incompatible.
- **Assumptions.** The railroad adopts mining's one-package-id gate.
- **Alternative/defeater check.** MCP can run as a separate process with its own pin (the "Subprocess" posture, R2:377–384). The pins may be bumped before the MCP milestone.
- **Reversal condition.** fastmcp_rust publishes a 0.7.x-compatible release.
- **Materiality.** Medium.
- **Uncertainty.** Low (verified today).

### P00-B15 · deductive
- **Statement.** E067's ranking and E068's 30/60/90 sequence are orderings of *sellable real-world products* by data access and deployment difficulty. DR was commissioned from an investor and product-builder perspective. These orderings constrain which **real-world claims** can be made before a design partner. They do not constrain which **gym capabilities** can be built: in synthetic sealed-truth worlds, dispatch, ETA and yard planning have no data dead end. Using them as the gym's milestone order would be a category transfer.
- **Scope.** How DR evidence bears on milestone order.
- **Evidence.** `deep_research_prompt.md:5`; DR:422, DR:455; E015, E046, E067, E068.
- **Inferential bridge.** DR's "should wait until a design partner" (DR:455) is about "operator-grade" products, meaning real-world performance claims.
- **Assumptions.** A synthetic gym counts as "checkable value" under the success criterion, since sealed-truth known-answer tests are checkable (R2:505).
- **Alternative/defeater check.**
  - E001 ties value to "these rail assets", which are real. A gym-only first milestone does not by itself satisfy E001.
  - Synthetic worlds whose topology and economics are not anchored to the public network may train policies with no transfer value. So gym realism still depends on U01 and P00-B10.
- **Reversal condition.** The owner states that early value must be real-world products, which makes DR's ordering directly applicable.
- **Materiality.** Medium to high for sequencing.
- **Uncertainty.** Medium.

### P00-B16 · question
- **Statement.** U02 is unbounded by evidence for the design that survives.
  - E102 bounds only the task-per-event design, which is already rejected (P00-B1, P00-B2).
  - Neither the case nor R1–R5 gives a per-event cost for a pure deterministic kernel, or event counts per simulated day by fidelity tier.
- **Scope.** Feasibility of continental worlds on the owner's compute: 36 cores, at load of about 200 on 2026-11-27 (MOR_CASE:52).
- **Evidence.** E042, E100–E102; DR:184 (about 1.63M revenue freight cars in Umler at Q4 2025); DR:418 (only the dispatch tier needs switch- and signal-level detail).
- **Inferential bridge.** A consistency check: 1.63×10⁶ cars × an assumed 1–10 events per car-day gives about 1.6×10⁶–1.6×10⁷ events, consistent with E102's assumed order of magnitude. Element counts differ by only about one order between the arc tier (E100) and the switch tier (E101).
- **Assumptions.** The events-per-car-day multiplier is an assumption.
- **Alternative/defeater check.** NONE_IDENTIFIED_AFTER_BOUNDED_CHECK for an existing pure-kernel benchmark. I searched R1 §3, R4 §1.4 and §2.1, and asupersync `README.md:1218–1239`.
- **Resolution condition.** A microbenchmark of a pure event kernel on a synthetic network sized to E100, for one simulated day at the strategic and dispatch tiers, run under `rch` per E007.
- **Materiality.** Medium. It decides whether continental dispatch-tier worlds are feasible, and whether parallel replications for training fit the owner's compute.
- **Uncertainty.** High.

### P00-B17 · deductive
- **Statement.** FA's known gaps bind only milestones that post FA books for multi-currency groups or for regulatory (USOA/R-1) accounting. The gaps are: no MXN, no cross-book consolidation or translation, no group depreciation, no leases. So U07 has little capacity to reverse early sequencing, but full capacity for any milestone that claims consolidated CPKC- or GMXT-like group books.
- **Scope.** The FA dependency in the sequencing.
- **Evidence.** E049, E050; R3 §3.1 (the pack must compute consolidated figures itself until `fa-76hy` and MXN land), §3.7 (one book per episode, daily or monthly summaries); R2:541 (mining's firewall has "None" for FA through M2); E014.
- **Inferential bridge.** Gym rewards can come from the simulator's own cost model, with FA summaries optional.
- **Assumptions.** Early milestones need no statutory-grade books.
- **Alternative/defeater check.** If the owner reads "manage entire railroad companies" (E002) to mean a book of record from M0, FA moves onto the critical path. Even then, R3 §3.1's pack-side workaround exists.
- **Reversal condition.** An early milestone requires consolidated multi-currency FA books.
- **Materiality.** Medium.
- **Uncertainty.** Low to medium.

### P00-B18 · question
- **Statement.** Answering §0 well under the success criterion ("a fresh implementation agent can start without asking the owner") needs owner answers to four questions, or fail-closed defaults with a named owner and deadline (mining practice, R2:522–526):
  - (1) U03, the real-world authority envelope, function by function;
  - (2) confirm or reorder the loss ranking and the scope exclusions (P00-B4);
  - (3) U04, rider permission for Anthropic and OpenAI agents and the terms of any public distribution (P00-B13);
  - (4) adopt or rescope the chokepoint self-limit (P00-B12).
- **Scope.** The owner-only decisions on the critical path for the expensive-to-reverse items.
- **Evidence.** MOR_CASE:13, 32–36 and 54–60; P00-B4, P00-B5, P00-B12, P00-B13.
- **Inferential bridge.** These are values or authority, not facts. No analysis can supply them, only the owner.
- **Assumptions.** None.
- **Alternative/defeater check.** The plan could freeze fail-closed defaults and proceed. That satisfies the success criterion only if the defaults are stated explicitly.
- **Resolution condition.** One owner message answering (1)–(4).
- **Materiality.** High.
- **Uncertainty.** Not applicable; the answers depend on owner choice.

---

## NULL OR BLOCKED RESULT

The result is not null. Four items are blocked on owner authority, not on evidence: U03, the loss ranking, U04 and the self-limit scope (P00-B18). The cheapest step that resolves all four is one owner reply.

Two evidence gaps have cheap, non-owner resolving steps:
- the materials-admissibility census (P00-B9);
- a pure-kernel microbenchmark (P00-B16).

A third, the U01 held-out hindcast (P00-B10), is testable without a partner but is larger work.

The E102 and §8 rationale correction (P00-B1, P00-B2) needs no further evidence; it is a direct read of the source table.
