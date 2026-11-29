# R1 integration log: integrator I6

- **Date:** 2026-11-27.
- **Review integrated:** `planning/rounds/R1_review_F.md`, items 1–15.
- **Scope:** Part V, Part VI, Part VII and Appendices B–I and K. Appendix A belongs to I1 (D1) and Appendix J to I2 (D3).
- **Files edited.** These are the only files I edited, all in place:
  - `planning/drafts/D9_partV_substrate.md`: §32–§38 plus the drafter notes.
  - `planning/drafts/D10a_partVI_appB_D_G.md`: §39–§42, App. B, D and G, plus the drafter notes.
  - `planning/drafts/D10b_partVII_appC_E_F_H_I_K.md`: §43–§45, App. C, E, F, H, I and K, plus the drafter notes.
- **Not edited:** `check_dag.py`, the spine, B8, MOR_FOLD_IN, INTEGRATION_DECISIONS and every other draft. No file was deleted.
- **Binding context:**
  - PLAN_SPINE;
  - B8;
  - MOR_FOLD_IN (MF-1…MF-18);
  - INTEGRATION_DECISIONS (ID-1…ID-49).
- **Method.** Edits were exact-once string replacements, made with Edit or with `scratchpad/i6_rep.py`. That script refuses a replacement whose old text does not occur exactly once. I deleted no section. Labels (FACT, DESIGN, HYPOTHESIS, TARGET, OPEN), anchors, ID scheme and heading format are unchanged.
- **New IDs and retired IDs.** No new gate, kill, PO or OPEN ID was minted. No retired ID was reused. GATE-KERN-9 already existed as an integrator-added gate in D10a.
- **Supporting files**, all in the scratchpad `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-railroads/111f2fd7-1af3-4a38-8bbd-563bd176667e/scratchpad/`:
  - helper scripts `i6_rep.py`, `i6_x12.py` and `i6_amended_rules.py`, the last read-only;
  - pairs files `p_d10a_*.txt`, `p_d9_mods.txt` and `p_d10b_*.txt`.

## 1. Review items

Decisions use three values: W = wholeheartedly agree, S = somewhat agree, D = disagree.

| Review | Item | Decision | What changed (file, section) | Reason |
|---|---|---|---|---|
| R1_review_F | 1 Gate receipts executable and scope-bound | W | **D10a §40.1:** rule 1 (eligibility by scope, vintage, jurisdiction, build and deployment; gate uses with trigger, consumer and required outcome; `NotRun`, `NotApplicable`, pre-specified exercised fallback; optional receipt leaves its claim unopened; new admission fixture through the exit evaluator and `frr doctor`); rule 4 (one check kind per measurement, stable check keys under the existing gate ID, explicit all-of/any-of); rule 7. **D10a §40.2:** `GateReceipt` gains `spec`, `check`, `scope`, `execution`, `evidence`, plus the `FallbackExercised`, `NotRun` and `NotApplicable` verdicts. **D10a §40.3:** GATE-PROGRAM-M3 binds follow-on spend to the evidence that earned it, each path under its own check key; gate-use notes on GATE-FA-3 and GATE-AUTH-4. **D10b:** §43.1 milestone doctrine (gate consumers, NotRun, optional receipts); BD-0050 runs the admission fixture | The review is correct that several rows combined kinds and that a failed record could silently satisfy a hard requirement. Splitting under check keys keeps every gate ID and result |
| R1_review_F | 2 Remove optional work from mandatory delivery paths | W | **D10b §44.2:** WP-33 drops WP-15; WP-54 drops WP-53; WP-62 waits only for WP-58; WP-53, WP-60 and WP-61 are labelled branch terminals. **D10b §44.1:** new DESIGN branch-terminal bullet. **D10b §44.4:** the single-sink and single-leaf rules are replaced by four rules (named branch-terminal sinks; feasibility fixture with no partner, no MXN and a pending Rail Mill result reaching M6 with all three qualifications withheld; multi-milestone checkpoint resolution; allowed bead leaves). **D10b §44.3:** regenerated (25 WPs, now called a "longest blocking chain", explicitly not a duration forecast; round-0 27-WP chain noted). **D10b §45.7:** regenerated with round-0 counts kept as history. **D10b beads:** BD-0068 drops 0030 and 0067, recording mirror and Test Track progress at their own checkpoints; BD-0242 drops 0241 and records its status; BD-0256 drops 0254 and 0255 and records their dispositions. **D10b §43.5, §43.10, §43.12:** M0 says Test Track is a parallel lane; M5 is split into main-ladder evidence and conditional gates; the GATE-FA-3 row is conditional. **D10b App H.1:** C-B6-01 row. KILL-AUTH-SHADOW 2028-05-31 kept (ID-49) | Spine §9 heads the main ladder "no partner, no sibling on the critical path" and lists Test Track v0 and Rail Mill tranche 1 as parallel lanes, so the round-0 edges contradicted the spine. The round-0 single-sink rule was D10b's own, not a binding rule. See §6 and §7 |
| R1_review_F | 3 Resolve the crate graph | W | **D9 §32:** `FxRate.evidence: ClaimRef` (opaque, resolved by Gauge under §8). **D9 §35.1:** new DESIGN paragraph registering the refinement of spine §8 (pure `frr-store`; native fsqlite driver in `frr-runtime` behind `native-store`; moves only via FD-SUITE-3 and GATE-SUITE-3). Crate map rows: `frr-flow` (new, ID-36); `frr-core::rng`, `::time`, `::refusal` (ID-31); kernel, micro, yard, plan, crew, harness, demand, gym and authz modules. **D9 §35.2:** World row (kernel → `plan::schema`, `plan::check`; plan never → kernel; `ReplayOracle` injected by the trusted composition; recon → flow); `check-deps` checks each supported build selection with feature unification, bound to the build receipt; new pure checker profile row. **D10b §44.5:** History plus DESIGN, pointing to §35.2 as authoritative; WP and bead text aligned | Cargo resolves features per invocation and unifies them, which is documented Cargo behaviour. A module listing cannot keep solver features out of a package's closure, so the check has to bind the actual build. The ClaimRef fix removes a substrate → Gauge inversion. The "must include frr-flow and frr-core::rng" instruction is met |
| R1_review_F | 4 Preserve EP 724 history; qualify successor series | S | **D10a §40.3:** GATE-SRC-EP724-ARCHIVE (inventory of obligations with explicit gaps and revisions), -XWALK (cell-level comparison with comparable, omitted and mismatched keys; no source-wide overlap pass), GATE-YC-EP724-XWALK alias. **D10b §43.4:** crosswalk cell-level bullet; inventory-of-obligations bullet keeping SRC-US-050–052's auction-bid, fuel-surcharge and PUWS roles outside the EP 724 overlap denominators; Demo and Dependencies rewritten so capture starts immediately. **D10b beads:** BD-0007 adopts the immediate start; BD-0011 files both the immutable inventory and the capture outcome. **D10b App I:** EP 787 row gains a verified FACT | **Somewhat:** BD-0007 keeps its formal dependency on BD-0001, because removing it would create a second bead root against §44.4's single-root rule. The intent (inventory capture does not wait for BD-0001 to close) is written into the acceptance text and §43.4. The App A and App J parts of this item belong to I1 and I2. EP 787 was verified against the Federal Register before being written as FACT |
| R1_review_F | 5 Durable publication, retry and fencing | W | **D9 §33.3 item 5** rewritten: re-authorize; resolve the in-scope idempotency record for (principal, compartment, session, verb, key) before fence and predecessor checks; fence and predecessor checks apply only to a new mutation; atomic publish; acknowledge after commit. **D9 §33.4:** new DESIGN (durable publication) paragraph: persistence on the tested backend, not read-back; inline small artifacts allowed; external blob durable before the head commit. **D10b:** BD-0044 and BD-0046 exercise the contract on the reference and native paths, with competing writers and lost acknowledgements; native durability cost is measured separately | A read-back hash does not prove persistence after power loss, and checking a stale predecessor before idempotency rejects a completed retry. Both are real defects |
| R1_review_F | 6 Bound sweep cancellation; remove ordered-result stalls | W | **D9 §33.3 item 4:** two cancellation clocks; jobs stay in Ballast's bounded queue until a permit exists; finalizer reserve; isolated process for non-cooperative tools. New HYPOTHESIS: out-of-order staging under a byte cap, admitted only if a skewed-batch measurement on the default ordered path shows idle workers. **D9 §33.5:** GATE-RT-1 (50 ms p99 default, T-KERN-17, a denominator over all requests); new GATE-RT-3. **D10a §40.3:** GATE-RT-1 mirrored (denominator; completion, drain and budget recorded separately; anchor kept as D9:370); GATE-RT-3 adopted | The ordered-window behaviour was verified at the pin, `asupersync@v0.7.0:src/cx/scope.rs:321–331`: "completed values waiting for an earlier input" count against the retained-work limit. Because the stall cost is unmeasured, the remedy is labelled HYPOTHESIS until measured, as the review itself asks |
| R1_review_F | 7 Red-first CI and mutation evidence | W | **D10a §39.4:** condition-3 row. **D10a §39.6:** kill validity (known-good control, demonstrated hit, expected failing assertion; compile-fail only through an exact diagnostic fixture); per-merge scope; determinism typing D0–D4 (D4 replays captured inputs; a missing second ISA leaves cross-ISA evidence unavailable). **D10a `MutationReceipt`** gains `baseline`, `activation` and `InvalidRun`. **D10a §39.9:** expected-red markers. **D10a §39.10:** oracle closure; a shared solver gives repeatability only. **D10a §40.3:** GATE-HARN-2, -4 and -5 rewritten. **D10b:** BD-0047 (expected-red markers), BD-0051 (`InvalidRun`), BD-0170 (`fsci-opt::milp` gives a reproducibility check, not optimality evidence) | Nonzero exits from compile failure or setup timeout are not mutation kills. The `fsci-opt` dual use was a real independence gap |
| R1_review_F | 8 Provider permissions and partner admission before data use | W | **D9 §37.3:** licence FACT rewritten per MF-12, with the rider text re-read at `asupersync@v0.7.0:LICENSE:12–44`. New DESIGN: check exact dependency, principal, executor, payload, use and scope at admission and before transfer; separate owner-use and third-party positions; `undecided` gives no permission; internal-only is a publication disposition; unauthorized route gets zero bytes. **D10a §42:** OD-01 default rewritten, with round-0 history noted. **D10a §40.3:** GATE-ARENA-4 timing (CLI and native at M1 via BD-0139; MCP and annex at their M2 admission via BD-0215). **D10b:** §43.14 OD-01 row; BD-0064, BD-0137 (zero bytes; the eligible reference agent keeps its full simulated company), BD-0250, BD-0251 (synthetic custody battery on the actual deployment is the pre-ingress GATE-SEC-1 evidence), BD-0252 (GATE-SEC-1 filed before partner bytes, distinct from witnessed dialect admission); §43.10 M6 makes GATE-SEC-2 a deployment precondition | "Undecided lanes run internally" conflated publication with execution and recipient. The text came from D8, not B8; B8 OD-01's default (provider as manifest field, segregated results, check at session start) is kept. BD-0251 keeps its explicit PO list instead of the reviewer's "PO-SEC-1…5" shorthand, because the check script parses explicit IDs and coverage would otherwise drop. That preserves the intent, so this counts as agree |
| R1_review_F | 9 Bounded traces replayable across producer classes | W | **D9 §32.6 / §36.3:** `DrawAddress` retired for `DrawKey` (ID-46); `DrawSource::u32_at` matches §15's `draw_u32`; packing bound to §15.10's layout with a railroad-specific known answer. **D9 §33.5:** MF-5 paragraph (bounded default, run manifest, selector, distinct digests for full and sampled traces; D4 replay from captured outputs); PO-RT-2 and PO-RT-3 expanded. **D9 §36.4:** PO-DET-4 adds packing-toggle and fork-new-entity fixtures; GATE-DET-REPLAY cites T-KERN-4. **D10a §39.11:** MF-5 DESIGN binding; C049's 0.7–5.4 TB kept as HYPOTHESIS; manifest fields. **D10b §45.2:** summary line adds run-manifest reference and sampled-projection replay digest; before and after anchors for stateful steps; new DESIGN (bounded diagnostics) with explicit expected exits, interruption record, no inferred pass, bounded sampler and full step denominator. **D10b:** BD-0172 bounded DP-batch sample and replay from the manifest; App E.13 DrawKey line | A full trace and its sample have different digests, so the old comparison could never pass honestly. The review's description of the Philox known-answer tests (they cover the block function, not addressing) is correct |
| R1_review_F | 10 Three-country screen executable decision contract | W | **D10a §40.3:** GATE-KERN-8 (T1 benchmark with event count, workload digest and allocation; the 72-minute projection only where the 2 µs floor was shown) and GATE-KERN-9 (T0 one-year study, T1 refinement trigger, per-layer coverage, scripted border custody fixture). **D10b §43.7:** exit gates add GATE-KERN-9 (delivery) and label GATE-KERN-8 as T1 performance; NS-2 v0 rewritten (decision-flip witness; separate geometry, rights, service and traffic denominators; §12 crossing and yard linkage denominators per ID-48/R001); new synthetic border witness bullet; new DESIGN bullet (boundary match is geometry evidence only; MF-16 Mexican overlap census at the M1 border check). **D10b §43.5:** workload-measured fallback. **D10b §44.2:** WP-37 deps add the WP-26 handoff contract and gates name both. **D10b:** WP-46 inventory includes GATE-KERN-9; BD-0191 (deps 0184, 0143), BD-0192, BD-0193; App H.1 §4.4 row | Keeps ID-33's two-level target. Separates delivery from performance. Adding WP-26 makes BD-0143's explicit edge legal under the ancestor rule |
| R1_review_F | 11 Coverage and prospective evidence contracts | W | **D10a §40.3:** GATE-GEN-COVERAGE (nominal 90% per D4 §14.6, empirical band 80–97%, one primary target per eligible world per regime; one discovery-only fix, then fresh confirmation); GATE-YC-PROSP-01 (M2 target; confirmation needs the registered dependence, minimum-information and missing or revision rules; scoped receipt counts). **D10b App E.13:** e-process stake bounds `−1/(1−p₀) ≤ λ_t ≤ 0` with filtration freeze; general stationary `n_eff`, with the exchangeable Form 71 formula as the special case and the 3.06 vs 14.36 example (derived); freeze rules; grouping of same-release yards. **D10b:** BD-0156 (forecast start, original vs restated target, dependence method frozen); BD-0190 (sealed copied-release fixture gaining zero information; distinct calibration and prospective slices) | Verified that D4 §14.6 states nominal 90%. Reviewer arithmetic re-derived: P(Bin(200, 0.8) ≥ 160) ≈ 54.2%; exchangeable n_eff ≈ 3.06; AR(1) n_eff ≈ 14.36. Round 0 had no stake bound, so a factor could go negative |
| R1_review_F | 12 Adaptive qualification and C3 repeated looks | W | **D10b App E.3:** procedure shares `DrawKey` for common exogenous opportunities, with pairing coverage and arm marginals; report gives the interval; single confirmatory look by default; preallocated or anytime-valid error if adaptive; round-0 stopping rule marked withdrawn; 39 pairs at ρ = 0.7 (`ceil(128·(1−ρ))`; D7:144's 38 noted as rounded down). **D10b App E.4:** uninformative-study EVSI check. **D10b App E.7:** atomic index persistence; no budget reset under a new `CampaignId`; cross-campaign selection registration; independent-retry vs repeated-use distinction (1 − 0.95⁵⁰⁰ > 0.99); 123/2,000 threshold kept; α = 0.05 labelled a DESIGN default per ID-49. **D10a §40.3:** GATE-ARENA-1 separate mutants. **D10b:** BD-0140 | Arithmetic verified: 128 × 0.3 = 38.4, so 39 pairs; 128 × 0.1 = 12.8, so 13; 1 − 0.95⁵⁰⁰ > 0.99. The SE-vs-distance rule is not a valid sequential procedure |
| R1_review_F | 13 Capital bundle search and missed enabling sets | W | **D10b App E.5:** incremental-value normalization; forced bundles with removal witnesses; size ≤ 5 is a discovery budget, not a completeness claim, so the search returns a certificate, an omitted-value bound or `Unresolved`; pruning on absolute normalized interaction; bundles co-located or explicitly linked; MIP membership `u_j = Σ_{p∋j} x_{k,p}`, `y_B ≤ u_j`, `y_B ≥ Σ u_j − (|B|−1)`; whole-portfolio verification; new Witnesses bullet (three-link GB-CAP-2 kept, six-link enabling path added). **D10b:** BD-0201; App H.2.1 R006 row | The six-improvement counterexample is valid, and B8 requires `Unresolved` where higher-order coverage is weak. The round-0 `y_B ≤ x` was ambiguous |
| R1_review_F | 14 Cross-border rail semantics and source coverage | S | **D9 §38.2:** FACT for the X12 transaction-set titles (214, 322, 404, 417, 418; checked 2026-11-27, with URL) while mappings stay HYPOTHESIS; 418 row holds custody and accounting until handoff evidence; 214 row notes deployment and revision. **D10b App E.13:** US HOS clauses rewritten as FACT from 49 U.S.C. §21103 (re-read 2026-11-27): the A1 counter content; consecutive-hour predicates; A4 consecutive-day rules with conditions; (b)(4) deadhead to vs from; C1 limited to post-12-hour limbo with C2 exceptions and C3 reporting; C4; D; E. Canadian Duty and Rest Period Rules cited as FACT (checked 2026-11-27). Mexico per ID-10 | **Somewhat:** only the D9 §38 and App E.13 parts are mine. The App A glossary fix (deadheading), the *derecho de paso* / *derecho de arrastre* row and the App J SRC-US-011 rename belong to I1 and I2. The CTA §127 interswitching and LRSF definitions are not used in my files, so I did not verify them. Everything I did write as FACT was verified first |
| R1_review_F | 15 Binding rulings on remaining stale registers | W | **D10a §40.6:** row 18 replaced (settled by ID-42). **D10a §42:** OPEN-KERN-9 (apply and verify the mapping, with paired stale-belief and backward-fork cases); OPEN-FA-2 rewritten to the MF-7 measured question (BD-0209); G14 updated. **D10a App B.6:** heading "Refusal-code renumbering (ID-42, ID-30; adopted by §31 as the registry owner)"; RC-840 row says "ID-42 governs"; family-ruling paragraph keeps the ID-16 history. **D10a §40.3:** GATE-CAB-3 (single §31 registry; RC-608 and RC-610 paired); §39.12 and the drafter notes say HARN is adopted by ID-43. **D10b App E.1:** RC-610, and the D8:96 defect cites ID-47. **D10b:** BD-0018 covers both codes; BD-0106 expects RC-610; §43.5 M0 cites ID-42 instead of ID-16; App K.1 covers ID-1…ID-49 with supersessions and the exercising sections. **D10a §41 F6:** cites B8 §4 for the under-ambition corrections (round 0 cited §3). **D9:** T-001 → T-KERN-1, T-004 → T-KERN-4 (ID-23) | All of these are direct applications of binding rulings. The B8 §4 cite was checked against B8's headings (§3 is the disagreement register, §4 the under-ambition corrections) |

**Counts:** 13 wholeheartedly agree, 2 somewhat agree (items 4 and 14), 0 disagree.

## 2. D10a §40.6 "Cross-draft consistency findings": rows that target my files

| Row | Target | Fix |
|---|---|---|
| 7 | Host core assumption (ID-44) | **R1 note.** Fixed in D10a §40.1 rule 8 and in D9 §35.4's new A-SUITE-3 HYPOTHESIS row ("36 physical cores, heavily shared (load ~200 on 2026-11-27)"; core-seconds; never dedicated cores). GATE-NET-BUILD and GATE-GYM-5 are restated in core-seconds on a scheduled allocation. The D1, D3, D5 and D8 parts stay with their owners |
| 8 | D9:252, H-004 | **R1 note.** D9 §33.1 row now gives the MF-3 reasons (causal order, D0, replay), limits the cost refutation to the task tier and adds the fiber figure (2.7–6.9 s per 10⁷); new §33.2 MF-3 paragraph |
| 17 | Kernel and Cab refusal-code collisions | **R1 note.** App B.6 is adopted by §31 under ID-42. GATE-CAB-3, BD-0018, BD-0106 and App E.1 all use RC-610 for fork-before-frontier and RC-608 for stale belief revision |
| 18 | ID-16 vs D8 families | **Replaced:** settled by ID-42. B.6 family-ruling paragraph, OPEN-KERN-9 and G14 updated |
| 19 | D9:705, PO-DET-4 vs PO-KERN-11 | **R1 note.** D9 §36.4 PO-DET-4 "amends PO-KERN-11, which carries B2 PO-RNG-01", with packing-toggle and fork-new-entity fixtures |
| 23 | D9:370 GATE-RT-1 | **R1 note.** D9 §33.5 and the D10a register row give the 50 ms p99 default, T-KERN-17 and the all-requests denominator. The anchor scheme keeps "D9:370" |
| 27 | KILL-AUTH-SHADOW date | **R1 note.** ID-49 keeps 2028-05-31 as a DESIGN default (D10b §43.11–§43.12, BD-0242). The register row is labelled likewise |
| 29 | Bare T-001 and T-004 | **R1 note.** D9 OPEN-RT-2 cites T-KERN-1 and GATE-DET-REPLAY cites T-KERN-4. The D3–D8 parts stay with their owners |
| 30 | AREA list and HARN | **R1 note.** Adopted by ID-43 (§39.12, §40.5 row 26, drafter notes) |
| 33 | D5 §15 / D9 §33 MF-5 | **R1 note.** D9 §33.5 is landed (ID-48 owner for §33). §15's part stays with the §15 integrator |

Rows 1–6, 9–16, 20–22, 24–26, 28, 31 and 32 target D1–D8 or the spine only, so I left them.

## 3. D10b App H.2.3 "Conflicts to fix": rows that target my files

| Row | Target | Fix |
|---|---|---|
| 14 | D9:252 | **R1: fixed** in D9 §33.1, plus a new MF-3 paragraph in §33.2 |
| 19 | D9:378 (and D8:497) | **R1:** the D9 part is fixed. The D8 part stays with its owner |
| 30 | D9 §35 `frr-flow` (ID-36) | **R1: fixed** in D9 §35.1 and §35.2 |
| 32 | D9 `frr-core::rng` and module splits (ID-31) | **R1: fixed** in D9 §35.1 |
| 41 | Spine §8 `frr-store` vs D9 | **R1: fixed.** New registered-refinement paragraph in D9 §35.1. The spine is not edited |
| 42 | `ReplayOracle` cycle | **R1: fixed** in D9 §35.2 (World row and pure checker profile). §44.5 points to §35.2 |
| 46 | `DrawKey` vs `DrawAddress` (ID-46) | **R1: fixed** in D9 (§32.6 sketch, §36.3 `u32_at`, packing bound to §15.10) and in E.13 |
| 49 | KILL-AUTH-SHADOW date (ID-49) | **R1:** kept as a DESIGN default in §43.11 and §43.12 |
| 50 | B8 "FD-FSIM-RAIL-xx" | **R1:** Appendix F carries FD-FSIM-RAIL-13. B8 is binding and is not edited |
| 51 | Campaign α (ID-49) | **R1:** E.7 labels α = 0.05 a DESIGN default. §28 confirms |
| 52 | MOR_CASE "~445" | **R1:** Appendix I records DR:443. The source file is not edited |

Rows 1–13, 15–18, 20–29, 31, 33–40 and 43–45, 47–48 target D1–D8. Their fixes stay with those owners. App H.1's §4.4 and C-B6-01 rows were also updated (items 2 and 10).

## 4. MOR items assigned by ID-48

- **MF-5 → §15 and §33.** The §33 part is landed in D9 §33.5: bounded-tracing default, run manifest, selector, digests, D4 replay and GATE-RT-3. It also landed in D10a §39.11, D10b §45.2 and BD-0172. H.2.2 marks MF-5 as landed for §33 and §39. §15's part stays with the §15 integrator.
- **R001 → §12, R006 → §25, R008/MF-15 → §11 plus the §31 registry, R009 → §28.** None of these sections is mine. App H.2.1 now names each owner, replacing the round-0 "Gap … proposed for" text, and notes that the content belongs to that section's integration. For R006, BD-0201 and App E.5 carry the six-link witness and the cross-cluster bundle, which fall within my scope. D10b K drafter note 8 records that item 5 of the round-0 drafter notes is superseded by ID-48.

## 5. Binding-decision fixes no reviewer raised

- **ID-40 ("reconcile" only for partner records and bookkeeping).**
  - D9 §32: "must sum exactly to a rounded control total", replacing the reconcile wording.
  - D10a GATE-CAB-3: "single §31 registry", replacing "reconciled registry".
  - D10a App B.6: retitled as a renumbering table, with a note citing ID-40.
  - I swept the remaining uses in all three files. Each is case (a), case (b), a quoted round-0 or source label kept as history, or the claim-type name.
- **ID-42:** D10b §43.5 said "frr-core::refusal (CF-07, ID-16)". It now says D8's families per ID-42, which supersedes ID-16.
- **ID-49:** labelled in E.7, §43.11, §43.12, BD-0242, the D10a KILL-AUTH-SHADOW register row and §40.6 row 27.
- **ID-47:** the App E.1 defect line cites it.
- **ID-23 and ID-46:** fixed in D9, as described under items 9 and 15.
- **Typo:** the "FrankenRailroads" typo in D9 is fixed.

## 6. DAG check

Command:
```
python3 -I .../scratchpad/d10b/check_dag.py drafts/D10b_partVII_appC_E_F_H_I_K.md PLAN_SPINE.md drafts/_ID_INDEX.md
```
I ran it from `planning/` after the last dependency edit, and again after the final acceptance-text edits.

**Result after the review-F edits: FAIL (2)** (see §9 for the final run after ID-52, the I2 hand-offs and ID-53: FAIL (10), all expected). Both failures are the intended effect of item 2. The script still encodes D10b's round-0 single-sink and single-leaf rules, and I did not edit it because it is outside my ownership list.

| Check | Result |
|---|---|
| WPs | 65 packages, 194 edges (round 0: 197), root WP-01 only, no cycle, unreachable 0. Sinks are WP-53, WP-60, WP-61 and WP-65. **FAIL (round-0 rule):** "WPs with no successor other than the sink WP-65: [53, 60, 61]" |
| WP longest chain | 25: 01 → 03 → 04 → 06 → 07 → 08 → 15 → 18 → 19 → 22 → 24 → 25 → 32 → 34 → 35 → 37 → 46 → 47 → 54 → 55 → 57 → 58 → 62 → 63 → 65 (round 0: 27) |
| Ownership | 60 of 60 required crates and modules have exactly one owner |
| Beads | 266 beads, 456 edges (round 0: 461), root BD-0001 only, no cycle, ancestor rule holds. **FAIL (round-0 rule):** leaves are BD-0241, BD-0254, BD-0255 and BD-0263 |
| Longest bead chain | 47 (round 0: 50) |
| PO coverage | 249 POs with a DEF row; all 249 are named by a test bead |
| Warnings | PO-NET-16 has no DEF row (unchanged from round 0, D3's ID). GATE-KERN-9 is not in `_ID_INDEX.md`, because it is D10a's integrator-added gate and the index predates it |

**Amended §44.4 rules.** `scratchpad/i6_amended_rules.py` is new and read-only. **Result: PASS.**
- The only WP sinks are WP-53, WP-60, WP-61 and WP-65.
- The only bead leaves are BD-0241, BD-0254, BD-0255 and BD-0263.
- No main-ladder exit WP (33, 34, 46, 54, 58, 62, 65) has an ancestor among WP-45, -53, -59, -60 or -61.
- No exit bead (BD-0068, -0176, -0224, -0242, -0249, -0256, -0263) has an ancestor in those WPs.
- 31 WP edges have no direct bead edge and are satisfied transitively.
  - 13 of them start at a multi-milestone WP: 04→22, 06→59, 08→29, 08→37, 09→51, 09→59, 11→42, 15→44, 15→53, 16→35, 25→38, 25→47 and 26→48.
  - D10b's drafter notes flag these 13 for `xtask plan-check`, which must name the checkpoint bead or artifact for each.

§44.3, §45.7 and the D10b drafter notes (item 8; round-0 item 1 is now marked "Result (round 0)") were regenerated from these runs.

## 7. Proposed changes to binding decisions

No binding decision was reversed. Three points for the operator:

1. **Spine §9 M5 wording (interpretation, not a reversal).**
   - The tension: the main-ladder header says "no partner, no sibling on the critical path", but the M5 main-ladder entry lists "R3 recommend with a partner; FA certification incl. MXN when FA supports it".
   - What I did: D10b follows the header and §43.10's existing no-partner clause. M5 has main-ladder evidence and conditional gates (GATE-AUTH-4, GATE-FA-3), and BD-0256 records their dispositions.
   - **Proposed:** the spine owner rewords the M5 entry so that both items read as conditional.
2. **The round-0 D10b graph rules were D10b's own.** "Single sink WP-65" and "only leaf BD-0263" are not in the spine, B8 or any ID ruling.
   - What I did: they are replaced in §44.4. `check_dag.py` still encodes them.
   - **Proposed:** the script's owner adopts the four §44.4 rules (a drop-in reference is `i6_amended_rules.py`).
3. **OD-01 (B8 §6).** B8's default is kept: provider as a manifest field, results segregated, licence positions checked at session start. The round-0 "undecided lanes run internally" came from D8, not B8, so making `undecided` refuse is not a binding change. It is recorded here because it changes the round-0 default text in §42 and §43.14.

## 8. What I could and could not verify

**Verified before writing FACT:**
- **X12 transaction-set titles:** x12.org catalog, 2026-11-27.
- **49 U.S.C. §21103:** Cornell LII, 2026-11-27. The uscode.house.gov URL returned 404.
- **Transport Canada Duty and Rest Period Rules:** 2026-11-27.
- **EP 787 final rule:** Federal Register 2026-05-08, effective 2026-06-07, initial reporting 2026-07-08. OETA is system level; spot-and-pull is reported at system and division level.
- **asupersync, at the v0.7.0 tag:**
  - `map_reduce` retained-work window: `src/cx/scope.rs:321–331`;
  - licence rider: `LICENSE:12–44`.
- **D4 §14.6** states nominal 90% coverage.
- **Gate timing:** MCP and annex admission at M2 (WP-42, BD-0215); GATE-ARENA-4's CLI part closes at BD-0139.
- **SRC-US-050–052 roles** in D3.
- **Reviewer arithmetic:** 54.2%, 3.06, 14.36, > 99%, 39 and 13.

**Not verified, and therefore not stated as FACT:**
- The STB notice's statement of a missed reporting period after a carrier outage (item 4). I used it only as motivation; no text cites it.
- Canada Transportation Act §127 interswitching and the Mexican LRSF *derecho de paso* / *derecho de arrastre* definitions (item 14). These are not used in my files and belong to App A, §12 and §24.
- The reviewer's reading of the fsqlite and fastmcp manifests (item 3). I did not re-open them, and the §35.1 refinement does not depend on them, because it was already D9's design (H.2.3 row 41).
- The RFN file-level qualification (item 14). Not touched.

**Known drift:**
- D10a's register anchors (for example "D9:370") are round-0 line numbers. D9 grew in round 1, so they no longer point at the current lines.
- §40 notes this. A regenerated anchor index is needed once all round-1 integrations land.

## 9. ID-52 (coordinator relay, ruled during round 1)

ID-52 adds `frr-plan-solve` to spine §8 (P2) and amends ID-28 item 2 (P1, the limbo-cap reading).

| File | Section | Change |
|---|---|---|
| D9 | §35.1 crate map | `frr-plan` row is now solver-free: `::schema` (plan types, `ReplayOracle`) and `::check` (integer feasibility checker); 12k; no `solve` feature. New `frr-plan-solve` row: blocking, train plan, car trip plans, empty distribution and locomotive engines plus `::dispatch` (`RollingMip`) and `::decomp`; depends on `frr-plan` and `fsci-opt` (behind `suite-solvers`); never a dependency of `frr-kernel`; 15k (both caps from the amended spine). The doctrine paragraph records the round-1 single-package version as history |
| D9 | §35.2 | World row lists `plan-solve` and its edges (`plan-solve` → `plan`, crew contracts, `maxplus`, `fsci-opt`); `kernel` → solver-free `plan` only; `ReplayOracle` injected into `plan-solve::decomp`. The ban list adds any path from `kernel` to `plan-solve` or `fsci-opt`. The former "Pure checker profile" row becomes "Pure checker profile and kernel closure (ID-52)": a **package-level dependency-closure check** over every supported selection, including any combined build, that `frr-kernel` reaches neither `frr-plan-solve` nor `fsci-opt`. Planted kernel → plan-solve, plan → fsci-opt, plan → kernel and co-selected-feature cases must each fail (BD-0095) |
| D9 | §35.3 | `suite-solvers` lives on `frr-plan-solve` only, never in `frr-kernel`'s closure |
| D9 | §34.2 frankenscipy row, §34.3 solver DESIGN | Trip Plan consumes `fsci-opt` only from `frr-plan-solve` |
| D9 | Drafter notes | ID-52 line |
| D10b | §44.1 ownership DESIGN | Names `frr-plan-solve` as a spine §8 crate. WP-18 owns both Trip Plan packages; WP-43 owns `frr-plan-solve::decomp` |
| D10b | §44.2 | WP-18 owned column: "`frr-plan` (`::schema`, `::check`), `frr-plan-solve` (`::dispatch`)", plus the closure check. WP-43: `frr-plan-solve::decomp`. WP-57 extends `frr-plan-solve::decomp`. **No dependency changed** |
| D10b | §43.6, §43.7 | M1 domain-leaf bullet and the M2 decomposition bullet use the new package names |
| D10b | §44.5 | ID-52 rationale (feature unification; a package boundary is enforceable, a feature flag is not), the closure check and the edge statement |
| D10b | §45 beads | BD-0095 title and acceptance gain the closure rule in `xtask check-deps`. BD-0097 builds the engines in `frr-plan-solve` and keeps the closure check green in the combined build. BD-0002 plants a kernel → `frr-plan-solve` edge. BD-0216 uses `frr-plan-solve::decomp`. App C I-09 is renamed accordingly |
| D10b | H.2.3 rows 32 and 42, App K.1, drafter notes | ID-52 recorded |
| D10b | App E.13 | C1 keeps the statute text. A new DESIGN default (ID-52, amending ID-28 item 2) follows FRA's interpretation (77 FR 12408 §V.D.1, effective 2012-05-29): limbo counts toward the 30 h cap once it falls more than 12 h after the duty tour starts, net of interim release. The literal reading is a labelled sensitivity and a planted verifier defect. ID-28 item 1 is unchanged |
| D10b | BD-0094 | Limbo cases use the ID-52 default, with the literal reading as a sensitivity and a planted verifier defect (Proves list unchanged) |
| D10a | §42 OPEN-CREW-5 | The limbo reading is settled by ID-52 (default and sensitivity stated). The §21101(5) yard-role question stays open |

I also checked the D10a register and the D10b H.2 tables for the old limbo reading. Neither stated it outside OPEN-CREW-5. GB-CREW-3's "after 12 h" is consistent with the FRA reading and is unchanged.

**Check results:**
- **Ownership** (one owner per crate, `scratchpad/i6_amended_rules.py` with ID-52 names): 60 required, 47 spine §8 crates. None missing, none multi-owned. `frr-plan-solve` is owned by WP-18 and `::decomp` by WP-43.
- **`check_dag.py`:** see §12.

## 10. I2 hand-offs

| # | Hand-off | Change |
|---|---|---|
| 1 | §40.3.4 coverage level | GATE-GEN-COVERAGE already said nominal 90% (item 11). It now also matches D4 §14.6 word for word: a design choice frozen before scoring, an inclusive 80–97% band, ≥ 200 distinct worlds with declared independent clustering, and the required issuance and decision usefulness at each registered identifiable scope. No other §40.3.4 row states a coverage level for this gate (GATE-YC-SYN-01's nominal 80% is Yard Check's separate diagnostic) |
| 2 | App B.5 test crosswalk | Added rows, with definitions and "was" provenance from D3 and D4 checked against the B1 and B4 test tables: T-NET-1 (B1 T-001 release-lineage harvest), T-NET-3 (B1 T-003 licence firewall), T-YC-2 (B4 T-002 R-1 posted-identity parity), T-YC-3 (T-003 NEI inversion), T-YC-4 (T-004 leave-one-state-out), T-YC-5 (T-005 Test Track sealed synthetic), T-YC-6 (T-006 EIS anchors), T-YC-7 (T-007 WSDOT tier), T-YC-8 (T-008 prospective scoring) and T-YC-10 (T-010 regulatory-rule contradiction, done), each with the gates that use it |
| 3 | §43.5 renderer and model | The Test Track v0 bullet now says §14 owns the forward observation renderer (`ObservationOperator`) and §21 owns the inverse `ObservationModel` (WP-29), as two separate dependencies. Round 0's "(owned by §21)" is noted. BD-0065 and App E.6 setup are aligned |
| 4 | D9 §35 `frr-flow` | It was already registered (ID-36, no asupersync). The row now states it explicitly: pure model crate, no `frr-runtime` or other shell edge, consumes frozen inputs and returns ensembles to its caller |
| 5 | New I2 IDs | **POs.** D10a GATE-SRC-FREEZE cites PO-SRC-10…12, `RefusalBasis`, `Interpretation` and `AdmissionReceipt`. GATE-SRC-MIRROR cites PO-SRC-11 frozen-reader receipts. GATE-NET-PT cites PO-NET-18 linkage denominators. D10b test beads name the new POs: BD-0029 (PO-SRC-10, -12), BD-0073 (PO-SRC-11) and BD-0041 (PO-NET-17, -18). H.2.1 R001 and R008 and H.2.2 MF-2 record that I2 landed them. **Sources.** My files hold no source register. D10a OPEN-SRC-6 now notes SRC-CA-019, SRC-MX-009 and SRC-MX-010. **KILL-GEN-2.** The D10a row is now an alias pointing at D4 §14.9 (D4:500) with D4's trigger and consequence. §40.5's "added by integrator" kills drop from 3 to 2, and §40.6 row 22 and the drafter notes are updated. **Fit levels.** F0–F3 became YF0–YF3 under ID-53 (see §11). My files had no bare fit-level tokens. H.2.3 row 8 and §40.6 row 3 now note the rename |
| — | Spine §9 M0 wording | D10b §43.5 Roadbed bullet and the §43.12 placement row quote "R-1 702/700 mileage parity" (ID-40), with round 0's "reconciled to R-1" kept as history. H.2.3 row 10 records that the spine is fixed. The other M0 text already said parity |

## 11. ID-53 (coordinator relay)

- **D10a §41.**
  - Pre-mortem paths F1–F14 are renamed PM-1…PM-14 everywhere in D10a: 38 tokens across the §41 table rows, RISK-01…18 "(Fn)" references, §39.9 (PM-13), the GATE-SRC-EP724-ARCHIVE consequence (§41 PM-12), the header note and the drafter notes.
  - The single "was F1…F14 until ID-53" note is in the §41 table header.
  - The source note now says that PM-n are failure paths, F-nn are gym foils and YF0–YF3 are Yard Check fit levels.
- **P02 labels kept.** The MOR raw pass's own labels "P02-F15" and "P02 F5" (cited by B8, the spine and D4) are kept verbatim, because they name the external pass, not this plan's paths.
- **No other bare F-number tokens.** The coordinator's 13 bare F0–F3 tokens were all failure paths (F1, F2, F3 and the F1–F14 ranges). No Yard Check fit-level token occurs in D10a, D10b or D9. D10b and D9 have no bare F-number IDs. Foils F-nn and fixture IDs such as F-LIN-1 and F-ID-1 are unchanged.
- **App K.1** lists ID-1…ID-53 with ID-53's three prefixes.

**Other rulings applied in the same pass:**
- **ID-50 (OD-01 fails closed).** Cited in D9 §37.3, D10a §42 OD-01 and D10b §43.14. My item-8 edits already implemented it.
- **ID-51 (NONGOAL-01).** Not in my sections.

## 12. Final check runs (after ID-52, the I2 hand-offs and ID-53)

**`check_dag.py` (round-0 rules, unchanged script): FAIL (10).** Every failure comes from rules or inputs that predate round 1:

| Count | Failure | Why it is expected |
|---|---|---|
| 2 | WP-53, -60 and -61 have no successor; BD-0241, -0254 and -0255 are leaves | Item 2's branch terminals (§44.4) |
| 3 | No owning WP for `frr-plan::solve`, `::dispatch`, `::decomp` | The script hardcodes the pre-ID-52 module names. Under ID-52 they are `frr-plan-solve` (WP-18), `frr-plan-solve::dispatch` (WP-18) and `frr-plan-solve::decomp` (WP-43) |
| 5 | PO-SRC-10, -11, -12 and PO-NET-17, -18 are not in `_ID_INDEX.md` | D3 defines them in round 1 (I2). The index predates that and needs regenerating |

Unchanged results:
- 65 WPs, 194 edges, root WP-01, no cycle, all reachable;
- 266 beads, 456 edges, root BD-0001, no cycle, ancestor rule holds;
- 249 of 249 indexed POs proved; 255 distinct POs named in total;
- warnings unchanged (PO-NET-16 has no DEF row; GATE-KERN-9 is not in the index).

**`i6_amended_rules.py` (amended §44.4 rules plus ID-52 ownership): PASS.**

D10b §45.7 and the D10b drafter notes record both results.

**Proposed follow-ups for the operator.** These are not binding changes.
1. Update `check_dag.py`'s hardcoded required-module list to the ID-52 names, and its sink and leaf rules to §44.4.
2. Regenerate `_ID_INDEX.md` to include I2's new POs and source IDs, GATE-KERN-9 and a DEF row for PO-NET-16.

**Not verified.** I could not open 77 FR 12408 (federalregister.gov redirected to a bot check, and the govinfo URL I tried was wrong). The FRA limbo reading is therefore written as a DESIGN default citing ID-52, not as my own FACT.
