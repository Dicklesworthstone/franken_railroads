# Polish round 2 — scope M3-b (WP-39, WP-43, WP-49, WP-50, WP-52, WP-53, WP-54 at M3)

Actor `polish-r2-M3-b`. 61 issues, 9 untouched by round 1 (BD-0237.1–.6, BD-0287, BD-0287.2, BD-0304). All 9 now meet the round-1 standard. After every batch, `br dep cycles` found no cycles and `check_tracker.py --from-db` reported 0 errors and 0 warnings. The final run checked 1,062 issues.

**Totals:** 28 existing descriptions revised; 2 children created; 5 edges added (4 of my own, plus 1 under operator ruling OR2-03); 4 comments (2 of them under OR2-03); 2 child acceptance fields corrected (OR1-22), and BD-0233.4's title and acceptance re-set under OR2-03. No plan-seed title or acceptance field was touched, and no epistemic label was upgraded.

## Operator ruling OR2-03 (applied after the first pass)

M2-b's BD-0203.5 (frr-bf5.1.5, M2) is now the single owner of KILL-REG-1's state. That covers:
- the state itself, derived from the CV-10 fired events and later passing-audit records, never a stored flag;
- the 30-day bound. "Window" means the §26.3 current-use verification window (90 days, or 30 for a fired jurisdiction); the audit cadence stays quarterly;
- the M2 guard;
- the read interface `frr-econ::kill_reg_1::jurisdiction_standing(j, as_of, records) -> JurisdictionStanding`, with records from `load_records(root)`. Its fields are `jurisdiction`, `as_of`, `suspended`, `current_use_bound_days`, `fired_event` and `lifting_audit`, the last two as `RecordRef` (a path and a digest). The names are HYPOTHESIS.

I read the interface names from BD-0203.5 in br, updated 09:33:09 UTC, before writing anything that names them.

| Key | ID | What changed |
|---|---|---|
| BD-0233.4 | frr-0bv.1.4 | **Re-scoped as the M3 extension.** Full rewrite, new title and new acceptance (all are child fields). The `JurisdictionStanding` series and the `audit_window_days` reading are dropped. `JurisdictionStanding`, `RecordRef` and `KillReg1Records` are now imported from BD-0203.5, and the child defines no type or state of its own. One guard function (name HYPOTHESIS) calls `jurisdiction_standing` on public `frr regime show`, `frr regime branch` and the regulatory parts of `frr econ cost`. Each output path reaches exactly one guard: paths that render through BD-0203.1 keep BD-0203.5's guard. The refusal is BD-0203.5's. Current-use citations honour `current_use_bound_days` (code 258). BD-0233.1's passing `m3-quarterly-audit` record lifts the suspension, read through BD-0203.5. 10 tests, adding `one_guard_per_path`, `no_second_state` and `same_refusal_as_m2`, with pooled-guard, fixed-90-day, missing-guard, double-guard and own-flag mutants |
| BD-0233.3 | frr-0bv.1.3 | E2E rebuilt to **22 steps**. Step 6 reads the fired event's `jurisdictions` list, which replaces the old standing-rows artifact. Step 7 is `frr regime show` on CA's status (BD-0203.5's status). Step 12 checks the 30-day bound on an M3 path (code 258). Step 14 reads BD-0233.1's passing record as the lift evidence. The `no_lift` mutant becomes `stale_cache`. **Acceptance corrected again** (OR1-22) |
| BD-0233 | frr-0bv.1 | The child bullet, the KILL-REG-1 bullet (OR2-03's reading), the event's `jurisdictions` list, test 5 (now `fired_kill_has_event_for_state`), the acceptance checklist line, the PO line and the dependency on BD-0203.5 through BD-0233.4 |
| BD-0233.1 | frr-0bv.1.1 | Item 3: the event carries a `jurisdictions` list, which BD-0203.5 reads; this child writes no state. Its record is the M3 lift evidence: `evidence_links` cite the T-ECON-11 `AuditReceipt` by digest, the shape BD-0203.5's reader recomputes from. Test 1 revised. New test 12, `passing_record_lifts_through_bd0203_5`. **Acceptance corrected again** |
| BD-0242, WP-50, WP-54 | frr-s6k.1, frr-0bv, frr-s6k | KILL-REG-1 references now point at BD-0203.5's state rather than "BD-0233.4's executor rows". BD-0242's test 22 now checks the event and `jurisdiction_standing` |

**Edge (OR2-03):** BD-0233.4 (frr-0bv.1.4) → BD-0203.5 (frr-bf5.1.5), [contract], metadata `{"plan":"polish round 2 (operator ruling)","ruling":"OR2-03",…}`. It runs M3 → M2 and creates no cycle; BD-0203.5 reaches no BD-0233 issue.

**Stale edge text (proposal 13).** The why-text of my earlier edge BD-0233.1 → BD-0233.4 still says the audit "applies the consequence through the executor". The edge itself still holds, because the M3 guards must be in force before the audit can fire. Only its metadata is out of date, and I may not remove or re-add edges.

**Scratch (ruling OR2-02).** I made `scratchpad/M3-b/` and the root `scratchpad/scan.py` before OR2-02 arrived. They stay where they are, because the binding rules forbid moving or deleting files. Everything written after the ruling goes in `scratchpad/r2-M3-b/`. I overwrote no file I did not create.

## Two real gaps found

1. **Nobody authored the Canadian duty-and-rest rows.** Several beads cite "D7 §26.9's `LawVersion` rows" (SRC-CA-022) and the two DESIGN reading rows (`BusinessCalendarRef` and the 08:00 reading of ss.7.7–7.8), among them BD-0304.1, BD-0287.1, BD-0233.1, BD-0233.2 and BD-0233.3. No bead authored them. BD-0087 binds only the SRC-CA-022 snapshot, BD-0088 writes the US rows and BD-0360 the Mexican ones. Under §26.9, Rule Book owns these rows and the expected verdicts of the base-clause known answers, which §20 then runs. The fix is the new child **BD-0304.3**.
2. **KILL-REG-1 had no executor (OR1-C10).** The audit recorded the kill, but nothing applied its consequence. The fix is the new child **BD-0233.4**. Under OR2-03 (below) it was re-scoped as the M3 extension of M2-b's BD-0203.5, which owns the state.

## Children created

| Key | Tracker ID | Type | Parent | Why |
|---|---|---|---|---|
| BD-0304.3 | frr-0bv.4.3 | task P1, WP-50, M3 | BD-0304 | Authors, in `frr-regime`, the §26.9 Canadian clause rows (ss.2.1, 3.1, 5, 7.1–7.4, 7.6–7.11, 8.1–8.4, 9.1–9.3 and 10.1, each FACT with effectivity by part and role). It also authors the two DESIGN reading rows; the 08:00 rest ends "never before the base end". It writes the known-answer fixture specifications as data: the base clauses, the r5 cases, the 08:00 and business-calendar cases, and the §20.4 extension fixture. It refuses a non-FACT row at load. 11 tests, CV-7 receipts. Row IDs `ca.duty_rest.s<clause>` are HYPOTHESIS |
| BD-0233.4 | frr-0bv.1.4 | task P1, WP-50, M3 | BD-0233 | *Superseded by OR2-03 (see the section above): now the M3 guard extension on BD-0203.5's `jurisdiction_standing`, with no state of its own.* As first created: the KILL-REG-1 consequence executor (OR1-C10). It writes append-only per-jurisdiction `JurisdictionStanding` rows and sets a 30-day audit window. A public-output guard covers `frr regime show`, `frr regime branch` and the regulatory parts of `frr econ cost` (CA interswitching and MRE); it refuses with exit 3 and the CV-6 refusal wording, while internal and synthetic scopes keep running. The suspension lifts only on a passing audit for that jurisdiction. 10 tests, with pooled-executor and missing-guard mutants. HYPOTHESIS: the per-jurisdiction pass reading, keeping the 30-day window after a lift, and which outputs count as regulatory |

## Edges added (all with `plan: polish round 2` metadata)

| Dependent → dependency | Purpose | Why |
|---|---|---|
| BD-0237.1 (frr-40q.3.1) → BDX-0005 (frr-ur0.17) | contract | CX-x1-13. Conflation and the GATE-NET-OSM audit run under the LIC-9 manifest version that BDX-0005's OD-09 record selects. Before this edge, BD-0237 reached BDX-0005 only through BD-0238. M3 → M2 |
| BD-0304.1 (frr-0bv.4.1) → BD-0304.3 | contract | The encoding cites BD-0304.3's rows by `LawVersionId` and its reading rows by digest |
| BD-0304.2 (frr-0bv.4.2) → BD-0304.3 | contract | The battery reads its expected verdicts from BD-0304.3's fixture specifications |
| BD-0233.1 (frr-0bv.1.1) → BD-0233.4 | build | The M3 audit applies the consequence when the kill fires, and its event record cites the `Suspended` row. BD-0233.3 reaches BD-0233.4 through BD-0233.1. *After OR2-03 the edge still holds, because the M3 guards must be in force before the audit fires, but this why-text is stale (proposal 13)* |
| BD-0233.4 (frr-0bv.1.4) → BD-0203.5 (frr-bf5.1.5) | contract | **Operator ruling OR2-03.** BD-0233.4 consumes `jurisdiction_standing`, `JurisdictionStanding` and the suspension refusal. M3 → M2; no cycle |

## Changes by issue

### WP-52 (Roadbed v1)

| Key | ID | What | Why |
|---|---|---|---|
| BD-0237.1 | frr-40q.3.1 | Full rewrite (was untouched). Match rule: distance in millimetres, then `LinkId`; a 90% length share (HYPOTHESIS). Micro projection and A-NET-5 cost receipts (CV-7). 10 tests with input, expectation and failure meaning, including the any-vertex and no-allocation mutants. E2E step 1 is an artifact step (CV-8). Names the BDX-0005 contract | Round-1 standard; CX-x1-13 |
| BD-0237.2 | frr-40q.3.2 | Full rewrite. Coverage interval union; a US frame of 200 seeded nodes with a NAIP reviewer; unresolved nodes counted as wrong (denominator-drop mutant, 186/192); CA and MX `NotRun`. The synthetic Open micro carries a projected-meso lineage and is never `Generated`. 10 tests; e2e steps 2–3 are artifact steps. The `_slice_notes.md` pointer is replaced by its content | Untouched; no pointers |
| BD-0237.3 | frr-40q.3.3 | Full rewrite. T-NET-4 runs through `frr study run --manifest` (BD-0219.4), using `frr-recon::ident` in `frr-harness`. Uses BD-0153's exact names (`IdentifiabilityReport`, `IdentifiabilityVerdict`, `BoundBasis::Certified`, `ProvenEmpty`, `Unresolved`). 8 tests with interval-mislabel and unchecked-certificate mutants. E2E steps 4 (cab) and 5 (artifact) | Hand-off names; CV-8 |
| BD-0237.4 | frr-40q.3.4 | Full rewrite. T-NET-5 with the prior-versus-posterior spread and the κ < 0.8 potency control. A class table for the 12 families, per country. Grade comes from BD-0305's `RailProfile`, never from terrain. The KILL-NET-4 replacement is named for each failed family. OPEN-INF-7's default is recorded. 8 tests; e2e steps 6–7 | Untouched |
| BD-0237.5 | frr-40q.3.5 | Full rewrite. The MF-16 refresh uses tolerances byte-equal to BD-0077's (30 m, 20/50 m sensitivities, 100 m Fréchet distance, same review rules). It writes a new receipt and keeps the M1 one, adds a diff report, and requires an ADR for any authority change; with no newer release it records `NotRun`. 7 tests; e2e step 8 | Untouched |
| BD-0237.6 | frr-40q.3.6 | Full rewrite. GATE-SUITE-8 compares three queries in two arms. The threshold is predeclared, parity is required, rebuild and memory cost are counted (wall-time-only mutant), and the lane walls hold. A candidate that does not build gives `NotRun`, so the gate fails. 7 tests; e2e step 9 | Untouched |
| BD-0237 | frr-40q.3 | Dependencies name BDX-0005 and the producers reached through closure. Per-child test counts. The e2e is rebuilt to CV-8: 10 steps (2 `frr study run` cab steps, the rest artifact steps over receipts), §45.2 fields, CV-4, CV-11, denominator 10, a `quarantine_read` negative run and a CV-7 receipt path | Round 1 had all 7 steps as cab steps over pipeline runs, which breaks CV-8 |
| BD-0238 | frr-40q.4 | CX-x1-13 folded into the text. CV-9 keys made explicit (GATE-NET-OSM `us`/`ca`/`mx`, GATE-NET-IDENT `classes`, GATE-SUITE-8 and KILL-SUITE-1 `graph-projection`, KILL-NET-3 per country, GATE-NET-BORDER `m3-mf16-refresh`). CV-10 event slugs `kill-net-3-fired` and `kill-suite-1-fired`. BD-0242's use path corrected to `uses/M3-exit/`. The e2e gains a GATE-NET-BORDER refresh step (denominator 8, CV-7 path; acceptance line 8/8 inside the description) | The round-1 uses path `uses/BD-0242/` contradicted CV-1, CV-10 and BD-0242 |

### WP-50 (Rule Book v1)

| Key | ID | What | Why |
|---|---|---|---|
| BD-0304 | frr-0bv.4 | Full rewrite (was untouched). Lists the 3 children; FACT and DESIGN rows inline; two parent tests with input, expectation and failure meaning; CV-7 receipts. Removes the children.json pointer | Untouched; gap 1 |
| BD-0304.1 | frr-0bv.4.1 | Cites BD-0304.3's rows by `LawVersionId`. Adds "never before the base end". Adds the dependency on BD-0304.3. Test 12 now requires the same row digests in both components | Hand-off |
| BD-0304.2 | frr-0bv.4.2 | Expected verdicts read from BD-0304.3's specifications. New test 11 (the §26.9 base-clause known answers, including both s.8.4 readings) and test 12 (s.7.2 and s.7.3 boundaries and the business calendar, with a calendar-day mutant). Acceptance checklist updated to cases 1–12 | The plan's known answers were missing |
| BD-0287 | frr-0bv.3 | Full rewrite (was untouched). FACT and DESIGN content inline; the rows are BD-0304.3's. Parent integration test `ca_17h_wait_planned_verified` with the 16 h cap mutant. CV-7 receipts. Children.json pointer removed | Untouched |
| BD-0287.1 | frr-0bv.3.1 | Cites BD-0304.3's ss.7.6–7.10 rows and reading rows; adds "never before the base end" | Hand-off |
| BD-0287.2 | frr-0bv.3.2 | Full rewrite (was untouched). 8 tests, each with input, expectation, failure meaning and a mutant; per-case count receipt for BD-0233.2's group 1 | Untouched |
| BD-0233 | frr-0bv.1 | Lists BD-0233.4; split now 4 children; CV-9 keys; CV-10 event `kill-reg-1-fired.md` (was a per-jurisdiction slug); BD-0242's `m3-exit-kill-judgment` named; new test 5 `fired_kill_cites_applied_consequence`; acceptance checklist line for BD-0233.4 | OR1-C10, CV-9, CV-10 |
| BD-0233.1 | frr-0bv.1.1 | Key `m3-quarterly-audit` and `_repeats.log`; the event path follows CV-10 and cites BD-0233.4's row; window and next due date reported; BD-0304.3's reading rows checked as DESIGN reading rows (new test 11); dependency on BD-0233.4. **Acceptance corrected** (OR1-22; comment added) | OR1-C10; a FACT-only check must not reject the plan's own DESIGN rows |
| BD-0233.2 | frr-0bv.1.2 | Key `ca-verifier-run`. Group 4 now runs on BD-0304.3's rows and specifications. The group receipts are named | CV-9; hand-off |
| BD-0233.3 | frr-0bv.1.3 | Rewritten to 19 steps. KILL-REG-1 now has a firing audit, a standing-rows artifact, CA public refusals on `frr regime show` and `frr econ cost`, US public and CA internal output still served, a passing audit and a resume. The crew calls name their verb (`frr decide propose … --action crew.call`, the form BD-0173 uses). Each cab step runs one verb. Six mutants (adds pooled-suspension and no-lift). The `_slice_notes.md` pointer is removed. **Acceptance corrected** (OR1-22; comment added) | OR1-C10 user-visible effect; CV-8; OR1-C02 |
| BD-0284.3 | frr-0bv.2.3 | Row IDs `ca.subpart_f.s5_2.winter_count` and `mx.nom003.s4_2.special_inspection` (HYPOTHESIS, same scheme as BD-0284.4) | Hand-off to BD-0230.4 |
| WP-50 | frr-0bv | Bead map lists BD-0304.3 and BD-0233.4; KILL-REG-1's executor and its CV-10 exit judgment | Epic map |

### WP-49 (Section Gang v1)

| Key | ID | What | Why |
|---|---|---|---|
| BD-0230.4 | frr-8vq.1.4 | Names every row it reads, with producer and ID: BD-0284.2, BD-0284.3 and BD-0284.4's `mx.nom003.*` rows | Hand-off names |
| BD-0231.1 | frr-8vq.2.1 | Step 5 (`frr world new` plus `frr run until`) split into steps 5 and 6. Summary denominator 7, CV-11, CV-7 path | OR1-C02 |

BD-0230, BD-0230.1–.3, BD-0230.5, BD-0231, BD-0231.2–.5 and BD-0232 were reviewed with no change. BD-0232 keeps "Not applicable" for its e2e, as round 1 ruled; see proposal 11.

### WP-53, WP-54, WP-39, WP-43

| Key | ID | What | Why |
|---|---|---|---|
| BD-0242 | frr-s6k.1 | **CV-10:** `m3-exit-kill-judgment` records and uses for the nine kills that have no register filer and no predecessor judge: KILL-AGENT-LLMOPS, KILL-ECON-3, KILL-DEC-1, KILL-ARENA-VACUOUS, KILL-ARENA-TV, KILL-NET-4, KILL-PHYS-GYM, KILL-HARN-1 and KILL-REG-1. Kills a predecessor judges are cited under the filer's key and never re-filed. **Hand-off:** a full table of filer keys for every exit-set record. BDX-0028's lower-case folder is read at the CV-1 path. New tests 18–22 (missing judgment, re-filed kill, KILL-PHYS-GYM "not judged" mutant, key mismatch, KILL-REG-1 fired with no consequence). E2E step-2 predicate; negative run (vi) | The CV-10 scope note; hand-off audit |
| BD-0292 | frr-s6k.2 | CV-10 applied to the dated kill. Declared key `month18-later-evidence` for later records; `_repeats.log`; consumer uses named (`uses/M3-exit/KILL-AUTH-SHADOW.md`, with no exit judgment because the bead is the filer); CV-7 receipt path. New fixture 10 (same-date repeat, `overwrite-on-repeat` mutant). Failure meanings added to fixtures 2 and 9 | The CV-10 scope note; CV-9; CV-7 |
| WP-54 | frr-s6k | Kill list split into CV-10 judgments and filer-key citations | Epic map |
| BD-0241 | frr-y9z.3 | Downstream note: BD-0242 writes KILL-PHYS-GYM's CV-10 record from this bead's `m3-kill-judgment` record, or records "not judged" | Hand-off |
| BDX-0029 | frr-rka.8 | E2E: the trigger is read before `e2e_plan`, so the 2-step or 7-step plan is fixed before any step runs. Steps 2–6 are no longer planned and then skipped | BD-0048 V7 |
| BD-0294 | frr-ugx.4 | E2E: an MF-9-excluded set gets its own `exclude-<id>` step with a predicate, instead of a skipped solve step | BD-0048 V7 |

**Hand-off audit with no change needed:** WP-53's names (`AuthoredProxy`, `EnclosureMethod`, `InterpolationEvidence`, `GeneratorReceipt`, `GeneratorRefusal`, `PhysicsGenerator`, `ResponseSurface`) all resolve to BD-0178 or BD-0179 in the consumers' closures. BD-0233.4 reaches BD-0089, BD-0206.4, BD-0203 and BD-0207. BD-0237.x reaches BD-0077, BD-0153, BD-0219.4, BD-0305, BD-0223 and BD-0325. **Comments:** every conversion and round-1 comment in scope (CX-x1-12, CX-x1-13, CX-x1-41, CX-x3-98…104, CA-003 and the BD-0240.2 round-1 note) is already in its description.

## Proposals (outside scope or for the operator)

1. **BD-0249 (M4, WP-58): apply CV-10.** Its text has no `m4-exit-kill-judgment` records. Candidates are KILL-PLAN-COLGEN, the cumulative KILL-ARENA-VACUOUS and KILL-ARENA-TV, KILL-HARN-1 and KILL-REG-1, each with a use at `uses/M4-exit/<KILL-ID>.md`.
2. **OR1-C10, second half (M2 scope):** move BDX-0008's codes 168 and 256 out of comment CX-x3-82 and into its description, or into BDX-0010's list.
3. **KILL-REG-1 before M3 (M2, WP-40).** *Resolved by OR2-03:* BD-0203.5 is the M2 executor and the state owner.
4. **GATE-REG-1's blocked-scope release guard has no named owner.** BD-0207 tests `held_scope_refusal`, BD-0089 records blocked scopes and BD-0208.2 files the gate. The M2 scope should name the owner, which BD-0233.4's two-cause refusal then cites.
5. **Refusals with no code (OR1-21, BDX-0010 and BD-0014):** the KILL-REG-1 public suspension refusal, which BD-0203.5 defines and BD-0233.4 reuses, so it needs one code; and the CA/MX non-FACT admission refusal (BD-0233.1, BD-0284.3, BD-0304.3). Both use CV-6 wording.
6. **BDX-0028 (WP-38):** normalize `kill-agent-llmops` to CV-1's `KILL-AGENT-LLMOPS` in its acceptance field and description (OR1-22 allows this). BD-0242 already reads the upper-case path.
7. **WP-52 epic:** `frr study run --manifest` is now also used by `e2e/net_m3_osm_ident_census_graph.sh` (BD-0237); the BDX-0005 contract edge on BD-0237.1 is new; that e2e's denominator is 10.
8. **BD-0328 (WP-15):** name the `topology_lineage` variant for a projected-meso synthetic micro. BD-0237.2 needs it and marks the name HYPOTHESIS.
9. **BD-0077 (M1):** some `cab_step`s name no `frr` verb (CV-8).
10. **Verb registry (OR1-C04 and OR1-C07, BD-0014):** pin the argument shapes for public and internal scope and for fixture registers on `frr regime show` and `frr econ cost`, and for `frr decide propose … --action crew.call`. All are HYPOTHESIS in BD-0233.3.
11. **Operator consistency question:** BD-0238 (a gate) ships an artifact-only e2e, while BD-0232 (a gate) declares "Not applicable". Pick one rule for gate beads.
12. **Plan erratum:** §45's BD-0304 row takes "D7 §26.9's `LawVersion` rows" as an input, but no seed bead produces them. BD-0304.3 fills the gap; the operator may want the plan to name it.
13. **Operator:** update or drop the metadata of the edge BD-0233.1 → BD-0233.4. Its "why" text predates OR2-03, and I may not remove or re-add edges. Also for M2-b: BD-0203.5's "Event naming" risk is now moot, because BD-0233.1 uses the CV-10 name with a `jurisdictions` list. Plan erratum (OR2-03): KILL-REG-1's consequence should read "current-use window".

## Size

**Medium.** Two genuine ownership gaps were closed with new children: the Canadian duty-and-rest rows and the KILL-REG-1 executor. The 9 untouched beads were brought to standard. CV-10 is applied at the M3 exit, with a full filer-key hand-off table. The rest were targeted fixes.
