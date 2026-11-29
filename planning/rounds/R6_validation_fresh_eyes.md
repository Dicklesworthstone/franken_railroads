# R6 validation: fresh-eyes checks on PLAN_round6.md

**Reviewer.** A fresh reader with no prior context, 2026-11-28. Line numbers refer to `PLAN_round6.md` (21,641 lines).
Appendix L counts as in-plan. The drafts, B-files, spine and mining plan were not opened for the self-containment and
flow checks, so a gap that only an external file fills counts as a missing input.

**Method.**
- **Sample.** Six items were picked under the brief's constraints (one M1, one M2–M3 and one M4+ seed bead, chosen for
  obscurity; two WPs; one gate). They avoid the parts Flow E covers:

  | Kind | Item | Plan line | Milestone | Why picked |
  |---|---|---|---|---|
  | Seed bead (M1) | BD-0107 zero-time guard (WP-22) | 19689 | M1, full detail | An obscure kernel bead with a registry and a static check |
  | Seed bead (M2–M3) | BD-0285 T-ASSET-1/-2 censuses and T-ASSET-8 parity (WP-49) | 19906 | M3, outline | Section Gang; a census built from public data |
  | Seed bead (M4+) | BD-0257 EC-2 standing delegation at R4 (WP-63) | 19896 | M6, outline | Interlocking; the last rung of the ladder |
  | Work package | WP-52 Roadbed v1 (BD-0222, -0223, -0237, -0238) | 19248 | M2–M3 | LRS, identity freeze, OSM |
  | Work package | WP-40 Public products (BD-0203…0208) | 19236 | M2 | Tariff and regulatory products, billing audit |
  | Gate | GATE-YC-HOLD-02, followed into §21.9 | 18296 → 10252 | M2 (BD-0189) | The spine's "flows beat baseline" example (19055) |

- **Parallel reads.** The three self-containment pairs and the Flow E trace ran as four independent fresh-reader passes.
  None was shown the others' findings or this reviewer's hypotheses. The checker run, the manual producer checks, the
  justification sample, the check that R4's fixes landed and the steady-state judgment were done directly.
- **Quote check.** Every finding carried into §5 was re-checked against the file by `grep -n`/`sed -n` at the cited
  line. One reader claim failed that check and is dropped (§2.2, break E3).
- **Severity.**
  - *High*: blocks a full-detail (M0–M1) bead or an M1–M2 exit gate, with no in-plan workaround.
  - *Medium*: an outline epic cannot be split without the owner, a gate cannot be decided, or two sections contradict
    on what is built.
  - *Low*: a named gap with an obvious default, or a contradiction in a summary.

## 1. Self-containment

### 1.0 Results at a glance

| Item | Verdict | Material gaps (lines) |
|---|---|---|
| **BD-0107** zero-time guard (M1, full detail) | **Implementable with a named gap** | `E_MAX` has no value (5369; OPEN-KERN-11 at 6578 covers only `R_MAX`). The registry row format is unstated: 5370 says "one variant per cycle", 20643 one "per strongly connected component". The static guard is not bound to handler code, so an empty registry satisfies PO-KERN-6 (6522) |
| **BD-0285** T-ASSET censuses (M3, outline) | **Not implementable as written** | T-ASSET-1 needs fuel, MOW opex and road capex (6098, 6511), but no bead interprets Schedule 750, and OPEN-FA-6 withholds the expense and capex schedule numbers (12018). Form 54 is consumed at M2 (10251) but interpreted only here, at M3. OPEN-ASSET-1 and -2 (8270–8271) have no bead, and the binding default "Use only verified code groups" leaves T-ASSET-2's ranking empty |
| **BD-0257** EC-2 standing delegation (M6, outline) | **Implementable with named gaps** for the caps and revocation; the demotion and detection half is not | The monitors exist only as a comment (15253), with no intake path into the release domain (15478 "accepts two commands from `frrd`"). `t_detect` is declared nowhere (15611). The sandbox is "a Test Track world exposed through a connector interface" (15479), but §14 never mentions a sandbox. The truth-table axis "{none, live, revoked, expired}" (15111) disagrees with `DelegationState { None, Live {…}, Suspended, Revoked }` (15346) |
| **WP-52** Roadbed v1 (M2–M3) | **Not implementable as written** for the LRS and the identity freeze; OSM and IDENT have named gaps | GATE-NET-LRS (3629) rests on T-NET-7, whose procedure is only the pointer "was B1 T-007". There is no LRS record or fitting rule (3394–3397), and `LrsRouteRef` (16760) is undefined. No bead builds the OSM-SA canonical table (2788, 3407). Form 54 and NRWN marker posts (3396) have no producer upstream of BD-0222. IDFREEZE waits on an undated NARN release with no fallback (3493, 19833) |
| **WP-40** Public products (M2) | **Not implementable as written** for GATE-ECON-5's engine disposition and TASK-BILLING-AUDIT; the regulatory part is implementable with a gap | The ≥ 30 tariff examples (11168) come from short-line tariffs with no App. J row (11028) and from SRC-US-053, which has no endpoint (21250). TASK-BILLING-AUDIT (14823; BD-0205 at 19814; GATE-ECON-9 at 11172) has no desk, action schema, world family, leak generator or match rule. The MRE inputs A–F are unpinned, and SRC-CA-015 has no endpoint (21269). No bead interprets the TOFC/COFC or ERDC facilities (11046, 21163–21164). BD-0207 (19816) admits NS-7 and NS-10 from gates filed outside its closure |
| **GATE-YC-HOLD-02** (M2) | **Implementable with named gaps**, but two careful agents could file opposite verdicts | §43.7 calls it a "Capacity-screen hindcast against EIS segment counts, internal only" (19038), while its owner row's Pass is a "Validated (scoped) receipt" (10252). BD-0186 reads the same sealed EIS counts upstream of BD-0189, and "Detailed answers retire the slice" (9998). The point or interval reading, the denominator, the corridor-group floor and the mapping when fewer than 30 counts exist are all unstated (10252 against 9983, 10016–10018 and 10253). The EIS source is "[U] \| Search mechanics [U]" (21279), and no bead extracts the counts, although BD-0027 commits them at M0 (19599) |

**Tally.** 0 implementable as written, 3 implementable with a named gap, 3 not implementable. All three "not
implementable" items are M2+ outline epics, which §45.1 says are split before their milestone (19527). The one
full-detail sample, BD-0107, needs three small additions.

**Trend** (R1–R4 rows from R4_validation_fresh_eyes.md).

| Round | Implementable | With guesses or a named gap | Not implementable |
|---|---|---|---|
| R1 | 0 | 4 | 2 |
| R2 | 0 | 5 | 1 |
| R3 | 0 | 3 | 1 (+2 split) |
| R4 | 0 | 2 | 4 (+1 split) |
| **R6** | **0** | **3** | **3** |

**The class of blocker.** No sample failed on architecture, typing or the DAG. Every "not implementable" verdict comes
down to one of two things:
- a **data producer named only by section**: an interpreter, an extraction or a reference set that the owner text calls
  "WP-36's" or says "Roadbed computes", but that no bead builds;
- a **gate whose decision rule is still a pointer or a name**: T-NET-7, the billing-audit task, HOLD-02's reading.

R4's class was "producers named only by module or section". Round 5 fixed every named instance but not the class, and
for data ingestion the class is still open (§5 defects 1–3).

### 1.1 BD-0107 · Zero-time guard (19689; WP-22; M1)

**Well specified.**
- The event key and phase order (5204–5276), and `Frontier { last, rounds_this_tick, events_this_tick }` (5302).
- `KernelFault::ZeroTimeCycle` (5459), with RC-523 in the registry (16140).
- `R_MAX` defaults to 64 (5369, 6578).
- PO-KERN-6 (6522) is proved by BD-0113.
- GATE-KERN-3 (6547) is measurable, blocks the M1 exit and is filed by BD-0119.

| # | Line · quote | Why it blocks |
|---|---|---|
| 1 | 5369 "and `events_this_tick ≤ E_MAX`" | `E_MAX` appears only here and at 20642, with no value or default. One builder's cap faults legitimate continental runs with RC-523, which is "never a gym outcome", and another builder's never fires. Two builds disagree on whether a run is valid |
| 2 | 5370 "lists which event kinds may schedule which others with zero delay" | There is no TOML schema. A node may be one of the ten top-level `EventKind` variants or a payload variant. The variant is declared per cycle at 5370 and per SCC at 20643. BD-0113's planted loop and the later handler beads can each pick a different format |
| 3 | 5370, 6522 "every cycle in the zero-delay registry has a declared decreasing variant" | Nothing checks that a handler's same-tick child follows a registered edge. An empty registry passes the static check and PO-KERN-6, so the acceptance "An undeclared zero-delay cycle fails the static check" fails only for a cycle someone has typed in. The dynamic cap is the only real guard |

**Dependency check.** Passes. The closure has 17 beads, including BD-0003 (the registry check), BD-0012 and BD-0105.
Nothing arrives later. OPEN-KERN-11's registry content is due at M1 under GATE-KERN-3 (18779), and no bead fills it.

### 1.2 BD-0285 · T-ASSET-1 and -2 censuses, T-ASSET-8 parity (19906; WP-49; M3 outline)

**Well specified.**
- The renewal arithmetic r = Q/(N·t), with its fixture and zero-denominator rule (8155–8157).
- The Schedule 720 interpreter and its BNSF known answers (upstream, in BD-0290).
- The BD-0232 filing text (19861).

| # | Line · quote | Why it blocks |
|---|---|---|
| 1 | 6098 "Schedule 750 fuel against MOW opex and road capex"; 12018 OPEN-FA-6 "No numbers cited as FACT" | T-ASSET-1 needs three dollar series. BD-0285 adds only the 721/722 and Form 54 interpreters, no bead interprets Schedule 750, and the expense and capex schedule numbers are withheld. The census cannot be computed without inventing the account mapping |
| 2 | 10251 GATE-YC-HOLD-01 "Held-out R-SC Form 54 sampled-support MALE ≤0.35" (M2); 9790–9791 "NEI, Form 54, EIS and WSDOT, PUWS, StatCan and ATTRAPI … are WP-36's (M2)"; 19906 "Adds the … Form 54 interpreters" (M3) | This is a milestone inversion. BD-0189 scores Form 54 at M2, but the only bead that interprets it is at M3. The agent cannot tell whether to build the interpreter or reuse one (defect 2) |
| 3 | 8270 OPEN-ASSET-1, default "Use only verified code groups for ranking" (due M1, 18799); 8271 OPEN-ASSET-2 (due M2) | No bead runs the cause-code audit or writes the carrier-year coverage ledger. Under the binding default no code group is verified, so T-ASSET-2's ranking is empty |
| 4 | 8252 "Admit renewal-based level anchors only after … the steady-state sensitivity" | The sensitivity check has no pass rule, and "the candidate life curve" (8187) names no source. BD-0232 cannot state pass or fail for GATE-ASSET-2 |

**Dependency check.** The edges are sound: BD-0285 depends on 0032, 0104, 0224 and 0290, and its consumer, BD-0230, is
downstream. The producers in rows 1–3 are missing.

### 1.3 BD-0257 · EC-2 standing delegation at R4 in the sandbox (19896; WP-63; M6 outline)

**Well specified.**
- The `ExposureLedger` API and its invariants.
- `StandingDelegation`, `Caveat`, `DoaRow`, `Connector`, `FenceToken`, `SendIntent` and `SendOutcome`.
- §29.7 steps 1–8.
- The PO-AUTH-8 and -9 fixtures.
- The spot-quote ℓ_floor and its worked example (10848).
- The macaroon encoding and the KILL-AUTH-STANDING trigger.

| # | Line · quote | Why it blocks |
|---|---|---|
| 1 | 15253 "drift e-process, override spike, refusal spike, complaints, feed staleness"; 15478 "It accepts two commands from `frrd`, `draft.submit` and `status`" | The monitors exist only in a comment, with no statistic, window or threshold, and no path brings outcome, complaint or feed data into the release domain. Demotion "on a monitor trip" cannot be built, and GATE-AUTH-2's planted trips have nothing to plant into |
| 2 | 15611 "is detected within the declared `t_detect`" | No field or registry declares `t_detect`, and the 3 days at 15576 is only illustrative. GATE-AUTH-3's threshold can therefore be set after the 200 runs, so the gate cannot be relied on to fail |
| 3 | 15479 "The sandbox target is a Test Track world exposed through a connector interface"; §14 (4170–5054) has 0 hits for "sandbox" | No section says how a released EC-2 quote reaches a Test Track world's shippers and returns as an acceptance or a loss outside `frrd`. On BD-0234's mock endpoints, GATE-AUTH-3's planted "+4% inside the band" has no observable effect |
| 4 | 15111 "delegation state {none, live, revoked, expired}" against 15346 `DelegationState { None, Live { epoch }, Suspended, Revoked }` | The PO-AUTH-6 truth-table vectors for "expired" cannot be built from the type, and the truth table does not enumerate `Suspended`, the likely demotion state |
| 5 | 19897–19898 BD-0258 "Proves PO-AUTH-4, PO-AUTH-8, PO-AUTH-9" | Nothing in BD-0259's closure runs GATE-AUTH-3's 200-run campaign or GATE-AUTH-2's planted trips |

**Dependency check.** Passes: BD-0257 depends on BD-0236 and BD-0256, and WP-63 on WP-51 and WP-62.

### 1.4 WP-52 · Roadbed v1 (19248; BD-0222, -0223, -0237, -0238; M2–M3)

**Well specified.**
- F-LIN-1…7, with exact arithmetic (3502–3508).
- The freeze false-join arithmetic, n ≥ 299 (3630).
- The GATE-NET-OSM and KILL-NET-3 thresholds, with the 92%/90% worked case (3631, 19867).
- The A7 census tolerances (3401–3405).
- T-NET-4 and T-NET-5, which round 5 inlined (3632).

| # | Line · quote | Why it blocks |
|---|---|---|
| 1 | 3629 "Monotone ≥ 95%; residual p90 ≤ 0.05 mi; equation recall ≥ 90% (T-NET-7, was B1 T-007)" | T-NET-7 exists only as a pointer to B1. "Monotone" has no unit or denominator, and the residual has no held-out set. Equation recall needs labelled true equations, but track charts are excluded (2789). GATE-NET-LRS cannot be computed the same way twice |
| 2 | 3396–3397 "Its calibration is a claim fitted from NTAD mileposts…"; 16760 `route: LrsRouteRef, // owned by §12` | There is no fitting method, equation-detection rule or `Lrs` record, and `LrsRouteRef` is defined nowhere. BD-0222 has no algorithm to build, and its acceptance "False-join rate on F-LIN-3 measured" (19832) cannot fail |
| 3 | 2788 "The OSM-SA parser splits tags into the admitted canonical table and a quarantine table"; 3407 | No bead builds the OSM-SA parser or the LIC-9 split. BD-0032's list (19604) omits it, and only BD-0189, -0237, -0238 and -0307 mention OSM. BD-0237's conflation has no admitted table to read (defect 3) |
| 4 | 3396 "Form 54, NRWN marker posts" | The Form 54 interpreter arrives in BD-0285 (M3, not upstream), and no bead builds an NRWN parser. The A6 calibration inputs are incomplete |
| 5 | 3493 "The next NARN release captured by weekly polling provides it"; 19833 "filed only after the second release-pair replay" | The trigger is an undated external publication, with no fallback. BD-0237 depends on BD-0223 and BD-0242 on BD-0238, so the M3 exit hangs on that publication |
| 6 | 3631 "switch precision ≥ 95% on n = 200" | There are no reference labels, frame or seed per country. NAIP is US-only, so Canada and Mexico have no truth source |

**Dependency check.** The WP edges match the bead edges: BD-0222 depends on 0079, 0163 and 0176, and BD-0237 on 0189
and 0223. Rows 3 and 4 are missing producers. Rows 1, 2 and 5 are defect 5.

### 1.5 WP-40 · Public products (19236; BD-0203…0208; M2)

**Well specified.**
- The §22.10 material-dependency admission rule.
- The interswitching fixtures (zones 4A and 4B, the Prairie window, the s.149 test).
- The MRE payout tiers and published figures.
- The GATE-REG-1 and -2 conditions.
- Both GATE-ECON-5 dispositions, and GATE-ECON-9's numbers.
- `TariffItem`, `RateBasis` and `IncentiveTier` (10647–10700).

| # | Line · quote | Why it blocks |
|---|---|---|
| 1 | 11028 "short-line 2026 tariffs and accessorial schedules (R. J. Corman, OmniTRAX, Patriot; DR:98)"; 11168 "≥ 30 registered published-tariff examples reproduced to the cent"; 21250 SRC-US-053 with endpoint "—" | The examples have no App. J rows or rights records, and no reference amount is defined for "reproduced to the cent". BD-0203 cannot assemble or admit them, so the engine disposition cannot be computed. The fallback disposition still stands |
| 2 | 14823 "Demurrage and billing audit with planted leakage"; 19814 BD-0205 "Planted leakage on ≥ 20 worlds"; 11172 "recall ≥ 0.9 and precision ≥ 0.9" | The plan does not say who is scored, a reference heuristic or an agent. There is no desk or DP kind, action schema, world-family ID, leak generator or rule for matching a flag to a planted leak. The task cannot be compiled, and recall and precision are undefined (defect 7) |
| 3 | 13182 "MRE = [A/B + ((C − D) × $0.022)] × E × F"; 21269 SRC-CA-015 endpoint "—" | A–F are never pinned, so PO-REG-4's entitlement case and PO-REG-5's historical case cannot run, and both feed GATE-REG-2 (defect 3) |
| 4 | 11046 "NTAD TOFC/COFC terminals and ERDC transload facilities"; 21163–21164 | No bead interprets SRC-US-005 or -006, so the prospect packs have no admitted facility input (defect 3) |
| 5 | 19816 BD-0207 "(NS-3, NS-7, NS-10) … Exercises §22.10 admission from the filed dispositions" | NS-7 and NS-10 are admitted by gates filed in BD-0189 (WP-36) and BD-0202 (WP-39), and neither is in BD-0207's closure. The e2e either exercises only fallbacks or races its M2 siblings (defect 14) |

**Dependency check.** The WP edges match §44.3 (19285), and each has a direct bead edge. Nothing arrives at a later
milestone. Rows 4 and 5 are missing producers.

### 1.6 GATE-YC-HOLD-02 · EIS segment train counts (18296 → owner row 10252; filer BD-0189; M2)

**Well specified.**
- §21.4's EIS lineage rule (9975) and frozen common-case rule (10011–10025).
- MF-6's exclusion.
- The coverage band, consistent at 1150 and 10252.
- GATE-YC-SYN-01 is ordered before holdout scoring.
- BD-0189 is in the M2 exit set.

| # | Line · quote | Why it blocks |
|---|---|---|
| 1 | 19038 "Capacity-screen hindcast against EIS segment counts, internal only (GATE-YC-HOLD-02)", against 10252 "Pass: Validated (scoped) receipt" and 19055 "'flows beat baseline' … They are GATE-YC-HOLD-02" | Two sections give the gate different subjects (the internal capacity screen, or `frr-flow` trains/day) and different publication status (never published, or a published scoped validation) |
| 2 | 19788 BD-0186 "EIS capacity-screen hindcast, internal only"; 9998 "Detailed answers retire the slice" | BD-0186 sits in BD-0189's closure and reads the same sealed EIS counts first. The plan does not say whether that read is charged, aggregate-only or on a separate slice. Read literally, the slice retires before the HOLD-02 score rule is frozen (10013) |
| 3 | 10252 "Trains/day MALE ≤0.40 and nominal 80% coverage 70–90%", against 9983 "with cluster-level uncertainty" and 10253's "interval lies wholly inside" rule for PROSP-01 | Is the threshold on a point estimate or an interval? At n = 30 and p = 0.80 the binomial 95% interval is about [0.66, 0.94], so the interval reading can never pass at the minimum n. The two readings give opposite verdicts |
| 4 | 10016–10018 "Report eligible targets, independently scoreable targets, primary predictions and grouped precision as distinct denominators" | The gate does not say which denominator the thresholds use, or whether refusals count as misses. There is no corridor-group floor ("adequate predeclared") and no improvement margin |
| 5 | 21279 SRC-US-071 "[U] \| Search mechanics [U]"; 19599 BD-0027 "EIS anchors … committed before any model" | No bead extracts ≥ 30 EIS base-year counts from STB dockets or classifies their lineage, as BD-0316 does for NAIP. A roster under 30 has no verdict mapping: inconclusive, `NotRun` or Fail (defect 2) |

**Dependency check.** Passes. BD-0189 depends on 0186, 0188, 0298 and 0316, and its closure holds BD-0027, BD-0031,
BD-0154, BD-0160 and BD-0176. OPEN-YC-7 (18765) has no bead, but its fail-closed default governs.

## 2. Dependency graph

### 2.1 Mechanical checker

`zsh …/scratchpad/r6run.sh` was run once, read-only, on 2026-11-28. Its output is kept at
`/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-railroads/111f2fd7-1af3-4a38-8bbd-563bd176667e/scratchpad/r6fe/checker_out.txt`.
All six prototypes report **PASS**.

| Prototype | What it checks | Result |
|---|---|---|
| `i6_amended_rules.py` | Shape, roots, sinks, leaves, cycles | 65 WPs and 206 WP edges, with sinks WP-53, -60, -61 and -65. 323 beads and 701 bead edges, with leaves BD-0241, -0254, -0255 and -0263. One WP edge has no direct bead edge: WP-36 → WP-37, the declared advisory edge |
| `i6_rules_r2.py` | Single root, ID-55 map | Root BD-0001; 26 map rows |
| `i6_rules_r3.py` | Gate evidence (R10), PO coverage (R11), deny-list, type lint, M1 exit set | 263 POs, all proved. M1 exit 53/53. Type lint finds 0 undefined non-opaque types, and up to 151 opaque ones per draft (D7). Notes: 7 gates are satisfied by partial claims and 10 POs are proved in parts, both by design; KILL-FA-3 names a PO but has no filing bead |
| `i6_rules_r4.py` | Named-check runners, map rows, criterion tokens, dated checkpoints, WP spans, deny-list, export round trip | 35 terse task, spike and doc rows have no criterion token (reported, not failed). All 701 edges round-trip |
| `i6_rules_r5.py` | Dated gates, exit sets at every milestone, producer map, builders | Exit sets M0 10/10, M1 53/53, M2 43/43, M3 19/19, M4 6/6, M6 5/5. 56 modules and registries, all with a builder |
| `i6_rules_r6.py` | Derived-text consistency | Blocking WP chain 29; longest bead chain 54; next free BD-0324 |

The checkers read the drafts, not `PLAN_round6.md`. The plan was assembled one second after the last draft write (D10b
18:07:37, plan 18:07:38), and its bead count (323) matches.

**What the checkers cannot see.** Each blind spot below hides at least one defect in §5:
- Rule 16 treats every `*Ref`/`*Id` as an opaque newtype, so `InfraSpecRef` (5951, its only occurrence) and
  `LrsRouteRef` (16760, never defined) both pass.
- R29 counts crates, modules and registries, not source interpreters. §11.4 lists 13 parser families (2690). Beads
  build 7 of them in BD-0032 (19604), plus 3DEP (BD-0305) and R-1 720/755 (BD-0290). PUWS, FAF, NEI, StatCan, NRWN and
  OSM-SA have no bead.
- Rule 12 checks producers named by bead, not producers named by section ("WP-36's", 9791; "Roadbed and Trip Plan
  compute", 12591).
- R18 checks named test runners only where the owner row names the test. GATE-ECON-3's owner row (11166) gives the
  measurement without naming T-ECON-6.

### 2.2 Flow E: a Mexican-origin carload interchanged into the US

This was traced by an independent reader pass and re-checked here at the cited lines.

| # | Hop | Producer (line) | Consumer (line) | Bead, milestone | Status |
|---|---|---|---|---|---|
| 1 | Mexican sources and licence lanes | App. J SRC-MX rows (21185–21296); SRC-MX-012 Banxico FX is only a "candidate", licence "To be recorded" (21272) | `frr-ingest` ATTRAPI parser (19604); Rule Book rows | BD-0032, BD-0087; M0–M1 | OK |
| 2 | Mexican network, rights, border | `RightKind` paso/arrastre (3139–3160); `Interchange` (3180); `BorderCrossing` (3193); `BorderKind::UsMx` (3034) | §16.9 (7055); `Region` (6179) | BD-0077, BD-0079; M1 | OK |
| 3 | A world that runs the move | `gen:shortline-mx/v1` (4881–4897); `ContinentalScenarioV0` (6175) | Gym scoring; GATE-FA-3 | BD-0308 (M4); BD-0191, BD-0192 (M2) | **Break E1** |
| 4 | Trip plan and handoff | `TripLeg.handoff` (6742); `HandoffState`, `CustodyTrigger` (7021–7038) | Kernel `CustodyTransfer`; §22.9 car hire | BD-0114; M1 | OK |
| 5 | Border holds and customs | `BorderInput`, `BorderScript`, `CustomsHold` (7064–7084); `CustomsPredicate` (13358) | Kernel border handler; §27.7 customs channel | BD-0295, BD-0318 (M2); BD-0317 (M1) | **Breaks E2, E3; inversion E6** |
| 6 | Mexican crews | The ID-10 rule and RC-406 (8949–8950); `RegimeScope::Synthetic` (8827) | Kernel and proposal check | GATE-CREW-2 (M1); BD-0308 (M4) | OK: scoped out with a refusal code |
| 7 | §26.6 Mexico modules | Tariff instruments (13231–13242); art. 232-B concession duty | §22.10 public product; §23 | WP-40 (M2); BD-0314 (M4) | OK |
| 8 | Pricing the move | `Quote` (10755); `PricingAuthority` (10642); `SettlementPath` (10926) | `CommercialTrigger` → Paymaster | BD-0277, BD-0300, BD-0143; M1 | OK on the US side |
| 9 | Interline currency and FX | `SettlementTerms` (10951); statement currency (11004); `FxRate`, `FxReceipt` (16555–16582) | `SettlementAllocation.fx` (11440) | BD-0143, BD-0012; M0–M1 | **Break E4** |
| 10 | MXN in the books | Interim posture (11685); GATE-FA-3; pack part 15 | BD-0255; the M5 exit | BD-0312–0315; M4–M5, conditional | **Contradiction E5** |
| 11 | Scoring | `TruthEconomicEvent` (11425) | Value scoring in an explicit currency (14385) | BD-0147 (M1); BD-0228 (M3) | **Break E1** |

**Breaks.**
- **E1. No world carries a Mexico→US carload to scoring, and the plan never says so** (Low; defect 12).
  - The only Mexican family is "One concessionaire railroad with a *paso* right over a second concessionaire's line and
    one *arrastre* movement" (4892), with no US partner or crossing.
  - The only US–Mexico crossing is the scripted M2 border witness, "A through order uses scripted Canada–US and US–Mexico
    interchanges" (19059). It runs in a scenario card, whereas scored arms run on "fresh sealed clusters" (15876).
  - Cross-currency certification covers only "A USD–CAD pair" (11761).
  - Individual scope-outs exist ("no Mexican FA book, no multi-carrier interchange" for M2, 19067), but Mexico–US
    interline is never scoped out with a reason.
- **E2. The US release predicate cannot be satisfied in the M2 continental e2e** (Medium; defect 8).
  - 13372: "the US release predicate is HYPOTHESIS and returns `Unresolved` without scenario evidence."
  - BD-0318 closes a hold only on a disposition "that passes the pinned release predicate" (19798).
  - No type carries that scenario evidence:
    - the four `BorderInputBody` variants carry no premise (7073–7078);
    - `BorderScript` holds only `inputs` and `timing` (7084);
    - `CustomsPredicate` is keyed by a law `(LawVersionId, ClauseRef)` (13358), with no synthetic profile as crew has
      (8827);
    - `ContinentalScenarioV0` has no rule-profile field (6175–6178).
  - Yet §43.7 says "Every illustrative delay, operating parameter and rule profile is frozen in the scenario manifest"
    (19059).
  - The intent is clear, but there is no slot for it. A car entering the US in BD-0192 waits under
    `WaitCause::CustomsHold` indefinitely, unless the implementer invents the profile.
- **E3. The Mexican customs steps are named but not written** (Medium; part of defect 8).
  - BD-0317 seeds "RGCE rule 1.9.11 and the RMF rules" (19672). §26.9's predicate list, however, gives advance
    information, arrival and release steps only for Canada and the US (13372).
  - Mexico's exit notice must arrive "2 to 12 h before arrival" (13326), but `lead: Option<DurationMs>` (13360) holds
    one bound, so a notice sent 13 h early cannot fail.
  - *Dropped on check:* the reader claimed BD-0192 omits §26.8's Mexican fiscal known answer. It does not: 19796
    carries the transport-service, own-means and foreign-carrier profiles, the superseded document and the 30-minute
    exchange-list cutoff.
- **E4. Nothing supplies an FX rate value** (Medium; defect 9).
  - `FxRate` needs `evidence` and a Paymaster `selection` witness (16555–16566).
  - Paymaster's rule is that "A missing eligible value refuses" (16592).
  - §32.3 hands the choice back: "Selecting one of these to satisfy a rail contract or accounting purpose remains
    §22/§23's" (16598).
  - §22–§23 never select a rate type or series. SRC-MX-012 and SRC-CA-023 stay candidates (16596), no bead admits
    either, and no §14 world card carries a synthetic FX path (0 hits).
  - So BD-0228's M3 USD–CAD certification and BD-0313–0315's MXN remeasurement refuse for a missing rate.
- **E5. The Mexico currency and certification statements contradict each other** (Low; defect 12).
  - BD-0315 "closes its month in MXN analytically" (19894), while the family card defaults to "USD functional, MXN
    items remeasured" (4896; OPEN-FA-7 at 12019).
  - §43.3's M5 row lists GATE-FA-3 as an exit gate with the demo "a Mexican episode certifies" (18948). But ID-54
    (21634) and §43.10 (19113) make GATE-FA-3 conditional, and KILL-FA-2 is "Expected to fire" (12006).
- **E6. An M1 test needs an M2 producer** (Low; defect 13).
  - BD-0145 (M1) "keeps a border hold under D5 §16.9's `CustomsHold`" (19727).
  - A hold is "kernel state opened and closed only by committed border events" (7054), and its ID is "kernel-minted"
    (7067). Both come from BD-0318 at M2, and BD-0145 has no edge to it.

**Verdict on Flow E.**
- **Where it stops.** The flow reaches the border and stops. Hops 1, 2, 4, 6, 7 and 8 hold, and the Mexican crew and FA
  scope-outs are explicit and coded.
- **What breaks.** The US entry (E2), the FX value (E4) and the end-to-end scope (E1) break.
- **No backwards edges in the flow's beads.** BD-0308 → 0312/0313/0255/0315 is ordered correctly. The one inversion is
  BD-0145's hand-built hold (E6).

### 2.3 Five manual producer checks

The rows were drawn at random (`awk`, fixed seed) from the 53 In/Out interface rows and the 29 "consumes … §N"
phrases. For each row, the named producer section was searched for the named artifact.

| # | Row (line) | Claim | Producer found | Verdict |
|---|---|---|---|---|
| 1 | §25.11 Out → §15 (12748) | §15 accepts "D5 §15.4.5 `InterventionBody::Construct { project: CapitalProjectRef, spec, in_service }`" | `Construct { project: CapitalProjectRef, spec: InfraSpecRef /* §12 dated span and unit additions */, in_service: Tick }` at 5951, in §15.11, not §15.4.5. `CapitalProjectRef` is at 12555 and homed in `frr-core::key` (17208). **`InfraSpecRef` occurs once in the plan.** §12 defines no "dated span and unit additions" record for a proposed project | **Fail on `spec`** (defect 4) |
| 2 | §23.12 In ← §15, §20 (11915) | "Quantity-only `UsageEvent`s, priced by Paymaster (crew pay, fuel)" | `pub enum UsageEvent` (6343), with `CrewDuty { crew, interval: frr_crew::DutyInterval }` and `Fuel { loco, train, ml, … }`; `DutyInterval` at 8974 (§20.5) | Pass |
| 3 | Part III rule 3 (2254) | Test Track "consumes a pinned Roadbed projection (by its `ProjectionReceipt`, §12.5)" | `pub struct ProjectionReceipt` (3249), returned by `Projector::project` (3297) and bound by §14 at 4272 | Pass |
| 4 | §24.9 In ← §25 (12302) | "Portfolio values, `ValueDecomp`, coverage status, regret" | `PortfolioEval { …, decomp: ValueDecomp }` (12489), `CoverageStatus` (12472) and `Additive { max_regret, … }` (12492). `ValueDecomp` is §24's own type (12111), which §25 fills | Pass |
| 5 | §22.11 In ← §26 (11065) | "Determinations (interswitching, MRE), scoped applicability receipts …, notice rules, FSC rules, regime branches" | `ScopedDetermination`, `MarketDominanceScreen`, `Applicability` and `ScopedRuleReceipt` are in §26.3–§26.5. The "FSC rules" and "notice rules" are §26 `LawVersion` rows for EP 661 and §11101 (BD-0302), typed by §22's own `NoticeRule` (10693). `RegimeBranch` is §24's (12122), over §26's `RegimeVersion` | Pass (loose naming only) |

**Follow-up from check 1.** §25.11's In row "§12 Roadbed, §16 Trip Plan | Route feasibility with and without candidate
sets" (12745) and §25.5 step 3's "Roadbed and Trip Plan compute the feasible route set with and without candidate sets"
(12591) have no producer. Neither §12 (2931–3663) nor §16 (6585–7182) mentions §25, AFE or a candidate overlay, and no
bead names the computation. This fails the producer check (defect 4).

**Result.** 4 pass and 1 fails. The failure is the same class as in §1: a producer named by section that the named
section never mentions.

### 2.4 Dependency results for the six samples

Every sample's "Depends on" chain is acyclic, upstream and milestone-ordered. No sample needs a bead from a later
milestone, with three exceptions. All three are missing producers or missing edges, not wrong edges:
- Form 54 is consumed at M2 (GATE-YC-HOLD-01, 10251; LRS calibration, 3396) but interpreted only at M3 (BD-0285).
- BD-0207's e2e admits NS-7 and NS-10 from gates filed outside its closure (19816).
- In Flow E, BD-0145 (M1) relies on BD-0318's (M2) kernel-minted hold.

## 3. Justification

Seven DESIGN decisions were drawn at random (fixed seed) from the 597 prose DESIGN lines in Parts II–V. Two were gate
specifications rather than decisions: 2195, GATE-YC-PROSP-01's thresholds, and 8187, the T-ASSET census order. The
five architectural decisions below are the remainder.

| # | Decision (line) | Why given? | Where |
|---|---|---|---|
| 1 | §10.4: score service availability alongside forecast quality (2145) | Yes: "because a model can improve paired CRPS by omitting the hardest yards or weeks" | Same paragraph |
| 2 | §14.3: the observation contract is a capability boundary, with a paired information-set test (4249) | Yes, labelled "Why": a field can leak through a refusal, a timestamp or a counterfactual query | Same paragraph |
| 3 | §15.12: the meso kernel is D0, built from integer state and integer draws (5978) | Yes, in another subsection. §15.2 (5104) gives the binding reasons: causal ordering, and D0 trajectory determinism and replay, because a task scheduler's same-tick order is not world-addressed. KILL-KERN-D0 (6008) names the cost of losing D0: cross-ISA paired comparisons are refused | §15.2, §15.12 |
| 4 | §22.7: elasticities are joint `SensitivityRange`s, and the decision rests on a search over the joint set, not on its endpoints (10563) | Yes: "Why endpoints are not enough", with a worked fixture where the decision reverses in the interior | Next bullet |
| 5 | §30.5: model-authored policy enters only as a typed `PolicyPatch` (15731) | Yes, phrased as mechanism. The solver and the legal-set boundary still validate every action, and "the patch format carries neither executable code nor connector operations". It also names the equal-budget experiment the patch enables | Same block |

Three more decisions were drawn, and all are justified:
- §21.4's compensation detector (10135): "A small system residual can coexist with opposing corridor residuals".
- §34.2's posture of using frankensympy as a tool (17057).
- §44.5's two-package Trip Plan split (19478): "a package boundary is enforceable and a feature flag is not".

**Result: 5 of 5 carry at least one sentence of why.** No justification defect was found. One decision (D0) keeps its
reason in a different subsection, which is a navigation issue, not a missing rationale.

## 4. Steady state

### 4.1 What the churn and the logs show

- **Churn is low and local.**
  - Overall churn is 5.6%, down from 15.5% in round 5 (VALIDATION_round6.md line 3).
  - Every section of Parts 0–VI is at 0–10%, except §35 at 19%, where type homes moved down to `frr-core`.
  - §44 (37%) and §45 (38%) absorb the hand-offs between owners as bead acceptance text.
  - No IDs were lost, there are no multiple definitions, and 6 IDs are new (BD-0320…0324 and RC-722).
- **The high-impact count is flat.**
  - Counts by round, from K.3: 83, 62, 46, 46, 45 and 43.
  - Round 6's defects-only prompt cut the review text to 185 KB from 295 KB, but the yield has not fallen toward zero.
    It has changed kind instead: all 48 round-6 items were "local seam defect[s]", and none proposed a restructure (K.3
    R6 row, 21428).
- **The integrators' "structural" share is local, not architectural.**
  - Estimates: I1 about 55%, I2 65%, I3 80%, I4 65%, I5 80% and I6 35%.
  - I2 defines structural as fixes that "change what an implementer builds or what a gate decides".
  - I3 describes each of its structural items as supplying "a field, event or record that the existing prose already
    required but the contract lacked".
  - The sample agrees, and none of this round's findings reverses an architectural decision either.
- **The integrators' "steady" claims, tested.**
  - The claims hold for Parts 0–I, Part VI, App. B–I and K, and §15–§17, where BD-0107's gaps are small.
  - The claims overstate three areas:
    - §11–§12, called "steady": WP-52's LRS gate and the missing interpreters each need a bead or a method, not one
      field;
    - §21, called "steady once…": HOLD-02 contradicts §43.7;
    - §22–§26, called structurally "steady": §25.5's route-feasibility producer is missing, TASK-BILLING-AUDIT is a name
      rather than a task, and the border release and FX value have no slot or source.
  - These exceptions are local, but each is a missing producer or an undecidable gate. That is exactly the class round
    6 was hunting, so round 6 was not exhaustive.
- **R4's own steady-state test** asks for three things (R4 fresh-eyes §5). Round 6 meets one of them:

  | Requirement | Result |
  |---|---|
  | Churn under 10% | **Met** (5.6%) |
  | No flow trace with a missing hop or an undefined seam | **Not met**: Flow E breaks at E2 and E4 |
  | At least three of six samples implementable as written | **Not met**: 0 of 6 |

  This round's brief required two outline-epic beads (M3, M6) and outline WPs. Of the samples, only BD-0107 is
  full-detail, and it is close.

### 4.2 Did rounds 5–6 close R4's structural items?

| R4 structural item | Landed? | Evidence |
|---|---|---|
| §20 Canada: base clauses, M1 timing, OPEN-REG-8 | **Yes** | The BD-0304 base clauses (19907) come before BD-0287 (19908). "M1 runs no Canadian law", with a synthetic shaped-on regime (8941). OPEN-REG-8 is due at M3 with WP-50 (13488). BD-0233 takes the Canadian cases moved out of M1 (BD-0115's and PO-DET-2's) (19862) |
| §22 commercial front end and the pricing contract | **Yes** | BD-0300 builds `quote`, `shipment` and `billing` (19773), and BD-0303 the instrument book (19774). BD-0277 depends on 0143 and 0300–0303 (19776). `PricingGap.competing` is at 11337, and `Currency` replaces `Ccy` (10336) |
| §23 cross-currency settlement and MXN | **Yes, in the type and rule** | Statement currency (11004), cross-currency pairs (11761) and the USD–CAD pair at M3 (19237, 19821). WP-61's work beads BD-0312 and BD-0313, and the M5 analytical close BD-0315 (19891–19894). The rate value itself has no source (defect 9) |
| §16 WP-18 contract and GATE-PLAN-2 timing | **Yes** | `trait ReplayOracle` (6659). `check::plan` with `PlannedCrewAssignment` and `PlanCrewFinding` (9048–9062), built by BD-0092 (19674). BD-0096 writes `plan_constraints.toml` and takes the T2a tables via WP-16. GATE-PLAN-2 is split three ways, across BD-0099, BD-0218 and BD-0294 (7166, 18275). There is one border-hold model, `CustomsHold` (6967; BD-0318) |
| §13 M4 head-to-head truth and fit | **Yes** | BD-0306 NAIP labels, BD-0307 real-regime fit and BD-0316 Val-SIDING (19879–19880, 19792). The holdout partition (4055), size and power (4056), B-PRIOR as the B0 analogue (4059), and the three canned decisions (4066) are all defined |

All five R4 structural items landed. The class behind them survives: "a producer named by section, never by bead".
Round 5 fixed each named instance, but the class persists in data ingestion (defects 1–3), the capital overlay (defect
4), and the border and FX value seams (defects 8–9).

### 4.3 Per-part verdict

| Part | Verdict | Basis |
|---|---|---|
| Part 0 (§0) | **Steady** | 0% churn; nothing sampled breaks here |
| Part I (§1–§5) | **Steady** | 0–4% churn |
| Part II (§6–§10) | **Steady** | 2–6% churn. Round 6's five Gauge items were local, and the sampled claims, ledgers and rationales resolve |
| Part III §11–§13 (Waybill, Roadbed, Fieldbook) | **Near-steady** | The architecture holds, and R4's §13 M4 item landed. What remains is interpreter coverage (§11.4 against §45) and GATE-NET-LRS's method, both missing producers or methods of the round-6 kind (defects 1–3, 5) |
| Part III §14, §21 (Test Track, Yard Check) | **Near-steady** | HOLD-02's decision rule and its contradiction with §43.7; acquiring the EIS anchors (defects 2, 6) |
| Part III §15–§17, §20 (Train Sheet, Trip Plan, Hump, Extra Board) | **Steady**, except §16.9's border script slot | R4's §16 and §20 Canada items landed. BD-0107's gaps are small (defect 11). `BorderScript` cannot carry a release profile (defect 8) |
| Part III §18–§19 (Section Gang, Rail Mill) | **Near-steady** | BD-0285's census inputs (defect 3) |
| Part III §22–§26 (Tariff, Paymaster, Train Order, AFE, Rule Book) | **Near-steady** | R4's commercial and settlement items landed. Still open: the capital network overlay, TASK-BILLING-AUDIT's gate, the tariff example sources, the Mexican and US customs rows, and the FX value (defects 3, 4, 7, 8, 9) |
| Part IV (§27–§31) | **Near-steady** | TASK-BILLING-AUDIT's registry row (defect 7); BD-0257's M6 monitor intake and sandbox connector, which are gaps at outline level (defect 10) |
| Part V (§32–§38) | **Steady** | §35's 19% is the round-6 move of type homes, and the samples resolve against it. §32.3 hands the FX selection to §22–§23 explicitly (defect 9 is theirs) |
| Part VI (§39–§42) | **Steady** | 0–10% churn. The §40 index form holds, and the HOLD-02 register row matches its owner |
| Part VII (§43–§45) | **Near-steady** | The graph is clean, the seed import procedure matches `br 0.7.6` (verified below), and the exit sets are complete. Missing: the interpreter beads, the EIS extraction and the capital overlay bead. §43.7's HOLD-02 line contradicts §21, and §43.3's M5 row contradicts ID-54 (defects 1–2, 6, 12) |
| Appendices | **Steady**; App. J near-steady | App. J rows that feed M2 gates still have "[U]" or "—" endpoints (SRC-US-071, SRC-US-053, SRC-CA-015) |

No part has structural work left, in the sense of a change to architecture, ownership or the type model.

### 4.4 Answers

**Would another full six-reviewer round find structural problems, or mostly polish?** Neither.
- **No structural problems.** No sample, flow or producer check this round touched architecture, and R4's structural
  remainder has closed.
- **Not mostly polish either.** Going by four rounds of evidence, another round would find about 30–45 more material
  *local* defects of the round-6 kind: missing producers, undecidable gates and stale cross-references. They would be
  concentrated in the M2+ outline epics.
- **A targeted pass is cheaper.** Each full round costs a 21,600-line review. One sweep for "a producer named by
  section, not by bead" (data interpreters, extractions, reference sets and value sources such as FX), plus a checker
  rule for it, would cover the same class. The remaining M2+ gaps are what §45.1's split before each milestone exists
  to absorb.

**Is the plan ready for conversion to beads with `br`?** **Yes, after a small patch before import.**
- **Ready now.**
  - The seed graph is mechanically sound: 323 beads, 701 edges, one root, named sinks, and all six checkers pass.
  - §45.1's import procedure (external refs, then edges, then an export comparison) matches the installed tool.
    `br create --help` on `br 0.7.6` lists `--external-ref`, `--acceptance-criteria`, `--description-file`, `--type`
    and `--deps`, as the FACT at 19490 says.
- **Patch first.** Defects 1 and 2 change full-detail beads: BD-0032 and BD-0142 at M1, and BD-0027 at M0. They also
  change the M2 exit gate set.
- **File as beads after import.** Defects 3–14 each fall in an outline epic before its milestone, or are one-line text
  fixes. §45.1 already allows this ("New beads take the next free number").

## 5. Material defects

**Count:** 2 high, 8 medium, 4 low.

### High

**1. GATE-ECON-3 (an M1 exit gate) has no producer for its FAF fit.**
- **Location.**
  - Owner row 11166: "FAF rail-share MAE ≤ 8 pp on the held-out region".
  - The type and the test: 10561, `BaselineDemand { fit: FafShareFit }` (10587, 10602) and T-ECON-6 (11083).
  - Where it is filed: the M1 exit list (19021, "all four filed by BD-0146").
  - The beads: BD-0032 (19604) lists no FAF or PUWS parser, BD-0142 (19724) accepts only "Both range ends reported",
    and BD-0146 (19728).
- **Failure.**
  - No bead reads FAF5 or PUWS, builds `FafShareFit` or runs T-ECON-6 and its shuffled-distance control.
  - BD-0146 therefore has no measurement to file. Under §40.1, "A required check with missing evidence blocks its
    consumer and records `NotRun`" (18004), so the M1 exit review is blocked.
  - Alternatively, a filer declares "Fail" without a measurement, which the rule does not permit.
- **Smallest fix.**
  - Add the FAF5 and PUWS parsers to BD-0032.
  - Extend BD-0142's acceptance to: fits `FafShareFit` by distance band × commodity, and runs T-ECON-6 with the
    held-out region and the shuffled-distance control. BD-0146 already reaches BD-0142 through BD-0145.
- **Owner.** D10b for the bead rows; D3 for §11.4's parser list; D7 for §22.7.

**2. The M2 interpreters assigned to "WP-36" have no bead, and BD-0027 (M0) commits EIS anchors that nothing extracts.**
- **Location.**
  - 9790–9791: "NEI, Form 54, EIS and WSDOT, PUWS, StatCan and ATTRAPI … are WP-36's (M2)".
  - None of WP-36's beads (BD-0185–0190, 0298, 0316; 19787–19794) builds them.
  - The gates that consume them: GATE-YC-HOLD-01 (Form 54, 10251), GATE-YC-HOLD-02 (EIS, 10252) and GATE-YC-NEI
    (10255), all filed by BD-0189 (M2 exit set).
  - BD-0027 (19599) commits "EIS anchors … before any model", and SRC-US-071 is "[U] | Search mechanics [U]" (21279).
  - BD-0285 (M3, 19906) is the only Form 54 interpreter.
- **Failure.**
  - BD-0189's three holdout gates record `NotRun`, which blocks the M2 exit.
  - BD-0027 cannot meet its M0 acceptance without a search and lineage step that no bead owns.
  - Form 54 is built a milestone after its first use.
- **Smallest fix.**
  - Add one WP-36 interpreter bead (NEI, Form 54, EIS extraction and lineage classes, WSDOT, StatCan) upstream of
    BD-0185 and BD-0189. BD-0285 then reuses its Form 54 interpreter.
  - Reword BD-0027 so that it commits the EIS anchor roster and docket identities at M0, with the counts extracted
    under the new bead before HOLD-02 is scored.
  - Add an under-30 verdict mapping to GATE-YC-HOLD-02.
- **Owner.** D10b for the beads; D4 for §21.4 and §21.9; D3 for App. J SRC-US-071.

### Medium

**3. Other interpreters and reference sets are named in owner prose with no bead.** This is the class beyond
defects 1–2.
- **Location.**
  - **OSM-SA.** The canonical and quarantine split (2788, 3407) has no bead, yet it is consumed by BD-0237 and BD-0238.
  - **NRWN.** The marker posts (3396) have no parser.
  - **TOFC/COFC and ERDC.** SRC-US-005 and -006 (11046) have no interpreter, yet BD-0204 needs them.
  - **Schedule 750 and the expense and capex schedules.** These (6098) are withheld by OPEN-FA-6 (12018) and have no
    interpreter, yet BD-0285 needs them.
  - **OPEN-ASSET-1 and -2.** The audit and ledger (8270–8271) have no bead.
  - **WP-40's reference amounts.** The short-line tariff examples have no App. J rows (11028), and SRC-US-053 (21250)
    and SRC-CA-015 (21269) have no endpoints. They are needed by BD-0203 for GATE-ECON-5's engine disposition, PO-REG-4
    and PO-REG-5 (MRE inputs A–F, 13182).
  - **BD-0285's sensitivity pass rule.** It is missing (8252).
- **Failure.** Each of these outline epics (WP-40, WP-49, WP-52, WP-39) reaches its milestone with an input that only
  the owner can define. Their gates either record `NotRun` or are filed on invented mappings. The checker cannot see
  any of this (§2.1, R29 and rule 12).
- **Smallest fix.**
  - Add a parser and reference-set coverage table to §11.4: source → interpreter → bead → first consuming gate →
    milestone.
  - Add the missing rows to BD-0032 and BD-0204, add a Schedule 750 interpreter to BD-0285 (or a stated fallback), and
    add an OSM-SA and NRWN bead before BD-0237.
  - Add a checker rule: every parser named in §11.4, and every App. J source named in an owner row's inputs, has a
    building bead before its first consumer.
- **Owner.** D3 for §11.4 and App. J; D6 for §18; D7 for §22.10 and §26.4; D10b for the beads and the checker rule.

**4. The capital-candidate network overlay has no producer.**
- **Location.**
  - `spec: InfraSpecRef /* §12 dated span and unit additions */` (5951) is the only occurrence.
  - `WorkScope::New { kind: AssetKind, placement: NetObjectRef }` (12448).
  - §25.5 step 3, "Roadbed and Trip Plan compute the feasible route set with and without candidate sets" (12591), and
    the §25.11 In row (12745).
  - §12 (2931–3663) and §16 (6585–7182) never mention §25 or candidate sets.
  - The consumers: PO-CAP-1 (12827), GATE-CAP-3 (12840, 18341), BD-0199 and BD-0201 (19808, 19810), and WP-39.
- **Failure.**
  - A `Construct` intervention cannot carry a proposed span, so a new siding or connection cannot enter a world.
  - The "newly-feasible-path bundles" that AFE's lumpy-capacity valuation consumes have no producer.
  - GATE-CAP-3 cannot be computed as written.
- **Smallest fix.**
  - Define `InfraSpec` (proposed spans, units, rights and in-service date) in §12.5 as a dated overlay on a pinned
    projection, with a §12.10 Out row.
  - Reword §25.5 step 3 so that AFE runs §16's path oracle over that overlay.
  - Name both in BD-0199's acceptance.
- **Owner.** D3 for §12; D5 for §15.11 and §16; D7 for §25; D10b for BD-0199.

**5. GATE-NET-LRS is undecidable, and IDFREEZE has no fallback.**
- **Location.**
  - 3629: "(T-NET-7, was B1 T-007)" is the only procedure.
  - The calibration is described in 3394–3397 with no fitting rule.
  - `LrsRouteRef` (16760) is undefined.
  - BD-0222's acceptance, "False-join rate on F-LIN-3 measured", cannot fail (19832).
  - IDFREEZE waits for "The next NARN release" (3493, 19833).
  - GATE-NET-OSM's switch precision has no truth set per country (3631).
- **Failure.**
  - Two implementers compute "monotone", the residual and the equation recall differently, so the M2 gate can pass or
    fail on the same data.
  - The M3 exit (through BD-0242) hangs on an undated external publication.
- **Smallest fix.**
  - Inline T-NET-7: the monotonicity denominator, a held-out milepost set, and an equation label source other than
    track charts.
  - Define an `Lrs` record and `LrsRouteRef` in §12.5.
  - Give BD-0222 a pass threshold.
  - Add a dated fallback to IDFREEZE (for example, "if no release by M3 − 8 weeks, freeze on the single-release
    replay, labelled").
  - Name GATE-NET-OSM's label frame per country, or scope it to the US.
- **Owner.** D3 for §12; D10b for BD-0222 and BD-0237.

**6. GATE-YC-HOLD-02 has two subjects and no single reading.**
- **Location.**
  - §43.7 (19038) says "Capacity-screen hindcast … internal only (GATE-YC-HOLD-02)", against the owner row's Pass,
    "Validated (scoped) receipt" (10252).
  - BD-0186 (19788) reads the sealed EIS slice upstream of BD-0189, and "Detailed answers retire the slice" (9998).
  - The point versus interval reading (10252 against 9983 and 10253), and the denominator (10016–10018).
- **Failure.**
  - The M2 filer can score the wrong model.
  - The filer can retire the slice through BD-0186 before scoring.
  - At n = 30 the interval reading cannot pass, while the point reading can, so the two careful readings give opposite
    verdicts.
- **Smallest fix.**
  - Make §43.7's line read "`frr-flow` trains/day against EIS counts (GATE-YC-HOLD-02); the capacity-screen hindcast is
    BD-0186, internal".
  - Have BD-0186 use a separate slice, or aggregate answers only.
  - State "point MALE and empirical coverage on the eligible-target denominator; refusals count as misses; ≥ k corridor
    groups".
- **Owner.** D4 for §21.9; D10b for §43.7 and BD-0186.

**7. TASK-BILLING-AUDIT is a name, not a task.**
- **Location.** 14823 ("Demurrage and billing audit with planted leakage"); BD-0205 (19814); GATE-ECON-9 (11172).
- **Failure.**
  - There is no desk or DP kind, action schema, world-family ID, leak generator, or rule for matching a flag to a
    planted leak. The plan does not say whether a reference heuristic or an agent is scored.
  - BD-0205 cannot compile the task, and GATE-ECON-9's recall and precision have no definition.
  - The gate's Fail path ("the task stays a fixture") is the only possible outcome.
- **Smallest fix.**
  - Add a §28 task row: desk, observation, action (`flag(charge_component, reason)`), a leak generator over §22.9's
    charge components, matching on `ChargeComponentRef`, and the scored subject.
  - Point BD-0205's acceptance at it.
- **Owner.** D8 for §28; D7 for §22.15; D10b for BD-0205.

**8. The M2 continental e2e cannot close a US customs hold, and the Mexican customs steps are absent.**
- **Location.**
  - 13372: the US predicate "returns `Unresolved` without scenario evidence"; BD-0318 (19798).
  - The types: `BorderInputBody` (7073–7078), `BorderScript { inputs, timing }` (7084), `CustomsPredicate` keyed by law
    (13358) and `ContinentalScenarioV0` (6175–6178).
  - §43.7's "rule profile is frozen in the scenario manifest" (19059).
  - The Mexican steps: absent from §26.9 (13372) although seeded by BD-0317 (19672). The 2–12 h window (13326) against
    `lead: Option<DurationMs>` (13360).
- **Failure.**
  - In BD-0192 (an M2 exit e2e), a car entering the US waits under `WaitCause::CustomsHold` with no end, unless the
    implementer invents a release profile.
  - The Mexican exit notice cannot fail on early arrival.
- **Smallest fix.**
  - Add `release_profile: Option<RuleProfileRef>` to `BorderScript` (the ID-10 pattern, as crew has at 8827), and let
    the US predicate resolve against it.
  - Add the Mexican advance, exit and arrival rows to §26.9's list.
  - Make `lead` a `(min, max)` window.
  - Add one Mexico→US known answer to BD-0317.
- **Owner.** D7 for §26.9; D5 for §16.9; D10b for BD-0317 and BD-0192.

**9. No FX rate value has a source, so cross-currency certification refuses.**
- **Location.**
  - `FxRate { evidence, selection, … }` (16555–16566).
  - Paymaster's selection rule, "A missing eligible value refuses" (16592).
  - §32.3: "Selecting one of these … remains §22/§23's" (16598).
  - SRC-CA-023 and SRC-MX-012 remain candidates (16596, 21272).
  - The consumers: BD-0228's USD–CAD certification (19857) and BD-0313–0315 (19891–19894).
- **Failure.**
  - §22–§23 never pick a rate type or series, no bead admits either source, and no §14 world card carries a synthetic
    FX path.
  - The M3 USD–CAD pair and the M4–M5 MXN remeasurement refuse with `MissingRate`, or the implementer invents a
    rate.
- **Smallest fix.**
  - Have §23 name the synthetic-world rule: each §14 world card carries a dated synthetic `FxRate` path as a world
    parameter, with `FxRateKind::DailyReference` and a registered `ConversionLawId`.
  - Name the real-data rule too (SRC-CA-023 or SRC-MX-012, FIX column, and the remeasurement purpose).
  - Add it to BD-0228's acceptance.
- **Owner.** D7 for §23; D4 for the §14 cards; D10b for BD-0228.

**10. EC-2's demotion half has no inputs (M6 outline).**
- **Location.**
  - The monitors exist only in a comment (15253), and the release domain accepts only `draft.submit` and `status`
    (15478).
  - `t_detect` is undeclared (15611).
  - The sandbox connector is unspecified (15479; §14 has 0 hits).
  - `DelegationState` is inconsistent (15111 against 15346).
  - BD-0259's closure has no campaign runner for GATE-AUTH-2 or GATE-AUTH-3.
- **Failure.**
  - "Demote on a monitor trip" cannot be built.
  - GATE-AUTH-3's threshold can be chosen after the runs.
  - The PO-AUTH-6 vectors for "expired" have no type.
- **Smallest fix.**
  - Specify each monitor (statistic, window, threshold) and the `frrd` command that carries monitor inputs.
  - Add `t_detect` to `StandingDelegation`.
  - Add a §14 sandbox connector row.
  - Align the truth table and the enum on {None, Live, Suspended, Revoked, Expired}.
  - Add a campaign-runner bead before BD-0259.
- **Owner.** D8 for §29 and §30; D4 for §14; D10b for BD-0257 and BD-0259.

### Low

**11. BD-0107's caps and registry are underspecified (M1, full detail).**
- **Location.** `E_MAX` (5369, 20642); the registry format (5370 against 20643); the static guard not bound to handlers
  (5370, 6522).
- **Failure.**
  - Two builds disagree on whether a large run faults with RC-523.
  - An empty registry satisfies PO-KERN-6.
- **Smallest fix.**
  - Give `E_MAX` a default in OPEN-KERN-11 (6578).
  - Fix the TOML row as `{from: EventKind, to: EventKind, variant}` per SCC.
  - Have the static check derive the same-tick edges from handler signatures and compare them with the registry.
- **Owner.** D5 for §15; D10b for BD-0107.

**12. The Mexico scope statements contradict each other.**
- **Location.**
  - §43.3's M5 row (18948) says "a Mexican episode certifies", against ID-54 (21634), §43.10 (19113) and KILL-FA-2,
    which is "Expected to fire" (12006).
  - BD-0315 says it "closes its month in MXN" (19894), against the USD-functional default (4896, 12019).
  - No statement scopes Mexico→US interline in or out (Flow E1).
- **Failure.**
  - The M5 demo promises what the plan expects not to happen.
  - BD-0315's criterion has two readings.
  - TASK-INTERLINE (BD-0228) cannot tell whether MXN–USD pairs are in scope.
- **Smallest fix.**
  - Change the M5 row to "MXN analytical close; GATE-FA-3 conditional".
  - Make BD-0315 read "USD-functional close with MXN items remeasured".
  - Add one sentence to §43.10: "Mexico–US interline is scripted at M2 only and is never scored or FA-certified before
    GATE-FA-3".
- **Owner.** D10b.

**13. BD-0145 (M1) uses a kernel-minted `CustomsHold` that is built at M2.**
- **Location.** 19727, against 7054 and 7067, and BD-0318 (19798).
- **Failure.** The M1 test either waits on BD-0318 or hand-builds a hold the kernel forbids.
- **Smallest fix.** State that the hold is "a frozen, hand-built trace consumed only by `frr-econ`", or move the case to
  BD-0192.
- **Owner.** D10b, with D7 for §22.9.

**14. BD-0207's e2e admits products from gates outside its closure.**
- **Location.** 19816: NS-7 and NS-10, against BD-0189 and BD-0202.
- **Failure.** The e2e either exercises only the fallbacks or races its M2 siblings, so its result depends on the order
  in which the beads run.
- **Smallest fix.** Add edges from BD-0207 to BD-0189 and BD-0202, or restrict the e2e to NS-3 and the fallback paths.
- **Owner.** D10b.

## 6. What I could not verify

- **External facts behind the gates.** These were not checked against the web; none looked wrong, only missing:
  - the NARN release cadence (3493);
  - whether at least 30 EIS base-year segment counts exist in STB dockets (SRC-US-071, [U]);
  - whether R-1 Schedules 721 and 722 exist for the needed years, and what they define;
  - Form 54's cause-code fields;
  - CTA's MRE inputs A–F;
  - the B1 T-007 definition behind T-NET-7, which is external by design and was not opened.
- **Assembly byte-equality.** The assembler writes into the drafts, so it was not run. Only the timestamps and the bead
  count were compared. The checkers read the drafts, so a draft-to-plan divergence after 18:07:38 would not show.
- **The checker's internals.** The six prototypes were run and confirmed not to write. They were not audited rule by
  rule. The 35 terse rows were counted, not each read.
- **Open points in Flow E:**
  - which way the M2 through order runs (break E2 holds either way);
  - whether the M2 Mexican partner runs simulated crews (if so, the continental card has no crew-profile slot, which
    would end in a stated refusal);
  - which bead creates the dated `BorderCrossing` facilities (probably BD-0191; no bead names it);
  - whether `gen:shortline-mx/v1`'s scripted partner is Mexican or American.
- **Ranges this review did not sample.** These were not traced end to end: Part IV beyond §29–§30, §17 Hump, §19 Rail
  Mill, §24 Train Order, and App. C–I content.
- **Web checks.** This reviewer and the four reader passes made no web requests, so there were no refusals to record.
- **Scratch files** (small, kept, not deleted), under
  `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-railroads/111f2fd7-1af3-4a38-8bbd-563bd176667e/scratchpad/r6fe/`:
  - `checker_out.txt` (5.3 KB);
  - `beads_list.txt` (32 KB);
  - `a2/closure.py` and `a2/q.py` (under 1 KB each).
