# Drafter notes (collected HTML comments; generated)

### D10a_partVI_appB_D_G.md

<!--
Drafter: D10a (integrator, part 1; Claude subagent). Date: 2026-11-27.
Assignment: PART VI (§39–§42) and Appendices B, D and G of COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md.
Sources read:
  - planning/drafts/_DRAFTER_BRIEF.md; planning/PLAN_SPINE.md (binding); planning/brenner/B8_adjudication_and_verdict_register.md (binding);
  - planning/MOR_FOLD_IN.md (MF-1…MF-18, binding); planning/INTEGRATION_DECISIONS.md (ID-1…ID-41 as of 2026-11-27, binding;
    the assignment names ID-1…ID-13, and the later rulings ID-14…ID-41 are applied too);
  - planning/drafts/_DRAFTER_NOTES.md (all); planning/drafts/_ID_INDEX.md (GATE, KILL, OPEN, GB sections, MULTI-DEF entries);
  - every gate, kill, OPEN and galaxy-brain table in D1–D9 (read at the file:line positions cited below), D1 §0.2 and §2, D5 §15.14, D6 §18.4;
  - planning/brenner/B7_cross_family_attack.md C-B6-02 and C-B6-03 (for the four §213.237 cases); B5:795 (KILL-MIRROR-1);
  - MOR_CASE.md Pivotal Unknowns, Errata (ERR-1…5) and Evidence Index;
  - franken_mining COMPREHENSIVE_PLAN…FRANKENMINING.md §33–§36 (mining:7166–7542), used as the structural model.
Not read: .mor/ raw files (spine §3). The PM-1…PM-14 pre-mortem paths are therefore reconstructed from B8, the spine and the drafts (§41.1).
Section-to-draft map used for file:line anchors: D1 = §0–§5, App. A; D2 = §6–§10; D3 = §11–§13, App. J; D4 = §14, §21; D5 = §15–§17, §20;
D6 = §18–§19; D7 = §22–§26; D8 = §27–§31; D9 = §32–§38.
-->

### D10a_partVI_appB_D_G.md

<!-- DRAFTER NOTES
D10a, 2026-11-27.

Conflicts, and how this part resolved them:
1. Refusal-code families: ID-16's family names (1xx protocol, 6xx episode and world state, 8xx internal, no 5xx) differ from
   D8:1885–1892 (1xx domain law, 5xx integrity, 8xx qualification). App. B.6 keeps D8's numbers as ID-16 directs; the family
   names need one operator ruling (§40.6 finding 18).
2. Host size: MF-4 cites an assumed 24 dedicated cores; D1, D3 and D8 assume a 36-core host; A-KERN-6 says about 16
   effective. The register treats every core count as a scheduled allocation and labels it HYPOTHESIS (§40.1 rule 8).
3. PM-1…PM-14 (ID-53; see the §41 table header for the round-0 names): P02 is out of bounds and neither B8 nor the spine lists the paths. They are reconstructed (§41.1); PM-5 follows
   D4's "P02 F5 carry".
4. KILL-AUTH-SHADOW had no date ("the date the integrator fixes"). Fixed at the M3 exit (month 18).
5. GATE-YARD-3 (persistence) vs GATE-YC-PROSP-01 (seasonal-naive): seasonal-naive is canonical.
6. Spine M1 "foil audits" vs GATE-GYM-4 at M3: met at M1 by the GATE-ARENA-2 fixtures; full battery at M3.
7. OPEN-MICRO-3 and OPEN-CREW-3 defaults are replaced by ID-29 and ID-10.
8. "Reconciliation" labels on public legs (D2, D3, D4, D6, D1 codename rows): relabelled in the register per MF-1 and
   ID-40; the text fixes are §40.6 findings 1–5.
9. GATE-SRC-FREEZE lacked MF-2 per-principal availability; the register row adds it.
10. The assignment names ID-1…ID-13. INTEGRATION_DECISIONS.md held ID-1…ID-41 when drafting finished. All are applied,
    including ID-40 (reconcile wording) and ID-41 (planted Part 1145 fixture), which arrived while this part was drafted.
11. Mining model line ranges used: §33 7166–7270, §34 7271–7405, §35 7406–7469, §36 7470–7542.

Timings placed by the integrator where the drafts give none (owning sections to confirm): KILL-INF-3 at the M2 rehearsal;
GATE-RT-2 nightly and before M1 exit; GATE-ASSET-1 before detailed maintenance scoring; KILL-YC-5 at M2; KILL-YC-6 at M2 (r6: the owner moved it to M4,
filed from BD-0243's closure test, and M2 keeps only OPEN-YC-6's coverage and provenance preparation; CO6-I2-2 (a));
KILL-GYM-CENSUS from the M1 census; GATE-FSIM-RECONV first checked at the M0 week-4 spike.

Unanchored items:
- App. D.1 falsifiers marked "(int.)" are the integrator's negations of the card's own claim; those cards state none.
- App. D.2 scores and the §41 likelihood, impact and residual ratings are integrator judgments (HYPOTHESIS).
- The B-file source of T-NET-4, T-NET-5 and T-NET-11 is B1, lines 430–452 (r5, CO5-I2-2: confirmed by I2 and inlined in D3 §12.14's GATE-NET-IDENT row; was "B1 or B4 … not confirmed").
- App. G attribution is mechanical by enclosing heading; text before the first section heading of D3 and D8 is shown as
  "Part III intro" and "Part IV intro".
- §43 acceptance criteria (D10b) are referenced by GATE-HARN-1, GATE-HARN-4 and GATE-PROGRAM-M3 but were not read.

New IDs minted here:
- Gates: GATE-EPI-7, GATE-PROGRAM-M3, GATE-KERN-9, GATE-ECON-10, GATE-RT-3, GATE-HARN-1…5.
- Kills: KILL-GEN-2 (re-key of B5 KILL-MIRROR-1 per ID-26; defined by D4 §14.9 since round 1, alias row here), KILL-KERN-CONT, KILL-HARN-1.
- Registered without minting: GATE-SUITE-ONEASUP (ID-17).
- Proposed AREA code HARN (Geometry Car); adopted by ID-43.
- Fixtures FX-MOW-1…4 (the four §213.237 cases). Round 2 adds FX-MOW-5 (the §213.240 continuous-test branch).
- Test IDs under the home-area rule (App. B.5): T-KERN-1, -1b, -4, -5, -6, -9, -12, -13, -14, -17; T-NET-2, -4, -5, -7,
  -8, -9, -10, -11; T-YC-9, -11…-15; T-GYM-1, -2, -3, -6, -9, -10, -11; T-ECON-2, -5, -9, -11; T-ASSET-3, -4, -5.
- RC-610 (D5's RC-608 renumbered); tombstones RC-706 → RC-720 and RC-521 → RC-730.
- RISK-01…RISK-29; overlap groups G1–G16; check-kind tags [KA] [PAR] [HOLD] [PROS] [REC] [PERF] [INT] [DEC].
- PM-1…PM-14 failure paths (ID-53; round-0 names in the §41 table header; distinct from gym foils F-01…F-12 and the Yard Check fit levels YF0–YF3).

Counts: 156 canonical gates and 75 canonical kills, plus 2 alias rows and 1 evaluation-note row (234 register rows); every
draft line cited by a register row was checked to contain its ID. §42.2 holds 11 ODs and 159 OPEN items (all in the drafts).
67 GB cards. 30 entries in the renaming and collision log; 33 consistency findings.

Round 1 (integrator I6, R1_review_F items 1, 4, 6–15; log in planning/rounds/R1_integration_I6.md):
- Conflict 1 above is settled by ID-42 (App. B.6 heading, family ruling, §40.6 finding 18, OPEN-KERN-9, G14). B.6 is now titled
  a renumbering table (ID-40). Conflict 2 is settled by ID-44 (§40.1 rule 8; A-SUITE-3 in D9 §35.4).
- §40.1 rules 1, 4 and 7 and the GateReceipt now carry gate uses, check keys, scope, execution and evidence references, and
  the NotRun, NotApplicable and FallbackExercised verdicts. §39.6 and MutationReceipt add baseline, activation and InvalidRun.
- §40.6 findings 7, 8, 17, 18, 19, 23, 29, 30 and 33 carry an "R1" note naming what was fixed in D9, D10a or D10b; the parts
  in D1–D8 stay with their owners.
- §40.3 rows changed: GATE-HARN-2, -4, -5, GATE-RT-1, GATE-RT-3, GATE-SRC-EP724-ARCHIVE, -XWALK, GATE-YC-EP724-XWALK,
  GATE-GEN-COVERAGE, GATE-NET-BUILD, GATE-ARENA-1, -4, GATE-CAB-3, GATE-YC-PROSP-01, GATE-KERN-8, -9, GATE-PROGRAM-M3,
  GATE-GYM-5, GATE-FA-3 and GATE-AUTH-4 (gate-use notes). Draft line anchors in the register are round-0 lines.
- Counts unchanged: no gate, kill, PO or OPEN ID was added or removed in this part. KILL-GEN-2 stays as an alias row now
  that D4 §14.9 defines it, so the "added by integrator" kill count is 2 (round 0: 3).
- Later rulings applied: ID-50 (OD-01 fails closed; §42 OD-01), ID-52 (limbo-cap default follows FRA, 77 FR 12408 §V.D.1;
  OPEN-CREW-5), ID-53 (pre-mortem paths renamed PM-1…PM-14; the round-0 names are noted once, in the §41 table header;
  P02's own "F5"/"F15" labels are quoted unchanged).
- I2 hand-offs: GATE-GEN-COVERAGE wording matches D4 §14.6; App. B.5 gains T-NET-1, T-NET-3, T-YC-2…8 and T-YC-10;
  GATE-SRC-FREEZE, GATE-SRC-MIRROR and GATE-NET-PT cite PO-SRC-10…12 and PO-NET-18; OPEN-SRC-6 notes SRC-CA-019,
  SRC-MX-009 and SRC-MX-010.
Round 2 integration (I6, R2_review_F items 2, 3, 4, 8 and 9; fresh-eyes fixes 4 and 7 and items R4, R14; I2, I3 and I5 hand-offs):
- §40 intro: rows follow their owner text, and registry CI fails on a divergence (fix 4). §40.1 item 9: a consumer rejects a mismatched `PromotionScope` (I5; BD-0050 fixture). Rows aligned to owners: GATE-ARENA-1, GATE-ARENA-3 and GATE-GYM-5 (core-seconds; I5, R4); GATE-NET-BORDER, GATE-INF-RULES (T-YC-10), GATE-INF-H2H and GATE-GEN-INDEPENDENT (I2); GATE-ECON-6, KILL-ECON-1 and GATE-FA-5 (item 3); GATE-SUITE-ONEASUP (compilation-unit evidence, item 8). GATE-CAP-4 is registered (item 3, D7 §25.15).
- §40.3.2 heading is "Week 0 and the first M0 checks (to 2027-01-31)" (R14). §40.4 totals regenerated.
- §39.5 FX-MOW-1…5 follow D6 §18.5 (I3): the two-consecutive-year §213.237 response is (d)(1), (e) is marking, and FX-MOW-5 is the §213.240 continuous-test branch. FX-MOW-5 is a new fixture name; no gate, kill, PO or OPEN ID was minted.
- §39.11 bounded diagnostic storage (item 9). OPEN-SRC-7 asks which TDIH successor series can be admitted (item 4; D3 registers SRC-CA-020/021). App. B.5 T-NET row and the T-YC-10 deny-list entry (fix 7).

Round 3 integration (I6, R3_review_F items 1, 5, 6 and 9; R2 fresh-eyes fix 2 and bloat B1, B2, B7; CO3-3; I2, I3 and I5 hand-offs; log in planning/rounds/R3_integration_I6.md):
- §40.3 and §42.2 are indexes (ID, owner §, timing, filing bead, kind, pointer). The owner diff's counts are in §40.4 and D10b §45.7. Register-only content moved to owners in D9, D10a and D10b; other owners' content is held verbatim under "Held for the owner (CO3-n)" or marked "Register-owned" (`R3_carryover.md` CO3-9…CO3-13). §40.3.4 points to D10b §43.6 for the M1 exit set (B7).
- §39.1–§39.4: one `ClaimType` wire type (§8.3), class-specific proofs, checker fixtures (item 9; CO3-3's `ResolvedCheck` fields). §39.9 runner-owned records (item 6). §40.1 consumer uses (item 1).
- §39.5 adds FX-MOW-6, the continuous-test annual report (item 5, with R3 review D item 9's filing cases). FX-MOW-6 is a new fixture name; no gate, kill, PO or OPEN ID was minted.
- App. B.6 registers RC-406 and RC-721 (I5), and RC-722 (r6, CO6-I5-4), and widens RC-310's label (r6b, CO6-I5-11 (d)).

Round 4 integration (I6, R4_review_F items 1, 2, 3, 7 and 10; R3 fresh-eyes §6 fix 9; CO3-op-3; CO4-I2-1, CO4-I5-2 (a)–(b) and the I1, I3 and I4 adoptions of held cells; R2 fresh-eyes B3 and B9; log in planning/rounds/R4_integration_I6.md):
- §39.8 splits the calendar shift from carrier renaming and requires proved equivalence plus a control shift across a fold or rule change (item 7). §40.1–§40.2: a join of receipts is evaluated on verified manifest fields before any verdict, and each gate use's decision is immutable and kept with its evidence (item 3). §42.1 and §42.3: closing a primary closes an alias only when all of the alias's obligations are resolved (item 10).
- §40.3 and §42.2: every CO3-9…CO3-13 held cell was adopted by its owner and now reads "owner row (§X; held text adopted r4, CO3-n)"; no held block remains. GATE-YC-SYN-01's When is M2, and it stays out of the D10b §43.6 M1 set (CO4-I2-1). New filers: BD-0274 (GATE-YC-PARTNER) and BD-0275 (KILL-FA-2) (item 2); BD-0227 files GATE-ARENA-2's family part (item 1). §40.3 defines the cell shorthand "r3 moved" and "r3 withdrawn" (B3). OPEN-YARD-2's index row points to D5 §17's reframed owner row, and D4 §21.4 applies its default (reconstructed EP 724 dwell only for supported carrier-method vintages), so §42.2 needs no change (CO3-op-3).
- §40 opener: pointers go to the gate beads that file each ID (R3 fresh-eyes §6 fix 9).
- §40.6 keeps only its open rows (25, plus new rows 34 and 35), each with a carry-over row (`R4_carryover.md` CO4-I6-4, CO4-I6-5); the 33 round-0 findings with their closures moved to D10b App. K.4.1 (B9).
- App. B.6 registers RC-313, RC-314, RC-407, RC-525 and RC-611…RC-617 and widens RC-131, RC-522, RC-603 and RC-604 (CO4-I5-2 (a); CO3-op-2). These codes are D8's; no gate, kill, PO or OPEN ID was minted.
-->

### D10b_partVII_appC_E_F_H_I_K.md

<!--
Drafter: D10b (integrator, part 2; Claude subagent). Date: 2026-11-27.
Assignment: PART VII DELIVERY (§43 Milestones, §44 Work packages, §45 Seed beads) and Appendices C, E, F, H, I, K.
Sources read:
  - planning/drafts/_DRAFTER_BRIEF.md; planning/PLAN_SPINE.md (binding, in full); planning/brenner/B8_adjudication_and_verdict_register.md (binding, in full);
  - planning/INTEGRATION_DECISIONS.md (ID-1…ID-39, binding); planning/MOR_FOLD_IN.md (MF-1…MF-18, binding);
  - planning/drafts/_DRAFTER_NOTES.md (in full); planning/drafts/_ID_INDEX.md (GATE, KILL, PO, FD sections, with every definition row re-read at its file:line);
  - D1 §0.6, §2 BETs, §4 goals, §5 NS-1…NS-10 (D1:700–990); D3 §11.5, §11 gates, §12 gates, §13 gates (D3:320–500, 980–1024, 1287–1376);
    D4 §14 gates, §21 delivery sequence and gates (D4:440–470, 925–960, 1075–1104); D5 §15.14, gate tables of §15–§17, §20 (D5:108–122, 700–716, 1011–1026, 1387–1393, 1637–1641, 1930–1935);
    D6 §18 gates, §19.6–§19.8, upstream map (D6:430–511, 750–881); D7 FA asks, interim postures, gate tables of §22–§26 (D7:380–480, 636–656, 795–919, 1100–1174, 1387–1469, 1705–1763);
    D8 §27.10, gym, arena, authority, agent and Cab gate tables (D8:403–447, 541–579, 863–875, 986–1018, 1426–1453, 1682–1770, 2059–2082); D9 §33.5, §34.4, §35, §36.4, §37.5 (D9:224–240, 360–373, 440–482, 483–616, 698–710, 797–809, 887–895);
  - planning/idea_wizard/IW_codex_30_5_15.md (in full); planning/brenner/BRIEF.md and HANDBACK.md; research R1–R5 headers;
  - franken_mining COMPREHENSIVE_PLAN §37–§39 (mining:7543–8000) as the structural model;
  - Delegated read-only extractions (three subagents), each re-checked against the cited lines before use:
    (a) deep_research_prompt.md, deep-research-results-chatgpt.md, MOR_CASE §3 and Errata (for Appendix I);
    (b) the formal models in D2–D9 (for Appendix E);
    (c) MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md and the MF landing and conflict audit (for Appendix H.2).
Not read: .mor/ raw files (spine §3).
-->

### D10b_partVII_appC_E_F_H_I_K.md

<!-- REVIEW-ROUNDS: filled by the operator -->

### D10b_partVII_appC_E_F_H_I_K.md

<!-- DRAFTER NOTES (D10b)

1. Mechanical check. Script: /Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-railroads/111f2fd7-1af3-4a38-8bbd-563bd176667e/scratchpad/d10b/check_dag.py, run with `python3 -I` against this file, PLAN_SPINE.md and _ID_INDEX.md.
   - Result (round 0): PASS. Round 1 changed the graph and the rules; see item 8 and §45.7.
   - WPs: 65 WPs, 197 edges, no cycle. The only root is WP-01 and the only sink is WP-65; none is unreachable or orphaned.
   - Ownership: 60 of 60 required crates and modules have exactly one owner.
   - Beads: 266 beads, 461 edges, no cycle. The only root is BD-0001 and the only leaf is BD-0263. Every bead's dependencies lie in its own or an ancestor WP.
   - POs: all 249 defined POs are named by a test bead.
   - Warning: PO-NET-16 has no DEF row in _ID_INDEX.md. It is used at D3:999 and should get one.
2. IDs this file introduces, for D10a's §40 and the index:
   - FD-FSIM-RAIL-13 and FD-FSIM-RAIL-14;
   - WP-01…WP-65 and BD-0001…BD-0266;
   - scenario card `scn:continental-aggregate/v0`;
   - the `ReplayOracle` trait;
   - `xtask plan-check`;
   - the e2e log fields of §45.2.
   It introduces no new GATE, KILL or PO ID.
3. Decisions fixed here that were left to the integrator:
   - KILL-AUTH-SHADOW date 2028-05-31;
   - OPEN-GYM-1 resolved as tabled;
   - the calendar (month 0 = Dec 2026);
   - campaign α = 0.05 (E.7, flagged for §28 to confirm);
   - GATE-AUTH-1 and -6 at M3, and GATE-AUTH-2, -3 and -5 at M6 (D8 says "before R4 in the sandbox", and the spine puts R4 at M6);
   - GATE-FA-7 closed at Shortline-1 (WP-32), because it needs the company trajectory.
4. D10a dependencies. §40 should carry the §43 gate placements as its "when" column. §42 should carry the MF-14 default labels (H.2 rows 26–28). §31 carries the refusal family table and D5's renumbering under ID-42 (rows 33–35). ID-44's host wording applies to rows 15–17 and to BD-0075.
5. Gaps with no owner yet (H.2.1 and H.2.2):
   - R001 crossing and yard denominators and the unmodified-reader rule;
   - R006 predeclared capacity outcome;
   - R008/MF-15 typed refusal basis;
   - R009 nonfinancial columns;
   - MF-5 bounded tracing default;
   - nested-logit parameters and the CUSUM formula (E.11, E.13).
6. The bead count (266) is above the 150–250 guidance; §45.7 says why.
7. Not read: .mor/ raw files; D10a's draft.
8. Round 1 (integrator I6, R1_review_F items 1–15; see planning/rounds/R1_integration_I6.md).
   - Graph change (item 2): WP-33 no longer waits for WP-15; WP-54 no longer waits for WP-53; WP-62 waits only for WP-58; WP-37 adds WP-26; BD-0068 drops 0030 and 0067; BD-0242 drops 0241; BD-0256 drops 0254 and 0255; BD-0191 takes 0143 instead of 0189. 65 WPs and 194 edges; 266 beads and 456 edges.
   - The round-0 check script, rerun unchanged, reports FAIL (2): WPs 53, 60, 61 have no successor, and BD-0241, BD-0254, BD-0255 are leaves besides BD-0263. These are the intended branch terminals of the amended §44.4 rules. After ID-52 the script also reports `frr-plan::solve`, `::dispatch` and `::decomp` as unowned, because its required list hardcodes the pre-ID-52 module names, and it reports PO-SRC-10…12 and PO-NET-17…18 as missing from `_ID_INDEX.md`, which predates I2's round-1 D3 additions (FAIL (10) in total; the index needs regenerating). Every other check passes (no cycle, single root, reachability, ancestor rule, all 249 defined POs named; `frr-plan-solve` from the amended spine §8 is owned by WP-18). Warnings: PO-NET-16 has no DEF row; GATE-KERN-9 is not in _ID_INDEX.md (it is D10a's integrator-added gate).
   - The amended-rules check (scratchpad i6_amended_rules.py, with ID-52 ownership: 60 required, none missing or multi-owned) passes: the only sinks are WP-53, -60, -61 and -65; the only bead leaves are BD-0241, -0254, -0255 and -0263; no exit-review WP or bead has an ancestor in WP-45, -53, -59, -60 or -61.
   - 13 WP edges into multi-milestone WPs are satisfied only transitively at bead level (for example WP-04 → WP-22); `xtask plan-check` must name the checkpoint bead or artifact for each.
   - ID-52 (ruled during round 1): Trip Plan is two packages. WP-18 owns `frr-plan` (::schema, ::check) and `frr-plan-solve` (::dispatch); WP-43 owns `frr-plan-solve::decomp`; BD-0095 adds the kernel-closure check (frr-kernel never reaches frr-plan-solve or fsci-opt), BD-0002 plants a kernel → plan-solve edge, BD-0097 builds the engines in the new package. No dependency changed. The round-0 check script hardcodes the old `frr-plan::solve`, `::dispatch` and `::decomp` module names, so it now reports them as unowned; the amended-rules check uses the ID-52 names. ID-52 also moves the limbo-cap default to FRA's reading (E.13, BD-0094).
   - I2 hand-offs (round 1): §43.5 separates §14's forward observation renderer from §21's inverse `ObservationModel` (also BD-0065, E.6); §43.5 and H.2 quote spine §9's "R-1 702/700 mileage parity" (ID-40); BD-0029, BD-0073 and BD-0041 now name PO-SRC-10…12 and PO-NET-17…18; H.2.1 R001 and R008 and H.2.2 MF-2 record what I2 landed in D3. ID-50 (OD-01 fails closed) is cited in §43.14. ID-53: no bare F-number IDs occur in this file; H.2.3 row 8 notes the YF0–YF3 fit levels.
   - Item 5 above is superseded by ID-48: R001 → §12, R006 → §25, R008/MF-15 → §11 plus the §31 registry, R009 → §28, MF-5 → §15 and §33 (H.2.1, H.2.2). The nested-logit parameters and the CUSUM formula (E.11, E.13) still have no owner.
   - Round 2 integration (I6, R2_review_F items 1, 2, 3, 5, 6, 9, 10 and 11; fresh-eyes fixes 1 and 10 and items 1.1 #7–9, 1.2, 1.3 #5, #8, #9, 1.4 #1, 1.5 #3, #4, #9, 1.6 #5–7, R5, R12; I1, I2, I3 and I5 hand-offs):
   - §44.4 is rewritten around the committed `tools/plan-check` (BD-0003): ID-55 direct-edge and advisory rules with planted failures, the §45.1 map check, rule (a) verification inputs, rule (b) gate filing, the §40 owner-text diff, the App. B.5/B.6 stale-ID deny-list and the type-definition lint. WP-36 → WP-37 is the one advisory WP edge. §45.1 carries the 17-row ID-55 map (the 0240 row cites BD-0084, which files the seal over BD-0067's fixture).
   - New beads BD-0267 (TASK-REGIONAL-E2E, WP-47), BD-0268 (PO-FA-7 K-EV foil test, WP-32) and BD-0269 (GATE-SRC-MIRROR filer, WP-06). New WP edges WP-17 → WP-30 and WP-29 → WP-30 (BD-0162's inputs). BD-0162 proves the M1 parts of PO-INF-3 and PO-INF-8 per D3 (I2). §44.3 and §45.7 regenerated: 65 WPs, 196 edges; 269 beads, 501 edges.
   - Checker results (2026-11-27): `i6_amended_rules.py` (round 1's, unchanged) PASS, listing only the advisory 36->37 edge; `i6_rules_r2.py` PASS on R1–R9 over D10b, with D10a App. B as the deny-list source and D9/D10a scanned. Planted copies (a removed map edge, an exported advisory edge, an unfiled gate plus an over-claimed PO) each FAIL.
   - App. E.1, E.4, E.8 (regenerated from §15.14), E.12 (`share_Δ`) and E.13 (FRA's worked example); App. F FD-FSIM-RAIL-13; App. I TDIH row; App. K cites ID-1…ID-57 and Appendix L. The K.3 R1 row is unchanged and the R2 row is left for the operator.
   - ID-52 → ID-57 wherever the package split is meant; historical rows (H.2 row 32 and the round-1 record in §45.7) keep "ID-52" with the new number beside it.
9. Round 3 integration (I6, R3_review_F items 1–11; R2 fresh-eyes fixes 1, 2 and 4, bloat B3, B4 and B7, J7; CO3-4; I2, I3 and I5 hand-offs; two D9 items and FX-MOW-6 from I4's notes; log in planning/rounds/R3_integration_I6.md):
   - §44.4 is a rules table (20 rules, each with inputs, its planted BD-0003 fixture, prototype and round-3 result). New: rule (c) gate evidence, PO coverage from the PO tables, rule (d) producer closure with the misplaced-witness check, milestone order, the register index, the whole-plan deny-list, the type lint and the M1 exit set. The round-2 owner-text diff rule is replaced by the register index (§40.4 generated view). BD-0003 plants all of them.
   - New beads BD-0270 (GATE-EPI-5's filer, split from BD-0160; item 3), BD-0271 (`SL1-M1-CAND@1`), BD-0272 (native `VecEnv`) and BD-0273 (OPEN-GEN-4 resolution) (I5). New WP edges WP-09 → WP-06 (I2), WP-27 → WP-26 (fix 1) and WP-10 → WP-19 (I3). 47 bead edges added and one removed: 273 beads, 547 edges; 65 WPs, 199 edges; longest chains 26 WPs and 49 beads. §44.3 and §45.7 regenerated as tables.
   - §43.6's exit-gate list equals the gates filed in BD-0176's closure (53; B7). §43.14 adds OD-04…OD-10. §43.7 records GATE-DEC-2 and GATE-YC-PROSP-01 dispositions (item 1). App. E.7 sizes are per arm or per pair (item 11).
   - Checker results (2026-11-28): `i6_amended_rules.py` and `i6_rules_r2.py` unchanged, PASS; `i6_rules_r3.py` PASS on R10–R17, with all eight planted violations failing under `--selftest`.
10. Round 4 integration (I6, R4_review_F items 1–8 and 10; R3 fresh-eyes §6 fixes 2, 5, 7, 9 and 10 for these parts; VALIDATION_round3 residuals; CO3-op-3 and CO3-14 (a)–(f); R2 fresh-eyes B3 and B9; I1–I5 hand-offs CO4-*; log in planning/rounds/R4_integration_I6.md):
   - New beads BD-0274…BD-0291 (§45.7 names their sources); new WP edges WP-17 → WP-29 and WP-50 → WP-49: 291 beads, 611 edges; 65 WPs, 201 edges; longest chains 27 WPs and 51 beads.
   - §44.4 gains rules 21 (seed export) and 22 (acceptance criterion) and extends rules 5, 8, 10, 13 and 15; the in-plan verification-input map; the fourth prototype `i6_rules_r4.py` (R18–R24, seven planted violations). Rules 10, 15 and 16 are recorded "FAIL (handed off)".
   - §40.3 and §42.2: every held cell is now an owner pointer; GATE-YC-SYN-01 moved to M2. §40.6 and H.2.3 closed into App. K.4.
   - Checker results (2026-11-28): the round-1 to round-3 scripts unchanged, PASS; `i6_rules_r4.py` FAIL (1), R18's five named checks in other owners' gates, with all seven planted violations failing under `--selftest`.
-->

### D1_part0_partI.md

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

### D1_part0_partI.md

<!-- Integrator: place Appendix A under the single "# APPENDICES" heading that D10 owns. -->

### D1_part0_partI.md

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

### D2_partII_gauge.md

<!-- Drafter D2 · 2026-11-27 · Sources: _DRAFTER_BRIEF, PLAN_SPINE, B1, B3, B4, B7, B8, MOR_CASE including Errata, and FrankenMining Part II. Supporting anchors checked in B2, B5, B6 and R5. Round 1 (integrator I1, 2026-11-27): Review A items 1–4, 5 (§9), 8, 9 (§6.4, §10.2) and 13 (§8.3, §10.5), §40.6 row 1, H.2.3 rows 1, 24 and 45, and MOR_FOLD_IN / INTEGRATION_DECISIONS fixes applied; log in planning/rounds/R1_integration_I1.md. Round 2 (integrator I1, 2026-11-27): Review A items 1–6 (§6.3, §8.2–§8.6, §9.3–§9.4, §10.2–§10.5) and the fresh-eyes validation items for this Part (type index §8.6, `EvidenceColour` name, `UtcMillis`) applied; log in planning/rounds/R2_integration_I1.md. Round 3 (integrator I1, 2026-11-28): Review A items 1–9 (§6.3–§6.6, §8.2–§8.6, §9.3–§9.4, §10.2–§10.5), the R2 fresh-eyes bloat items B3 and the flag duplication (round-history notes compressed to "was …" provenance), log in planning/rounds/R3_integration_I1.md. -->

### D2_partII_gauge.md

<!-- DRAFTER NOTES
Binding conflicts incorporated: B1 publication brackets replaced as valid-time evidence by C-B1-01. The spine's four clocks govern, with observation and delivery as metadata. B4 contraction thresholds are diagnostics under C-B4-01. B4's county GTM ceiling is downgraded pending independent scale and county transfer. B4's maximum baseline error is replaced by minimum error on common cases. Form 55 geographic wording in B1, B2, B5, R5 and uncorrected E085 yields to ERR-2 and CF-09. B3's earlier R3 release paths yield to B8's draft-only contract.
Unverified items left open: usable NEI county/SCC payload and independent county-scale transfer, observation lag bounds, EP 724 successor comparability, and null/dependence contracts on the public forecast series. No qualification or runtime result is asserted. New residual-uncertainty and monitoring mechanisms are design choices adapted from mining.
D10 register: PO-EPI-1…15, GATE-EPI-1…6, KILL-EPI-1…6, A-EPI-1…5, GB-EPI-1…5, OPEN-EPI-1…6 and NL-1…15. Round 1: §7.5 adopts the integrator-added GATE-EPI-7 (MF-1). No other new IDs; PO-EPI-1, -2, -6, -10 and -14 were extended in place. New type sketches: InformationCut, CheckReceiptRef, UseAssessment, ForecastTarget, KnowledgeState::Unresolved. GaugeEnvelope no longer embeds EffectEnvelope (Cab composition, §35.2). Cross-reference original B IDs inline. Coordinate Waybill's archive/crosswalk and Yard Check's prospective and partner gates with D3/D4. Gauge does not allocate a second prospective-performance gate ID. CF-07 mappings remain owned by the shared refusal registry.
Round 2 (integrator I1, 2026-11-27; detail in planning/rounds/R2_integration_I1.md): no new IDs. I2 hand-offs: §6.3 now
registers EvidenceCutId (with ResolvedCut) and CivilInstant as frr-core wire types whose meaning §6.3 defines; PO-EPI-2 gains
cut-identity fixtures; §8.6 points ExactSpeed to §32.2 (D9 to register it). Extended in place: PO-EPI-10 (elapsed-time and shared wire-type fixtures), PO-EPI-11 (whole-menu fixture), PO-EPI-13 (dependency-closure and stamp fixtures), PO-EPI-14 (informative missingness), GATE-EPI-6 (observation-process nulls), GATE-EPI-7 (receipt-resolution fixtures). New subsection §8.6 (type index). New type sketches: UseContext, ResolvedCheck, ForecastRequest, CurrentUseView, CanonicalClaim, EvidenceRead, Availability, UsePurpose, CalibrationStatus, GuardWitness, GuardReceiptSet, Bounds/Bound, ValidWindow/TimeBound, Probability, CoverageLevel. CheckReceiptRef no longer carries a kind; ClaimType's wire enum moves to frr-core (hand-off to D9 §35 and D10a §39.3/§40.2). Renamed in sketches: UtcInstant → UtcMillis (§32.4), Level → CoverageLevel, ReviewInstant → UtcMillis. Hand-offs: D5 §17 renames its EvidenceColour field; D9 §32 registers the forecast-ledger clock witness; D8 §29.7 consumes the current-use revisions at its send preflight; D4 §14.4/§21.4 consume the reporting-population recipes; D7 §24 applies the whole-menu robustness rule.
Round 3 (integrator I1, 2026-11-28; detail in planning/rounds/R3_integration_I1.md): no new IDs. Sketch changes: ClaimUse and
Provenance take EvidenceCutId (Provenance splits cut from used_inputs); EvidenceRead gains resolved_cut; ResolvedCheck gains
specification and evaluated_subject; ForecastRequest.input_cutoff is an EvidenceCutId and baseline an Option<ForecastRef>;
ForecastRegistration loses its clock field to the new ForecastCommitWitness; ForecastLedger::resolve becomes close(forecast,
acquisition). Extended in place: PO-EPI-2 (recipient projection), PO-EPI-3 (Canadian interswitching through settlement, §6.4),
PO-EPI-4 (subject/specification), PO-EPI-10 (resolved cut), PO-EPI-11 (flip path), PO-EPI-13 (durability order, period key),
PO-EPI-14 (publisher order), GATE-EPI-5 (synthetic releases first). New FACTs: SOR/88-41 ss. 2–6; 49 CFR §1250.1; SICT Anuario
2025 Cuadros 2.2.10–2.2.11; ATTRAPI methodology page (was HYPOTHESIS). Body round-history notes compressed to "was …" notes.
Hand-offs: D9 §32.4 ClockReading wording; D10a §39–§40 adapter (specification, evaluated subject); D8 §29.8 R1 → R2 row;
D10b §45 BD-0033, BD-0156, BD-0159, BD-0160; D7 §§22–23 and §26 and D5 §17 for the interswitching arm.
Round 4 (integrator I1, 2026-11-28; detail in planning/rounds/R4_integration_I1.md): no new gate, PO or kill IDs. Sketch changes:
ResolvedCut.could_read → eligible; Provenance gains producer_access; GuardWitness.expires → stable_during; ForecastRequest gains
slot (new ForecastSlotRef); Lane → LicenceLane and TaintSet → Taint (§11.3 names); SimCursor, DeliveryCursor and ReleaseStamp
defined in §8.6 (CO3-9 (5): D2 type lint 0 non-opaque). Held register text adopted into GATE-EPI-2 and GATE-EPI-4 (CO3-9 (1)).
Extended in place: PO-EPI-6 (sample-tie control), PO-EPI-10 (producer access, counting basis, activation and reverse order),
PO-EPI-13 (roster slots), PO-EPI-14 (skill-threshold and comparator controls). New FACT: 49 CFR §1250.2(a)(1).
Round 5 (integrator I1, 2026-11-28; detail in planning/rounds/R5_integration_I1.md): no new gate, PO, kill or OPEN IDs. Sketch
changes: TimeBound gains Unbounded { witness }; ClaimValue gains Quantiles; ForecastRequest.baseline becomes an
Option<ForecastSlotRef>; CurrentUseView gains dependency_heads; EvidenceRead gains verify_gate_use (§40.2 GateUseDecision);
TickWindow and SimCursor use frr-core Tick (§32.2) instead of bare i64. New rules: half-open validity membership (§6.3), slot
pairing at close (§10.2), dependency heads for current use (§8.2), the gate-use predicate (§8.3) and the confirmation family
(§10.4). Extended in place: PO-EPI-1 (membership), PO-EPI-4 (gate use), PO-EPI-10 (dependency heads), PO-EPI-13 (pairing),
PO-EPI-14 (quantile grid), PO-EPI-15 (confirmation family). New FACTs: CTA ss. 127(2)–(4) and 129(1) and SOR/88-41 s. 7(1)
(§6.4); the CTA straight-line reading stays HYPOTHESIS (pages unreachable). §8.6 notes now record the r4 owner definitions.
Round 6 (integrator I1, 2026-11-28; detail in planning/rounds/R6_integration_I1.md): no new IDs. Sketch change:
InformationCut::Actor.delivery becomes Option<DeliveryCursor> (Dated visibility, §6.3); DeliveryCursor.generation and
.revision are typed Option<WorldGeneration> and BeliefRev (CO6-I5-8). Rewritten in place: §6.3 actor
replay (Cursor and Dated bases), §6.4 Canadian arm (M2, §22.9 settle, §23 truth-cash projection), PO-EPI-3 and GATE-EPI-1
(M1 fixed receipts, M2 native continuation), GATE-EPI-2 (About::World trigger), GATE-EPI-5 (BD-0270 fixture, BD-0176 live
check), §10.2 recipe ownership, OPEN-EPI-5 (post-cutoff first release), §8.6 index rows (AssetVersion, ActorObject, §29.6
objects, the §15.4 Tick use, §21.3 GateBinding). Extended in place: PO-EPI-2 (dated-cut fixture).
Round 7 (integrator I1, 2026-11-28; external GPT-family deep review "DR"; detail in planning/rounds/R7_integration_I1.md):
no new IDs. Sketch changes: IntervalKind::CertifiedEnclosure and ::FeasibleSet carry RegionSemantics; new types
RegionSemantics, SensitivityDomain, DomainRule, ConfidenceRegion, RegionTarget, RegionConstruction (§8.2, DR E01),
ValueTag, KnowledgeTag, IntervalTag, RegionTag (§8.2 fixed-shape vocabulary, DR E08) and GuaranteeKind (§8.3, DR EX-04);
UuTerm::FlipMargin resolves a D7 §24.3 FlipBoundary (DR E06). New rules: region semantics with the exact Normal worked
values (§7.3), the fixed-shape projection rules (§8.2), the guarantee-kind table (§8.3), the flip-margin wire type
(§9.3), causal transport (§10.5, DR E13), and terrain versus rail support in §7.2's Measured row (DR OP-01). Extended in
place: PO-EPI-6 (region semantics), PO-EPI-8 (fixed-shape projection, guarantee kind), PO-EPI-11 (public-schema round
trip). §8.6 indexes MethodCardId, FunctionalDefinitionId, AssumptionRef and SelectionScopeRef. Arithmetic checked in r7
(2Φ(1)−1 = 0.6826894921; z0.975 = 1.959964; 1.920729 nat; Φ(1) = 0.841345; 1 − e^−0.5 = 0.393469).
-->

### D3_waybill_roadbed_fieldbook.md

<!--
Drafter: D3 (Part III intro; §11 Waybill; §12 Roadbed; §13 Fieldbook; Appendix J)
Date: 2026-11-27
Sources read:
  planning/drafts/_DRAFTER_BRIEF.md
  planning/PLAN_SPINE.md (binding)
  planning/brenner/B8_adjudication_and_verdict_register.md (binding)
  planning/brenner/B1_network_twin_representation.md (in full)
  planning/brenner/B4_data_calibration_truth_signal.md (in full)
  planning/brenner/B7_cross_family_attack.md (C-B1-01..03, C-B4-01..03, CF-01, CF-04, CF-07, CF-09, §8)
  planning/research/R5_free_rail_data_sources.md (in full)
  MOR_CASE.md (Decision Contract, §4 E080-E096, Errata ERR-1..5)
  planning/idea_wizard/IW_codex_30_5_15.md (I-02, I-26)
  franken_mining COMPREHENSIVE_PLAN §11, §13 and Appendix J (structure and density only)
  frankensim crates/fs-evidence/src/color.rs:209 (Color), :848 (compose), :974 (check_regime);
  frankensim crates/fs-rand/src/lib.rs:135 (StreamKey), src/philox.rs:31 (philox4x32_10) - names checked
-->

### D3_waybill_roadbed_fieldbook.md

<!-- DRAFTER NOTES
1. Conflicts between sources (integrator D10 to resolve or record):
   a. R5 §2 says NARN "cannot support sidings and switches as discrete objects"; B1 finding 1 shows NET=S (8,692 US arcs) and NET=Y. Followed B1 (also AN-001).
   b. R5 §5 and E085 call Form 55 county-level spatial; ERR-2 / CF-09 / B4 P5 say Class I is at one HQ county. Followed ERR-2.
   c. R5 §3 "Filter on revisiondate" vs B4 EV-006 (re-stamping). Followed B4; PO-INF-7.
   d. TC Grade Crossings: R5 "last update shown April 2026" vs B4 P12 CKAN metadata modified 2024-12-09 with 2023 content. Recorded both.
   e. StatCan 23-10-0274 last release: 2023-04-14 (R5 key finding 2) vs 2023-05-05 (B4 P10).
   f. NRWN: catalog "January 28, 2026 update" vs files dated 2019-07-25 (B1 EV-022, R5).
   g. NARN trackage-rights fields: E080 says TRKRGHTS1-9; B4 P11 uses TRKRGHTS1-4; B1 EV-002 discusses TRKRGHTS1. Not resolved; §12 avoids a count.
   h. Form 71 15% denominator: B4 P13 gives 8,496 "No" of 56,795 rows including 647 nulls (14.96%, printed 15.0%); B7 calls it a rate among non-null rows (8,496/56,148 = 15.13%). Immaterial to the design; noted in §13.4.
   i. B4 lanes (pd, attr, odbl, internal, model-only, partner) vs spine lanes (Open/ShareAlike/Private). Mapped pd+attr -> Open with attribution sets; internal -> Private(Internal); model-only and quarantine are admissibility classes, not lanes (§11.6).
   j. B4 GATE-B4-HOLD-01 "beat max(B0,B1,B2)" vs B8 lowest-baseline amendment. Followed B8 (PO-INF-11, GB-INF-3). §21 owns GATE-B4-HOLD-01 and must apply the same rule.
   k. B4 HC-3 lacks the §236.0(d)(2) exception (C-B4-03). Amended in §13.5. The exact exception text was not in the inputs; OPEN-INF-3. R1: the clause text was read from the govinfo 2025 annual CFR edition and is quoted in §13.5; OPEN-INF-3 now asks for applicable approvals.
   l. B4 KILL-B4-06 timed at M2 vs spine M4 "Fieldbook joint model head-to-head". Placed GATE-INF-H2H and KILL-INF-1 at M4 with an M2 Test Track rehearsal.
   m. B1 GATE-NET-CARRIER at M1 vs spine M0 exit gate "carrier coverage". Split: GATE-NET-CARRIER (coverage, M0) and GATE-NET-BUILD (10-min build, M1).
   n. B1 H-012 identity freeze vs DR-1. Followed DR-1: IdContract::InternalOnly until GATE-NET-IDFREEZE.
   o. B1 RightKind::ReciprocalSwitching labelled "US 49 CFR 1145" vs ERR-4 (Part 1145 vacated). Kept the variant for contractual or historical instruments only. R1: Part 1144 is in force (ID-27, ID-5), so the variant also holds operative prescribed instruments (a §11102(c) order, the operative Part 1144 version); pending, vacated or hypothetical regimes create no right.
   p. B4 crate frr-flow (traffic field coupled to Fieldbook) is not in the spine crate map. §13 assumes the traffic field lives in frr-recon (§21). Integrator to confirm owner. R1: settled by ID-36; `frr-flow` is the Yard Check traffic-field crate (no asupersync, ~12k LOC cap) and `frr-recon` consumes it; §13.9 and the Part III table cite it.
   q. GATE-NET-PARTY target 95% vs the 89.5% alias baseline (C-B1-03). Target kept; flagged as not yet met. R1: ID-38 confirms; the gate row says it is expected to fail until the alias work lands.
   r. B1 PO-NET-7 rule "Between(published_k, published_k+1)" replaced per C-B1-01 by NotAfter / LagBounded / Instrument (§12.6 A3). R1: tightened to §6.3's constructors: dated witnesses at both ends and an enclosing lag limit for Between; a fitted quantile is a statistical estimate only; metadata-only gives Open.
   s. NARN hazard-exposure layer (R5 §2) vs OD-06: registered as Quarantined, never joined.
2. Items that could not be anchored (labelled HYPOTHESIS, TARGET or OPEN in the text):
   - The exact text of the §236.0(d)(2) exception (B7 calls it a continuation-approval exception) -> OPEN-INF-3. (R1: text now read; the open part is evidence of applicable approvals.)
   - Whether R-1 Schedule 700 splits miles by ownership class -> HYPOTHESIS in §12.7, checked at GATE-NET-RIGHTS.
   - Frequency of anchorless components, self-loops and parallel arcs in NARN (A-NET-8, OPEN-NET-14).
   - Existence of a measurable reporting-lag bound (A-NET-9, OPEN-NET-15).
   - Public sources for dispatching railroad and haulage rights (OPEN-NET-16).
   - NAIP 60 cm adequacy for siding and turnout audit (A-INF-5; R5 [U]).
   - Licence texts of StatCan, ORWN, CROR, INEGI, ATTRAPI monthly files, ERDC fused inputs, state GIS layers (OPEN-SRC-6, "to be recorded" cells).
   - Numerical TARGETs I set: false-join <= 0.5% (GATE-NET-IDFREEZE), epsilon_L = 0.5 nat (§13.7), stale-batch posterior >= 0.9 (PO-INF-8), learner gain >= 2% (KILL-INF-3), unexplained R-1 residual <= 5% (GATE-NET-RIGHTS), siding coverage band [0.60, 0.95] (KILL-INF-2), lag-study n >= 30.
   - Endpoints with "—" in Appendix J: no ID or URL was recorded in R5 or MOR_CASE; registration must capture them from the publisher.
3. New IDs for the integrator to register (gate register / crosswalk, Appendix B):
   - R1 additions: PO-SRC-10..12 (evidence cut, atomic admission, refusal basis); PO-NET-17..18 (rights query, linkage denominators); SRC-CA-019, SRC-MX-009, SRC-MX-010; new types Interpretation, AdmissionReceipt, RefusalBasis/RefusalRecord, LinkVersionRef, ObsWitness, LagAssurance, GroupRollup, LinkageDenominators, HandoffStatus.
   - Waybill: PO-SRC-1..9; GATE-SRC-EP724-ARCHIVE, GATE-SRC-EP724-XWALK (was GATE-B4-EP724-XWALK, split), GATE-SRC-FREEZE, GATE-SRC-HOLDOUT, GATE-SRC-MIRROR (was B1 GATE-NET-SRC), GATE-SRC-DRIFT (was GATE-B4-DRIFT-01), GATE-SRC-LIC (was GATE-B4-LIC-01); KILL-SRC-1..2; OPEN-SRC-1..8 (was OPEN-B4-07, -01, -05, -08, -15 where marked); A-SRC-1..6; GB-SRC-1..3; LIC-11 (new); deny class X-VULN-RANK (new).
   - Roadbed: PO-NET-1..16 (12-16 new; 7 amended); GATE-NET-LIC, -CARRIER (was G-NET-CARRIER), -BUILD (new, split), -REPLAY (new), -RIGHTS (new), -LIN, -PARTY, -PT, -BORDER, -LRS, -IDFREEZE (new, DR-1), -OSM, -IDENT; KILL-NET-1..5; OPEN-NET-1..3, 5..8, 10..16 (14-16 new; 4 resolved; 9 moved to §15); A-NET-1..10; GB-NET-1..4 (4 new); fixtures F-LIN-1..6.
   - Fieldbook: PO-INF-1..12; GATE-INF-RULES, -SYN, -SIDING (was B4 T-009), -H2H (DR-4); KILL-INF-1 (was KILL-B4-06), -2, -3; OPEN-INF-1..8 (was OPEN-B4-06, -16, -12 where marked); A-INF-1..8; GB-INF-1 (was B1 GB-NET-4), GB-INF-2..4; HC-1..HC-5 (HC-5 new; HC-3 amended); fixtures F-ID-1..3.
   - Refusal codes: RC-210 (was B4 FRR-REF-210), RC-106 (was B1 FRR-REF-106), RC-213 (proposed; R1: refuses a forbidden use of a flagged field, no longer whole sentinel rows), RC-1xx LaneCeiling (B1 Refused(LaneCeiling)). Numeric allocation belongs to the single registry (CF-07).
   - SRC IDs: SRC-NA-001..004, SRC-US-001..089 (gaps reserved), SRC-CA-001..018, SRC-MX-001..008, SRC-OSM-001..003; crosswalk to B4 S-* rows in §11.3.
4. Review round 2 integration (I2; log in planning/rounds/R2_integration_I2.md):
   - New SRC rows: SRC-US-090 (Lake County IL centerlines), SRC-US-091 (49 USC 21103), SRC-US-092 (77 FR 12408), SRC-US-093 (WSDOT 1:24K rail lines), SRC-CA-020 (TDIH weekly successor), SRC-CA-021 (TC 2025 annual-report origin dwell), SRC-CA-022 (TC Duty and Rest Period Rules), SRC-MX-011 (LFT railway chapter). Amended: SRC-MX-001 (schema, CRS, no segment ID), SRC-US-013/-014/-016, SRC-CA-006, SRC-CA-014, SRC-MX-010, SRC-US-021.
   - Item 2's "Whether R-1 Schedule 700 splits miles by ownership class" is now FACT (BNSF 2025 R-1, §12.7) and a known-answer fixture (PO-NET-16).
   - Item 1h (15.0% vs 15.13%): §13 now uses the non-null denominator 8,496 / 56,148 = 15.13% and treats it as a filing-response rate (GB-INF-2 rewritten; the round-1 card is kept as a labelled sensitivity).
   - New types: ReleaseSetManifest, SyntheticOrigin, OriginBinding, NetSelection, BorderKind, Side, MatchQuality, LinkedObject (Milepost, Bridge added), ExclusionReason, PrecisionAudit, LawRef, ExactSpeed, ScopedRuleReceiptRef, PtcEvidence, NonIdReason, AxisLevel; TrackClass and AuthSpeed restructured; Roadbed's own AsOf retired in favour of Gauge §6.3. EvidenceCutId, CivilInstant and TrackClassCode are pointed to §6.3, §6/§32 and §26, whose owners must register them.
   - New fixtures and rows: F-LIN-7; PO-NET-17 Canadian fixture extension; PO-INF-2 fixture extension. GATE-NET-BORDER in §12.14 is the authoritative text (§40 aligns).
   - LinkId minting moved to `frr.link.v2` birth keys (§12.6 A1); any other section quoting the v1 formula should cite §12.6.
5. Review round 3 integration (I2; log in planning/rounds/R3_integration_I2.md):
   - Round-history markers in the body are compressed to "r1/r2/r3" and one-line "was …" notes; the long history stays here and in the logs.
   - New types: SchemaContract, UnitInvariant, DriftKind, DriftVerdict, DriftCheck, DriftStat, CompletenessVerdict, Completeness, ReaderRunRef, LicenceEvidenceRef (§11.3); HandoffStatus, NetClass, `Interchange.ca_interchange` (§12.5); GrammarVersion, GrammarCard, CouplingSpec, TrafficFieldSampler, CapacityView, CapacityInputs, TrafficFieldSample, FunctionalReport, FunctionalOutcome (§13.8). `ClaimId` and `EvidenceCutId` are imported (§6.3, frr-core); `ProviderLaneId` is §28.7's.
   - Fix 9 (coordinator): PO-SRC-11 is proved at M0 at contract scope (BD-0029, WP-05 reference store, Waybill reference reader) and stays in GATE-SRC-FREEZE; BD-0073 re-proves it on the native shipped path at M1. Downstream readers enroll later (WP-08 at M0 exit, WP-29 at M1). "Current head", never "current receipt".
   - Fix 1 (coordinator): every PO-NET Verification cell names its milestone and proving bead. PO-NET-4 is split into an M0 exact-repartition part (for GATE-NET-REPLAY) and an M1 part (BD-0078). PO-NET-7, -12…-15 have M0 parts that need proving beads in BD-0042's closure (note for D10b).
   - Fix 8 (coordinator): §13.9 J now gives the siding intensity, its priors, the HC-4 likelihood, the one-observation-one-conditional rule and the loop owner (`frr-infer::joint`, traffic through the injected TrafficFieldSampler; no new Cargo edge). Topology families named (NarnInference fits, Generated evaluates). KILL-INF-3 is filed by WP-56's GATE-INF-H2H bead.
   - Notes for D10b/I6: BD-0031 needs BD-0010, BD-0026, BD-0029; BD-0068 joins the WP-08 reader enrollment receipts; BD-0073 depends on BD-0029; BD-0074 needs BD-0029; BD-0162 gains the scoped-outcome fixture; BD-0189 gains the 0.70 / 0.58 coverage cases and the underpowered ShareAlike case; BD-0219's acceptance evaluates the GATE-INF-SYN criteria; §40 rows for GATE-SRC-MIRROR, GATE-NET-PT, KILL-SRC-1 and KILL-INF-3 follow §11.14, §12.14 and §13.14.
   - Not verified (kept HYPOTHESIS): FRA Crossing Inventory Guide items cited for Form 71 report scope (PDF 403); BTS border-crossing definitions page and historical container table (403). The CTA straight-line radius reading is FACT [V-S] only (TLS failure on direct fetches).
6. Review round 4 integration (I2; log in planning/rounds/R4_integration_I2.md):
   - Review B: §11.3 sealed use and `max_uses: Option<u8>`; §11.4 promotion against head and roster, the commit-outcome matrix and the Form 71 combined-count witness (7 + 11 = 18, then 7 → 9); §12.6 A2 correspondence components with a reciprocal rekey, F-LIN-3 controls, PO-NET-3; §13.5 HC-1 jurisdiction cases (NOM-003 Tabla 13 Class 6 now [V]); §13.8–§13.9 one joint target with a finite traffic base support and the four-state known answer; rule 3's real-evidence path. Fresh-eyes #9: §13.7 step 2 combines model forms by D4 §21.4 ident step 3 (the authority).
   - Review D/F: §12.7 and SRC-CA-014 point to §26.4's dated Prairie branch; App. J intro, keys, J.7 legend and admission-check row; SRC-CA-013 publisher row; new SRC-CA-023 (Bank of Canada), SRC-MX-012 (Banxico FIX), SRC-NA-005 (Schotsman coupon traces, data rights OPEN-MAT-7).
   - Carry-over: `PartyId` newtype moves to `frr-core::key` (meaning stays here); `ExactSpeed` cited from D9 §32.2; `SmolStr`/`Uuid`/`Ratio` replaced by std types; held D10a text adopted for GATE-NET-LIN, GATE-NET-BUILD, GATE-NET-OSM (with OD-09), OD-04, OPEN-SRC-6, OPEN-NET-4, OPEN-NET-9; OPEN-SRC-1 aligned with OPEN-YARD-4 by period; OPEN-NET-16 made non-blocking for GATE-NET-RIGHTS; LRSF 2025 amendments dated to their 2026-01-13 effect.
   - I1/I3 hand-offs: §11.3 defines `VisibilityRelation`, `AvailabilityWitness` and `SeriesSegment`; §12.5 names what `NetSpanVersionRef`, `SpanSetVersionRef` and `LayerObjectVersionRef` address; the §21 support-algebra speed rule is a ratio of sums; PO-NET-6's M2 part and PO-NET-17's feed to PO-PLAN-1 are marked.
   - I4 hand-off (CO4-I4-4): §12.7 and SRC-CA-014 cite D7 §26.4's dated Prairie branches (`Expired` from 2025-03-20; Bill C-39 hypothetical only), and the operating-leg witness consumes D7 §26.10's rights-evidence row.
   - Not verified (kept HYPOTHESIS or [V-S]): FRA Crossing Inventory Guide 2025-01 readings (FRA PDF and an OMB-docket copy both 403 on 2026-11-28); the CTA straight-line radius reading, now HYPOTHESIS as in D7 §26.4 (was FACT [V-S]; the guidance page failed TLS again).
7. Review round 5 integration (I2; log in planning/rounds/R5_integration_I2.md):
   - Review B: §11.4 unit invariants on one population (BNSF 720 A–D vs 755 line 104 as a cross-schedule diagnostic) and the Form 71 movement population (Guide July 2016 read from the UNT web archive, now FACT); §11.4 step 6 and §12.6 A1 M0 exact NARN pin (`StructuralOnly` ceiling); §11.5 independent admission and per-mirror crosswalk, OPEN-SRC-1 and GATE-SRC-EP724-XWALK; §12.6 A7 identity versus proximity (BD-0077 potency, 30 accepted components); §13.8–§13.9 normalized grammar, `InfraMember` and `MeetPoint` feasible meets; §12.7 zone 4A control (CTA reading stays HYPOTHESIS); Part III index names `frr-plan-solve`.
   - Review F item 9: SRC-US-054 and the J.7 density row use §17.8's OETA semantics.
   - Fresh-eyes #2, #6, #8, #10: border crossing as its own facility keyed by `BorderCrossingId`, `Interchange` keyed by `InterchangeId`; NARN → R-1 mapping for PO-NET-16; WP-56 reference records, NAIP protocol, holdout partition, power and metrics (§13.11), new OPEN-INF-9; `Restriction` defined here (§15's kernel type is `UnitRestriction`).
   - Carry-over: GATE-NET-IDENT runner (BD-0237, filed by BD-0238; T-NET-4/5 inlined from B1); AN-002 and A-006 given "was" notes; `LicenceLane`/`Taint` placement pointer; 3DEP grade producer; type lint 104 → 0 non-opaque undefined names; CO5-I1-2 validity-membership rule in the operating-leg witness.
   - New IDs: SRC-US-094 (BNSF 2025 R-1 publisher copy), OPEN-INF-9. Not verified: CTA guidance (TLS and timeout again), NuRail meet-spacing figure (cited from the review), per-image NAIP dates, ROSA P 53568 contents, equality of FRA owner codes with NARN marks, SOO/KCSR filing split.
8. Review round 6 integration (I2, defects-only steady-state check; log in planning/rounds/R6_integration_I2.md):
   - Review B: item 5, `SnapshotId` binds every acquisition field and PO-SRC-4's two-retrieval fixture (§11.4 step 3); item 2, `ValidSpan` carries Gauge's `ValidWindow` with a basis per endpoint, the per-endpoint lint, A3 and the end-endpoint fixtures (the local CivilDate `Bound` is retired); item 4, `LocalServiceOnly { industries }`, `Restriction::EndpointRelation` and `EndpointBasis`, with the rights-query endpoint binding and the destination-substitution fixture; item 7, GATE-NET-PARTY decided by per-state crossing-to-span mark agreement, with A4 step 5 and PO-NET-15 naming the held-out mergers as potency (ID-38 wording kept); item 8, GATE-NET-OSM's on-fail is the synthetic Open fallback and KILL-NET-3 is judged separately; item 3, §13.11 paired superiority tests at the allocated level beside the 10% hurdle (size and power, aggregation, rule, PO-INF-11, GATE-INF-H2H).
   - Review F item 8 (D3 part): Schedule 720 column (d) is a per-category average at respondent-year support (App. J speed row, §13.3 speed row; checked on the BNSF 2025 R-1 text).
   - I1 hand-off CO6-I1-6: PO-SRC-10's dated control (§11.4 step 6 fixture, §11.9 step 5, PO-SRC-10 row) and the `VisibilityBasis` comment on D2 §6.3's optional actor cursor.
   - Carry-over: CO5-I6-2 (a), BD-0316 cited in §13.11's holdout partition. Own check: six PO-NET rows that still said "no bead yet" now cite BD-0041 / BD-0078 (§45). ID-40: all "reconcil*" uses are compliant. No new PO, GATE, KILL or OPEN IDs; new type names `EndpointBasis` only.
9. Round 7, external deep review (I2; log in planning/rounds/R7_integration_I2.md):
   - EX-01: publisher versions, candidates and bridges (§11.3 `PublisherVersion`, `PublisherRelease`, `SourceVersionCandidate`, `VersionBridge`, `ZoneCrosswalk`, `Allocation`, `PriceBasis`; §11.4 paragraph with the FAF FACT; coverage-table rows; §11.8; PO-SRC-13; App. J SRC-US-066 and J.9). FAF 6 released 2026-07-31 and FAF5.7.1 on 2025-08-15, read from archive captures of bts.gov (403 live) and the ORNL and FHWA hosts. ID-4 and the PLAN_SPINE FAF line went to the operator (CO7-I2-1), who amended both in r7 with that wording and "FAF 6"; §11.4, the §11.8 Tariff cell, SRC-US-066 and J.9 now cite the amended ID-4 (late hand-off; CO7-I4-2 also applied).
   - E12: semantic monitor modes (`SemanticMonitorMode`, `SemanticNull`, `AlarmScope`, `SemanticReview`); the quantile-δ₀ counterexample; the α_k restart thresholds; PO-SRC-9, GATE-SRC-DRIFT and KILL-SRC-2 amended.
   - OP-01: `RailProfile` and `StructureInterval` (§12.7) with the USGS DEM FACT; §13.3 grade row; B step 1; App. J elevation rows; PO-INF-13; OPEN-INF-10. OP-02: factored `ControlState` (§13.8) with the CROR 303(a)/(b), 505 and 507 FACT; HC-2 over dimensions; factored priors; PO-INF-14. OP-16: `FollowingAuthority` and `TrafficPattern` in `CapacityInputs`; the conditional 120-mi example and fleet-cycle known answers; HC-4 row, A-INF-1, PO-INF-15, OPEN-INF-11. OP-03 screening-index note. E01 consumer note in §13.7. EX-02 schema/adapter rule (§11.4) and the §13.10 family split. §9 item 5: SRC-US-024. CO6-I6-6 (c): NAIP coverage row.
   - Hand-offs received: CO7-I1-1…3 (region-semantics consumer in §13.7; FAF facts verified; names confirmed) and CO7-I3-2 (`StructureIntervalRef` key with the D6 `AssetId`; the §13.8 `ClearanceProfile` envelope form with `EnvelopeSide`, `EnvelopeBasis`, `CurveGeometry`, `ClearanceStatus` and `ClearanceProfileRef`, its curve-throw and cant comparison rule and fixture).
   - New IDs: PO-SRC-13, PO-INF-13…15, OPEN-INF-10…11; RC-220 (cross-vintage comparison without an admitted bridge) and RC-221 (grade requested on an unsupported rail-profile interval), handed to I5 (§31.7) and I6 (App. B.6).
-->

### D4_testtrack_yardcheck.md

<!--
Drafter D4 · 2026-11-27
Sources read: _DRAFTER_BRIEF; PLAN_SPINE; B8; B4 in full; B3 truth, observation, and qualification contracts; B5 disclosure and private-information contracts; B6 truth families and physics tests; B7 C-B4-01…03, C-B6-01, and cross-file resolutions; R4 §3; R5; MOR_CASE including errata; FrankenMining §§20 and 33; 49 CFR §236.0 as linked in B7.
-->

### D4_testtrack_yardcheck.md

<!-- DRAFTER NOTES
- Heading-first follows the assignment. The source comment follows the first heading.
- B8 §1.4 overrides B4's posterior-contraction classifier, county GTM ceiling, max-baseline comparison and H-007 status. MOR_CASE ERR-2 overrides E085/R5's spatial reading of Form 55. B7 and the cited §236.0 text add the continuation approval branch missing in B4.
- B4's RolePlan examples assign several source lineages two roles. The draft enforces one role per canonical source per method version. Same-source holdout experiments use companion versions with the relevant source removed from calibration.
- The assignment supplies the P02 80–97% band and the proportional-baseline KILL. The spine gives ≥200 worlds. The public B8 register does not state those numeric terms, and the raw P02 pass was out of bounds. Nominal 90% for the broad gate is a design choice to register. Retain the distinct B4 nominal-80% R-SC diagnostic.
- Disclosure operators require pinned reporting instructions and parity examples, including PUWS masking, Form 54 density basis, Form 71 observation vintage and EP 724 successor coverage. Independent county-integral transfer and the public NEI county/SCC payload are unresolved. No source archive, fixture execution or measured gate result is represented as completed by this draft.
- D10 register PO-GEN-1…6, GATE-GEN-SEAL/COVERAGE/SHORTLINE/INDEPENDENT, KILL-GEN-1, OPEN-GEN-1…4, A-GEN-1…6, GB-GEN-1…2 and TF-D. Crosswalk PO-GEN-1 to B4 PO-B4-06 and KILL-GEN-1 to B4 KILL-B4-05.
- D10 register PO-YC-1…8, GATE-YC-PARITY-01/SYN-01/HOLD-01/HOLD-02/PROSP-01/EP724-XWALK/NEI/PARTNER, KILL-YC-1…7, OPEN-YC-1…10, A-YC-1…6 and GB-YC-1…3. B4 predecessor IDs are inline. Keep GATE-SRC-EP724-ARCHIVE and KILL-PHYS-GYM in their owning sections. Link KILL-YC-2 to GATE-GEN-COVERAGE and the §28 rotation ledger to §14.4.
- Round 1 integration:
  - ID-40/MF-1: `ReconciliationReport` is now `YardCheckReport` with `YardCheckRow` and `YardCheckEvidence` (claim type per row, §39.2 `ClaimType`). Public legs and gates are typed Holdout validation, Prospective scoring or Parity; "Reconciliation" remains only on L5 / GATE-YC-PARTNER and on ledger bookkeeping (Treasury row). Fit levels renamed YF0–YF3 (ID-53) (was R0–R3).
  - KILL-GEN-2 (was B5 KILL-MIRROR-1; ID-26) restored in §14.9 with the report-cadence rendering contract in §14.4.
  - Pointer rows: KILL-YC-2 in §14.9 (canonical §21.9), KILL-PHYS-GYM in §14.9 (canonical §18.11, BET-7 falsifier), GATE-YC-EP724-XWALK (alias of the GATE-SRC-EP724-* pair), KILL-YC-7 (alias of KILL-INF-1).
  - `DrawAddress` retired in favour of §15.10 `DrawKey` (ID-46). New Yard Check rules: principal visibility cut (MF-2), MF-6 restriction on the proportional baseline, §10.2 registration before the target period, dependence-adjusted count (MF-11), coverage floors and fallback loss, series-level continuity receipts. §14.6 adds issuance and usefulness to coverage; §14.4 adds seed and roster commitments and lineage-grouped clustering.
  - B-file test IDs re-keyed (ID-23): T-YC-2, -3…-7, -11, -12, -14, -15 (was B4 T-0nn). D10 to add any missing App. B.5 rows.
  - The §40.3.4 nominal level for GATE-GEN-COVERAGE should read 90% (owner D10a).
- Review round 2 integration (I2; log in planning/rounds/R2_integration_I2.md):
  - B-13: synthetic origin travels in the authenticated Waybill admission envelope (`AdmissionReceipt.origin`, §11.3); PO-GEN-3 extended with byte-identical real/synthetic payloads and the cold/warm cache path.
  - B-7: §14.4 joint-information check for decision-facing mirror products; KILL-GEN-1 also fires on a planted decision-relevant joint shift (BET-6).
  - B-12: TF-D is now a class of independently reviewed mechanisms; BET-7 needs ≥ 2 eligible families; aliases, parameter variants and reseeds collapse to one family. PO-GEN-5, GATE-GEN-INDEPENDENT and OPEN-GEN-1 amended. §40's singular-family summary and WP-53's evidence description must follow (owners D10a, D10b).
  - B-5: the Form 71 renderer separates Item II.5 and II.6 and draws `tracksignaled` from overlapping causes.
  - D-1: roles apply to canonical outcome groups at each forecast origin (the seasonal-naive EP 724 comparator is legal; target aliases and revisions are not). This supersedes the third bullet above ("one role per canonical source per method version"), which is kept as history. MF-11 is now dependence-adjusted precision on the registered statistic; PO-YC-5 amended.
  - D-12: `CompatibilityReceipt` (Feasible / ProvenEmpty / Unresolved) on every `LikelihoodCheck`; ident steps 3–4 and PO-YC-3 amended with the disjoint-observation, empty-model and timeout fixtures.
  - Pointer rows for KILL-YC-2 and KILL-PHYS-GYM reworded to "Pointer to …" (VALIDATION_round1 multi-definition residual).
- Review round 3 integration (I2; log in planning/rounds/R3_integration_I2.md):
  - B-4: §14.4 EP 724 operator pins §1250.2(a)(1)–(2) and UP's dated methodology; PO-GEN-3 gains the 16⅔ h vs 15 h system-dwell fixture and the partial-week restatement. B-1: Form 71 combined-record and weekly-count rendering; the 7 + 11 = 18 fixture.
  - B-8 / R2 carry-over CO-4: `gen:shortline/v1` binds §17.3's `fx-flat-1`; GATE-GEN-SHORTLINE and GATE-YARD-1 cite one yard digest. BD-0158 consumes the BD-0084 seal receipt.
  - Fix 8: the five B4 misspecification variants are inlined in §14.4 (the stale batch is a separate sixth control); a state-DOT labelled-region renderer row supplies §13.6's labels.
  - D-4: Form 54 co-filing (49 CFR §225.23(c)) and EIS label lineage enter §21.4 enrollment, PO-YC-6 and GATE-YC-HOLD-01/02. FRA Guide ch. 7 item 23 stays HYPOTHESIS (PDF 403).
  - I5 companion edit: OPEN-GEN-4 resolved by §14.4 "Shortline-1-mini" (desks, action sets, horizon, terminal rule, regimes, scorer, budget 4²·4⁶·2⁷ = 8,388,608 ≤ 10⁷); hazard cards seal λ0 and θ per family (§14.3 `HazardCard`, §14.4). A §14 bead (I6) files the resolution ahead of BD-0170.
  - Round-history markers in the body compressed to "r1/r2/r3".
- Review round 4 integration (I2; log in planning/rounds/R4_integration_I2.md):
  - B-2: Shortline-1-mini enumeration budget, branch-reuse memoization (D8 §27.10), optimum semantics, same-action-space check and cache potency. B-3: Schedule 720 rendered as a longitudinal filing (§14.4 row, FACT and DESIGN; §21.4 row; PO-GEN-3). B-8: staggered Form 71 correction. B-9: `TopologySpec::NarnInference` binds the Roadbed `ProjectionReceipt`; §14.4 step 1 and PO-GEN-2 rewritten. D-5: §21.4 frozen comparison rule and PO-YC-6.
  - Fresh-eyes #4, #7 and #10 (BD-0153): Shortline-1 Davis, TE/DB and profile cards; `gen:corridor-fallback/v1`; §21.3 ident types, certificates, `Qualification` and `ValidityDomain`; §21.4 authority, M1 scope, default tolerances, step 4's three-way distinction and the BET-1 roster.
  - I1/I5 hand-offs: `ScenarioSpec`/`ScenarioObject`; hazard-card bins, `q` and exposure bounds; `selection_family` in the roster commitment; EP 724 speed as a ratio of sums; GATE-YC-PROSP-01 consumes D2 §10.5's contrast (GATE-EPI-6 sequential only); §7.2 role citations.
  - CO3-10: held register text adopted for GATE-GEN-SEAL, GATE-GEN-SHORTLINE, GATE-YC-SYN-01 (now M2), -PARITY-01, -HOLD-01/02, -PROSP-01, -PARTNER, KILL-YC-3/4; KILL-YC-7 alias text corrected. CO3-op-3: §21.4 EP 724 row uses D5 §17.8's carrier-method projection.
- Review round 5 integration (I2; log in planning/rounds/R5_integration_I2.md):
  - Review B: R-1 720/755 rendered from unlike populations with the BNSF 2025 known answer and the total-row failure (§14.4; L1; GATE-YC-PARITY-01 through BD-0290); Form 71 movement population rendered (§14.4); hazard exposure bounds moved from the card to a `ComparisonRangeReceipt` (§14.3–§14.4, mini bullet); OPEN-YC-5 and §21.4 EP 724 step 3 synced with D3's OPEN-SRC-1 and per-mirror crosswalk.
  - Review D: item 3, `InfeasibilityCertificate.problem`, Farkas multipliers on indexed canonical inequalities, the certificate rule, the profile-threshold direction rule and step 3's cross-form resolution test (BD-0157 cases); item 12, the precision paragraph consumes §10.5's receipt (GATE-EPI-6 sequential only).
  - Fresh-eyes #9: `gen:shortline-mx/v1` (§14.4). CO5-I1-1: `Qualification.gate` is a `GateBinding` with the `GateUseDecision` digest; GATE-YC-PROSP-01 cites the confirmation-family receipt. CO5-I5-4: complete eligible crew rosters in the mini.
  - Type lint (CO4-I6-3): 52 → 0 non-opaque undefined names (opaque 61 → 64: `PartyId`, `PopulationRef`, `FirmId`) (`DeterminismClass` → `Determinism`, `ClaimAbout` → `About`, `ValidTimeRange` → `ValidWindow`, `ForecastCommitment` → `ForecastRegistration`, `ReportAccess` → `AccessClass`, `ValueBounds` → `QuantityBounds`; the rest defined in place). CO4-I6-2: AN-005 cited as B2's.
- Review round 6 integration (I2, defects-only steady-state check; log in planning/rounds/R6_integration_I2.md):
  - Review B: item 1, the `TruthWorld` bundles become WP-15-owned sealed input tables (`OperatingSetup` replaces `KernelInitialState`; `NetworkRealization { graph, inherited, infra }`), which removes the WP-15 → WP-22/WP-30 type cycle; `AuthorizedTruthProjection` gains arm, committed prefix and fact rows, and the render paragraph and §14.5 row say who supplies them; item 6, GATE-GEN-COVERAGE and the KILL-YC-2 retry use the eligible-target denominator (§14.6, owner rows); item 3 sync, the KILL-YC-7 alias names the paired superiority test.
  - Review D item 5: §21.6's T-YC-11 closure compares a population-aligned full-population interval with [0.8R, 1.2R] (kill, consistent or unresolved), BD-0243 files it at M4 with three controls; KILL-YC-6 and OPEN-YC-6 synced.
  - Carry-over CO5-I6-2: (b) the Mexican family's bead is BD-0308 (WP-55) and the corridor family's is BD-0291; (c) new world card `gen:two-district/v1` (§14.4) for BD-0296's second arm. No new PO, GATE, KILL or OPEN IDs.
- Round 7, external deep review (I2; log in planning/rounds/R7_integration_I2.md):
  - EX-02: §14.4 "Dependencies by purpose" (generated family on the pure schema only; Roadbed-derived family keeps adapters; qualification edges kept). A-06: TF-E and §14.4 "Adversarial mechanism discovery" (`MechanismProposal`, `MechanismAdmission`, `AdmissionCheck`, `AdversaryBudget`, `HeldOutMechanismSet`), PO-GEN-7, GATE-GEN-ADVERSARY (M5), KILL-GEN-3, OPEN-GEN-5. A-07: `gen:mine-rail/v1` world card (M6) on D9 §34's `IndustrialScenarioContract`.
  - OP-05: Shortline-1 local-work maneuver fixture (D5 §17.6 `ManeuverWitness`); OP-01: the DEM and lidar analogue renderer and the profile card as a synthetic `RailProfile` with a level bridge; P-11: the tariff book cites D7 §22.8.1's clock law (no restatement existed). OP-13: no T2b energy balance is stated in §14, so no edit.
  - E11: §14.6 SBC test quantities, mutants, exact oracle and power; GATE-YC-SYN-01 amended; PO-YC-10. E01 (CO7-I1-1): `LikelihoodTolerance.semantics: RegionSemantics`, the `BoundBasis`/`BoundStatus` scope comments, §21.4 "Region semantics", PO-YC-9. E14: §21.4 step 6 on `MeasurementAction` and the strongest supported belief object. DR §9 item 2 derivative: truth economic event stream (§14.3 rows, `InitialCashState`, §14.5).
  - Hand-offs received: CO7-I1-1 (a)–(e); CO7-I3-2 (d) (Shortline-1 structure ratings, clearance profiles, dated block windows and declared duty histories; the OP-05 fixture is FX-KERN-15's Shortline-1 instance); CO7-I5-7 (a) (`ExecutionManifest.held_out` is the `HeldOutMechanismSet` commitment digest; TF-E confirmation excludes discovery-seen mechanisms per D8 §28.8, RC-852); the §14.5 sandbox connector row also serves D8 §29.8's standing arm (DR P-04).
  - New IDs: TF-E, PO-GEN-7, GATE-GEN-ADVERSARY, KILL-GEN-3, OPEN-GEN-5, PO-YC-9, PO-YC-10. No new refusal codes (RC-201 is reused for an uncalibrated confidence label).
-->

### D5_trainsheet_tripplan_hump_crew.md

<!--
Drafter: D5 (Part III §15 Train Sheet with Timetable and T0, §16 Trip Plan, §17 Hump, §20 Extra Board).
Date: 2026-11-27.
Sources read:
- planning/drafts/_DRAFTER_BRIEF.md; planning/PLAN_SPINE.md (binding); planning/brenner/B8_adjudication_and_verdict_register.md (binding).
- planning/brenner/B2_simulation_kernel.md (read in full, lines 1-1200).
- planning/brenner/B7_cross_family_attack.md (C-B2-01..04, CF-01..09, disagreement register, §10).
- planning/research/R4_asupersync_suite_and_gym_survey.md (§0, §1.4, §2.1 solver checks); R5_free_rail_data_sources.md (EP 724, AgTransport, Form C, gaps).
- deep-research-results-chatgpt.md (Sections 6-10, 26-28; lines 90-224 and 420-559).
- planning/idea_wizard/IW_codex_30_5_15.md (I-01, I-05, I-09, I-10, I-14).
- MOR_CASE.md (E001-E102, U01-U07, Errata ERR-1..5).
- B3 (§9.3-9.6 decision points, desks, refusal families), B4 (P5, P7, P8, P9, EV-011), B5 (Leg, DivisionRule, DemurrageRule, posting slots), B6 (H-006, typed effects at B6:703-706, FrictionState B6:533), B1 (SpanRef B1:719, lineage_root B1:661).
- Mining plan §15 Pushback (PlanCertificate, mining:2260), §16 Headframe, §19 Muster (structure and density).
- Model-project checks (read-only): frankenscipy fsci-opt Cargo.toml, linprog.rs:208, lib.rs:874 and :1686; franken_networkx network_simplex_int.rs:799; franken_mining crates/fmine-lp/Cargo.toml.
- Web checks of the statute cited in the inputs (B2 W1; B7 C-B2-02): https://www.law.cornell.edu/uscode/text/49/21103 for 49 U.S.C. §21103(a)-(e), and https://www.law.cornell.edu/uscode/text/49/21101 for the §21101 definitions.
Round 1 (integrator I3, 2026-11-27): integrated planning/rounds/R1_review_C.md items 1-15, the D10a §40.6 and D10b App. H.2.3 rows that target this file, and the ID-48 MF-5 assignment. Primary sources re-read for that round:
- FRA final interpretations, 77 FR 12408 (2012-02-29), https://www.govinfo.gov/content/pkg/FR-2012-02-29/html/2012-4732.htm (§§IV.A, IV.B, IV.E.6, V.D.1);
- FRA securement final rule, 80 FR 47350 (2015-08-06), §IV hours-of-service discussion and footnote 16;
- Transport Canada, Duty and Rest Period Rules for Railway Operating Employees (page modified 2026-04-29), https://tc.canada.ca/en/rail-transportation/operating-federal-railway/railway-employee-work-rest-rules-medical-rules/duty-rest-period-rules-railway-operating-employees;
- Ley Federal del Trabajo arts. 248 and 252 (última reforma DOF 14-05-2026), https://www.diputados.gob.mx/LeyesBiblio/pdf/LFT.pdf;
- STB EP 787 final rule, 91 FR 25141 (2026-05-08), https://www.govinfo.gov/content/pkg/FR-2026-05-08/html/2026-09189.htm (preamble read; §§1251.1-1251.2 text not read);
- STB rail service data page and change log, https://www.stb.gov/reports-data/rail-service-data/;
- INFORMS RAS problem repository, https://connect.informs.org/railway-applications/new-item3/problem-repository16;
- model projects (read-only): franken_networkx network_simplex_int.rs:69 and :799; frankenscipy fsci-opt lib.rs:1686 and Cargo.toml:19; frankensim fs-rand philox.rs:31.
Round 2 (integrator I3, 2026-11-27): integrated planning/rounds/R2_review_C.md items 1-6 and 9-12 (items 7, 8, 13 and 14 target D6), the fresh-eyes items for this file (planning/rounds/R1_validation_fresh_eyes.md §1.5 WP-19 #1-#9 and fixes 3, 5, 6(a), 7 and 10) and the ID-57 package-split ruling. Primary sources read for that round:
- STB EP 787 final rule, codified §§1251.1-1251.2 (govinfo HTML of 91 FR 25141, https://www.govinfo.gov/content/pkg/FR-2026-05-08/html/2026-09189.htm; the federalregister.gov page redirected);
- 49 CFR §§232.205, 232.209, 232.211 (LII, https://www.law.cornell.edu/cfr/text/49/232.205 and siblings);
- Transport Canada, Railway Freight and Passenger Train Brake Inspection and Safety Rules, Part II (https://tc.canada.ca/en/rail-transportation/rules/2022-2023/railway-freight-passenger-train-brake-inspection-safety-rules/part-ii-brake-test-requirements-0);
- NOM-005-ARTF-2023 §§2.5-2.8 (https://sidof.segob.gob.mx/notas/docFuente/5711432);
- Transport Canada Duty and Rest Period Rules ss.3.1, 8.1-8.4, 9.1-9.3, 10.1 (re-read) and the TC application document (Q8.4; the 6- and 27-day accumulation).
Round 3 (integrator I3, 2026-11-28): integrated planning/rounds/R3_review_C.md items 1-6, 11, 12 and 14 (items 7-10 and 13 target D6), R2 carry-over CO-8, R3 carry-over CO3-5 and CO3-6, the round-2 fresh-eyes items for this file (planning/rounds/R2_validation_fresh_eyes.md §1.1, §1.4, §3 J10/J11, §4.1 Flow A, §4.2 Flow B; fixes 4, 6 and 7) and I5's D8 companion edits (RC-406, RC-721, `CrewCallAction`). Primary sources read for that round:
- FRA final interpretations, 77 FR 12408 (govinfo HTML), §§I, IV.B.8, IV.D, V.C.1-V.C.4;
- 49 U.S.C. §21103(d) (LII); 49 CFR §228.19 (official annual CFR on govinfo, 2025 edition; the eCFR page redirected to an automated-access block and was not worked around);
- Transport Canada Duty and Rest Period Rules (page modified 2026-04-29): passenger effective dates and Part E s.14;
- Railway Interswitching Regulations, SOR/88-41 ss. 2-6 (Justice Laws, current to 2026-11-12);
- Union Pacific EP 724 methodology (2022-03-01) and CPKC EP 724 methodology (2025-05-28), STB-hosted PDFs, text extracted locally.
Round 4 (integrator I3, 2026-11-28): integrated planning/rounds/R4_review_C.md items 1-6, 8, 10 and 12 (items 7, 9 and 11 target D6): §15.7 rights check, §16.6 rights row and PO-PLAN-1 fixture; `DutyProposal` and §20.5 item 7; §16.9 custody on the qualifying event and PO-PLAN-7; the §16.7 itinerary producer, checker and `NoItinerary`; the §15.4.4 private action lifecycle and PO-KERN-15; ordered cut access (`TrackEnd`, `CutAccess`); §20.4 Canadian extensions and GATE-CREW-4; `NormalizedPeriodic` and the release-only control; the frozen TA-4 window and GB-YARD-2. Also CO3-11 (GATE-KERN-8, GATE-KERN-9, KILL-KERN-CONT, OPEN-KERN-9, OPEN-YARD-4 held text adopted; deny-list), CO3-10 (1) and (9) (OPEN-NET-9 row, OPEN-YARD-4 alias), and R3 fresh-eyes #1 (§15.4.5 `Construct` and `PossessionProgram`), #4 (T2b content, PO-MICRO-4 tolerance, GATE-MICRO timing) and #5 (continental v0 specification). Log: planning/rounds/R4_integration_I3.md. Sources read in round 4 (via a research subagent, no header spoofing, no refusals): LRSF art. 2 (diputados.gob.mx PDF); Transport Canada duty and rest rules page and application document, ss.7.6-7.10; FRA rosap 32572 landing page; Crossref record for doi:10.1016/j.trb.2006.02.003; 77 FR 12408 §IV.A (govinfo HTML).
Round 5 (integrator I3, 2026-11-28): integrated planning/rounds/R5_review_C.md items 1-7, 9, 10 and 11 (items 8 and 12 target D6): `AuthorityView::movement_duty` and `check::movement` on a `DutyProposal`; crew-call reservations and PO-CREW-2; en-route brake coverage; one boarding cutoff; executable disruption cases with `CrewPowerPackage`; PO-PLAN-2's permitted crew imports; `InterchangeDocumentation` and the pinned attempt roster; Canadian night-duty fitness and mitigation; US-E contact versus report eligibility; GATE-KERN-8's two outcomes. Also the R4 fresh-eyes items assigned to I3 (planning/rounds/R4_validation_fresh_eyes.md §1.3, §1.4, §3 Flow D, §4, §6 #2-#5 and #10): one evidence-driven border-crossing and customs-hold model (§16.9); the `ReplayOracle` signature, constraint-registry and service-module writers, T2a tonnage at M1, GATE-PLAN-2 split, `gen:plan-parity-small/v1` and the synthetic hazmat rule; the Canadian ss.7.2-7.11 terms, clause types, crossing-crew model and milestone moves (§20.3-§20.5); GATE-CREW-3's runner; `PlanViolation` and `UnitRestriction`. R4 carry-over rows CO4-I1-1, CO4-I4-1, CO4-I5-4, CO4-I2-6, CO4-I6-1/2/3/4/6 and R5 rows CO5-I1-3 (§17.8 OETA known answer), CO5-I5-1 (`TruthView`, `PendingEffect`, `AppliedPart` and `ActuationOutcome::Partial` in §15) and CO5-I5-2 (one `roster::eligible` predicate, the Canadian certificate kinds and the `LastPerformed` witness, §20.3 and §20.6; PO-CREW-6 amended). The R15 type lint for this file went from 95 non-opaque undefined names to 0 through supporting-declaration blocks in §15, §16, §17 and §20 (CO4-I6-3). `Tick` is now D9 §32.2's newtype. Primary sources read for that round: Transport Canada Duty and Rest Period Rules ss.3.1, 7.6-7.11 (re-read); SOR/87-150 ss.2, 5 (Justice Laws, current to 2026-11-12); 49 CFR §232.207 and NOM-005-ARTF-2023 §§2.6, 2.9, 2.10 and TC Part II §§13.1-13.2 (as cited by the review, checked); 49 U.S.C. §21103(e) and 77 FR 12408 §§IV.C, V.A; SOR/2026-141 ss.2, 3(4), 5, 6 and 24 and SOR/2026-142 s.1 (Canada Gazette Part II, 2026-07-01, read 2026-11-28). No refusals were met and no headers were spoofed.
Round 6 (integrator I3, 2026-11-28): integrated planning/rounds/R6_review_C.md items 1-5 and 7 (items 6 and 8 target D6), a defects-only pass: shared types moved to the graph root (§15.3 rows for `StreamNamespace`/`RangeSpec`, `EventBudget`, `OwnerClass`/`WeekTime`/`LocalService`/`IndustryStop`, and, same defect class, `AdhesionClass`/`MicroVariant` in `frr-micro::table`; `Blake3` world and trace digests and `Determinism` in the replay schema); dated boarding cutoffs (`StopPlan`, `RunOccurrence`, `TripLeg.board_at_stop`, `YardEvent::BoardingClosed`, §17.5 cutoff producer); `ReportForDuty { employee, action }`; `TonnageRatingRow` and the M1 tonnage producer; `UnitRestriction` identity and selector with `RestrictionApplied`/`RestrictionCleared`; `CrewContact` in the journal, its view and delivered timekeeping. Also the R5 carry-over rows for I3: CO5-I2-4 (OPEN-YARD-4 synced to OPEN-SRC-1; §16.9 border crossing applied by I2; §15.18 Fieldbook row; the `gen:shortline-mx/v1` crew card), CO5-I4-7 (`CustomsPredicate`, `CustomsAuthority`, the §26.9 TC, reading and brake rows, `Some(Ca)`) and CO5-I6-3 (BD-0318, the KILL-CREW-PAIRING runner, BD-0175 and BD-0304 placements). Round-6 hand-offs: I1's CO6-I1-5 (KILL-KERN-CONT adopts D1 BET-9's census, filed by BD-0244), and I2's CO6-I2-3 (the §15, §16, §17 and §20 consumers decode D4 §14.3's sealed WP-15 input tables; §15.18's §14 row projects committed events for operator cards; `gen:two-district/v1` in §20.9 and GATE-CREW-3; §16.6's rights row reads D3's endpoint relation and `ValidWindow`), and I5's CO6-I5-6 (`PrivateReason::CrewCallConflict` → RC-722 with its §15.8 row, closing §20.3's conflict cause; §16.7's delayed-miss-report witness; the `TripPlan` variant names `car.itinerary/1`), and I6's CO6-I6-1 (§15.5 and §16.4 name the trusted composition that injects the `ReplayOracle`, per D10b §44.5: `frr-harness`'s evaluator composition for BD-0216, never `frr-agent-ref`). Round 6b (R6 fresh-eyes #4, #8, #11): §15.11's `Construct` and §16.6's path oracle accept a D3 §12.5 `InfraSpec` overlay; `BorderScript.release_profile` (§16.9); `E_MAX`'s default, the zero-delay registry row schema and the `SAME_TICK` handler derivation (§15.4.6, PO-KERN-6, OPEN-KERN-11). Primary sources read for that round: 49 CFR §213.237(a) (govinfo 2025 annual edition) and DOT/FRA/ORD-88/13 (UNT web-archive copy; rosap and the FRA copy returned HTTP 403 to a plain tool client and were not worked around), both for D6. No headers were spoofed.
Round 7 (integrator I3, 2026-11-28): integrated the deep review (FRANKEN_RAILROADS_DEEP_REVIEW_AND_PROPOSED_REVISIONS.md), items OP-01…OP-15, OP-17, P-01, A-03, A-04 and A-05 for D5 (D6 carries OP-03, OP-06, OP-07, OP-17, OP-18 and E04 inputs). §15: `ControlState` behind the method projections (OP-02); `OccupiedInterval`, `SeparationWitness` and `CouplingAuthorization` in shared units (OP-04, PO-KERN-21, FX-KERN-11); `SecurementProof` and its invalidation and release (OP-07, PO-KERN-22, FX-KERN-12, OPEN-KERN-12); address-unique, value-free draws (OP-14); `InterventionBody::Mechanism` and `WaitDependency` (A-03, GATE-KERN-10); stored draft-gear energy and the ε_abs + ε_rel·G residual (OP-13, PO-MICRO-4, FX-KERN-13); `PneumaticState`/`PneumaticSupport` (OP-06, PO-MICRO-6, OPEN-MICRO-5); line versus mass-weighted train grade from D3's `RailProfile` (OP-01, PO-MICRO-7, FX-KERN-14); T1 boundary ports with four ledgers and circulation (OP-08, PO-KERN-23, T-KERN-11 rewritten). §16: `EquipmentRouteCompatibility` (OP-03, PO-PLAN-10, FX-KERN-18); the dated Blocking family (OP-09, PO-PLAN-11); `EquipmentSuitability` and conditioning (OP-17, PO-PLAN-12, GATE-PLAN-6, KILL-PLAN-SUIT); `ClaimSource::Reservation` (A-04); constructive witnesses for design search (A-05); GB-PLAN-3's units (OP-15); `FilingReceived.step` (CO6-I4-13). §17: `BlockTrackAssignment` (OP-09, FX-KERN-16); `ManeuverWitness` and `LocalWorkPlan` (OP-05, PO-YARD-7, FX-KERN-15); inspection versus pressure readiness; standing-cut securement. §20: the composed Mexican profile and RC-415 (P-01); `DutyHistory` (OP-10, PO-CREW-10); schema-only `hos` and the symbol-level gate (OP-11); employee-hour staffing (OP-12, PO-CREW-11; FX-KERN-17 covers both). New refusal codes RC-410…415 and RC-731…734 (§15.8). Primary sources read with a plain client: eCFR 49 CFR §§232.103(n) and 237.71 and FR Doc. 2026-08254; the Union Pacific allowable-gross-weight page and *Industrial Track Specifications* (April 2026); CROR rule 105 and its definitions; the official LFT (DOF 14-05-2026) arts. 58–69 and 181 and the DOF 01-05-2026 decree's transitorios. railroads.dot.gov returned HTTP 403 for DOT/FRA/ORD-24/18; it was not worked around, and the report was read from a railwayage.com copy (labelled in §15.13). SCJN thesis 242875 was not read and stays HYPOTHESIS. No headers were spoofed. Log: planning/rounds/R7_integration_I3.md.
-->

### D5_trainsheet_tripplan_hump_crew.md

<!-- DRAFTER NOTES
Conflicts between sources (and how this draft resolved them):
1. B2 HOS: CrewLaw's 276 h cap counted on-duty time only. 49 U.S.C. §21103(a)(1) counts on-duty, limbo and other mandatory service. B2's 30 h limbo cap omitted the (c)(1) wording "following a period of 12 consecutive hours on duty" and "not including interim rest periods". Both corrected in §20.4. The (c)(1) reading was OPEN-CREW-5; round 1 (R1 review C item 1) adopts FRA's published interpretation (77 FR 12408 §V.D.1) as the default, with the literal reading as a labelled sensitivity. Logged as R1 I3 P1; ruled by ID-52, which amends ID-28 item 2 (§20.4).
2. B2 PO-CREW-01 checked the alarm (B7 C-B2-02). Replaced by PO-KERN-18 (must-stop guard) plus PO-CREW-1 (independent verifier on actual intervals).
3. B6:530 says modern Davis coefficient sets are copyrighted [U]. B2 cites the RP-548 coefficients via W3. Both are kept, as OPEN-MICRO-3.
4. R4's table shows the frankenscipy workspace pinning asupersync 0.7.0, while the spine says frr-plan has no asupersync dependency. Checked: fsci-opt's own Cargo.toml has no asupersync dependency. Was (round 0): solvers behind a feature of frr-plan. Now ID-57's package split; §16.4 "History" is the single retelling (round 3 bloat fix). Round 2 removed the "proposed" wording from §15.3, §15.5 and §16.4.
5. B2 performance numbers corrected per C-B2-04:
   - B2 GATE-KERN-01 2 µs/event versus 40 min/sim-year (split into a floor, GATE-KERN-1, and a target, GATE-KERN-8);
   - T2a "about 10⁴ train-h/s" corrected to 2,778;
   - E102's 100-230 s/day corrected to 44-107 s (ERR-1).
6. B2 refusal codes (-101..-140) collide with B3 family meanings (CF-07). Re-keyed in round 0 to proposed private codes RC-701..705 plus a sixth (was RC-706), integrity codes RC-522..524 plus a fourth (was RC-521), RC-608, RC-241, RC-131 and RC-132. Round 1 applies App B.6 and ID-42: RC-720 (was RC-706) and RC-730 (was RC-521), both 7xx, round-0 numbers tombstoned; RC-610 (was D5 RC-608; RC-608 is D8's "stale belief revision"); RC-701..705, RC-522..524, RC-241, RC-131 and RC-132 unchanged. (Rewritten r4 so tombstoned numbers appear only in "was" notes, CO3-11 (5).)
7. B2 RNG mapping (tile = 32-bit entity) is not slot-stable. The new Philox counter layout means fs-rand draw goldens do not transfer; only the core KAT does.
8. B2 oseq widened from u32 to u64. The A-004 snapshot estimate rises from about 287 to about 295 MB (A-KERN-4).
9. B2 GATE-REALITY ("no-claim" everywhere) is superseded by CF-05 scoped claims (GATE-KERN-7). Form 55 is used only as a system × month marginal (ERR-2, CF-09).
10. R5:194 treats EP 787 as a separate collection; DR:156 describes the 2026 modernization as adding ETA and spot-and-pull measures to the EP 724 data. This draft followed R5 and raised OPEN-YARD-3. Round 1 cites the docket directly (91 FR 25141, 49 CFR Part 1251; ID-32): EP 787 adds OETA and ISP reporting for Class I carriers (§17.2, §17.8).
11. DR:206 treats 49 CFR Part 1145 as live, which conflicts with ERR-4. It is not used here.
12. R2 review C cites "ID-52" for the package split. The review was written before ID-52 was split; this draft cites ID-57 for the package split and ID-52 for the limbo reading.
13. Fresh-eyes WP-19 #7: round 1 typed `YardSpec.evidence` as `EvidenceColour` with Synthetic/Estimated/Partner variants, colliding with Gauge's `EvidenceColour` (§7.2). Round 2 renames the origin field to `YardDataBasis` and reuses Gauge's type for the colour. The other `EvidenceColour` uses in this draft (AuthorityUnit, StreamSpec, PlanCertificate) already meant Gauge's colour and now say so.
14. Fresh-eyes fix 6(a): `UsageEvent::Fuel` was keyed by loco here and by train in §23's `TypedEvent::Fuel`. Round 2 keeps the kernel key on the locomotive (it owns the fuel state) and adds `train: Option<EntityKey>` attribution, so Paymaster's train-keyed summary is a grouping of kernel events.
15. I5 companion edits (D8 round 2): §15.7's `DispatcherView` is implemented in `frr-gym` over a per-recipient `BeliefCut`, not in `frr-belief` (D8 §27.8, §35.2), so `frr-belief` has no kernel edge. §15.4.4 now defines the truth-stopped state D8 §27.6 rule 4 relies on (`RunState`, `TruthStop`, `HeldEffect`, `close_held`, `ActuationOutcome::HeldAtStop`), with FX-KERN-9.

Unanchored or drafter-chosen items, all labeled in the text:
- Every GB substituted value marked illustrative: prices, the $2,000 uncovered-call cost, yard times and rates, the unit-train circuit.
- TARGET thresholds chosen by the drafter:
  - GATE-KERN-5 (50 ms p99), GATE-PLAN-3 (2% gap), GATE-PLAN-5 (rank correlation 0.6);
  - TA-1D (1% regret), KILL-CREW-PAIRING (10%), the T-CREW-1 expectation (1.5×), A-YARD-5 (±10%).
- HYPOTHESIS items:
  - fixed-point T2a-live as D0 (PO-MICRO-5);
  - A-KERN-10 (round 0: stop in place; round 1: the admitted stopping, securement and relief envelope is conservative; location limits not modeled);
  - per-cut yard event sufficiency (A-YARD-3);
  - Canadian regime structure (round 1: text read; the three added clause types are HYPOTHESIS sufficient);
  - three-process fatigue model validity for rail T&E;
  - existence and redistributability of published blocking and yard benchmark sets (OPEN-PLAN-1, [U]); round 1: existence verified (INFORMS RAS 2014, 2019, 2024), use terms still open.
- Secondary-source FACTs (DR lines), labelled FACT[U] in round 1 per D1 rule 4: CPKC 8.4 h dwell, the two-person crew rule status, the 2026 national agreement, the CROR revision date. Canadian rule dates are now FACT from Transport Canada directly.

IDs for the integrator (D10) to register:
- PO: PO-KERN-1..20 (19 and 20 added in round 1); PO-MICRO-1..5; PO-PLAN-1..9; PO-YARD-1..6; PO-CREW-1..9.
- GATE: GATE-KERN-1..8; GATE-MICRO-1..3; GATE-PLAN-1..5; GATE-YARD-1..3; GATE-CREW-1..4.
- KILL: KILL-KERN-PDES, KILL-MICRO-LIVE, KILL-KERN-TASKS, KILL-KERN-FSDEP, KILL-KERN-D0, KILL-PLAN-COLGEN, KILL-PLAN-STATIC, KILL-YARD-QUEUE, KILL-YARD-MICRO, KILL-CREW-PAIRING, KILL-CREW-FATIGUE.
- OPEN: OPEN-KERN-1..11; OPEN-MICRO-1..4; OPEN-PLAN-1..5; OPEN-YARD-1..4; OPEN-CREW-1..6.
- GB: GB-KERN-1..4; GB-MICRO-1..2; GB-PLAN-1..3; GB-YARD-1..2; GB-CREW-1..3.
- A: A-KERN-1..11; A-MICRO-1..3; A-PLAN-1..6; A-YARD-1..5; A-CREW-1..5.
- Tests and fixtures:
  - new: T-KERN-12..T-KERN-17, T-KERN-1b (were T-012..T-017 and T-001b, continuing B2's numbering), T-PLAN-1, T-YARD-1, T-CREW-1;
  - amended: T-KERN-8, T-KERN-10 (were B2 T-008, T-010);
  - round 1 re-keyed every bare B2 test ID in this draft to T-KERN-n (D10a App B.5, ID-23; §40.6 #29), and B3/B6 references to T-GYM-n and T-ASSET-n;
  - fixtures FX-KERN-1..8 (6..8 added in round 1);
  - US HOS clause IDs US-A1..US-E.
- Refusal codes after App B.6 and ID-42 (OPEN-KERN-9 awaits only the adoption receipt; ID-42 settled the families, r4): RC-701..705, RC-720 (was RC-706), RC-730 (was RC-521), RC-522..524, RC-610 (was D5 RC-608), RC-241, RC-131, RC-132. Round 3 cites D8's RC-721 and RC-406, and uses RC-603/RC-604 for `ForkRefusal`.
- Registries: registries/zero_delay_edges.toml, registries/frr-streams.toml, registries/plan_constraints.toml; round 2 adds registries/entity_kinds.toml (the `EntityKind` values, including `Cut`) and registries/d0_record_families.toml (D0 witness record families).
- Round 2 IDs and fixtures: no new PO, GATE, KILL or OPEN IDs. New fixture names `fx-flat-1` and `fx-hump-1` (§17.3), and FX-KERN-9 (truth stop, §15.4.4; I5 companion edit for D8 §27.6 rule 4). Extended: PO-KERN-2, -15, -17, -18; T-KERN-12; PO-MICRO-3; PO-PLAN-1, -8; PO-YARD-2, -3, -5; PO-CREW-1, -8; TA-3, TA-4, TA-6; T-KERN-4, -6, -14; GB-KERN-2; A-YARD-3; OPEN-YARD-3, OPEN-PLAN-3, OPEN-CREW-2. New plan-checker constraint family "dated resource occupancy" for registries/plan_constraints.toml.
- Crate-map items for D9:
  - frr-core::rng (lifted Philox core and `DrawKey`; added by ID-31, name per ID-46);
  - frr-core::key (`EntityKey`, `EntityKind`, `Phase`, `EventKey`, `ConsistRevision`) and frr-core::service (`CarPhaseKind`, `WaitCause`, `PlacementKind`, `PlacementNotice`, `ConstructiveCause`), round 2 (R2 review C item 1), for §35.2's foundation row;
  - frr-plan modules schema/check (ID-31, as amended by ID-57); `frr-plan-solve` holds the engines, dispatch and decomp (ID-57; round 1 proposed it as R1 I3 P2);
  - frr-crew modules plan/verify; round 3: `hos` (shared factual schema and rule data), `plan`, `check` and `verify`, where `verify` imports neither `plan` nor `check`, and `frr-crew` reads `frr-regime` row identities (`LawVersionId`) as `frr-mow` does (a new `crew → regime` edge for §35.2);
  - round 3: frr-core::key adds `UnitId`, `SegId`, `GrantId`, `RailroadId`, `InterchangeId`, `HandoffLineageId`, `HandoffAttemptId`, `ShipmentId`, `ShipperSiteId`; frr-core::service adds `ServiceRun`, `PlanId`, `ServiceSymbol`, `ServiceDate`, `AssignmentRef`, `HandoffState`, `HandoffRefusal`; `ServicePromise.recipient: PartyId` needs `frr-plan` to read `frr-net`'s party key (check against §35.2);
  - frr-yard as kernel-phase handlers.
- Round 3 IDs and fixtures: no new PO, GATE, KILL, OPEN or RC IDs from this draft (RC-406 and RC-721 are D8's, adopted). New fixture name FX-KERN-10 (two holders of one direction). Extended: FX-KERN-2, FX-KERN-9; PO-KERN-5, -15, -20; PO-PLAN-1, -8; PO-YARD-3; PO-CREW-4, -5, -8; GATE-CREW-1, -2; GATE-KERN-6; TA-2, TA-6; T-KERN-3, -12, -14; OPEN-YARD-2.
  - The domain tag "MICRO" for Timetable IDs needs confirmation against the spine ID scheme.
- Round 5 IDs and fixtures: no new PO, GATE, KILL, OPEN, FX or RC IDs. New generator and rule card names `gen:plan-parity-small/v1` (§16.10, used by GATE-PLAN-1) and `rule:hazmat-placement-synthetic/v1` (§16.6, the RC-405 synthetic rule). Split: GATE-PLAN-2 into three separately filed parts under its existing ID. Amended: PO-CREW-6 (one roster predicate, Canadian certificates); GATE-YARD-2 and GATE-CREW-3 name their runners. New module `frr-crew::roster` (imports `hos` and `plan`; §35.2 row for D9). Renamed: the kernel's `WorkWindow` to `UnitWorkWindow` (D6's `WorkWindow` keeps the name; D7 `PossessionPlan` uses it), §16.4's checker record `Violation` to `PlanViolation` (HOS findings are `HosViolation`; §26.9's compliance Step is I4's), and the kernel's restriction to `UnitRestriction`.
- Round 6 IDs and fixtures: no new PO, GATE, KILL, OPEN, FX or RC IDs from this draft (RC-722 is D8's, adopted as `PrivateReason::CrewCallConflict`, CO6-I5-6). New types `TonnageRatingRow`, `CrewContact`, `ContactInitiator`; new event variants `YardEvent::BoardingClosed`, `ActivityEvent::Contacted`, `NetEvent::RestrictionApplied` and `RestrictionCleared` (replacing `RestrictionChange`). Extended: the §17.5 boarding fixture, §15.13's restriction fixture, PO-CREW-6's placement, KILL-CREW-PAIRING's runner; KILL-KERN-CONT's trigger is now D1 BET-9's census (CO6-I1-5); OPEN-YARD-4's default synced to OPEN-SRC-1; consumers of D4 §14.3's sealed input tables named (CO6-I2-3); §16.7's M1 witness adds the delayed miss report (CO6-I5-6); the `ReplayOracle` injector is a trusted composition, never `frr-agent-ref` (CO6-I6-1). Round 6b: new type `RuleProfileRef` and field `BorderScript.release_profile`; new `Handler::SAME_TICK`; PO-KERN-6 and OPEN-KERN-11 amended; no new ID.
- Round 7 IDs and fixtures (deep review): new PO-KERN-21, -22, -23; PO-MICRO-6, -7; PO-PLAN-10, -11, -12; PO-YARD-7; PO-CREW-10, -11. New GATE-KERN-10 (M5), GATE-PLAN-6 (M5) and KILL-PLAN-SUIT (M6). New OPEN-KERN-12 and OPEN-MICRO-5. New fixtures FX-KERN-11 (shared-unit separation), FX-KERN-12 (securement), FX-KERN-13 (stored draft-gear energy, review suite case 6), FX-KERN-14 (bridge and tunnel grade, case 7), FX-KERN-15 (facing-point local work, case 8; D1 NS-11's physical control), FX-KERN-16 (two tracks, four blocks, case 9), FX-KERN-17 (two-person crew and missing duty history, case 10) and FX-KERN-18 (equal-gross 40 ft and 60 ft strings on a 25 m span). New refusal codes from I3's blocks: RC-410…415 (4xx) and RC-731…734 (7xx); RC-416…419 and RC-735…739 stay unassigned. Amended: PO-MICRO-4, PO-CREW-8, T-KERN-11, GATE-KERN-4, GATE-KERN-9, GATE-MICRO-1, GATE-PLAN-4, GATE-YARD-1, GATE-CREW-1, GB-PLAN-3, OPEN-CREW-3. New modules `frr-crew::project` (the projection moved out of `hos`) and `frr-yard::maneuver`. New types needing §35.1 homes (I6): `ControlState` consumers, `OccupiedInterval`, `SeparationWitness`, `SecurementProof`, `PneumaticState`, `LineGrade`/`TrainGrade`, `BoundaryPort`, `WaitDependency`, `EquipmentRouteCompatibility`, `VehicleBasis`, `EquipmentSuitability`, `ConditioningTask`, `BlockTrackAssignment` (frr-core::service), `ManeuverWitness`, `LocalWorkPlan`, `DutyHistory`. No retired ID is reused.
- Cross-section contracts to align with other drafters:
  - UsageEvent enum (§15.18) with §23 Paymaster (CF-06);
  - interchange split with §22 frr-interchange;
  - GATE-KERN-5 co-owned with §33 Ballast;
  - calibration contract with §21 Yard Check;
  - OPEN-CREW-1/5 and OPEN-KERN-4 with §26 Rule Book;
  - crew desk rung with §29 and OPEN-AUTH-3 (was OPEN-B3-05).
  - All § cross-references should be checked against the spine section map.

Process note: one search command accidentally printed lines from files under .mor/. They were not used as sources, and no claim in this draft depends on them.
-->

### D6_sectiongang_railmill.md

<!-- D6, 2026-11-27. Sources read: drafter brief, PLAN_SPINE, B6 in full, B7 §6–10, B8, R1, R1b, targeted R5 and B1, MOR_CASE including Errata, FrankenMining §§0.1, 13.9–13.11, 16.5 and 27, the frankensim checkout at f2cc89fb856c, and the primary references identified below. Round 2 (integrator I3, 2026-11-27): R2 review C items 1 (shared `EventKey` home), 7, 8, 13 and 14, and the VALIDATION_round1 residuals for §§18–19. Sources read in round 2: 49 CFR §§213.237 and 213.240 (LII); Transport Canada Rules Respecting Track Safety, Part II Subpart F (2022-2023 page); NOM-003-ARTF-2023 (SIDOF text, partial: §1.2, chapter 3 and the index); the TU Delft author copy of Schotsman et al. (2025), Table 3 and the Data availability statement. -->

### D6_sectiongang_railmill.md

<!-- DRAFTER NOTES
D6, 2026-11-27. The first line is the assigned heading. The source comment follows it so this Markdown can be inserted directly into Part III.
Round 1 (integrator I3, 2026-11-27): integrated planning/rounds/R1_review_C.md items 3 (§18.6 possession grant, PO-MOW-3), 10 (§18.4 passage deltas, §18.5 reducer steps 2, 3 and 5, PO-MOW-1) and 13 (§19.5 admission, §19.6 steps 2 and 4, §19.8 registration, PO-MAT-6, OPEN-MAT-7); MF-8 in §19.2; D10a §40.6 rows 5 (ID-40 wording), 25 (KILL-PHYS-GYM uses the BET-7 falsifier) and 29 (B6 tests re-keyed to T-ASSET-n); and the D10b H.2 note on the "agents prepare" owner-default label. Sources re-read: 49 CFR §213.237 (LII, https://www.law.cornell.edu/cfr/text/49/213.237; the eCFR link redirected); frankensim `crates/fs-geom/src/router.rs` (read-only). The Schotsman data-availability statement was not reachable (403) and is labelled HYPOTHESIS.
Round 2 (integrator I3, 2026-11-27): integrated planning/rounds/R2_review_C.md items 1 (`EventKey` now lives in frr-core::key, §18.4), 7 (§18.5 §213.237 FACT corrections, reducer steps 4 and 5, the §213.240 continuous-test branch, PO-MOW-1), 8 (§18.5 shared ledger with scoped Canadian and Mexican profiles, OPEN-MOW-3), 13 (§19.5 `InterpolationEvidence` and whole-cell admission, PO-MAT-6) and 14 (§19.6 step 2 Schotsman FACT, same-ratio holdout, OPEN-MAT-7). VALIDATION_round1 residual: KILL-PHYS-GYM's §19.11 row is now a cross-reference; the per-link consequence moved into the single §18.11 registration. No new IDs.
- Corrections of round 1: the two-consecutive-year §213.237 response is (d)(1), not (e); (e) is marking. The (a) relay exclusion applies to failures on rail later relayed, not to "rail replaced through relay" in general. (b) adds FRA's written determination and the owner's written notice to affected employees.
- Sources read in round 2: 49 CFR §213.237 and §213.240 (LII); TC Subpart F page (2022-2023; no effective date on the page; the 2023-05-31 date is the App. J registry entry); NOM-003-ARTF-2023 via SIDOF (the fetched text stopped before §4, so Table 9 and §4.2 stay HYPOTHESIS); the TU Delft author copy of Schotsman et al. (2025), extracted locally.
- Not adopted from review item 7: an annual §213.240 report, which was not verified in the text read; the draft says "any records or reports the pinned rule requires". (Superseded in round 3: (g) verified, below.)
Round 3 (integrator I3, 2026-11-28): integrated planning/rounds/R3_review_C.md items 7 (§18.5 Mexico: NOM-003-ARTF-2023 Table 9, §4 traversal, §4.1.1 and §4.2 now FACT from the full SIDOF text; OPEN-MOW-3), 8 (§18.5 §213.240(c) pre-test designation and (g) calendar-year report, continuous-test branch, PO-MOW-1), 9 (§18.4 persisted `LatentThreshold`, PO-ASSET-2), 10 (§18.6 work-attempt usage facts, PO-MOW-4, GATE-MOW-3) and 13 (§19.4 `PackDeliverySubject`, the catalog and `NormalizedPack::from_bytes_verified` FACT, PO-MAT-1). R2 carry-over CO-9: §213.240(g) verified in the official annual CFR (govinfo, 2025 and 2024 editions; eCFR redirected to an automated-access block and was not worked around), so D6 now agrees with D7 §26.9. VALIDATION_round2 residuals: the §19.11 KILL-PHYS-GYM cross-reference row no longer starts with the ID; GATE-MOW-3 and PO-MOW-4 use "reconcile" only for ledger bookkeeping (ID-40(b)), now stated in the rows. Sources read in round 3: govinfo CFR 49 §213.240 (2025, 2024) and §213.237 (2024); the SIDOF definitive NOM-003-ARTF-2023 HTML (extracted locally; §§1.2, 2.57, 4, 4.1.1, 4.2, 13.1); frankensim `xtask/src/matdb_pack/catalog.rs` and `crates/fs-matdb/src/pack.rs` (read-only, commit b21249bd88). New type names only (`LatentThreshold`, `PackDeliverySubject`); no new PO, GATE, KILL or OPEN IDs.
Round 4 (integrator I3, 2026-11-28): integrated planning/rounds/R4_review_C.md items 7 (§18.5 §213.237(f) FACT and joint-capability DESIGN; NOM-003 §4.3.6 turnout FACT, DESIGN and fixture; OPEN-MOW-3), 9 (§19.5 runtime-card binding and executable-representation enclosure; PO-MAT-6) and 11 (§18.7 quantity-only Paymaster row; PO-MOW-4 two-rate paragraph). CO3-op-5 and CO3-11 (3): FX-MOW-6 in §18.5 and GATE-MOW-1. CO3-11 (1): held register text adopted into GATE-MOW-1, GATE-MOW-3, GATE-ASSET-4, GATE-MAT-3 and both GATE-FSIM-RECONV rows. R3 fresh-eyes #1 and #7 (§18.6 program and work identities, `renewal_needs`, one `WindowValuation` owner, GATE-MOW-2 and PO-ASSET-9 tolerances, the MTB default), #9 (§19.6 superseded paragraph merged into a "was" note) and #10 (§19.6 evaluation points, comparison tolerance and closed-form Paris check). Sources: 49 CFR §213.237(f) (LII); the SIDOF NOM-003-ARTF-2023 text extracted in round 3 (§4.3.6). New type names only; no new PO, GATE, KILL or OPEN IDs. Log: planning/rounds/R4_integration_I3.md.
Round 5 (integrator I3, 2026-11-28): integrated planning/rounds/R5_review_C.md items 8 (§18.5 Canadian new-rail anchor at the qualifying inspection, §9 yard branches, §5.6 and §2.3; PO-MOW-1) and 12 (§19.6 step 3 interval-scored evaluation support and tolerance). R4 fresh-eyes §6 #10: the §19.6 "HYPOTHESIS below" pointer and BD-0178's own reproduction tolerance (TARGET). Carry-over: CO4-I1-1 (b) and CO5-I1-3 (b) (`AssetVersion`, `AssetVersionRef` in §18.3), CO5-I1-3 (a) (§18.1 cites D1 §0.4 item 2), CO4-I4-1 (a)–(d) (Paymaster row names the D5 §15.18 work `UsageEvent` variants; the `PropertyUnit` opening-register seed; `InterventionSource` citing `CapitalProjectRef` and consuming D7 §25.11's Out row; PO-ECON-13 in §18.6), CO4-I2-6 (b) (`gen:corridor-fallback/v1` in §18.8), CO4-I6-1 (T-ASSET-3 and T-ASSET-5 now name GATE-ASSET-3 and -4 under BD-0241; GATE-MAT-3 rescoped to the numeric checks BD-0181 files), CO4-I6-4 (a) (§19.8 KILL-PHYS-GYM pointer), and CO4-I6-3 (type lint 45 → 0 non-opaque: supporting declarations in §18.4, §18.5, §18.6 and §19.5; `DriverAxis.unit` and `MaterialRow.original_unit` become `ReportUnit`). Sources read in round 5: the TC Subpart F page (2026-11-28; "Date modified: 2025-10-06"), the Schotsman et al. author copy (Table 2 and the §2.2 method text). New type names only; no new PO, GATE, KILL or OPEN IDs. Log: planning/rounds/R5_integration_I3.md.
Round 6 (integrator I3, 2026-11-28): integrated planning/rounds/R6_review_C.md items 5 (§18.6 restriction projection by `SlowOrder` revision, movement selector and covered slices; the fixture lives in D5 §15.13), 6 (§18.5 `AnnualRateResult` on the designated track length, reducer step 4, the PO-MOW-1 25-mile control) and 8 (GATE-ASSET-5's life roster, the §19.8 T-ASSET-4 life receipt with the ORD-88/13 Table 29 52.0 MGT reproduction candidate, GATE-MAT-3's dispositions). Carry-over: CO5-I4-7 (d) (§18.5 cites D7 §26.9's Subpart F rows and `ca.subpart_f.category`) and CO5-I6-3 (c) (§19.8: only the §18.11 BET-7 trigger fires KILL-PHYS-GYM; D10a §40.6 row 25). Sources read in round 6: 49 CFR §213.237(a) (govinfo, 2025 annual edition); Orringer et al., DOT/FRA/ORD-88/13 (1988), §1 (definition), §5.3 (Table 29) and §6, from the UNT web-archive copy, because rosap.ntl.bts.gov and the FRA copy returned HTTP 403 to a plain tool client; no workaround and no spoofed headers. Round 6b (R6 fresh-eyes #3): OPEN-ASSET-1 and -2 name BD-0285 as the producer of the audit and the ledger, and GATE-ASSET-2 states its sensitivity pass rule with the candidate life curve named (BD-0102's default prior). No new PO, GATE, KILL or OPEN IDs. Log: planning/rounds/R6_integration_I3.md.
Round 7 (integrator I3, 2026-11-28): integrated the deep review (FRANKEN_RAILROADS_DEEP_REVIEW_AND_PROPOSED_REVISIONS.md).
- OP-03: in §18.3, the 49 CFR §237.71(e)–(g) and UP allowable-gross-weight FACT, `StructureRating` as the rating input to D5 §16.6's `EquipmentRouteCompatibility`, and the 25 m span fixture. In §19.5, the `InfluenceCard` and `load_effect` reader.
- OP-06 and OP-07: in §18.4, `BrakeEquipmentCondition` and the DOT/FRA/ORD-24/18 FACT, read from a railwayage.com copy because railroads.dot.gov returned HTTP 403.
- OP-17: in §18.3, `CarConfigurationFact`, with conditioning kept apart from mechanical findings.
- OP-18: in §19.8, the `StudyPlan` designer and T-ASSET-9. §18.8 adds the field arm, GB-MAT-1 and -2 become designer cases, and §19.9 adds A-MAT-7.
- E04: the §18.6 `RenewalNeed` comment. No D6 text stated the Δhazard × consequence product.
- Sources read in round 7: eCFR 49 CFR §237.71 (current) and FR Doc. 2026-08254 on govinfo; the UP allowable-gross-weight page; DOT/FRA/ORD-24/18. No spoofed headers.
- New IDs: PO-ASSET-10, PO-MAT-9, GATE-MAT-5, KILL-MAT-6, T-ASSET-9 and A-MAT-7. Log: planning/rounds/R7_integration_I3.md.

Conflicts and resolutions
- B6 keys a maintenance segment by NARN arc and milepost, keys posting summaries by maintainer, and permits valuation through capacity duals. B8 CF-01, CF-06 and CF-08 supply the operative identity, Paymaster and paired-replay contracts.
- B6's general damage monotonicity, expected-hazard compliance shortcut, renewal inversion and T-ASSET-7 qualification are amended by C-B6-01 through C-B6-03. B6's "refuted" H-007 is OPEN under DR-6.
- B6 excludes signal assets from its investigation. The assigned taxonomy registers signals and PTC wayside with bounded evidence and explicit scenario defaults. It assigns the locomotive maintenance cycle to Section Gang and power assignment and energy to the service subsystems.
- B6 names data/matdb/rail-v1 internally, frr-asset, frr-units and a reader crate. The spine's packs/rail-v1, frr-assets and frr-core boundaries control. The inspected upstream catalog currently scans seed-v1, so the proposed validator workflow stages exact candidate bytes in an isolated checkout.
- R1/E026's partial-slip wording overstates the upstream physics. The inspected code is a Jenkins/Iwan return-mapping rung. The standalone upstream Walker stress-life resolver also has matdb and quantity dependencies. The lift proposal selects eligible law regions.
- T-ASSET-5 points to FD-FSIM-RAIL-05 for the spring oracle, whereas its upstream ask list places that test in -04. This draft uses -04 for the test and -05 for maturity. B6 T-001…008 were source-local IDs that collided with the Train Sheet T-001 benchmark. Round 1 re-keys them to T-ASSET-1…8 (D10a App B.5, ID-23; §40.6 #29), distinct from Train Sheet's T-KERN-1.
- B6's tranche gate omits R3 from a tranche whose proposed ask includes R3. Each candidate has its own gate. R4-first with R1 alternate is the drafting decision for the M1–M2 delivery slot, not a completed pack.

Unanchored or unverified
- Specific rail, wheel, wear, temperature, soil and regulated remedy parameter rows remain in the OPEN registers. No inferred timetable speed is offered as a certified track class.
- No pinned build, pack compilation, rights admission or independent consumer pass was executed in the read-only drafting session. The article is identified and inspected for method and reported results. Coupon-level holdout separability remains OPEN-MAT-7.
- Do not promote an upstream maturity count from the R1 snapshot or equate a schema inspection with build convergence. The source facts cited reflect the inspected checkout and dated source registers.

D10 registration
- PO-ASSET-1…10, PO-MOW-1…4, PO-MAT-1…9 (PO-ASSET-10 and PO-MAT-9 new in r7). Preserve inline crosswalks from B6 PO-DEG-1…8.
- GATE-ASSET-1…5, GATE-MOW-1…3, GATE-MAT-1…5 (GATE-MAT-5 new in r7), GATE-FSIM-RECONV. Cross-reference GATE-SUITE-ONEASUP in §34 and retain the inline B6 gate crosswalks.
- KILL-PHYS-GYM, KILL-ASSET-1, KILL-MOW-1, KILL-MAT-1…6 (KILL-MAT-6 new in r7). Register KILL-PHYS-GYM once with the C-B6-01 amendment.
- OPEN-ASSET-1…5, OPEN-MOW-1…3, OPEN-MAT-1…7. Preserve crosswalks from OPEN-B6-01…12.
- A-ASSET-1…5, A-MOW-1…4, A-MAT-1…7 (A-MAT-7 new in r7) and GB-MOW-1…3, GB-MAT-1…3. Preserve the inline B6 assumption and galaxy-brain anchors.
- T-ASSET-1…9 (T-ASSET-9, the `StudyPlan` discrimination battery, new in r7; §19.8).
- FD-FSIM-RAIL-01…12 in Appendix F. Use the spine's zero-padded sequence and the per-pack admission and Component-freeze rules above.
-->

### D7_tariff_paymaster_trainorder_afe_rulebook.md

<!--
Drafter: D7 (Claude subagent), 2026-11-27.
Part III §22–§26: Tariff, Paymaster, Train Order, AFE, Rule Book.
Sources read:
- planning/drafts/_DRAFTER_BRIEF.md; planning/PLAN_SPINE.md (binding); planning/brenner/B8_adjudication_and_verdict_register.md (binding), in full.
- planning/brenner/B5_commercial_capital_finance.md, in full (primary source).
- planning/brenner/B7_cross_family_attack.md, in full (C-B5-01..04, CF-06, CF-08 in particular).
- planning/research/R3_franken_accounting_fit.md, in full.
- MOR_CASE.md §2–§5, §7, §8 and Errata ERR-1..5.
- planning/idea_wizard/IW_codex_30_5_15.md I-10, I-11, I-13, I-14, I-15, I-19.
- planning/research/R5_free_rail_data_sources.md §5, §6, §9, §12, §13.
- Excerpts: B2:18–22, :650–655, :953, :1050 (HOS, posting); B3:590–598, :635–660, :794–799, :835–846, :958–966 (value estimand, ARH/foils, execution_authorized, effect classes); B4:335, :367–368, :646 (§236.0, A-012); B6:235–240, :680–710, :730 (§213.237, planner tiers).
- deep-research-results-chatgpt.md lines 13, 26, 32, 52–54, 96–104, 214, 220, 270, 274, 439, 494, 534.
- Mining plan §21 Bullion, §22 Helm I, §23 Helm II, §24 Hallmark (COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:4260–5612).
- Read-only checks: ~/projects/franken_accounting at HEAD b91345bc (2026-11-27): README.md:16–27, :2405, :2909–2910; registries (units, verbs, exit_codes, account_types, entry_classes, evidence_policy); crates fa-journal external_subledger.rs, fa-model ids.rs/rea.rs, fa-canon ir.rs, fa-statements regulatory.rs, fa book.rs, settlement_group.rs. ~/projects/asupersync/franken_decision (v0.7.0): Cargo.toml, src/lib.rs.
-->

### D7_tariff_paymaster_trainorder_afe_rulebook.md

<!-- DRAFTER NOTES (D7)

CONFLICTS BETWEEN SOURCES (for D10)
1. Codenames. B5 named its own subsystems (Manifest, Ladder, Interlocking, Tariff Bureau, Scoreboard, Clearing, Mirror). The spine wins; crosswalk in §22. B5's "Interlocking" (value and capital) is unrelated to §29 Interlocking (authority).
2. Effect-class numbering. Spine §6 reads "EC-0 read … EC-5; movement is absent". B3:835–846 makes EC-5 the absent movement class and names corporate acts Ec6CorporateStrategic. D7 uses B3's variant names (§24.7) and leaves the numbering to §29.
3. execution_authorized. B3:799 computes it in Interlocking from a verified release; B5 §9.7 and mining hard-wire it false. D7 puts no authorization field on the card at all. Resolved by ID-20 (round 1, D10b H.2.3 row 37): the computed flag lives on the Cab envelope (§31), set only by `frr-authz` (§29) from a verified release (§24.1, §24.3, PO-DEC-7). §29 must confirm.
4. Accounting truth (CF-06). B2:653–655 (one summary per period), B6:702–706 (maintainer in the key) and B3:963 (internal double-entry truth ledger; B3 KILL-FA-GYM) are superseded by the CF-06 design in §23.4: truth cash stream plus a pure projection, with one Paymaster contract. D8 (§27–§28) must not bring back a double-entry ledger in training.
5. Upstream ask priorities. R3 §3.6 ranks statistical units and Custom dimensions P0; B5 §9.11 ranks them P1 and P2 for rail. D7 follows B5 (FD-FA-RAIL-4, -13). Resolved by ID-22 (B5 wins); MF-7's asks (MXN at P0; carrier party kind, car-hire and interline document kinds, and cross-book translation at P1 by §23's judgment) are in §23.11.
6. Test IDs. B5 T-001 (corridor counterexample) is not spine T-001 (Train Sheet throughput spike). Resolved in round 1 under ID-23 and App. B.5 (D10a §40.6 row 29): D7 now writes T-ECON-n with "(was B5 T-0nn)" provenance at each use (n kept; T-012a → T-ECON-12a); the spine's T-001 is T-KERN-1. App. B.5 lists only T-ECON-2, -5, -9, -11; D7 also uses T-ECON-1, -4, -6, -7, -8, -10, -12a, -12b, -13 and -14, which App. B.5's owner should add.
7. B5 A-002 prints 0.2–57 core-years; it recomputes to 0.57–57 (GB-FA-1).
8. EVPI. B5's and B7's $1.75M is correct with the unrounded pair value ($26.38M); B7's 0.1405 threshold uses the rounded $26.4M (0.1413 unrounded). The conclusions do not change (GB-DEC-1). Round 1 (review D item 5): GB-DEC-1 now uses $26.38M throughout (threshold 3.50/24.77 ≈ 0.1413, first positive EVSI above a ≈ 0.8587, break-even ≈ 0.8910); the round-0 table mixed 3.48 with 24.77.
9. Branch prospect option. B5's "≈ $12.0M under Retain or Sell" holds for the network total only. The Class I's share under Sell is $7.7M. Sell still wins, 27.4 to 23.0 (GB-CAP-3).
10. FA revision. R3 and B5 checked FA at 86f817fa; D7 rechecked at b91345bc. RegulatoryForm is now at regulatory.rs:32–39 (R3 said :31; B5 said :29–37). Round 1 re-read the §23 FA facts at 47a8b993; unchanged.
11. Mining G-BULL-2 accepts a non-self-sourced document OR a review. G-FA-3 requires both for real books (deliberate; Why in §23.5.2).
12. PO-ECON-10 (was B5 PO-GYM-1, no cross-firm leakage) duplicates §27's leakage PO; dedupe. Resolved by ID-25 (D10a §40.6 row 20): PO-ECON-10 is tombstoned → PO-GYM-15, and Tariff's T-ECON-12a perturbation is one of its verifications.
13. Mirror. B5's KILL-MIRROR-1 belongs to §14 Test Track (re-key there). §26.8 owns the disclosure rules only.
14. The `prospect` module in `frr-demand` has no crate of its own in spine §8 (IW I-13 calls it frail-prospect).
15. ID prefixes. Guards (G-<AREA>-n) and assumptions (A-<AREA>-n) are not in the spine §6 scheme; D7 uses them (mining pattern). Add them to the scheme or re-key.
16. GATE-DEC-2 (was mining GATE-HELM-01, an M1 gate there) is M2, because spine §9 puts Tariff and AFE cards in M2.
17. IW cut I-17 (demurrage audit), but B8 §4.3 makes billing audit a synthetic closed-loop task. D7 follows B8.
18. Split B5 IDs. GATE-T13: US part GATE-ECON-4, Canadian part GATE-REG-2. GATE-FA-1 (US) and GATE-FA-2 (CA) (was GATE-FA-01). KILL-FA-1: KILL-FA-1 (throughput, per jurisdiction) and KILL-FA-2 (MXN), per C-B5-03.
19. B5 §9.9 listed Part 1144 as `Proposed{EP 788 repeal}`. It is operative with a ProposedRepeal docket action (C-B5-04; §26.3).
20. FA caps a CloseRun at 16 tasks (verbs.toml:179); R3 §3.4 lists about 20 railroad close tasks (OPEN-FA-5).
21. Spelling. The spine itself writes "colours" and "Licence lanes"; D7 uses American spelling (color, license, program) per spine §4.

ITEMS NOT ANCHORED (labeled HYPOTHESIS, OPEN, DESIGN or TARGET in the text)
- Rule 11 applicability, segment validity and dispute semantics (the billing-segment pattern itself is FACT from CN and Railinc public pages since round 1); car-hire rate granularity; haulage and trackage-rights fee bases (§22.9).
- KPI gaming actions (HYPOTHESIS until the foil suite runs). Public analogs for employee counts and fuel gallons; train length is not in the EP 724 list (§23.9).
- In-transit revenue method; depreciation-study cadence; KCSM functional currency; IFRIC 12; USOA and R-1 schedule numbers (OPEN-FA-6, -7).
- Read and anchored in round 1 (no longer unanchored): the §11102(c) text (OPEN-REG-9 now covers adjudicatory applicability only), the §236.0(d)(2) exception wording (OPEN-REG-12 now covers approval evidence), Transport Canada's duty and rest effectivity (OPEN-REG-8 now covers fixtures), the MRE penalty (SOR/2001-207; OPEN-REG-2 now covers clustering), Part 1333 (OPEN-REG-4 now covers carrier terms), and LRSF arts. 35–36 Ter, 40, 46–47.
- Still unanchored: CTA level-of-service and final-offer arbitration (OPEN-REG-8); Mexican interpretations, collective-agreement terms and instrument-specific operating rules, plus the transitories' unit and phasing questions (OPEN-REG-11; r7: LFT art. 181, arts. 58–69 and the 2026-05-01 transitories are now read); SCJN thesis 242875 (bot challenge, r7); concession duty, PTU and operative Mexican tariffs (OPEN-REG-6); hazmat synthetic-rule semantics (OPEN-REG-10); EP 661 full decision text (OPEN-REG-5); rate methodologies and revenue adequacy (OPEN-REG-1); the statutory text of 16 U.S.C. 1247(d) and 49 U.S.C. 10903–10904 (OPEN-REG-7); the R-2025-214 date (17 or 19 Dec 2025) and the final 2026 interswitching determination (OPEN-REG-3); the R-2025-214 order's rounding basis and the amount due (OPEN-REG-2). Round 3: the official uscode.house.gov text of 49 U.S.C. §§10709 and 11101(e) (read on the LII mirror only; I5's fetch returned 404); dof.gob.mx itself for the ATTRAPI decree date (I5's fetch failed TLS; the date rests on SIDOF); Part 228 beyond §228.19; any dispositive CNA instrument in IEBC-003-2023 (none located). The IEBC-003-2023 extract's DOF date is now anchored (below).
- Read and anchored in round 4 (R4_integration_I4, 2026-11-28): Transport Canada "Extended interswitching" page; Budget Implementation Act, 2023, No. 1, ss.436–451 (Justice Laws); Bill C-39 first-reading text cl. 208–214 and LEGISinfo; 49 U.S.C. §10904 (USCODE-2023 PDF); 49 CFR 1152.27(i)–(j) (CFR 2025); RMF 2026 rules 2.7.7.1.1, .1.2, .1.5 and RGCE 2026 rule 1.9.11 (SAT PDFs); 49 CFR §215.9 (GovInfo CFR 2025); Transport Canada Freight Car Safety Rules Part I §4; NOM-006-ARTF-2023 §§2.9.6–2.9.7.4 (SIDOF). Refused or failed, not worked around: otc-cta.gc.ca (ECONNRESET, TLS), a mcmillan.ca PDF (403).
- Read and anchored in round 3 (R3_integration_I4, 2026-11-28): SOR/88-41 ss.2–7 (Justice Laws); CTA ss.141–146.1 and Schedule I; CTA s.126 (Justice Laws, Act current to 2026-11-12); 49 CFR 1152.27 and 1152.29, 213.240 (CO-9 closed) and Part 1333 §§1333.1–1333.5 (GovInfo CFR 2025 annual edition); 49 CFR 228.19 (GovInfo 2025); FRA's 2026-10-14 PRA notice (OMB 2130-0010); 49 U.S.C. §10709(c)(1), (c)(2) and (f) and §11101(e) (LII mirror); LRSF arts. 11, 21, 36 Ter, 46 and 47 and the DOF 2025-07-16 decree's transitorios Primero and Segundo (diputados.gob.mx); the ATTRAPI creation decree, dated 2025-12-31 and published 2026-01-13, with transitorios Primero, Tercero, Cuarto, Quinto, Sexto, Octavo and Décimo Segundo (SIDOF 5778237); DOF No. 029/2026 of 2026-02-05 (the IEBC-003-2023 extract, 1,768 of 1,772 markets); the CNA investigation index and the CNA list notices published 2026-11-18; LFT arts. 246–255 (texto vigente, last reform DOF 2026-05-14).
- Read and anchored in round 2 (R2_integration_I4): CTA ss.141–146, 147, 149 and 150(3)–(6); the CTA 2025–26 annual report's C$2,793,262 total; 49 CFR 1152.27 and 1152.29 (LII); LRSF arts. 14, 18, 20, 21 and the art. 36 length rule (initial-title kilometres count; r6: in the ceiling, per the CNA's Cuadro 139, §26.4); the CNA succession (DOF 2025-10-27) and the IEBC-003-2023 preliminary opinion of 2026-02-03 (DOF extract), which closes round 1's "current competition authority" question; FA `rust-toolchain.toml` (`nightly-2026-08-31`) and `settlement_group.rs:39–58` at `47a8b993`.
- The train-order historical analogy (§24.1, HYPOTHESIS as history).
- Grant terms (CRISI/RAISE [U]); UP–NS branch names (DESIGN); 49 CFR 1152.50 class exemptions (R5 §9, search mechanics [U]).
- New TARGET thresholds proposed here: exact-case regret ≤ 2%; Kendall τ ≥ 0.9 for terminal-proxy admission (with the same top choice and a decision-preserving error bound, §28.4's single rule); forced-bundle size ≤ 5; ≥ 10 exact cases per decision class; 1-in-10 stale-row kill; the 200-binary MIP target counting portfolio, linking and recourse binaries together (round 1).
- Compute figures are HYPOTHESIS under MF-4 and ID-44: A-CAP-1's 585 core-s per portfolio, the §25.6 budget table, C3's illustrative affordability arithmetic (§22.4.2) and FA throughput (KILL-FA-1, FA-RAIL-ACC-16).

IDS TO REGISTER (gate register and Appendix B crosswalk)
§22 Tariff: G-ECON-1..9 (1–6 were B5 G-MONEY-1..6). PO-ECON-1..13 (1–4 were PO-MONEY-1..4; 5 was PO-MONEY-7; 6 was PO-VAL-1; 10 was PO-GYM-1). GATE-ECON-1..9 (1 was GATE-COST-01; 2 was GATE-CRN-01; 3 was GATE-DEMAND-01; 4 was GATE-T13, US part). KILL-ECON-1 (was KILL-COST-1), KILL-ECON-2 (was KILL-CRN-1), KILL-ECON-3. A-ECON-1..7 (1 was A-001; 2 was A-004; 3 was A-005; 4 was A-007; 5 was A-008). GB-ECON-1 (was GB-2), GB-ECON-2 (was GB-1), GB-ECON-3 (was GB-4), GB-ECON-4, GB-ECON-5. OPEN-ECON-1..8 (1 was OPEN-1; 5 was OPEN-10; 6 was AN-005; 8 was B5 §10).
§23 Paymaster: G-FA-1..9 (1 was G-RAIL-FA-1). PO-FA-1..10 (1 = B5 PO-FA-1; 7 was PO-VAL-3). GATE-FA-1 and -2 (were GATE-FA-01, US and CA), GATE-FA-3, GATE-FA-4 (was GATE-KPI-01), GATE-FA-5..7. KILL-FA-1 (was KILL-FA-1, throughput half), KILL-FA-2 (MXN half), KILL-FA-3. A-FA-1 (was A-002), A-FA-2..4. GB-FA-1..3. OPEN-FA-1 (was OPEN-8), OPEN-FA-2..7. FD-FA-RAIL-1..16. Acceptance tests FA-RAIL-ACC-01..17. Monitor: the Goodhart monitor (was B5 M-KPI-1) needs an ID in the monitor scheme.
§24 Train Order: G-DEC-1..7 (were mining G-HELM-1..7, lifted by B5), G-DEC-8..10. PO-DEC-1..3 (were mining PO-HELM-1..3), PO-DEC-4 (was PO-PUSH-11), PO-DEC-5 (was B5 PO-VAL-2), PO-DEC-6..8. GATE-DEC-1 (was mining GATE-HELM-02), GATE-DEC-2 (was GATE-HELM-01, at M2), GATE-DEC-3. KILL-DEC-1. A-DEC-1..3. GB-DEC-1. OPEN-DEC-1..3.
§25 AFE: G-CAP-1..7. PO-CAP-1..8 (PO-CAP-1 is the permanent serial-chain fixture). GATE-CAP-1 (was GATE-CAP-01, amended), GATE-CAP-2 (was GATE-CAP-02, amended), GATE-CAP-3. KILL-CAP-1 (was KILL-CAP-1, amended), KILL-CAP-2. A-CAP-1 (was A-003), A-CAP-2 (was A-006), A-CAP-3, A-CAP-4. GB-CAP-1 (was GB-3), GB-CAP-2, GB-CAP-3 (B5 §9.7 branch example). OPEN-CAP-1 (was OPEN-9), OPEN-CAP-2 (was OPEN-6), OPEN-CAP-3, OPEN-CAP-4.
§26 Rule Book: G-REG-1 (was G-MONEY-7), G-REG-2..6. PO-REG-1 (B5 PO-REG-1), PO-REG-2, -3, PO-REG-4 (was PO-MONEY-5), PO-REG-5 (was PO-MONEY-6), PO-REG-6..8. GATE-REG-1 (was GATE-REG-01), GATE-REG-2 (GATE-T13, Canadian part), GATE-REG-3. KILL-REG-1. A-REG-1..3. GB-REG-1, GB-REG-2. OPEN-REG-1 (was OPEN-3), -2 (was OPEN-4), -3 (was OPEN-11), -4 (was OPEN-2), -5, -6 (was OPEN-5), -7 (was OPEN-7), -8..12.
Round 1 additions (R1_integration_I4): G-ECON-10 (charge without a resolved authority receipt); GATE-ECON-10 (MF-10 label audit, minted in D10a App. B; row added to §22.15); PO-ECON-10 tombstoned → PO-GYM-15 (ID-25); FA-RAIL-ACC-18 (ambiguous and multipart outcomes); G-DEC-11 (anticipative recourse); G-CAP-8 (real-corridor ranking without GATE-CAP-4); G-CAP-9 (scenario-indexed stage-gate recourse); GATE-CAP-4 (proposed, R006 via ID-48; §40 must register it and link WP-57); T-ECON-1, -2, -4, -5, -6, -7, -8, -9, -10, -11, -12a, -12b, -13, -14 (ID-23 re-key of B5 T-0nn).
Round 2 additions (R2_integration_I4): no new or retired IDs. The changes are new types and expanded rows under existing IDs:
- §23.4.1: the UsageEvent → priced TypedEvent → cash contract; TypedEvent closed at 13 variants; Fuel priced per locomotive-keyed usage event and summarized by `train` attribution (FuelAttribution, FuelCostCentreRule, CostCentreRef; I3 hand-off 1); CashTransferRef, CashApplied, SettlementAllocation and ResolutionReason; PaymentTerms.
- §23.4.2: PolicySet, StatementLine, OpenItemRollForward and UnsupportedTreatment.
- §23.4.3: AccountFamily registry row and the posting-family map.
- §23.5.1: the "Why a subprocess" paragraph.
- §23.9: `frr-ledger::metric` and the bridge factor structure.
- §24.3: AdmissibilityReceipt and AlternativeValuation.
- §24.5: Weighting.
- §25.10: TerminalReferenceBasis.
- §26.3: LawStatus::Stayed.
- §26.3 and §26.4 (I2 hand-offs): ClauseEntry, CodeList, CodeEntry, TrackClassCode and ScopedRuleReceipt, plus MeasuredDistance and RirZone (`AccessRemedy::Interswitching` splits `km` into radial and track distances).
- §26.3, §26.9, §26.11 and GATE-REG-3 (I3 hand-off 2): the §213.237 row carries paragraph-level attributions aligned with D6 §18.5 (the two-year response is (d)(1); (e) is marking), and a new §213.240 continuous-testing row and seeded register row. No new IDs; the fixtures sit under the existing compliance-fixture row and GATE-REG-3.
Round 3 additions (R3_integration_I4): no new or retired IDs. The changes are new types and expanded rows under existing IDs:
- §22.3: the commercial-identity table (PartyId, ShipperSiteId, RailroadId with CarrierBinding, QuoteRef/RfqId, ShipmentId, ChargeId, InterchangeId, HandoffLineageId, HandoffAttemptId, InterchangeAgreementId, SettlementId); `CarrierId` retired; `BoundKind` → `LocalBoundKind`.
- §22.8.1 (new subsection): ShipperMessage, CarrierReply, Rfq, QuoteOffer, CarRequest, ShippingInstructions, ShipDestination (`frr-demand::message`); Quote, ShipmentId, ShipmentRecord (`frr-econ`); the M1 pricing components and the crate edges.
- §22.9: CustodyTriggerRef, CommercialTrigger, BillableOccurrence, SettlementTerms, ClearingRef, SettlementStatement, SettlementLine, SettlementDigest; `CommitmentState` retired in favour of §16.9's machine.
- §23.4.1: PricingInput, SupplyReceipt, FuelFlow, `Recognized.opens`, `price_episode`, `price_call_exposure` (the §29.7 crew-call ℓ), `StatutoryFlow::BranchDiscontinuanceCompensation`. §23.4.2: `PolicyKind::FuelInventory`; `PartyRef` → `FaPartyRef`. §23.6: `PendingPair.digest: SettlementDigest`. §23.9: the symmetric arithmetic OR bridge. §23.16: PO-FA-1's fuel fixture, PO-FA-7's threshold, PO-FA-9's zero-expense fixture, GATE-FA-6's citations.
- §24.13: GATE-DEC-1 made executable (TARGET exact points and binomial criteria). §26.11 and §26.14: T-ECON-11 and GATE-REG-1 pass conditions.
- §24.3: StudyLawValue, StudyWitness, StudyOutcomeRef; `InformationOption` re-shaped. §24.5: StageInformationSet. §25.5/§25.7: `PortfolioValueOracle::value` takes the stage-gate recourse policy; PortfolioEval re-shaped.
- §26.3: register rows for SOR/88-41, CTA s.126, the §§10709/11101(e) LII reads, the Mexican agency transition, LFT arts. 246–255 and §228.19; the audit's denominator and status-evidence rules. §26.4: the interswitching receipt-to-settlement design (CO3-5). §26.6–§26.7: branch-exit legal clocks and cash obligations (US, CA, MX) with fixtures; Mexican registrant roles and art. 47 scope. §26.9: the §213.240(g) filing obligation.
Round 4 additions (R4_integration_I4): two new IDs, none retired. **PO-FA-11** (§23.16: CIP → in-service equals the renewal lineage) and **G-CAP-10** (§25.15: no split forced bundle or bypassed stage recourse at release or desk action). T-ECON-13 now has one owner row (§22.12) and a §26.11 pointer (ID-56). New or re-homed types:
- §22.3/§22.8.1: `QuoteId`, `QuoteRef`, `RfqId`, `ContractRef`, `TariffItemRef` placed in `frr-core::key`; `QuoteAcceptance`; `PricingInput` moved to `frr-econ::pricing`; `AfeId`, `ScheduleRef`, `LeaseRef`, `FacilityRef` as `frr-core::key` and `CustodyIntervalRef` as `frr-core::service`. §22.4.5: `WindowValuation.schedule: MowScheduleRef` (D6 §18.6).
- §22.9/§23.4.1: `ChargeComponentRef`; `Revenue`, `CarHire`, `Interline` and `SettlementLine` carry `component`. §23.4.1: `PricingGap`, `GapKind`, `WorkKey`, `WorkClass`, `classify_work`, `PropertyAccount`, `PropertyUnit`, `CapitalSource`; `CapitalFlow` cases carry keys; `Capital.afe: Option<AfeId>` and `.property_account`.
- §24.3: `DecisionCardRef`, `DecisionClass`, `SignoffRequirement`. §24.5: `ScenarioDraw` (`world_key` retired).
- §25.3: `WorkScope`, `PossessionPlan`, `StageGate`, `CostEnsemble`, `RetireRule`, `CapitalDecisionClass`, `Portfolio`, `ClusterPortfolios`, `ProgramColumn`, `ColumnCoefficients`, `CrossBundleLink`, `StageGateRecourse`, `StageAction`, `SelectedProgram`, `AfeId`, `AfeRecord`, `AfeExposure`, `RenewalEncoding`, `CapitalProjectRef`.
- §26.3–§26.9: register rows for Prairie extended interswitching, Bill C-39, freight-car serviceability and the Mexican fiscal rules; the three §213.237/§213.240 predicates; the Canadian track/turnout and car-serviceability machine rows.
Round 5 additions (R5_integration_I4): no new or retired IDs. R15 type lint for D7: 126 non-opaque → 0 (opaque 148 → 151, each owned in the index above §22.1). New or re-homed types and rows:
- §22.8.1: `EpisodePricingInput`, `EpisodePricing` and the M1 pricer signatures; the Shortline-1 instrument book; §23.4.1 `PricingContext`, `RateTablePin`, `PricingFamily`; renames for the lint (`Side` → `EntrySide`, `Ccy` → `Currency`, `Color` → `EvidenceColour`, `Instrument` → `LegalInstrumentKind` and others, listed in R5_integration_I4).
- §22.9: the border hold maps to D5 §16.9's `CustomsHold` (`HandoffRefusal::CustomsHeld { hold }`). §23: the `PropertyUnit` opening-register seed. §24.3: `DecisionCardRef` in `frr-core::key`; `effect_drafts` left the card.
- §26.3: `Jurisdiction` as the single plan-wide definition; register rows for SOR/87-150, SOR/2026-141 and -142, Canadian and US customs, brake tests and TC Subpart F. §26.4: the zone 4A control and the M0 rule-receipt stubs for PO-NET-17. §26.9: `ComplianceViolation` (was `Violation`), `CustomsStep`, `CustomsPredicate`, `CustomsAuthority`; Canadian duty and rest clause rows for ss.5, 7.2–7.3 and 7.6–7.11 with the business-calendar and 08:00 reading rows; the brake-test machine row; the Subpart F category predicate for BD-0284.
Round 6 additions (R6_integration_I4): no new or retired IDs; cross-draft rows are R6_carryover.md CO6-I4-*. New or re-shaped types: §22.9 `ThroughDivision` (on `CommercialTrigger.division` and `JointThroughRate`, consumed by `price_divisions`); §23.4.1 `Statutory.obligation` and `.terms`, `TermsRule::StatutoryDue` (replaces `OrderDate`); §24.3 `InformationOption.support_net_bounds`, `VoiStatus::SupportOnly`; §25.3 `CandidateId` on every `InterventionCandidate`, `NetworkCapitalProgram.candidates`, `PortfolioEval.catalog`, `Portfolio` without `cluster`, optional `cvar` and `selection_freq`; §26.4 `LongHaulInterswitching { order, first_30km, full_rate }`. Re-read: LRSF art. 36 and the CNA preliminary opinion's Cuadro 139 (the art. 36 ceiling reading reverses round 2), CTA ss.129, 135 and 146.1, SOR/2001-207.

Round 7 additions (R7_integration_I4; the external deep review, cited "DR <item>"): new IDs, none retired or reused. Cross-draft rows are R7_carryover.md CO7-I4-*.
- **New IDs.** G-ECON-11; PO-ECON-14, PO-ECON-15; GATE-ECON-11; KILL-ECON-4. G-FA-10, G-FA-11; PO-FA-12 to PO-FA-15; FD-FA-RAIL-18 (FD-FA-RAIL-17 is I6's EX-03 money-core ask, mirrored in §23.11). G-DEC-12, G-DEC-13; PO-DEC-9 to PO-DEC-12; GATE-DEC-4 to GATE-DEC-6; KILL-DEC-2; OPEN-DEC-4. PO-CAP-9, PO-CAP-10; GATE-CAP-5; KILL-CAP-3; OPEN-CAP-5. G-REG-7, G-REG-8; PO-REG-9, PO-REG-10. No refusal code is minted here. RC-140 was proposed in an r7 draft for the Mexican legal-premise case and never registered. It is tombstoned to RC-415 (ID-10 as amended; ID-58 (b)) and is never reused.
- **Amended.** KILL-ECON-1's trigger, matching D1 BET-4 (DR §9 item 3); GB-ECON-2 and GB-ECON-5; G-FA-3, G-DEC-8, G-CAP-6, G-CAP-10, PO-DEC-5 and OPEN-REG-11.
- **New or re-shaped types.**
  - §22: `ExposureMeter` and the receipt kinds (§22.4.6); `ReliabilityProduct`, `RiskTreatment`, `PortfolioRule`, `DeliveryEvent`, `CustodyHandoff`, `DisruptionPriority` and `CapacityReservation` (§22.8.2); `ServiceLevel.product`.
  - §23: `ValueBasis` and its parts, and `ValueBasisRef`; `ReceivableStatus` and `RecoveryState`; `AssertionSupport`; `SettlementTopology` and `SettlementStatus`.
  - §24: `FlipBoundary` (replaces `FlipCondition`); `ValueDecomp` with `AttributionBasis`; `TerminalReport.paired` and `TerminalDiagnostic` as a struct of `DiagnosticStatus`; `InformationOption.measurement` and `.dual_purpose`; `DecisionAtlas`; `CausalDecisionSpec`.
  - §25: `ValuationBundle` (was `ForcedBundle`), `EnablementGraph`, `CommitmentGroup`; `AfeRecord.valuation` and `.commitment` (were `.bundle`); `PortfolioEval.decomp` optional; `CoverageGapReason` (was §25's `UnresolvedReason`, renamed to free the frr-core name); `DesignTarget`, `DesignMove` and `DesignAlternative` (§25.4.1).
  - §26: `LawVersion.limits` and `LimitBasis`; `LegalInstrumentKind::{Transitory, CollectiveAgreement, Interpretation}`; `MxCrewRuleProfile` and `MxApplicabilityReceipt`.
- **Read in r7 (plain client, 2026-11-28).** LFT texto vigente: art. 181 and arts. 58–69. The DOF 2026-05-01 decree's transitorios. AASB 7 ¶35F(e) and ¶35L. 49 CFR 236.901 and 236.1005(a)(2) and (a)(4); 49 U.S.C. 20157(h)(1); 49 CFR 213.5(a), 213.7(a)–(b) and 213.233(a) and (d). fa-money-core at FA f32c64a6.
- **Refused, not worked around.** bts.gov FAF version pages (403; the release facts are FACT through ID-4 as amended, on I2's Internet Archive read); pcaobus.org AS 1105 (403; HYPOTHESIS); sjf2.scjn.gob.mx thesis 242875 (bot challenge; HYPOTHESIS).
- **Operator rulings applied.** ID-4 (FAF 6), ID-10 (composed Mexican profile; RC-415), ID-51 and MF-13 (kinds of limit), ID-58 (b) (RC-140 tombstoned to RC-415) and ID-58 (d) (v1 K-EV stays `ScenarioCashUtility`).
-->

### D7_tariff_paymaster_trainorder_afe_rulebook.md

<!-- CROSS-DRAFT DEPENDENCIES OPENED IN ROUND 5 (for the owners; D7 does not edit them; R5_carryover.md CO5-I4-* carries them)
- D5 §16.9, §20.3–§20.4 (I3; applied, with §17.4's brake-test cite via BD-0309, r6 CO6-I3-13): the border handler evaluates §26.9 `CustomsPredicate`; `BorderInput.issuer` resolves to a `CustomsAuthority`; `RegimeScope::Synthetic { shaped_on: Some(CA) }` is written `Some(Ca)` against §26.3's variants (optional); §20.4's ss.5, 7.2–7.3 and 7.6–7.11 clause types can cite the §26.9 rows and reading rows.
- D6 §18.5 (I3; applied, r6 CO6-I3-13): BD-0284's Canadian rows and the `ca.subpart_f.category` predicate are in §26.9.
- D8 (I5): §27.7 customs reports name `CustomsAuthority`; §29 reads the frozen card, alternative and AFE revision (§24.3, §25.3).
- D10b (I6): the bead list in CO5-I4-*.
-->

### D7_tariff_paymaster_trainorder_afe_rulebook.md

<!-- CROSS-DRAFT DEPENDENCIES OPENED IN ROUND 4 (for the owners; D7 does not edit them; also R4_carryover.md CO4-I4-*)
- §15 (I3): name the `UsageEvent` variants for §18's committed work-attempt usage, completion and retirement facts (`WorkAttemptId`, `CompletedWorkId`, `WorkScopeRef`, asset and installation, `MowCategory`, `MaintainerRef`), priced through `PricingInput::Usage`.
- §18.6 (I3): `WindowValuation` now takes `MowScheduleRef`; D6 §18.6's "duals-only refusal is implemented once, in §22's valuation request" matches §22.4.5. §18 consumes `AfeRecord` work orders (§25.11 Out row).
- D8 (I5): `capital.cycle/1` and `capital.gate/1` act on `SelectedProgram` and whole forced bundles (G-CAP-10); §29.7's EC-6 ℓ reads `AfeRecord.authorized` and `AfeExposure.cancellation`, §29.5 reads `signoffs`; verb registry rows supplied in §22.11, §23.12, §24.9, §26.10.
- D9 §35.1/§35.2 and D10 (I6): register the new `frr-core::key` placements; confirm the `capital → ledger` edge and the reverse-dependency closure check; PO-FA-11 and G-CAP-10 in the registers and beads.
- D1 (I1): none required (BET-8 already cites KILL-ECON-3).
- D3 §12.7 and App. J SRC-CA-014 (I2): point to the dated §26.4 Prairie branches; the CTA straight-line reading stays HYPOTHESIS.
-->

### D7_tariff_paymaster_trainorder_afe_rulebook.md

<!-- CROSS-DRAFT DEPENDENCIES OPENED IN ROUND 3 (for the owners; D7 does not edit them)
- §15/§16 (I3; fresh-eyes Flow A): `CustomerId` → `ShipperSiteId`; `ServicePromise.recipient: PartyRef` → `PartyId`; `InterchangeRef` → `InterchangeId`; `CarOrder` gains `shipment: ShipmentId` and `site: ShipperSiteId`; the TripPlan interface of §22.8.1 (shipment per car, the car → (trip plan, revision, shipment) join); `HandoffLineageId` and `HandoffAttemptId` on §16.9 handoff events; committed acknowledgement, refusal and expiry events; an explicit expiry and a timed border hold in §16.9; the custody trigger keyed by `InterchangeId` and rule version in `frr-plan::schema`; a quantity-only refuelling occurrence in §15.18 (with CO-8's site). **All delivered by I3 in round 3** (R3_integration_I3 §9): `TripPlan.shipment`, `TripPlanAttached`, `HandoffPoint::Interchange(InterchangeId)`, the §17.4 `Interchange*` events, `HandoffState::Expired { at }`, `HandoffRefusal::BorderHold { expected_end }`, `CustodyTrigger`, `UsageEvent::Refuel` and `UsageEvent::Fuel.site: FuelSite`. D7 §22.8.1, §22.9 and §23.4.1 now cite them.
- §17 Hump (I3; CO3-5): keep the inventory and the work of both interswitching legs, including the s.6 zero-charge empty leg. **Delivered** (D5 §17.4 "Canadian interswitching").
- §18.5 (I3; CO-9 and review D item 9): the per-owner, per-calendar-year §213.240(g) filing obligation and its three fixtures. **Delivered**: D6 §18.5 adopted the annual report and cites the same GovInfo text, so D6 and D7 agree. Residual: D6's fixture list has the missing-report case but not the omitted-segment case, the complete-timely control or the discharge-by-field-verification mutant (§26.9 lists them).
- §20 (I3): §20's `verify()` and §26.9's `ComplianceMachine::step` (fresh-eyes Flow B item 9). **Delivered** (D5 §20.5 `HosMachine`).
- §32 and §35 (D9): register the §22.3 newtypes in `frr-core::key`; grant the `interchange → ledger` edge (§22.8.1).
- §40 and §44 (D10a, D10/I6): the M1 pricing bead in WP-26 (with BD-0143's demurrage), BD-0169 → BD-0097 and WP-26 → WP-27; BD-0142–0145 on both pricing paths and BD-0211; BD-0147/0148, BD-0175 and BD-0210; WP-39, BD-0199/0201/0202 and App. E.5 (§25.7); App. E.4, BD-0150–0152 (GATE-DEC-1 and the exact break-even); WP-40's gate column (§22.10); GATE-FA-6 citing FA-RAIL-ACC-14 and -18; §40's GATE-ECON-8 row carrying the owner's full condition.
- Glossary (I1; CO3-7): align to the §22.3 identity names.
-->

### D7_tariff_paymaster_trainorder_afe_rulebook.md

<!-- CROSS-DRAFT DEPENDENCIES OPENED IN ROUND 2 (for the owners; D7 does not edit them)
- §15/§16 (I3): the locomotive key of the kernel's `UsageEvent::Fuel` is decided (I3, round 2), and §23.4.1 groups it by `train`. Still open: the site of a `train = None` event. §23.4.1 needs the yard or terminal where the unit stood at the event's tick, either as a field on the event or through a documented position lookup, to resolve the fuel cost centre. **Round 3: CO-8 resolved** with the field `site: FuelSite` (D5 §15.18), and §23.4.1 reads it.
- §18.5 (I3): §213.240(g) requires an annual continuous-testing report to FRA within 45 days after each calendar year. I4 read the requirement on LII (2026-11-27), and §26.9 now cites it. D6 says the report was not verified, so I3 should re-check it. **Round 3: CO-9 resolved.** The GovInfo CFR 2025 annual text (read by I1 and I4, 2026-11-28), the eCFR text of 2026-11-25 and FRA's 2026-10-14 PRA notice all contain (g). D6 §18.5 should adopt the separate per-owner, per-calendar-year filing obligation and the three review D item 9 fixtures (I3 is aligning D6).
- §44/WP-27 (I6): a bead that builds `frr-ledger::metric` (PO-FA-8/-9 test it); BD-0148's PO-FA-4 split (M1 pure part, M2 FA-validator part in WP-41); PO-FA-7's dependency on WP-25; GATE-REG-3's HOS part on WP-20.
- §40 and WP-40 (D10a): mirror the scoped G-ECON-9, GATE-ECON-4 and GATE-REG-2 rows (§22.10 dependency rule).
- §28.4 and §35.2: place TerminalReferenceBasis, TerminalValueBasis and the receipt in the lower pure value contract; §28.4 consumes the §25.8 branch-rights state.
- §29.7: recheck the register revision at durable send admission against the §26.3 release preflight.
- §32.3: `FxReceipt` is used by SettlementAllocation.
- App. J (Waybill): SourceEntry rows for 49 CFR 1152.27/.29, CTA ss.141–151, the DOF CNA instruments and the CTA annual report. The hours-of-service rows (SRC-US-091, -092, SRC-CA-022, SRC-MX-011) now exist and are cited in §26.3 and §26.9.
- D3 §12 (I2): `LawRef`, `TrackClassCode` and `ScopedRuleReceiptRef` now resolve to §26.3 types. Interswitching takes typed radial and track distances (§26.4).
-->

### D8_partIV_gym_agent.md

<!--
Drafter: D8 (Claude Opus 5.5 subagent). Date: 2026-11-27.
Sources read:
- planning/PLAN_SPINE.md (binding); planning/brenner/B8_adjudication_and_verdict_register.md (binding, full).
- planning/brenner/B3_gym_agent_surface_authority.md (full, L1–1054).
- planning/research/R4_asupersync_suite_and_gym_survey.md (full).
- planning/brenner/B7_cross_family_attack.md §0, §3 (C-B3-01..03), §7 (CF-01..09), §8, §9, §10.
- planning/brenner/B2_simulation_kernel.md §9.2–9.3 (L665–720), §9.9 (L881–916), gym and daemon (L995–1010).
- planning/brenner/B4_data_calibration_truth_signal.md §9.6 observation operators (L763–790), Test Track (L957–975).
- planning/brenner/B5_commercial_capital_finance.md K-EV (L611), branch-line options (L565–590), car hire row (L700), EV-019 (L212).
- planning/idea_wizard/IW_codex_30_5_15.md I-04, I-06.
- MOR_CASE.md E001–E007, E011, E040–E049, E060, E064–E068, E072–E073, E093, E096, U01–U07, Errata ERR-1..5.
- Mining plan §26.1–26.7 (L5808–6025), §30.1–30.6 (L6731–6867), §31.3 (L6995–7022).
- FrankenRobotics plan ADR-CORTEX-01..08 (L12396–12403), §23.4 discounting (L12477–12487), ADR-ARENA-01..10 (L13310–13342), §24.13 protocol (L13885–13895).
- Code checked read-only: asupersync src/cx/cap.rs:85; src/cx/macaroon.rs:110–140, 744, 775, 1051–1066, 1482, VerificationContext (L1686–1720);
  fastmcp_rust/Cargo.toml:18 (version 0.14.0), :44 (asupersync =0.6.2); frankentui Cargo.toml:28 (0.11.1),
  crates/ftui-extras/src/charts.rs:101, 627, 656; crates/ftui-extras/src/canvas.rs:150, 1056.
- deep-research-results-chatgpt.md (DR) lines 106–152, 184–192, 418, 422–453 (secondary source; figures marked).
-->

### D8_partIV_gym_agent.md

<!-- DRAFTER NOTES
Conflicts found between sources (integrator D10 to resolve):
1. Effect-class numbering. The spine (§6) says "EC-0 read … EC-5; movement is absent by construction" and the assignment says
   "EC-0…EC-5". B3 §9.13 defines EC-0..EC-4 and EC-6 with EC-5 the deliberately absent movement slot. B8 is silent. Per the
   spine's precedence rule (B-file wins when B8 is silent) and "never renumber", this draft keeps B3: six live classes
   (EC-0..EC-4, EC-6) and an empty EC-5 slot. The integrator should confirm and fix spine §6's wording.
2. "DR-" collision. B3 names default heuristics "DR-<desk>-<name>@v"; B8 uses DR-1..DR-6 for disagreement entries; B3 also
   cites deep research as "DR line N". This draft renames defaults to DH-* and cites deep research as DR:<line>.
3. "TF-" collision. The spine reserves TF-x for Test Track truth families; B3 used TF-* for task families. Re-keyed to TASK-*.
4. Terminal value. B5 §9.8 K-EV uses "franchise value from the demand model" as its terminal term; §28.4 adopts continuation or
   proceeds per C-B3-03. §23 Paymaster's K-EV should be aligned with §28.4 (one estimand).
5. RC families. This draft adds a 7xx family (private actuation outcomes) and maps B2 FRR-REF-101..105/-110/-120/-130 to
   RC-701..705/601/720/730. D5 (Train Sheet) may have assigned kernel-native codes; frr-core::refusal owns the registry (CF-07).
6. Desk ceiling for EC-3 contracts/tariffs. B3 had R5; C-B3-01 plus OD-03's default make it R3 (per-effect human release only).
7. OD-01 default. B8 says lanes are segregated and the registry checked; B3 adds "no restricted-provider lane published or used
   for headline claims". This draft combines them (undecided/internal-only lanes run, never published; blocked lanes refused).
8. Spine §10 gives Part IV 900–1,300 lines; the assignment asked for 1,300–1,800. This draft is about 2,140 lines (§27 ≈ 520,
   §28 ≈ 440, §29 ≈ 450, §30 ≈ 315, §31 ≈ 355), mainly because of the full ARH/foil tables, the policy matrix and truth-table
   rows, and the Rust sketches. Candidates to cut if the integrator needs room: §27.12 Gymnasium annex detail, §28 fixture
   table, §31.11 transcript (shorten to three envelopes), §30.9 month table.
9. GATE-SUITE-ONEASUP is named only in B8 §5 (L139), not in the spine; §31 depends on it, so register it in §34/§40.

Items not anchored (labelled HYPOTHESIS, TARGET or illustrative in the text):
- All DH-* heuristic names (placeholders, to be written and digested before first use).
- Report-clock latencies, Shortline-1 world-card values, exception rates (3% / 0.5%), tokens per plan cycle and exception,
  K = 32 particles, the Kendall tau 0.9 threshold, the 10-person-day franken_lean budget, the $250,000 cap and $900 contribution.
- The eCFR readings (B3 EV-006, EV-007) were FACT[U] in round 0. Round 1 (I5) re-read 49 CFR §§241.5, 220.61, 218.123,
  236.911(c), 236.1021, 271.3 and Parts 240/242, 49 U.S.C. §11101 and 15 U.S.C. §7001(h) on the Cornell LII mirror (eCFR
  redirected automated fetches), again through a summarizing fetch tool with verbatim fragments; CTA §§113-114 on
  laws-lois.justice.gc.ca; LRSF arts. 35 and 40 from the Cámara de Diputados PDF (DOF 14-11-2025) via pdftotext. CROR rule
  numbers come from the Transport Canada index page, not the rule text. Re-read the official pages before external citation.
- "EDI-like" and "AEI-like" channels are simulated analogs; no X12 transaction-set numbers are claimed.

IDs created here (register in §40 and the Appendix B crosswalk):
- PO: PO-GYM-1..15 (1-7 were B3 PO-GYM-01..07); PO-ARENA-1..9 (1 was B3 PO-ARENA-RR-01); PO-AUTH-1..12 (1-4 were B3
  PO-INT-01..04); PO-AGENT-1..6; PO-CAB-1..11 (1-2 were B3 PO-TWR-01/02; 3-4 mining PO-ADIT-3/4).
- GATE: GATE-GYM-1..7 (1-6 were B3 GATE-GYM-01..06), GATE-GYM-SHORTLINE, GATE-GYM-CENSUS;
  GATE-ARENA-1 (was B3 GATE-QUAL-RR-01), GATE-ARENA-2..4; GATE-AUTH-MATRIX, GATE-AUTH-1..3 (were B3 GATE-INT-01..03), GATE-AUTH-4..6;
  GATE-AGENT-1..3; GATE-CAB-1 (was B3 GATE-ROBOT-RR-01), GATE-CAB-2 (was B3 GATE-PARITY-01), GATE-CAB-3.
- KILL: KILL-GYM-DESK (was KILL-DESK), KILL-GYM-CENSUS, KILL-GYM-FA (was KILL-FA-GYM), KILL-ARENA-TV, KILL-ARENA-VACUOUS,
  KILL-AUTH-SHADOW (was KILL-SHADOW), KILL-AUTH-STANDING, KILL-AUTH-MATRIX, KILL-AGENT-PLANEX, KILL-AGENT-LLMOPS (was
  KILL-LLM-OPS), KILL-CAB-ADAPTER (was KILL-ADAPTER), KILL-CAB-UNIFIED (was KILL-UNIFIED).
- OPEN: OPEN-GYM-1 (was OPEN-B3-08), OPEN-GYM-2..3; OPEN-ARENA-1..3 (were OPEN-B3-06/07/09), OPEN-ARENA-4..5;
  OPEN-AUTH-1..3 (were OPEN-B3-03/04/05), OPEN-AUTH-4; OPEN-AGENT-1..3; OPEN-CAB-1..3. OPEN-B3-01 -> OD-01;
  OPEN-B3-02 -> OD-02; OPEN-B3-10 closed by CF-04 (Test Track owns frr-gen).
- GB: GB-GYM-1 (was GB-B3-1), GB-GYM-2; GB-ARENA-1 (was GB-B3-3), GB-ARENA-2 (was GB-B3-4), GB-ARENA-3; GB-AUTH-1 (was
  GB-B3-2, amended), GB-AUTH-2; GB-AGENT-1..3; GB-CAB-1.
- A: A-GYM-1..12 (1 was A-001, 2 was A-003, 4 was A-005, 5 was A-006, 6 was A-007, 7 was A-008); A-AUTH-1 (was A-004),
  A-AUTH-2..4; A-AGENT-1 (was A-002), A-AGENT-2..4; A-CAB-1..3.
- Other: foils F-11, F-12; fixtures FX-09..FX-11; task families TASK-* (re-keyed from TF-*); RC-308..312, RC-608, RC-609,
  RC-701..705, RC-720, RC-730, RC-847, RC-848; approval path AP-HUMAN; durable obligation OB-RECONCILE; registries
  policy_matrix.toml, desks.toml, licence_positions.toml; world families gen:shortline/v1 and gen:shortline-mini/v1 (for §14).

Round 1 (integrator I5, review E; log planning/rounds/R1_integration_I5.md). No PO, GATE, KILL, OPEN, GB or A id was added
or retired; no retired id is reused.
- Test ids re-keyed per ID-23 / App. B.5: T-GYM-1..11 (were B3 T-001..T-011; T-GYM-n = B3 T-00n); T-KERN-1 (was B2 T-001,
  §15). B5 T-012a keeps its provenance name inside PO-GYM-15.
- §27.6 rules 6 (actor identity and anchors, MF-2) and 7 (project before serialization) appended; rules 1-5 keep numbers.
- New names: ActorClosure, ClosureStatus, ClosureReasonCode, ClosureContract, OwnerEpoch, Deadline (SimDeadline |
  WallDeadline); OperationManifest, RegisteredOperationId; CapRow, CapRowId, SendIntent, PreflightProof,
  ExposureLedger::begin_send (was `release`) and ::confirm; RulePackDigest, QualificationProgramRef, DispositionCounts,
  DecisionErrorBound, ObligationRef; NextAction, RetryDisposition; verb run.cancel; event frr.replay/1; atom groups
  legal.service.ca and legal.interconnection.mx; §30.11 ablation arm "Plan + OR exceptions".
- §31.7 adopts App. B.6 (ID-42): RC-106, 131, 132, 210, 241, 522..524 and RC-610 (was D5's RC-608) listed as adopted codes;
  RC-706 and RC-521 tombstoned (-> RC-720, RC-730). Drafter note 5 above is resolved by ID-42.
- Drafter note 7 (OD-01) is superseded: undecided/missing positions are now refused per use (§28.10, MF-12); the round-1
  proposed binding change was confirmed by ID-50 (fail closed).

Round 2 (integrator I5, review E plus the fresh-eyes validation items; log planning/rounds/R2_integration_I5.md). No PO,
GATE, KILL, OPEN, GB, A or T id was added or retired; no retired id is reused.
- New type names: ActorEpisodeEnd (Running | Closed | Truncated), AuthorizedCutoff, EvaluatorStepSignals; BeliefCut,
  AuthorizedActorScope, WeightedParticleInit (frr-gym now owns legal_visible and ParticleWorld construction); TaskSemantics,
  TaskSemanticsRef, ExecutionManifest, ExecutionManifestRef, QualificationSummary (Receipt split), QualificationProgram,
  ClaimText, StudyType, DispositionCounts (now defined), QualDecision, Signature, PromotionScope, RequestCommitRef,
  RosterCommitRef, UnitSummary; RateWindow, IntendedCap (CapRow fields rate_windows, suspended); PolicyPatch, ParamChange,
  PatchScope; ReplayData, DurableDisposition. Referenced-types tables added to §27.8, §28.7, §29.6, §30.10 and §31.12.
- Renames: LegalGrants -> LegalSet (§15's name); incremental terminal share s_Δ -> share_Δ (MF-18 uses s_Δ for the paired
  standard deviation); `receipt` -> `receipt_utf8` in the frr.replay/1 wrapper; WorldStep's terminated/truncated/invalid/
  needs_reset/trainer -> end: ActorEpisodeEnd plus the crate-private EvaluatorStepSignals.
- Registry names (not plan ids): test version `hoeffding-fixed/1`; scripted adversary `adv-reselect/1`.
- Authoritative gate text for §40 to align to: GATE-ARENA-1 (fixture parameters and ledger mutants), GATE-ARENA-3,
  GATE-GYM-5 (core-seconds per simulated year is the sole pass criterion).
- Not verified: the DOF publication date of the Reglamento del Servicio Ferroviario text read at SIDOF note 5448475, and
  whether arts. 95 and 99 are current after the 2025 LRSF reforms; 49 CFR §218.35 and the CROR pages were read through a
  summarizing fetch tool. The GATE-ARENA-1 power figures are analytic (normal approximation to the cluster mean).

Round 3 (integrator I5, review E items 1-10, R2 carry-over CO-1/2/3/6 and the round-2 fresh-eyes items for Part IV;
log planning/rounds/R3_integration_I5.md). No PO, GATE, KILL, OPEN, GB, A or T id was added or retired; no retired id
is reused.
- New refusal codes (register in App. B.6 and the §31 registry): RC-406 (crew assignment under a regime with no loaded
  crew-duty rule, ID-10) and RC-721 (crew call refused on truth during required rest or the quiet period). RC-720 is
  narrowed to the must-stop guard; RC-524's wording follows §20.5 item 3.
- New type names: WorldGeneration; CrewCallAction (carried by §15's ActionBody crew-call variant, which §15 must define);
  TerminationKind, SuccessorRule, TerminalSpec::Continuation.on_stop, TerminalMethod::WindDown; ActorCheckRecord,
  CheckResult, PreflightProof.valid_before; ScopedDecision, MemoRouteId, OrgMemo.route; RequestRef, RetryDisposition as an
  enum with ExactRetry { request_ref }; ResultProjection and Verb.projection.
- Renames: frr-authz `Release` -> `ReleaseAuthority`; §30.11 first cells "Default baseline (F-02, …)" and "Oracle
  ceiling (F-03, …)" so the validator's multi-definition check no longer reads them as definitions.
- DpKey is now (WorldId, generation, raised_at, desk priority, CompanyId, DeskId, seq: u64).
- Registry names (not plan ids): artifact SL1-M1-CAND@1 (the M1 candidate, written in WP-32); annex manifest
  frr.annex.manifest/1; actor reward reward.actor.delivered-delay/1 and reward.zero/1; handshake frr.session.hello/1.
- Not verified: the hazard law's v1 sources and coefficients are DESIGN or TARGET values with no empirical source; CPython
  3.12 is a DESIGN choice inside Gymnasium 1.4.0's supported range. 49 U.S.C. §§10709 and 11101 were read on the LII
  mirror (uscode.house.gov returned 404). Two dof.gob.mx pages failed TLS (certificate name mismatch), so the ATTRAPI
  decree date comes from the SIDOF note (DOF 13-01-2026).

Round 4 (integrator I5, review E items 1-11, R3 carry-over CO3-1/op-1/op-2/op-4/op-6/13, the R3 fresh-eyes Cab and WP-51
items, and I3's two D5 hand-offs; log planning/rounds/R4_integration_I5.md). No PO, GATE, KILL, OPEN, GB, A or T id was
added or retired; no retired id is reused. GB-ARENA-3 is retitled; OPEN-GYM-1 is marked resolved (ADR number pending).
- New refusal codes (register in App. B.6 and the §31 registry): RC-313 (session missing or expired), RC-314 (release
  outcome indeterminate, exit 9), RC-407 (mechanical disposition excludes revenue placement), RC-525 (verification
  failure, exit 8), RC-611 (no common protocol version), RC-612 (read-only or degraded, exit 4), RC-613 (I/O, exit 5),
  RC-614 (lease), RC-615 (stale fence), RC-616 (expired page anchor), RC-617 (admission refused, exit 4). Widened labels:
  RC-131, RC-522, RC-603, RC-604 (CO3-op-2).
- New type names: DraftRoute, ReviewBundle, ClaimSummary, ExposureBasis, DoaRow, Connector, FenceToken, SendOutcome,
  TargetReceipt (now sketched), ConnectorKey, ReleaseAuthority::MultiPartyApproval, CampaignRequest.selection_family,
  PagingRule, CursorKind, RetryClass, Refusal.retry, Verb.paging; OperationManifest gains a types row.
- Ownership moves: ArtifactManifest, ComputeLedger and the requirement-language declarations to frr-gym::task; Pin,
  PrincipalKind and ProviderLaneId to frr-core.
- Registry names (not plan ids): handshake frr.session.renew/1; launch variable FRR_BOOTSTRAP_FD; FRR_ROBOT,
  FRR_PRINCIPAL, FRR_COMPARTMENT; estimator frr.tokens.utf8div4/1; warning degraded.read_only; verbs op.status and the
  owner-proposed card.*, econ.*, demand.fit, ledger.*, kpi.price-list, regime.*; meta frr verbs and frr retry.
- Verified 2026-11-28: 49 CFR §§215.9, 215.11, 215.13 and Part 241 with §241.5 on the Cornell LII mirror (ecfr.gov
  redirected the automated request to an unblock page, which was not worked around); Transport Canada Freight Car Safety
  Rules Part I §4; NOM-006-ARTF-2023 (SIDOF note 5720215; Secretaría de Economía catalogue: DOF 2024-03-14, in force
  2024-09-10); the Gymnasium fundamental-spaces page. All read through a summarizing fetch tool.
- Not verified: the ℓ floors, the K_max proof method and every TARGET added this round are DESIGN or TARGET values.

Round 5 (integrator I5, review E items 1-10, R4 carry-over CO4-I1-2/I2-6/I4-2/I6-2/I6-3, R3 fresh-eyes Cab #6/#8/#11-13
and Flow C #20, R4 fresh-eyes Flow D #6, and CO5-I1-5; log planning/rounds/R5_integration_I5.md). No PO, GATE, KILL,
OPEN, GB, A, T or RC id was added or retired; no retired id is reused. PO-AGENT-1/2, GATE-AGENT-1 and GATE-ARENA-1 are
reworded in place.
- New type names (definitions, r5 type lint 110 -> 3 non-opaque; the 3 are §15's TruthView, PendingEffect, AppliedPart):
  PolicyEntry, ArtifactManifest.policy_root; SendOutcome::Retryable, SendIntent.attempts, resume_send, close_unapplied;
  OperationRow.roster; RepairRef, Repair.reference, ProposalPatch; JobRule, Verb.job; DefaultReason, ForkResult,
  ActorObject, RequirementOutcome, Omitted, MemoBody::BudgetTransfer; PrincipalRef, AccessScope, Attestation,
  PermissionRevision, OwnerRef (CO4-I1-2); every former one-line table type owned here (§27.8, §28.7, §29.6, §30.10, §31.12).
- Retired names: TickDelta and UtcTimestamp (now DurationMs and UtcMillis, D9 §32); Layer (now D2's RailLayer).
- Renamed commands: frr repair plan/apply -> frr doctor plan/apply. New verb: claim.get (cluster `claim`). New channel:
  customs and border holds (§27.7, D5 §16.9 types).
- Verified 2026-11-28: SOR/2026-141 (registered 2026-06-22; CG II Vol. 160 No. 13, 2026-07-01; s. 24 in force
  2028-07-01; ss. 2(1), 3(4), 6) and SOR/2026-142 (repeals SOR/87-150) on the Canada Gazette pages, plain tool UA, HTTP 200.
- Not verified: the 24 h key-retention TARGET, the 128-bit key size and the frozen currency margin are DESIGN or TARGET.

Round 6 (integrator I5; review E items 1-9, carry-over CO5-I1-5/I2-6/I3-5/I4-8/I6-4 and CO6-I1-8/I3-12; log
planning/rounds/R6_integration_I5.md). Defects only. New ids: car.itinerary/1, RC-722; none retired or reused.
- New types: TerminalReferenceReceipt, TerminalValueReceipt, DurableDisposition::FinalNoMutation; Receipt.summary split
  into its signed fields; EffectDraft.alternative and .afe. Removed duplicates: ActuationOutcome (D5 §15.8), Rational
  and TickInterval (D9 §32.2). Shared wire and refusal values move to frr-core (§27.8 ownership).
- No new external fact; the brake-test citations follow D7 §26.9's 2026-11-28 read.

Round 7 (integrator I5; deep review FRANKEN_RAILROADS_DEEP_REVIEW_AND_PROPOSED_REVISIONS.md items P-02, P-03, P-04,
E02, E03, E07, E08, E10, E14, A-02 primary; EX-05, EX-06, P-05, E13, P-09, P-01, A-03, A-06, OP-02, E05, §9 items 1 and 4,
P-13 secondary; carry-over CO7-I1-7, CO7-I3-5, CO7-I2-7 and CO7-I4-4…6; log planning/rounds/R7_integration_I5.md):
- §27: BeliefObject (ProbabilisticLaw | LawFamily | SupportSet) replaces particle-only belief (BeliefTwin::belief was
  `sample`); robust preview rule and budgeted solver; MeasurementAction; Claim projection frr.claim.proj/1 on D2 §8.2's
  tags (was a (3,) Box); GB-GYM-2 separates the frozen-policy gain from the adapted gain and the information bound;
  role instances in §27.6 rule 6 and §27.9; §27.11 two-arm leakage test; §27.4 capital row on ValuationBundle and
  CommitmentGroup; §27.7 territory on D3 §13.8's factored ControlState.
- §28: EndpointConstraint and EndpointVector (noncompensating safety endpoints; per-endpoint λ_e, margins, zero-baseline
  and normalization rules); HazardEstimand, RiskTarget and ProcessWitness (GB-ARENA-2 rewritten with the stopped-
  exponential counterexample); AmountResult in TerminalValue, TerminalValueReceipt, PairedAmounts and ValueEstimate;
  ValueBasis and recovery rights in §28.4; regret attribution (RegretAttribution, on D7 §24.3's AttributionBasis and
  D5 §15's wait-dependency view); held-out adversarial mechanisms (D4 §14's HeldOutMechanismSet commitment);
  PromotionScope gains InterventionMode, ReviewerPolicyRef, eligibility, volume band and exposure regime.
- §31.7: RC-406 narrowed to the no-profile case; RC-413 and RC-414 name the action schemas that raise them (CO7-I3-5).
- Operator rulings cited (ID-58): (a) standing needs standing-specific evidence (§29.1, §29.8); (b) RC-415 is the single
  Mexican legal-premise code, RC-140 (never registered) tombstoned to it (§28.3, §31.7); (c) ID-51 and B8 §1.3 amended
  (§29.3); (d) v1 K-EV declared as ScenarioCashUtility with the EnterpriseOperatingValue bridge reported (§28.4).
- Consumer confirmations: §28.4 reads ReceivableStatus.legal/.recovery, ValueBasis.discount_kernel and
  eligible_cash.families (CO7-I4-4); §27.8 cites D7 §24.4 EVSI costing and D4 §21.4 step 6 (CO7-I4-5, CO7-I2-7);
  §28.8 discovery findings; §29.8 sandbox standing arm; §31.7 RC-220/221 wording and RC-201 reuse (CO7-I2-7).
- Closing pass (CO7-I6-3): RegretAttribution, RegretChannel and MeasurementCost homed in frr-core (frr-arena emits the
  attribution; MeasurementAction and MeasurementTarget stay in frr-gym); DR suite cases 2–5 named with their beads and
  mutants (rao-blackwell-everywhere, summed-hazard, shared-self, mixed-batch, floor-as-receipt); GATE-ARENA-5 and its
  first demonstration moved to M5 (BD-0390, BD-0391), after GATE-KERN-10 and GATE-DEC-5.
- §29: ExposureBoundReceipt and ExposureClaimKind (step 5 receipt check; exposure trust rewritten); StandingBasis
  (Identified | StandingTrial) checked at the constructor and at begin_send; R4 standing-arm row; GB-AUTH-1 separates
  the enforced invariant from the loss claim; EC-5 refusals render D1 §4.2's kind of limit.
- §30: CompanyArtifact and RoleInstance (RoleBinding, RoleSnapshot) replace CompanyAgent.
- New IDs: PO-GYM-16..18, GATE-GYM-8, KILL-GYM-ACTIVE, T-GYM-12, A-GYM-13..14; PO-ARENA-10..13, GATE-ARENA-5,
  KILL-ARENA-ATTRIB; PO-AUTH-13..14, A-AUTH-5. New codes RC-320..323, RC-620..621, RC-850..852; registered adopted
  codes RC-220..221, RC-410..415, RC-530..533, RC-731..734.
- New external facts: none. EX-05's legal anchors are D1 §4.2's (I1's 2026-11-28 reads).
-->

### D9_partV_substrate.md

<!-- Drafter D9 · 2026-11-27. Sources read: PLAN_SPINE, B8, R4, R1, R3, B2 runtime and numerics, B3 surfaces and authority, B7, MOR_CASE with errata, mining Part IV, and targeted passages in B1, B4, B6 and R5. Model checks used asupersync v0.7.0, fastmcp_rust, frankensearch, frankensqlite, frankenscipy, franken_networkx, frankensim, franken_accounting, franken_mining and the FrankenRobotics plan. -->

### D9_partV_substrate.md

<!-- DRAFTER NOTES
Conflicts resolved in this draft:
- D9's explicit first-heading and verbatim-output instructions place this document's source comment after the heading and put the handoff here.
- Native synchronous fsqlite links asupersync transitively in the checked manifests. §35 keeps the pure `frr-store` contract and moves native driver linkage to Ballast. Register this refinement against spine §8.
- fastmcp_rust's 0.6.2 pin is exact. frankensearch's manifest says `0.6.2` without `=`, and its component crates need per-package pins. `GATE-SUITE-ONEASUP` is a closure check, with a separate MCP exception.
- B2's early queue, RNG and protocol sketches are subordinate to the committed-frontier, stable-key and refusal-registry amendments. Its 2 µs/event gate cannot establish the 40-minute continental target at the stated event count. ERR-1 replaces the E102 arithmetic.
- B2 permits floating-point online paths in some T0/policy/reporting sketches. D9's narrower rule puts such solvers and fitting in offline generation and requires exact or quantized online adapters. Coordinate with §§15–16, 21–25 and 28 on boundary contracts.
- B1's coarse 2 m cross-frame allowance remains a scoped hypothesis. Keep the exact CRS refusal assignment in the one registry. The mining numeric classes and historical runtime pins are examples, while B8 and the railroad spine govern.
Unanchored or unexecuted: The numbered EDI mappings are hypotheses. Source-specific vertical and Mexican horizontal frame metadata, time-zone rules, schedule redistribution, candidate-package build and performance evidence, and partner dialect rights need their named gates.
Register in Appendix B and §40: PO-DET-1–6, PO-NET-20, PO-CAB-20, PO-RT-1–4, PO-SUITE-1, PO-SEC-1–5 and PO-SRC-20–22.
Register gates: GATE-DET-INPUTS, GATE-DET-REPLAY, GATE-DET-TABLE, GATE-RT-1/2, GATE-SUITE-ONEASUP, GATE-SUITE-1–9, GATE-SEC-1/2 and GATE-SRC-INTEROP.
Register kills: KILL-RT-1/2, KILL-SUITE-1/2, KILL-DET-1, KILL-SEC-1/2 and KILL-SRC-INTEROP. KILL-SUITE-1 adapts mining KILL-2.
Register Appendix F asks: FD-ASUP-1/2 and FD-SUITE-1–4. Paymaster and Rail Mill retain their own upstream asks.
Register open items and assumptions: OPEN-NET-20, OPEN-RT-1–3, OPEN-SUITE-1/2, OPEN-DET-1, OPEN-SEC-1, OPEN-SRC-20/21, A-NET-20, A-RT-1, A-SUITE-1/2, A-DET-1, A-SEC-1 and A-SRC-20. Appendix D receives GB-DET-1. Align new IDs with the other drafts before freezing the registry.
Round 1 integration (I6, R1_review_F items 3, 5, 6, 8, 9, 14; §40.6 findings 7, 8, 19, 23, 29, 33; H.2.3 rows 14, 19, 30, 32, 41, 42, 46):
- §33 now states bounded tracing by default and carries GATE-RT-3 (MF-5; ID-48 assigns §33 with §15). The C049 byte projection is HYPOTHESIS.
- §33.3 adds the two cancellation clocks, the Ballast-held queue and the out-of-order staging HYPOTHESIS; item 5 resolves retries by idempotency record before new-write preconditions; §33.4 adds durable publication.
- §35.1 registers frr-flow (ID-36), frr-core::rng and ::refusal, and the frr-plan, frr-crew, frr-yard, frr-kernel, frr-micro and frr-harness modules (ID-31), plus the frr-store/native-driver refinement against spine §8. §35.2 removes plan → kernel (ReplayOracle) and adds the pure checker profile.
- A-SUITE-3 (new) is the plan's one host assumption (ID-44). DrawAddress is retired for DrawKey (ID-46) and DrawSource returns u32.
- §38.2's five X12 titles are FACT (verified on the X12 catalog 2026-11-27); mappings, versions and rights stay HYPOTHESIS.
- ID-52 (operator ruling during round 1; split out as ID-57 on 2026-11-27, and ID-52 now means only the HOS limbo reading): Trip Plan is two packages. §35.1 rows `frr-plan` (solver-free: ::schema, ::check, ReplayOracle; 12k) and `frr-plan-solve` (engines, ::dispatch, ::decomp; depends on frr-plan and fsci-opt; 15k). §35.2 adds the edges, the kernel → plan-solve / fsci-opt ban and the package-level kernel-closure check (BD-0095); §35.3 puts `suite-solvers` on frr-plan-solve only; §34.2 and §34.3 route fsci-opt through frr-plan-solve.
Round 2 integration (I6, R2_review_F items 3 (the GATE-CAP-4 backlink on the `frr-capital` row), 6, 7, 8, 9 and 11; fresh-eyes fix 9 and items 1.2 #5, 1.5 #1; I1, I2, I3 and I5 hand-offs):
- §32.2 registers `ExactSpeed` in native units (NOM-003 states km/h; mph × 1609344/1000000 is exact). §32.4 defines `ZoneRulesId`, `LocalDateTime`, `LocalTime`, `LocalTimeEvidence` and `CivilDate`, references D2 §6.3's `CivilInstant` without restating it, and adds the clock witness (`ClockWitness`, `ClockSource`, `ClockReading`; D2 §10). PO-DET-2 gains the CA–US crew-calendar fixture (TC rules 7.4 and 7.11), the MX arm under ID-10 and the straddling-reading case.
- §33.4 object lifetime and PO-RT-2 (item 7). §33.5 exact-trajectory commitment, GATE-RT-1 and GATE-RT-3 (item 9). PO-DET-3 and GATE-DET-REPLAY cite D0's state and output witnesses (§15.5, §15.12; I3).
- §35.1 states the five-reason decomposition principle and the LOC-cap provenance (FACT: spine §8 gives caps with no derivation), registers `frr-core::key` and `::service` (I3), recasts `frr-yard` as pure phase-5 step functions called by the kernel's Yard-phase adapter, and gives `frr-gym` `legal_visible`, `ParticleWorld` and `DispatcherView` over a `BeliefCut` (I5, D8). §35.2 adds build-unit evidence to `check-deps` and `BuildClosure` (item 8; Cargo unit-graph documentation quoted), the build-unit potency row, the `xtask plan-check` row, bans on `yard` → `kernel` and `belief` → `gym`/`kernel`, and the `infer`/`recon` composition note.
- §37.3 names the "could-read set" (LIC-3; I2). §38.3 item 4 adds the typed border inputs (item 6).
- ID-52 → ID-57 wherever the `frr-plan` / `frr-plan-solve` split is meant; ID-52 now means only the HOS limbo reading. No new gate, kill, PO or OPEN ID.

Round 3 integration (I6, R3_review_F items 3, 8 and 10; fresh-eyes J7; CO3-2; I3 and I4 hand-offs; log in planning/rounds/R3_integration_I6.md):
- §32.2 `ExactSpeed` is a reduced `numerator: u32` / `NonZeroU32` denominator compared in checked `u128` cross-products (mph × 25146/15625 = km/h, NIST HB 133 App. E), with downward rounding of executable caps (item 10). §32.3 gives the reason for integer minor units and `i128` (J7). §32.4's clock witness brackets the durable commit (item 3; CO3-2: "appended for the named durable commit"). `ZoneRulesId` holds a `String` instead of the unadmitted third-party `SmolStr` (R15 type lint).
- §33.5 states T-KERN-17's finite-workload order statistic and lifecycle endpoints (item 8).
- §35.1 `frr-core::key` adds the I3 kernel and commercial keys and, from I4, `ChargeId`, `SettlementId` and `ClearingRef`; `frr-crew` rows follow D5 §20 (I3). §35.2 grants `crew` → `regime` (I3) and `interchange` → `ledger` (I4; D7 §22.8.1), and records the `PartyId` OPEN for the §12.5 owner (closed r4: the newtype moved to `frr-core::key`).
- No new gate, kill, PO or OPEN ID.

Round 4 integration (I6, R4_review_F items 4–7; CO4-I1-1 (c), CO4-I2-2 (b), CO4-I4-3 (b), CO4-I5-1 (a)–(c); R2 fresh-eyes B3; log in planning/rounds/R4_integration_I6.md):
- §32.3 FX selection is reproducible at the evidence cut (item 6). §32.4 resolves local clocks by dated place and use (item 7). §32.5 adds `ProjectedSourcePoint` and the projected-coordinate admission path (item 5). §32.7's PO-DET-1 and PO-NET-20 rows carry their fixtures. §32.2's `Tick` is the one definition (CO4-I1-1 (c)).
- §33.3 `WorldSliceGrant` carries admission limits across world slices, retries and recovery, and §33.5's PO-RT-1 row plants the resets (item 4). §33.3 session records are durable, RC-617 is the admission refusal, and `op.status` resolves across sessions (CO4-I5-1 (c)).
- §35.1 registers the I1 wire values and `core::lane`, the I4 `frr-core::key` placements and `PartyId`; `gym::task` owns the contract that `agent-ref` and `arena` read. §35.2 admits `fsci-opt` to `recon` behind the offline solver boundary, adds `capital` → `ledger` with the ledger reverse-closure check, and names the `agent-ref` → `gym::task` edge (CO4-I2-2 (b), CO4-I4-3 (b), CO4-I5-1 (a)). §37.4 adds the deployment identity and custody manifest (CO4-I5-1 (b)). `AffordabilityReceiptRef` stays open for I5 (§35.1).
- §35.1's round-history parentheticals compressed to "was …" notes (B3). No new gate, kill, PO or OPEN ID.

Round 7 integration (I6, the external deep review FRANKEN_RAILROADS_DEEP_REVIEW_AND_PROPOSED_REVISIONS.md; items EX-02, EX-03, EX-04, E07, P-11, P-12, OP-11, OP-14, A-07, review §4 and EX-05's substrate half; CO7 hand-offs; log in planning/rounds/R7_integration_I6.md):
- §32.2 `AmountResult<T>`, `UnresolvedReason` and `PairingWitness` with the paired-difference rule and typed equations (E07, EX-04; DR suite cases 13–14). §32.3 `MoneyRegistryBinding` and `MoneyFault::RegistryAlias` / `InexactRounding` for the `fa-money-core` adapter (EX-03; case 16). §32.4 `TimeScale`, `ConversionPolicy`, `TimeLabelEvidence` and `SmearFunctionId`; `UtcMillis` is POSIX-ms with a declared scale; the leap-second label, smear and no-leap fixtures (P-12; case 15; smear arithmetic 43200.8 s = 23:59:60.800, 0.2 s before the cutoff, read 0.3 s late as plain UTC); its DST example now cites the separately registered demurrage instrument (D7 §22.8.1; P-11). §33.1 separates Ballast's monotonic and civil clocks (P-12).
- §34.1 the consumer admission record, per capability and never per repository (review §4); §34.2 rows re-read at the review's commits, and "Money core reuse" (EX-03; FACT at FA `f32c64a6`: `publish = false`, `no_std`, `forbid(unsafe_code)`, `Amount { unit: UnitId, mantissa: i128 }`, `UnitId(pub u32)`); §34.4 `ConsumerAdmission`, `ArithmeticClass`, `ProblemClassId`, `DeterminismClassId`; §34.5 the industrial scenario contract (A-07).
- §35.1 homes for the r7 types of every part (including the edge adjustments that keep `decide`↔`arena` acyclic and add `plan` → `assets`); `frr-net::schema` (EX-02); `frr-crew::project` (OP-11). §35.2 symbol-level forbidden imports (OP-11) and the plan-check executable contracts row (EX-04). §36.3 counter-address uniqueness cites D5 §15.10 (OP-14). §37.2 states each exclusion's kind of limit, and an approval in one control program widens no other (EX-05).
- New IDs: PO-DET-7, PO-DET-8, PO-DET-9; PO-SUITE-2; GATE-SUITE-10; KILL-SUITE-3; OPEN-SUITE-3. RC-530…533 are registered in D8 §31.7 and App. B.6. No ID retired.
-->
