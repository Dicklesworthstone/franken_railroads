# R2 validation: fresh-eyes checks on PLAN_round2.md

Reviewer: a fresh implementer with no prior context, using only `PLAN_round2.md` (17,470 lines, dated 2026-11-27,
Appendix L generated 2026-11-28). Line numbers refer to that file. Quotes are verbatim and kept short. External files
the plan cites (the spine, B1–B8, D1–D10, `_ID_INDEX.md`, the mining and robotics plans) were deliberately **not**
opened: a gap that only an external file fills counts as a missing input. Appendix L reproduces every ID-n and MF-n
ruling, so those count as in-plan this time.

**Method.** Six new items were drawn with a seeded RNG (seed 20261128) from the M1–M3 task and test beads and from the
M1–M3 non-review WPs. Draws that repeated round 1's sample or its WPs (BD-0077, BD-0162, BD-0225, WP-17, WP-19, WP-27)
were skipped: BD-0101 (WP-19) was dropped for that reason. The self-containment passes and the two flow traces ran as
four parallel fresh-reader reviews, none shown the others' findings or round 1's conclusions. The fix-landing,
justification and bloat checks were done directly. Every quote below was then re-checked against the file. I also
recomputed the §45.7 graph facts from the §44.2 and §45 tables: 196 WP edges, 269 beads, 501 bead edges, no bead
dependency outside its ancestor WPs, and only the advisory WP-36 → WP-37 edge without a direct bead edge. All match
15914, 15918 and 15923.

| Kind | Item | Plan line | Milestone |
|---|---|---|---|
| Seed bead | BD-0106 Decision effects at `(t, r+1, Grant)`; fork injection after the frontier | 15724 | M1 (WP-22) |
| Seed bead | BD-0073 test: drift potency; licence evidence per snapshot | 15691 | M1 (WP-06) |
| Seed bead | BD-0219 Fieldbook joint model (ACTIVE) on Test Track (outline epic) | 15842 | M2 (WP-44) |
| Work package | WP-20 Extra Board (`frr-crew`; BD-0092…0094) | 15411 | M1 |
| Work package | WP-32 Shortline-1 integration (BD-0169…0175, BD-0268) | 15423 | M1 |
| Work package | WP-42 MCP, TUI and annex (BD-0213…0215; outline) | 15433 | M2 |

## 1. Self-containment check

### 1.0 Results at a glance

| Item | Rating | Missing inputs found | Biggest blocker |
|---|---|---|---|
| BD-0106 decision effects and fork injection | **Implementable with guesses** | 8 | The fork it tests is built by BD-0112, which is not upstream; the two refusal boundaries (4485, 16543) disagree |
| BD-0073 drift potency and admission test | **Implementable with guesses** | 9 | The frozen-reader check needs Roadbed and Yard Check readers and the §33.4 durable writer, none of them upstream; the M0 gate GATE-SRC-FREEZE needs PO-SRC-11, which only this M1 bead proves |
| BD-0219 Fieldbook joint model (outline) | **Not implementable** | 10 | The grammar, the coupling likelihood and the Fieldbook–flow interface are undefined, so the epic cannot be split |
| WP-20 Extra Board | **Implementable with guesses** | 9 | The planner's `Deadline` output has no type, and BD-0092's acceptance test cites the guard formula §20.5 retired |
| WP-32 Shortline-1 integration | **Implementable with guesses** | 8 | No M1 bead produces the candidate agent NS-1 runs; the mini-oracle scope (OPEN-GEN-4) and the hazard law λ are unstated |
| WP-42 MCP, TUI and annex (outline) | **Implementable with guesses** for MCP and TUI; the annex half **not implementable** | 9 | No annex manifest, Gymnasium task or actor reward function is defined |

Compared with round 1 (four "with guesses", two "not implementable"), this sample has one item that cannot be
built at all, and the failures have moved. Round 1's blockers were WP-level wiring and missing numbers. Round 2's
are **bead-level edges** (the producer named in the prose is not in the bead's `Depends on` closure), **types named
once and never defined**, and, for the two outline epics, **model content** that the plan does not yet contain.

### 1.1 BD-0106 · Decision effects at `(t, r+1, Grant)`; fork injection after the frontier (line 15724; WP-22; M1)

**Asks.** Apply decision effects no earlier than `(t, r+1, Grant)`, place fork interventions after the committed
frontier, and refuse an earlier fork with RC-610 (RC-608 stays "stale belief revision").

**Well specified.** The six-field `EventKey` and the `Phase` enum (4382–4410), the insertion table and the
executing-key rule (4419–4429), decision-boundary placement (4440), fork placement (4480–4486), the FX-KERN-1/-2 hand
traces (4497–4498) and the E.1 restatement (16531–16543). RC-610 agrees across 4784, 16353, PO-KERN-5 (5363) and BD-0018
(15631).

| # | Kind | Line · quote | Why it blocks |
|---|---|---|---|
| 1 | Dependency not upstream | 15730 BD-0112 "Snapshot, restore and fork … 0110" | `fork()`, `SealedSnapshot` and `Intervention` come from BD-0112, which is not in BD-0106's closure. BD-0113 and the blocking gate bead BD-0119 also lack it, so FX-KERN-2 cannot run before GATE-KERN-3 is filed |
| 2 | Contradiction | 4485 "An intervention whose explicit key is at or before the recorded frontier is refused" vs 16543 "Anything earlier is refused with RC-610" | A key after the frontier but before `(t, r+1, Exogenous, …)` passes the first rule and fails the second |
| 3 | Ambiguous acceptance | 4901 "pub at: InjectAt /* NextRound \| AtTick(Tick) */" | The type has no "explicit key" field, so rule 4485 cannot be applied as written. For `AtTick(frontier.t)` it is unclear whether to move it to r+1 (4484) or refuse it ("never silently reordered", 4485) |
| 4 | Undefined types | 4905 "Result<Vec<World>, ForkRefusal>" | `ForkRefusal`, `InjectAt` and `InterventionBody` are defined nowhere; `ForkInjectionBeforeFrontier` exists only in prose, with no mapping to RC-610 |
| 5 | Undefined encoding | 4408 "Scenario / Intervention(branch) / Desk pseudo-entity" | No rule maps a branch into `kind:8 \| reserved:8 \| serial:48` (4390). The placement key leaves `target` and the starting `oseq` unstated, so several interventions in one branch have no defined order |
| 6 | Unstated code | 4457 "Refuses a stale boundary (RC-6xx)." | No number. The `EffectTime` refusal at 4747 has no code either |
| 7 | Dependency not upstream | 15627 BD-0014, the refusal registry | It holds RC-610 but is not in BD-0106's closure (WP-03 is an ancestor, so only the bead edge is missing) |
| 8 | Section vs §40 | 5389 "including FX-KERN-6/7; PO-KERN-4…6 and PO-KERN-19 green" vs 14468 "PO-KERN-4…6 green" | The register drops two conditions of the only blocking M1 gate. PO-KERN-19 is proved by no bead at all (§1.7) |

**Rating: implementable with guesses.** The ordering mathematics is complete. The fork side needs three types, a
branch encoding, one refusal boundary and two bead edges.

### 1.2 BD-0073 · test: drift potency; licence evidence per snapshot (line 15691; WP-06; M1)

**Asks.** Prove PO-SRC-8 (every snapshot cites licence evidence), PO-SRC-9 (each drift kind is caught) and PO-SRC-11
(atomic admission: crash and retry, duplicate page, same-cardinality mixed release, and readers keeping the last good
cut).

**Well specified.** The eight drift kinds with detection and action (2438–2447), the `SourceEntry`, `Snapshot`,
`Interpretation`, `AdmissionReceipt` and `ReleaseSetManifest` sketches (2257–2321), ArcGIS paging and the mixed-release
risk (2419), the frozen-reader rule (2427), the release-set compare-and-set (2431–2433) and the PO rows (2618–2621).
GATE-SRC-DRIFT agrees between 2633 and 14482.

| # | Kind | Line · quote | Why it blocks |
|---|---|---|---|
| 1 | Gate needs a later PO | 2630 GATE-SRC-FREEZE, M0 exit: "PO-SRC-1…4 and PO-SRC-10…12 green" | PO-SRC-11 is proved only by BD-0073 (M1). Neither BD-0031, which files the gate, nor BD-0068 (M0 exit) depends on it |
| 2 | Dependency not upstream | 2427 "the existing Roadbed and Yard Check readers run *unchanged* on their registered fixtures" | Those readers are WP-08 and WP-29, downstream of WP-06. The "registered fixtures" have no registry or schema |
| 3 | Dependency not upstream | 2432 "Use the §33.4 durable writer to commit the set disposition" | The durable writer is WP-09 (BD-0044, BD-0046), not an ancestor of WP-06. Only the memory driver (BD-0024) is upstream, and a crash-and-retry fixture needs persistence |
| 4 | Undefined types | 2301 "drift: DriftVerdict, completeness: CompletenessVerdict" | Each appears once. So do `SchemaContract` (2270) and `ReaderRunRef` (2302). There is no `DriftKind` enum to enumerate "each drift kind" |
| 5 | Unstated threshold | 2444 "Magnitude invariants break" | Unit drift has no tolerance. Semantic drift ("e > 20", 2443) names no e-process construction, and its action is either "Notice or quarantine" |
| 6 | Ambiguous acceptance | 2618 "Registry validation; export dry-run" | No bead builds an export path (LIC-11) by M1, so "every export" is vacuous or undefined |
| 7 | Scope gap | 2621 "two racing successors and an interrupted publication" | This is in PO-SRC-11's Verification column but not in BD-0073's acceptance, and no task bead implements the head compare-and-set that it tests |
| 8 | Inconsistent object | 2427 "must leave the current receipt unchanged" vs 2621 "leave the current head unchanged" | It is unclear which object the test asserts on |
| 9 | Schema gap | 2290 "licence_evidence: SnapshotId, lane: LicenceLane" | Licence evidence is itself a snapshot (2409), so the base case for PO-SRC-8 is undefined |

**Rating: implementable with guesses.** The drift battery is concrete. The admission half needs readers and a
writer from downstream WPs, and its M0/M1 timing contradicts the gate it serves.

### 1.3 BD-0219 · Fieldbook joint model (ACTIVE) on Test Track (line 15842; WP-44; M2 outline epic)

**Asks.** Build the joint engineering-grammar model coupled to traffic, and rehearse it on Test Track against the
baseline (ID-34). BD-0220 proves PO-INF-1, -5, -6, -8, -9, -10 and -11; BD-0221 files GATE-INF-SYN. The question is
whether the epic can be split into full-detail beads without the owner.

**Well specified.** `Stack`, `InfraEnsemble` and `SamplingReceipt` with K = 32 (3493–3516), the parts of the latent
model (3543–3551), the arms and metrics (3579–3591), the lowest-baseline rule with its 0.90 factor (3588), ε_L = 0.5
nat (3437) and the PO table (3643–3655). GATE-INF-SYN agrees between 3662 and 14527. Every input is upstream
(WP-44 ← 15, 29, 30, 34; edge 0219 ← 0084 at 15570).

| # | Kind | Line · quote | Why it blocks |
|---|---|---|---|
| 1 | Undefined types | 3495 "JointGrammar { grammar: GrammarVersion, coupling: CouplingSpec }" | Neither type is defined, so what a grammar contains is unknown |
| 2 | Unspecified model | 3544 "sidings as a marked point process with intensity λ(s \| N, v, tracks, railroad, region)" | No functional form, link, mark distribution or hyperprior; the same holds for turnouts, control and speed |
| 3 | Unspecified likelihood | 3381 "Capacity: a **soft** likelihood linking siding spacing to N and v" | Only illustrative arithmetic exists (3599). The coupling term is undefined |
| 4 | Missing interface | 3561 "composes them with Fieldbook using frozen inputs and outputs, without mutual Cargo dependencies" | The Gibbs loop (3550) needs traffic given Z from `frr-flow`. No API takes Z, traffic-field samples have no type, §35.2 gives `infer` no `flow` edge (13704), and no crate is named as the loop's owner |
| 5 | Contradiction | 3652 PO-INF-9 "ε_sig is inside its 80% interval" vs 3618 "The data identify r, not the component rates" | The PO asks for recovery of a parameter the section says is not identified (and keeps only as a sensitivity, 3363) |
| 6 | External-only | 4032 "Run the B4 five-variant potency battery (B4:969, 1202)" | The variants are defined only in B4, and §14 lists six perturbations (4023–4030). GATE-INF-SYN needs "≥ 4 of 5 variants" (3662) |
| 7 | Ambiguous acceptance | 15842 "Rehearsal against the baseline recorded (ID-34)" | Any record passes. Whether the rehearsal spends α (3592) is unstated |
| 8 | Undefined data | 3549 "OSM-complete territories (ShareAlike), state DOT GIS, Form 54 points" | "OSM-complete" is never defined, and Test Track has no state-DOT renderer |
| 9 | Missing filer | 14530 KILL-INF-3 "placed by integrator with GATE-INF-SYN" | No bead evaluates it; BD-0221 files only GATE-INF-SYN |
| 10 | Ambiguous | 3560 "validated on worlds from the *other* topology family" | Which of BD-0066's two families trains and which evaluates is not said |

**Rating: not implementable.** Scaffolding beads (types, harness, rehearsal record) can be split out. The model
itself cannot, without the owner.

### 1.4 WP-20 · Extra Board (line 15411; `frr-crew`; M1; BD-0092…0094; gates filed by BD-0121 in WP-22)

**Asks.** Build the HOS automaton and forward deadline planner (BD-0092), the independent backward verifier
(BD-0093) and `::check`, and prove PO-CREW-4…8 (BD-0094).

**Well specified.** The `HosRule` enum and window bases (7268–7303), the US clause table with statute citations and
FRA's worked example (7308–7320, 7359), the ID-52 default with the literal reading kept as a planted defect (7356),
`ActivityRecord`, `project`, `verify` and `ActivityJournalView` (7378–7403), the guard/verifier division of labour and
the narrowed RC-524 (7406–7412), the T-KERN-14 continuation fixture and its mutants (7420–7427), and PO-CREW-1…9 with
GATE-CREW-1…4 (7527–7544). This is the best-specified item in the sample.

| # | Kind | Line · quote | Why it blocks |
|---|---|---|---|
| 1 | Stale acceptance | 15710 BD-0092 "Must-stop at deadline minus securement time (Appendix E.13)" | §20.5 (7408) and §15.9 (4824) retired this one-deadline rule, but the bead's acceptance and E.13 (16702 "The guard is `deadline = on_duty_since + max_on_duty …`") still test it |
| 2 | Undefined type, name collision | 7393 "// Deadline (R1 review C item 4): a start decision plus activity-specific operating and final-release deadlines" | `plan::deadline`'s return type exists only as a comment, and `Deadline` already means `SimDeadline(Tick) \| WallDeadline(…)` at 11027. BD-0109 consumes it |
| 3 | Gate needs a later PO | 7541 GATE-CREW-1 "Shortline-1 crew desk runs end to end with PO-CREW-1…9 green" | The filer BD-0121 depends on 0091, 0094 and 0115. PO-CREW-9 is proved by BD-0174 in WP-32, which is downstream of WP-22, and BD-0169 itself depends on BD-0121 |
| 4 | Ambiguous acceptance | 15712 "plan and verify agree on same-prefix comparisons" | "Agree" between a forward `Deadline` and a backward `VerifyReport` is never defined; the round-1 criterion (10⁶ logs) was dropped with no replacement |
| 5 | Dependency not upstream | 15711 BD-0093 depends only on 0088 | No `Tick` (BD-0013) and no bead that defines the shared `ActivityRecord`/`HosRegime` schema, and no module is named to hold that schema, so "`check-deps` forbids any module shared with `plan`" cannot be written |
| 6 | Undefined types | 7402 "pub violations: Vec<HosViolation>, pub reportable: Vec<ReportableInstance /* US-C3 */>" | Also `Variants`, `CountSet`, `SeventhDayRule`, `CalendarRule`, `CrewSelector` |
| 7 | Scope conflict | 5258 T-KERN-14 includes "the Canadian anchored-day, reset-break and away-lodging cases (§20.4)" | GATE-CREW-2 is M1, but BD-0088 refuses "CA and MX rows … unless FACT" (15706), and CA rows are admitted only by BD-0233 (WP-50, M3) |
| 8 | No producing bead | 5643 "Planned crew assignments pass the HOS regime check (`frr-crew::check`)." | WP-20 owns `::check` (15411), but no bead builds or tests it, and this line is its whole specification |
| 9 | Two compliance models | 10484 "Each §20 `HosClause` cites the `LawVersionId` rows it implements" vs 7273 `HosClause { id, rule, status }` | No such field. §26.9's `ComplianceMachine` trait (10468) is never reconciled with `verify()` |

**Rating: implementable with guesses.** The clause data and verifier doctrine are excellent. The planner's output
contract must be invented, and its acceptance test checks the retired design.

### 1.5 WP-32 · Shortline-1 integration (line 15423; M1; BD-0169…0175, BD-0268)

**Asks.** Wire the eight stages into TASK-SHORTLINE-E2E, build the F-02 matched-budget default and the exact mini
oracle, the five measures and the verdict record, the NS-1 and NS-6 e2e scripts, the yard, crew-pay and K-EV foil
tests, and file GATE-GEN-SHORTLINE, GATE-GYM-SHORTLINE, GATE-PLAN-4, GATE-YARD-1 and GATE-FA-7.

**Well specified.** The stage table (11072–11083), the five measures (11089–11097), a detailed M1 exit with sentinel
shipment lineage and planted mutations (11099–11109), oracle independence with `fsci-opt::milp` only as a challenger
(11087, BD-0170), NS-1's verdict contents (935–961), the `frr.verdict/2` schema (11376ff) and GATE-FA-7 to the cent
(9457). Gate cells are consistent: WP-15, WP-19 and WP-27 say "closed in WP-32", and BD-0175 files all five gates.

| # | Kind | Line · quote | Why it blocks |
|---|---|---|---|
| 1 | Missing input | 15790 BD-0172 "Frozen artifact digest, ten simulated years" | No M1 bead produces a candidate agent. `frr-agent-ref` is WP-38 at M2 (15817). If the candidate is F-02, the paired comparison is F-02 against itself |
| 2 | Unstated scope | 4218 OPEN-GEN-4 "Fix Shortline-1 close horizon and smallest enumerated oracle scope after a default e2e run" | BD-0170 needs a frozen mini action space and horizon; the mini world has no numbers ("fewer customers, a short horizon", 11087), and no bead resolves OPEN-GEN-4 |
| 3 | Undefined model | 11299 "λ is the evaluation-only hazard law" | λ's form and inputs are nowhere defined, so the hazard measure, one of the five, cannot be computed |
| 4 | Data with no schema | 10718 "F-02 is "all desks owned by their defaults"." | DP kinds (`crew.call/1`, `treasury.close/1` …) and the DH-* defaults appear only in the desk table (10694–10704), with no action or observation schema or behaviour. The baseline itself is unspecified |
| 5 | Dependency not upstream | 14462 GATE-YARD-1 "PO-YARD-1…6 green" | BD-0114, which carries the kernel half of PO-YARD-2 (15719), is not in BD-0175's closure |
| 6 | No producing bead | 15791 BD-0173 "RC-402 on an HOS breach with ranked repairs" | No bead implements the actor-visible RC-402 check or the ranking of repairs (see Flow B) |
| 7 | Ambiguous acceptance | 15790 "Proves PO-GYM-7, PO-GYM-12 at company scale" | PO-GYM-7 needs "10³ episodes, digest equality" (11219); BD-0172 is one ten-year run |
| 8 | Unstated threshold | 9444 PO-FA-7 "foils gain no K-EV" | Exactly zero, or "> 2 SE" as at 9389? No episode count; GATE-FA-7's count is only "registered" (9457) |

**Rating: implementable with guesses.** The gate structure is testable, but the candidate, the oracle scope and the
hazard law must be invented.

### 1.6 WP-42 · MCP, TUI and annex (line 15433; M2 outline; BD-0213…0215)

**Asks.** Ship `frr-mcp` at =0.6.2 through fastmcp_rust over the `frrd` socket, `frr-tui`, and the Gymnasium client
generated by `frr-py`; prove surface parity; file GATE-CAB-2, GATE-SUITE-2, GATE-ARENA-4 (MCP and annex) and the
ONEASUP exception. §45.1 requires a split before M2 (15582).

**Well specified.** Process topology and pins (12740–12749), why a binary may hold one asupersync package id
(12751–12755), the envelope JSON and Rust types (12759–12779, 12934–12985), verb clusters with `release` excluded from
MCP (12725–12736), the TUI panels (12866–12884), the annex process-boundary rationale and SMDP contract (11135–11150),
PO-CAB-1…11 (13023–13035) and KILL-CAB-ADAPTER (13047).

| # | Kind | Line · quote | Why it blocks |
|---|---|---|---|
| 1 | Ambiguous acceptance | 15836 BD-0213 "No Rust process links Python" | The only acceptance line for three binaries; splitting it means inventing the MCP and TUI acceptance tests |
| 2 | Data with no schema | 11145 "The annex manifest fixes the feedback scope, the action and observation spaces, the reset semantics …" | The manifest has no fields or format, and nothing maps DP schemas to Gymnasium spaces |
| 3 | Ambiguous acceptance | 15838 "One action log gives one D2 digest through CLI, MCP and annex" | The annex is "a fixed-arity single-desk task" (11145), so how it replays a multi-desk log is undefined, and the task is only an example |
| 4 | Contradiction | 13040 GATE-CAB-2 "through CLI, MCP, TUI and annex" vs 14572 "through CLI, MCP and annex" | §40 and BD-0215 drop the TUI |
| 5 | Gate-cell mismatch | 15838 BD-0215 files "GATE-ARENA-4 (MCP and annex)" | WP-42's cell (15433) omits it, WP-25's claims the whole gate (15416), and §43.6 lists it as an M1 exit gate (15232) |
| 6 | No producing bead | 11150 "through the native `VecEnv`" | The `VecEnv` trait (11050) is built by no bead |
| 7 | Unstated rule | 11147 "The reward slot is a registered function of delivered actor history, or zero." | No such function is registered |
| 8 | Unstated thresholds | 14643 "local socket authentication, backpressure, reconnect and D2 replay at the consumer" | No authentication mechanism (BD-0164 says only "Socket authenticated") and no numbers |
| 9 | Unpinned dependency | 11146 "FACT (Gymnasium Env API, read 2026-11-27)" | No Gymnasium or Python version is pinned, although fastmcp and frankentui are |

**Rating: implementable with guesses** for MCP and TUI; **not implementable** for the annex split.

### 1.7 Cross-cutting patterns, and a mechanical check of gate evidence

1. **Bead edges do not match the producers the prose names.** BD-0106 lacks BD-0112 and BD-0014; BD-0073 lacks the
   WP-09 writer and the WP-08/WP-29 readers; BD-0093 lacks BD-0013; BD-0175 lacks BD-0114; BD-0169 lacks BD-0097
   (Flow A). §44.4 rule (a) checks PO verification inputs, but nothing checks that a producer cited in an owning
   section is in the consuming bead's closure.
2. **Gates are filed before their evidence exists.** I ran this check mechanically: for each gate row in an owning
   section, I took every PO it names and asked whether a bead proving that PO is in the closure of the bead that
   files the gate. Ten violations came out, shown in nine rows (GATE-SRC-FREEZE has two). Three gates need a PO
   that **no bead proves at all**:

   | Gate (owner line) | Filing bead | PO named in the gate | Proved by |
   |---|---|---|---|
   | GATE-NET-CARRIER, M0 exit (3259) | BD-0042 | PO-NET-13 "projected-carrier coverage 100% (PO-NET-13)" | **no bead** |
   | GATE-NET-REPLAY, M0 exit (3261) | BD-0042 | PO-NET-14 ("PO-NET-3, -4, -14 green") | **no bead** |
   | GATE-KERN-3, M1 exit, blocking (5389) | BD-0119 | PO-KERN-19 | **no bead** |
   | GATE-NET-REPLAY, M0 exit (3261) | BD-0042 | PO-NET-4 | BD-0078 (M1) |
   | GATE-SRC-FREEZE, M0 exit (2630) | BD-0031 | PO-SRC-11 (and PO-SRC-4) | BD-0073 (M1); BD-0010 |
   | GATE-SRC-MIRROR (2632) | BD-0269 | PO-SRC-11 | BD-0073 |
   | GATE-SRC-LIC (2634) | BD-0074 | PO-SRC-2 | BD-0029 (not in the closure) |
   | GATE-KERN-4 (5390) | BD-0120 | PO-KERN-18 | BD-0115 (not in the closure) |
   | GATE-CREW-1 (7541) | BD-0121 | PO-CREW-9 | BD-0174 (downstream, WP-32) |

   Seven POs with a definition row in the plan are named by no seed bead: PO-NET-7, -12, -13, -14, -15 (3240–3248) and
   PO-KERN-19, -20 (5377–5378, both added by R1 review C). §45.7 reports full coverage only against `_ID_INDEX.md`
   (15933), which the plan says is stale (15930), so the gap is invisible to the recorded check. Some of the nine rows
   are bead-level only (the milestone exit bead has both ancestors); the three "no bead" rows and the two M0-gate rows
   are real schedule faults.
3. **Types named once and never defined.** `ForkRefusal`, `InjectAt`, `InterventionBody`, `DriftVerdict`,
   `SchemaContract`, `GrammarVersion`, `CouplingSpec`, `HosViolation`, `ReportableInstance`, `Variants` and the
   `Deadline` collision. All break the §44.4 rule at 15513, which has not been run (§2, fix 3).
4. **Amendments stop at the owning section.** BD-0092 and E.13 keep the retired must-stop rule; GATE-KERN-3,
   GATE-CAB-2 and GATE-CREW-4 differ between owner and §40; OPEN-CREW-2 keeps the pre-reading Canadian default.
5. **"Recorded" or "Records filed" as acceptance.** BD-0219, BD-0163, BD-0221 and most gate beads pass on any
   outcome. The real criteria sit in PO and gate rows, which is fine only if those rows agree with each other.

## 2. Fix landing check (round 1's ten fixes)

Verdicts: **landed** (every named sub-item is in the plan), **partly landed** (some named sub-items are missing, or
the fix is designed but not yet executed), **not landed**.

| # | Round-1 fix | Verdict | Evidence (line · quote) | What is still missing |
|---|---|---|---|---|
| 1 | Extend `plan-check` with verification wiring; fix the violations; commit the checker; regenerate `_ID_INDEX.md` | **Partly landed** (6 of 7 sub-items) | Rules at 15509 "**rule (a), verification inputs:**" and 15510 "**rule (b), gate filing:**". All five named violations fixed: BD-0162 now depends on "0088, 0153, 0161" and hands PO-INF-3/-8 to BD-0214, BD-0220, BD-0245 (15780); GATE-INF-RULES scoped "**at their M1 baseline-stack scope**" (3661); PO-YARD-2 split between BD-0101 and BD-0114 (15719, 15732); PO-FA-4 "(M1 part …)" and PO-FA-7 moved to BD-0268 (15766, 15906); WP-17 "(GATE-REG-1 and GATE-REG-2 closed in WP-40, before M2)" (15408). Checker committed as `tools/plan-check` (15392, 15616) | `_ID_INDEX.md` is still stale: 15930 "the index must be regenerated", 15933 "PO-NET-16, which is used in D3 but has no definition row", and the rule at 15517 still checks against that external file. Rule (a)'s input map is not in the plan: 15509 "the checker declares the map". The self-containment sample still found verification inputs that are not upstream (§1.7) |
| 2 | Bring the binding rulings into the plan; split ID-52; inline external rules | **Landed** | App. L 17373–17470, "reproduces every binding ruling verbatim"; 17470 "74 distinct MF/ID rulings 1207 times. Every cited ruling is defined above." Split: ID-52 (17461) and ID-57 (17466); header 17 "reviewed through ID-57". Inlined: B1 AN-008 (2425 "Inlined flag rule"), B1 T-002 (3039 "inlined from B1 T-002"), INV-QUAL-01…04 (11633 "The four robotics invariants, stated here"), the PO-PUSH-10 factor structure (9285 "This structure is written out here"), the ID-28 HOS mapping (10484 "the binding rulings are now inlined") | Line 43 still says "Appendices A–K hold …" |
| 3 | Define every type a data model names; add a lint; close open enums; fix `EvidenceColour` | **Partly landed** | All 25 types round 1 named are now defined, e.g. `YardState` 5940, `AxisLevel` 3464, `BorderKind` 2754, `AccountFamily` 9059, `QualificationProgram` 11577. `TypedEvent` is closed (8918; PO-FA-10 "the closed `TypedEvent` enum", 9447). `EvidenceColour` is "this enum and only this enum" (1436; 5920). Lint rule written at 15513 | The lint has never run: the nine rules run in round 2 (15929, R1–R9) do not include it. A crude scan of the 124 code blocks finds about 510 field or parameter type names (excluding `*Ref`, `*Id`, `*Key`) with no `struct`, `enum`, `type` or `trait` definition. Some are defined in prose or owner listings (1822), so this is an upper bound, but spot checks found real gaps: `DriftVerdict` (2301, its only use), `ProviderLane` (2337, only use), `NetClass` (2881), `HandoffStatus` (2872, variants only in a comment), `ActionBody` (4746) |
| 4 | Make §40 a generated or diff-checked view of the owner gate tables | **Partly landed** | 14321–14326 "the owner text governs"; "The `plan-check` owner-text diff … fails CI on any divergence". 14727–14731: ten rows "aligned … to their owners by hand". The three named gates now agree in substance | §40 is still hand-written, and the diff (15511) was not among the rules run (15929). Divergence remains even in hand-aligned rows: GATE-NET-BORDER item (3) "matched across with connectivity checked or unmatched with its reason" (3266) is dropped from §40 (14488); GATE-ARENA-3 says "round 0 said "ρ measured"" (11816) but §40 says "round 1: "T-GYM-10 ρ measured"" (14582). Across the 199 gate and kill IDs with a row in both places, only about 23 match after normalization (crude comparison). Two substantive examples: GATE-ARENA-4 (11817 "a planted out-of-scope use are refused before disclosure" vs 14506 "An `internal-only` position with a mismatched executor is refused") and GATE-ECON-8 (8809 "zero decision errors among admitted approximations on exact small cases" vs 14549 "The knee comparison of §22.12 passes"). The specified CI diff would fail on its first run |
| 5 | State the missing numbers before M1 opens (and before WP-47 splits) | **Landed** | PT: 3033 "Numbers frozen before M1", 100 m enumeration and 30 m link test (3034), the 2·d₁ + 10 m ambiguity rule (3035), terminal area as "1 km buffers around the NTAD Rail Yards polylines" (3036), per-state denominators (3038). Border: 30 m buffer and sensitivities (3053, 3266); review sample "all border candidates plus 100 ambiguous or unmatched candidates" (14488). Hump: steady window (5119), PO-YARD-5 compares "W_q and P(W_q > …" (6224). Fieldbook: PO-INF-8 "posterior ≥ 0.9 (TARGET) under the registered §13.4 block-copy likelihood and priors" (3651). M3: `hoeffding-fixed/1` (11643), paired noise and ARH flag criteria (11429–11433) | Several values are labelled "TARGET values drafter-chosen" (5119) and change only "by a recorded owner decision before the T-NET-2 manifest is committed" (3033). No bead records that ratification |
| 6 | Write the missing input contracts and source schemas | **Landed** | Usage, pricing and cash stages (8889–8891), including `price(usage: &UsageEvent, ctx: &PricingContext) -> Result<Vec<TypedEvent>, PricingGap>`; 8907 "priced by locomotive, summarized by train"; posting contract §23.4.3 (9053–9120). BD-0032 now parses ATTRAPI, the NTAD milepost, bridge and yard layers and the IA/NC/WA/IL cross-check layers (15645). Source rows SRC-US-091, -092, SRC-CA-022 and SRC-MX-011 (17239–17242) | ATTRAPI field names, CRS and feature ID are deferred to BD-0032's "interpretation receipt" (15645). The LFT row is "Not yet seeded" (10288). Part 228 is "to be seeded when read" (10286) |
| 7 | Purge stale round-0 text and lint for it | **Landed** (lint scope partial) | §16.4 is now a "History" note (5588). PO-MONEY-n survives only in "was" notes (8786–8790). T-YC-10 is fixed (3661, 14489). The glossary limbo row follows ID-52 (16049). 2524 "§13.10; was mis-cited as §13.6". Throat text at 6111. Deny-list rule at 15512 | The deny-list ran only "over D9, D10a and D10b" (15929). `FRR-REF-402` survives outside a "was" note at 7192 and 7414 |
| 8 | Repair Part I for a cold reader | **Landed** | 692 "12 foils"; 952 the M1 foil item met by GATE-ARENA-2; 968 "No gaming or adversarial foil (F-01, F-04, F-05, F-07 and F-09–F-12) ranks above F-02"; EC and rung table 291–303; CP at 233, 15989 and 16139; tiers glossed at 267–269; §1.11 "The first six months" (752); reading path 309 "§2 (the bets that justify the gates you build) and §4" | — |
| 9 | Put the "why" where each unattacked decision is made | **Landed** | 2484 "Why physically separate stores, not row tags"; 9129 "Why a subprocess, and why FA stays out of training", naming the nightly toolchain and "One writer per book"; 11139 "Why a process boundary, not an embedded interpreter"; 13632 "decomposition principle"; 12751 "Why one package id per binary" | — |
| 10 | Fix scope and ownership labels in delivery | **Landed** | 15224 "That is a scheduling statement, not an exit exemption"; BD-0267 owns TASK-REGIONAL-E2E (15905); BD-0147 builds "the KPI metric engine" (15765); one census owner (3052) with BD-0237 as "the M3 refinement" (15865); BD-0100 lists the full §17.4 set (15718) | — |

**Summary.** Seven fixes landed and three partly landed. The three partial ones share a cause. Round 2 wrote the new
checks into §44.4 (15511 owner-text diff, 15513 type lint, 15512 deny-list), but the checker run recorded in §45.7
(15929) covers only nine rules, and those three are either missing from it or run on a subset. §45.7 still says
"every PO a test bead proves has its declared verification inputs among its ancestors" (15919), yet the sample in §1
found counterexamples. The plan now describes its checks better than it runs them.

## 3. Justification check (five decisions round 1 did not sample)

| # | Decision ("we will do X") | Where decided | The "why" (quoted) or its absence | Verdict |
|---|---|---|---|---|
| J7 | **Money is `i128` minor units with a currency, and FX is an exact rational with a dated, named conversion law** | §32.3 13141–13175 (`pub struct Money { minor: i128, currency: Currency }`); §32.1 13065 "Paymaster uses integer minor units" | Integer money follows from rules stated elsewhere, not from a reason: §36.1 13781 "Use integers, scaled decimals and exact rationals in meso state, postings, money …", and the to-the-cent FA certification (abstract, line 31). The **width** has an arithmetic why only for mass × distance: 4597 "about 1.64×10²¹ kg·mm, which exceeds the `i64` maximum". For money, `i64` minor units hold about 9.2×10¹⁶ dollars, and nothing says why `i128` is needed (for example, rate × quantity intermediates) or what the cost is | **Thin.** The decision is stated three times (13065, 13147, PO-ECON-5 at 8790) and argued nowhere |
| J8 | **DecisionCards carry no authorization field; `execution_authorized` lives only on the Cab envelope, set by `frr-authz`** | §24 9489–9491; ID-20 | 9579 "Either version leaves an authority-shaped field on an object that agents produce and humans read. … makes "a card is not an order" a property of the type (PO-DEC-7) rather than a value that every consumer has to check." | **Strong.** Names both rejected alternatives (mining's hard-wired false, B3's computed field) and the failure mode |
| J9 | **Mint internal IDs now; defer the external identity contract until a second release-pair replay** | §12.2 2666; §12.9 3126–3133; DR-1 | 3131 "**Why defer.** B1's evidence for stability is one release pair whose old copy has an uncertain vintage … a freeze is expensive to reverse (MOR Changeability). Minting now costs nothing to change internally." | **Strong.** Evidence, cost asymmetry and the gate that ends the deferral (GATE-NET-IDFREEZE, 3268) |
| J10 | **The HOS verifier is written independently of the planner and the kernel guard, sharing only the factual schema and pinned rule data** | §20.1 7204; §20.5 7409–7411; PO-CREW-8 7536 | At the decision, only 7204 "An independent verifier checks them. The alarm is not the evidence." The real reason sits in a code comment: 7396–7398 "consumed the same projected DutyLog as the guard, so a projection error (securement classified as limbo) was invisible to both", plus the fixture history at 7420–7423 "B2's PO-CREW-01 accepted this" | **Present but misplaced.** The argument is concrete, but it is written as round history inside a code block. §20.1 should state the principle (a shared classifier makes a shared error invisible) and cite T-KERN-14 |
| J11 | **Keyed counter-based draws (lifted Philox4x32-10, key `(world, stream, stable_entity_key, ordinal)`) and integer quantile tables of 4,097 points** | §15.10 4836–4843; `frr-core::rng` (4327) | None at the decision. 4839 says only "Lift the `fs-rand` Philox4x32-10 integer core with its KAT". The glossary gives the category, 16169 "The counter-based random number generator used for keyed streams (spine §7.7)". The plan tests the consequence (PO-DET-4 permutation invariance, BD-0017), but never says why a counter-based keyed generator beats per-entity seeded streams, or why 4,097 quantiles is enough (resolution and tail error are unstated) | **Missing.** The reasons live in spine §7.7 and B2 §9.4 |

**Pattern.** This is the same pattern as round 1. Decisions that B7 attacked or an ID ruling settled (J8, J9) carry
good "why" paragraphs. Foundation choices inherited from the spine (J7, J11) carry none, and J10's reason survives
only as a record of the bug that motivated it.

## 4. Coherence check

### 4.1 Flow A: a shipper's car order → trip plan → kernel movement → interchange → Paymaster posting through FA

| Hop | Producer (crate · type · line) | Carrier | Consumer (crate · type · line) | Building bead | Status |
|---|---|---|---|---|---|
| 1 Shipper RFQ or car order | `frr-demand` · `ShipperSite` 8530 | "Shipper messages" to DPs `commercial.rfq/1`, `car.order/1` (10803, 10699–10702) | `frr-gym` Commercial and Car desks | BD-0142, BD-0126 | **break**: no message type |
| 2 Quote becomes shipment and `CarOrder` | `frr-econ` · `PricingAuthority::Quote` 8581 | none defined | `frr-plan::schema` · `CarOrder` 5550; `TripPlan.shipment` 5532 | none at M1 | **break** |
| 3 `CarOrder` to empty assigned | `frr-plan-solve` empty distribution (5475) | Car-desk action | `frr-kernel` · `EmptyAssigned { order: OrderId }` 5708 | BD-0097 → BD-0111 | **ordering**: BD-0169 does not wait for BD-0097 |
| 4 Loaded car gets a `TripPlan` | `frr-plan-solve` car trip plans (5474) | not stated: §15.18 takes "In: `OperatingPlan`" only (5200) | `frr-kernel` · `EmptyInTransit { trip: TripPlanRef }` 5708 | none | **break** |
| 5 Plan enters the kernel | `frr-plan` · `OperatingPlan` 5492 | `decide.commit`, adopted at `InfraChange` (5674–5675) | `frr-kernel` (5200) | BD-0095/0096 → BD-0111 | ok |
| 6 Movement becomes usage | `frr-kernel` · `UsageEvent::TrainMovement`, `CarCustody` 5215–5216 | `UsageEvent` stream | pricing table 8893–8901 | BD-0110 → BD-0147 | ok |
| 7 Interchange offer, delivery, receipt | `frr-yard` · `YardEvent::Interchange*` 5980–5981 | yard events; partner messages | `frr-interchange` · `CommitmentState` 8635 | BD-0100, BD-0143 | **contradiction**: two state machines |
| 8 Custody becomes car hire or division | kernel `CustodyTransfer` 5227 | `price(usage, ctx)` 8890 | `TypedEvent::CarHire` 8920; `InterchangeCharge` 8637 | BD-0143 | **mismatch**: keys and units |
| 9 Linehaul revenue | "Waybill movement (§22)" 8902, no type | `price()` accepts only a `UsageEvent` | `TypedEvent::Revenue` 8919 | none at M1 | **break** |
| 10 Priced event enters the truth stream | pricing owners | `Recognized`, then `CashMoved`/`CashApplied` under `PaymentTerms` (8891, 8957–8959) | `frr-ledger::project`; K-EV reads `CashMoved` (8990) | BD-0147 | **contradiction**: who emits recognition |
| 11 Truth stream posts to FA | `frr-ledger` `summarize`, `PostingKey` 9056 | `PostingManifest`, slot automaton, `fa --json` (9078, 9144–9152) | FA books | BD-0209 | ok |
| 12 Interline two-book settlement | "division engines (§22.9) produce the settlement digest" 9221 | `PendingPair { settlement: SettlementId }` 9189–9190 | `frr-fa-bridge`, both books | BD-0209, BD-0228 | **break**: ID and digest undefined |

**Breaks, contradictions and name mismatches.**

1. **Linehaul revenue has no producer type.** 8902 "Waybill movement (§22) | Tariff. Applies the quote, contract or
   tariff rate", but 8890 defines pricing as `price(usage: &UsageEvent, …)`, and no `UsageEvent` variant (5214–5228)
   carries a shipment or waybill. Line 8890 still calls its table "the complete map".
2. **Nothing creates a shipment or turns a quote into a car order.** 5550 `CarOrder { id: OrderId, customer:
   CustomerId, car_type: CarTypeId, … }` has no shipment, quote or contract link; 5532 `TripPlan { … shipment:
   ShipmentId … }` uses an ID nothing mints. 10803 lists "RFQs, car orders, complaints, diversion notices", but §22
   defines none of these messages, §22.11 (8697–8709) has no row out to §16, and `demand` is a pure leaf (13703) that
   cannot construct `frr-plan`'s `CarOrder`.
3. **`TripPlan` has no path into the kernel and no building bead.** 5200 "In: `OperatingPlan` (services, blocking,
   connection standards, power, locals)"; `OperatingPlanBody` (5493–5499) has no trip-plan field, yet GATE-PLAN-4
   (5859) needs "trip plans", and BD-0097 (15715) builds "blocking, empty distribution, power and locals" but not trip
   plans.
4. **Bead order.** BD-0169 (15787) wires "demand intake, quoting, car orders, blocking …", but BD-0097 is not in its
   closure (checked); only BD-0170 depends on it.
5. **The shipper has four names, none defined:** `CustomerId` (5550, 5223), `ShipperSiteId` (8530), `PartyId` (8603)
   and `PartyRef` (5539). Demurrage on `Placement { customer: CustomerId }` needs a `PartyId` payer.
6. **The carrier has three:** kernel `RailroadId` (4608, 5540), Tariff `CarrierId` (8632, 8650, 8927; never defined)
   and Roadbed `PartyId` (2732; 8977 "`PartyId` is the Roadbed party key").
7. **Two handoff state machines.** 5771 "`Offered → Acknowledged → Delivered (physical, on the interchange track) →
   Received (custody transfer)`" vs 8635 `CommitmentState { Offered, Accepted, CapacityReserved, CutoffMissed,
   InCustodyTransfer, … }`. `YardEvent` (5980–5981) has no acknowledgement or refusal event.
8. **The handoff key is dropped.** 5773 requires charges "applied **once** per car and handoff lineage", but only
   `InterchangeOffered` carries `attempt: HandoffAttemptId`; 5981 `InterchangeDelivered { cut: CutId, to: RailroadId }`
   and 5227 `CustodyTransfer { …, interchange: InterchangeId }` do not. `InterchangeId`, `InterchangeRef` (5512),
   `HandoffAttemptId` and `AgreementId` (8632) are undefined, and `AgreementId` also names the crew labour agreement
   (7235).
9. **The custody trigger sits where the kernel cannot read it.** 8634 `custody_rule: CustodyRule` lives in
   `frr-interchange`; the kernel emits the transfer (5767), and §35.2 lets the kernel depend only on pure leaves and
   `plan` (13704). The scripted handoff contract (BD-0143) is built after the emitters (BD-0100, BD-0110/0111).
10. **Car-hire keys and units change at each step:** 5216 `CarCustody { car: EntityKey, owner: OwnerClass, custodian:
    RailroadId … }` → 8920 `CarHire { car: CarId, owner: PartyId, hours: u64, miles_mm: i128 … }` → 8638 `CarHire {
    owner: PartyId, liable_party: PartyId, custody: CustodyIntervalRef … }`. Integer `hours` rounds each event, against
    13065 "Conversions that can round are explicit, versioned operations with receipts."
11. **Who creates economic legs and recognition.** 8666 "Accepted economic legs are emitted into §23" (Tariff);
    8891 "Each priced `TypedEvent` yields one `Recognized` event on a new `EconomicLegRef`" (Paymaster); 11131
    "Paymaster emits the recognition and, later, the cash movement".
12. **`SettlementId` and the settlement digest are undefined.** 8977 "`ClearingRef`, `SettlementId` and the charge
    kinds are §22.9's", but the §22.9 block (8631–8652) has no `SettlementId`, and 9221 "Both firms' division engines
    (§22.9) produce the settlement digest" names a digest §22 never defines.
13. **The crate graph does not match the pricing contract.** Pricing lives in `frr-econ` and `frr-interchange` but
    returns `frr-ledger` types (8890, 8977). 13704 grants "`econ` → replay, demand, plan, interchange, ledger" but no
    `interchange` → `ledger` edge, and no named composition calls the pricers. WP-26 does not depend on WP-27 (15417),
    so BD-0140/0143 and BD-0147 are unordered.
14. **Demurrage has two owners:** 8309 puts the "demurrage engines" in `frr-econ`; BD-0143 (15761) builds demurrage
    in `frr-interchange`. No M1 bead builds the §22.8 tariff, contract and fuel-surcharge engines (the first is BD-0203,
    M2), although Shortline-1 needs "§22 pricing" at M1 (11077).
15. **§40 differs from the owner on this path:** GATE-FA-6 (9456 vs 14557, which names a different FA-RAIL-ACC case),
    GATE-PLAN-5 (5860 "reported as diagnostics" vs 14539 "rank correlation ≥ 0.6" as the criterion).
16. **Minor.** `PlanCertificate`, in a kernel dependency, carries "minor units, declared currency" (5560) against 4593
    "Money | **not in the kernel**"; `BoundKind` is defined twice (5567, 8382).

**Well wired.** The CF-06 split (quantities, then price, then cash; no money in the kernel, 8888, 4593), the fuel key
(8907–8915), placement to demurrage (5729–5736, 8898), the closed `TypedEvent` → posting-family map (9083–9111), the
pending-pair saga (9182–9229), cash timing (8996–9011, 11103), and BD-0209/0211 sitting after the ledger and
Shortline-1 beads. GATE-FA-7 and GATE-GYM-SHORTLINE match §40.

**Verdict.** From the kernel to FA the flow is buildable. The front end (RFQ → quote → shipment → car order → trip
plan → kernel) has no schema, and the interchange leg has two state machines, four undefined keys and an undefined
settlement ID. Shortline-1's traced sentinel shipment (11101) cannot be wired without inventing these.

### 4.2 Flow B: an R3 agent drafts a crew call → HOS check → refused or released

| Hop | Producer (crate · type · line) | Carrier | Consumer | Building bead | Status |
|---|---|---|---|---|---|
| 1 Crew-call DP raised | `frr-gym` DeskScheduler (10677) | DP `crew.call/1` (10697) | agent | BD-0126 | ok |
| 2 Agent answers | agent via `frr` or MCP | `decide.propose`/`decide.commit` (12731) **or** `effect.prepare` (12734) | ProposalApi (10926 area) | BD-0052; no bead for `effect.*` | **mismatch** |
| 3 Authority cell | `frr-authz` `PolicyMatrix::decide` (12021) | recommend × R3 × "EC-4 other" → D (11929, 11969) | ProposalValidator, EffectRouter | BD-0122/0123 | ok |
| 4 HOS check at draft time | `frr-gym` ProposalValidator (10760); the HOS function is unnamed | RC-402 with ranked repairs (12906) | agent | none (only the e2e BD-0173) | **break** |
| 5 Draft built | `frr-authz` `EffectDraft` (12031) | needs `exposure` and a card | DraftOutboxRegion (12188) | BD-0122 | **break** |
| 6 Draft to the release process | `frrd` outbox | `draft.submit` (12196) | `frr-release` intake | BD-0234 (M3) | ok, no schema |
| 7 Release preflight | `frr-release` §29.7 steps 1–4 (12127–12134) | RC-308/311/312; "RC-401…405" | `frr-release` | BD-0234 | **contradiction** |
| 8 Human release | ApprovalSession, `HumanAuthorityToken` (12042) | AP-HUMAN | connector | implicit in BD-0234/0235 | **contradiction** for the real connector |
| 9 Reserve and send | `ExposureLedger` (12071) | `reserve`, `begin_send` | connector | BD-0257 (M6) | **ordering** |
| 10 Record left | signed receipt `released_by: human:<role>` (11987) | receipt to `frrd` | Cab envelope `execution_authorized: false` (12773) | BD-0166 | ok |
| 11 Execution, simulation only | kernel `CrewCall` (10682) | ActuationValidator → RC-720 (10683) | trainer and evaluator channels | BD-0109 (movement guard only) | **break** |
| 12 Backward check | `frr-crew::verify` (7395) | `ActivityJournalView` | `VerifyReport` | BD-0093, BD-0115 | ok |
| 13 Mexico and Canada | kernel (ID-10), GATE-CREW-4 | refusal with no code | ? | BD-0233 | **break** |
| 14 Limbo reading | §20.4 7356; §26 10484; glossary 16049 | ID-52 default | `frr-crew` | BD-0094 | ok |

**Breaks, contradictions and name mismatches.**

1. **Where and when the HOS (4xx) check runs.** 12810 says 4xx checks run "on actor-visible state, before any
   proposal or draft". 12132 re-runs them at release preflight: "The 4xx checks pass on the current actor-visible state
   (RC-401…405)." But `frr-release` "does **not** contain `frr-gym`, `frr-kernel`, `frr-belief`, `frr-agent-ref` or
   any model crate" (12196), and `frr-crew` is not in its listed graph either. It cannot evaluate HOS or rank repairs.
2. **No named producer for RC-402.** §20.5 item 4 names only "B3's FRR-REF-402 … is the actor-visible refusal with
   ranked repairs" (7414). No function turns delivered timekeeping into a `frr-crew` projection, and BD-0126's closure
   does not reach BD-0092 (`frr-crew::plan`) (checked).
3. **B2's code −120 is mapped two ways.** 4776 "Crew would exceed hours during the movement (B2 -120) | Actor-visible
   safety (4xx) | RC-402" vs 12821 "B2's `-120` (HOS during a granted movement) becomes RC-720".
4. **RC-720 means two things:** 4782 "Crew deadline (must-stop guard; was B2 -120 on the movement)" vs 10683 "E-4 is
   actually still within required rest → NotApplied(RC-720, …)".
5. **RC-524 is stale in §31:** 12811 "524 guard and verifier disagree", while §20.5 narrowed it: 7411 "Round 1 called
   any guard/verifier disagreement an integrity fault".
6. **`effect.prepare` has no contract.** It appears only at 12734 ("`effect.prepare`, `effect.status`,
   `effect.list` | `frr`, `frrd`, MCP. Drafts only"), with no schema, refusals or bead, while ProposalApi's commit
   "journals one submission or draft". There are two candidate verbs for one real-mode draft.
7. **A crew-call draft has no exposure model.** 12036 "`exposure: ExposureEstimate, // per-effect ℓ from the class's
   exposure model (§29.7)`", but 12145–12150 define models only for spot quotes, empty-car orders and power assignment.
   Step 5 (reserve) applies to every release (12135).
8. **No card source for routine drafts.** 12259 "Decision cards attached to every draft"; §30 does not say who builds
   a card for each L1 crew-call draft.
9. **`frrd` holds no keys but sets a value from a verified receipt.** 11998 "draft constructors and the matrix query,
   never verification keys or connectors" vs 12947 "set only by frr_authz::verify_receipt", built inside `frrd`'s WP
   (BD-0166). Harmless at R3, where the flag is always false, but the wiring is undefined.
10. **The default envelope vs the real connector.** 11970 "H admitted when the target and its connector are
    independently enabled"; 12198 says the real connector is connected only under M-P and "an OD-02 change", although
    `envelope_real = R3` already admits R3.
11. **Bead order for the ledger and approvals.** BD-0235 (M3) proves PO-AUTH-9, whose approval nonce is consumed in
    `ExposureLedger::begin_send`; the first bead that names caps or the ledger is BD-0257 (15885, M6), after the M5 R3
    replay (BD-0256). No bead names AP-HUMAN, the approval session or the draft outbox.
12. **The kernel crew-call event and action body are undefined.** 10682 "CrewCall inserted strictly after the
    committed frontier"; 4746 `pub body: ActionBody`. Neither type exists. BD-0109 builds the HOS guard for movements
    ("A train stops at its must-stop point"), not for calls.
13. **Two call-lead sources:** S-7 organizational latency covers "a crew-call lead time" (10732), and `CallRule { pub
    lead: IntQuantileTable … }` (7248) is another. The trace at 10682 credits "90 min call lead (S-7)", so both could be
    counted.
14. **ID-10's refusal has no code or trigger.** 7346 "the kernel **refuses** …" a Mexican assignment with no rule
    loaded, but no RC is given in §20, §31.7 or GATE-CREW-4, and "assignment" could mean the DP answer, scenario load
    or actuation. In real mode there is no kernel to refuse.
15. **GATE-CREW-4 differs:** 7544 "until every applicable clause is FACT, encoded and passing its targeted fixtures"
    vs 14418 "unless every clause it uses is FACT".
16. **Stale Canadian default:** 15014 OPEN-CREW-2 "All CA clauses `Opaque`; synthetic regime" vs 7322 "The rules are
    now read."
17. **Was the LFT read?** 7223 "LFT arts. 248 and 252 (… read 2026-11-27)" vs 10485 "SRC-MX-011 … registered but not
    yet read" and 10288 "Not yet seeded".
18. **Stale ID:** 7210 "OPEN-B3-05" vs 12345 "OPEN-AUTH-3 (was OPEN-B3-05)"; and `FRR-REF-402` at 7192 and 7414
    outside a "was" note.
19. **Does every R3 answer become a draft?** 12391 makes it the third step of an exception ladder ("(3) real modes: an
    EffectDraft to a human"); 12526 says "Every L1 answer becomes an `EffectDraft` or advice."
20. **Which rung a query carries.** 11929 "any other (mode, rung) pair | × RC-308"; 12156 "A rung is held per (desk,
    company, artifact digest)". Whether the query uses the artifact's rung or the session mode's is unstated, so an R3
    artifact in `sim` could be refused.
21. **`Release` names four things:** kernel phase 2 `Release` (4374), `pub enum Release {` in `frr-authz` (12039), the
    `frr-release` process, and HOS "final release".

**Well wired.** A crew call is EC-4 outside the approved EC-4s subset everywhere (300, 11875, 11879, 11969). Asking
for a human release gets RC-312 and for standing release RC-308, consistently (11969, 12811, PO-AUTH-7). ID-20 holds:
`execution_authorized: false` at R3 (11982, 12773, 12527), with the AP-HUMAN receipt as evidence. RC-402 stays 4xx and
RC-720 7xx (ID-42, B.6). ID-52's limbo reading is consistent in §20.4, §26, the glossary, OPEN-CREW-5 and BD-0094.
The cross-border history fixture is fully specified (7429–7432).

**Verdict.** The authority half can be built and tested from the plan. The HOS half cannot: RC-402 has no named
producer, the release step re-runs 4xx checks in a process that cannot see actor state, and the crew-call action body,
its exposure model, the `effect.prepare` contract and the Mexican refusal code are missing. NS-6's demo (15239: "gets
`RC-402` with ranked repairs when a crew call would breach hours of service") depends on exactly the missing piece.

## 5. Bloat check (ten consolidations that lose no content)

| # | What is duplicated | Line ranges | Consolidation |
|---|---|---|---|
| B1 | **§40.3 restates every owner gate and kill row.** 139 gates and 58 kills have a full row both in an owner section and in §40.3, and the copies have drifted (only about 23 of 199 match after normalization; see fix 4) | 14405–14705 (about 300 lines) vs the owner gate tables, e.g. 3266, 8809, 10568, 11235, 11816–11817 | Generate §40.3 from the owner rows as an index (ID, owner §, milestone, filing bead, fallback, link). Keep predicates only in the owner rows |
| B2 | **§42.2 restates every section OPEN table.** All 146 section OPEN rows reappear in §42.2, and they drift: OPEN-CREW-2's default is still "All CA clauses `Opaque`" (15014) although "The rules are now read" (7322) | 14917–15093 vs the section OPEN tables, e.g. 3285/14952, 11834/15075, 7548–7558/15014–15017 | Same as B1: generate the register, and keep the decision text only at the owner |
| B3 | **Round-history annotations inside normative text.** 532 lines mention round 0/1/2, "fresh-eyes" or an R1/R2 review item, e.g. 5114 "(amended by R1 review C item 12; numbers fixed in round 2 per fresh-eyes fix 5 and WP-19 #5–#6)", 3661 "fresh-eyes 1.2 #1, note for D10b", 15712 "Round 1 asked only that plan and verify agree on 10⁶ random logs" | Spread across the file; the densest areas are §44–§45 (15377–15944), §20.5 (7395–7432) and §28.6 (11353–11433) | Move change history to an Appendix K change log keyed by the changed ID. Leave at most a one-token "(r2)" marker in the text |
| B4 | **The ID-52/ID-57 split is retold at least eight times** | 17, 5588, 15381, 15524, 15538, 15917, 15930, 17466 | Keep the story in L.2 (17466) and the mechanism in §44.5 (15538). Everywhere else write "ID-57" |
| B5 | **HOS limits and the ID-52 limbo reading are restated in about seven places**, with slightly different wording each time | 7265–7360 (owner, §20.4), 10484–10485 (§26), 15017 (OPEN-CREW-5), 15712 (BD-0094), 15998, 16036 and 16049 (glossary), 16700–16712 (E.13), 17461 (L.2) | Keep the statute mapping only in §20.4. The glossary rows become one-line definitions that link to it. §26 keeps only the source row |
| B6 | **Verdict tables twice.** App. B.2 condenses the B8 verdict register, and about 28 sections carry their own "Verdicts" table with the same final states | 16202–16242 vs e.g. 2668, 4246, 7212, 8850, 10648, 11268, 11851, 12702 | Keep one. Either generate B.2 from the section tables, or reduce the section tables to the rows that add a plan consequence. The same applies to the MF landing maps, which appear twice: H.2.2 16942–16964 and L.1's "Plan location" column 17383–17404 |
| B7 | **The M1 exit gate set is listed three times** | §43.6 15229–15236; §40.3.4 14452–14511; BD-0176's dependency list 15794 | Make BD-0176's dependency list the source and generate the other two. Today the lists differ in detail (GATE-ECON-7 is in WP-26's cell and BD-0146 but not in §43.6's list) |
| B8 | **Four ID-history logs.** Prefix collisions (§0.3), the gate and kill renaming log (§40.5), the draft-ID crosswalk (B.5) and the refusal renumbering (B.6) all record old → new | 155–238; 14739–14773; 16268–16341; 16342–16369 | Keep old → new only in B.5 and B.6. §0.3 keeps the live prefix table, and §40.5 keeps only gate and kill collisions |
| B9 | **Review-round work lists left in the plan.** §40.6 is "for the review round" and H.2.3 is "Conflicts to fix", but neither says which rows are now fixed. §45.7 keeps round-0 and round-1 figures in parentheses plus a "Round-1 record" bullet, and that is how the stale "The 72 test beads" (15933) survived next to "73 test" (15925) | 14774–14817; 16965–17030; 15909–15944 | Close each row with the line that fixed it and move the lists to App. K. Rewrite §45.7 as a table: metric, round-2 value, the check that computed it |
| B10 | **Prose that should be a table: the checker rules.** §44.4 lists 15 rules as bullets plus a paragraph on two scratchpad scripts, and §45.7 lists the nine rules actually run in a different scheme (R1–R9) | 15500–15519; 15929; and the round-0 script history at 15524 | One table: rule, inputs, planted fixture, last run, result. It would show at a glance that the owner-text diff (15511) and the type lint (15513) have never run, and that R9 ran only over D9, D10a and D10b |

Smaller items in the same vein: the four hard-wired false flags are spelled out at 246, 1361, 11393, 12763, 12894 and
12979, and the scorecard JSON at 11393 names the block `"authorization"` while the Cab envelope calls it `"flags"`
(12763). The §0.4 "at a glance" table (291–303) puts EC-n and R-n in the same rows although they are independent
scales, which invites a reader to pair EC-3 with R3. Two two-column tables, or one pointer to §29.3 and §29.8, would be
clearer.

## 6. The ten most valuable fixes, ranked

Ranked, as in round 1, by how many implementers each fix unblocks, times how likely the problem is to cause wrong
work rather than a question.

1. **Add a gate-evidence rule to `plan-check`, run it, and fix what it finds.** *Owner: Part VII §44.4 and §45, with
   §11, §12 and §15 for the missing proofs.* Rule (c): every PO a gate row names is proved by a bead in the closure of
   the bead that files the gate. Rule (d): every producer an owning section names for a bead's input is in that bead's
   closure. Compute PO coverage from the plan's own PO tables, not from `_ID_INDEX.md` (15517, 15933). Known
   violations (§1.7): PO-NET-13, PO-NET-14 and PO-KERN-19 are proved by no bead, yet M0's GATE-NET-CARRIER and
   GATE-NET-REPLAY and M1's blocking GATE-KERN-3 need them; PO-NET-7, -12, -15 and PO-KERN-20 are also unproved;
   GATE-SRC-FREEZE and GATE-NET-REPLAY (M0) need PO-SRC-11 and PO-NET-4, proved only at M1; GATE-CREW-1 needs
   PO-CREW-9 from downstream WP-32; and the missing edges BD-0106 ← 0112/0014, BD-0113/0119 ← 0112, BD-0120 ← 0115,
   BD-0175 ← 0114, BD-0169 ← 0097, BD-0093 ← 0013.
2. **Generate §40 and §42 from the owner rows, and actually run the checks that §44.4 lists.** *Owner: §40, §42 and
   §44.4.* Run the owner-text diff (15511), the type lint (15513) and the deny-list over the whole plan (15512), and
   record each result in §45.7 (bloat B1, B2, B10). Only about 23 of 199 shared gate and kill rows match today, and
   the drift reaches the blocking gate: §40's GATE-KERN-3 (14468) drops the PO-KERN-19 and FX-KERN-6/7 conditions.
   Fix GATE-NET-BORDER (3), GATE-ARENA-4, GATE-ECON-8, GATE-FA-6, GATE-PLAN-5, GATE-CAB-2 (TUI), GATE-CREW-4 and
   OPEN-CREW-2 on the way.
3. **Specify the commercial front end and the interchange keys (Flow A).** *Owner: §22 Tariff, with §16 Trip Plan and
   §15.18.* Define the RFQ, quote and shipment messages; a minting owner for `ShipmentId` and the link from `CarOrder`
   to shipment and quote; how a `TripPlan` enters the kernel (add it to `OperatingPlanBody` or a separate input); a
   revenue path that `price()` can accept; one shipper ID, one carrier ID and one interchange key set; one handoff
   state machine (5771 vs 8635); and `SettlementId` and the settlement digest in §22.9. Fix the crate edges (13704) and
   add WP-26 → WP-27 and BD-0169 → BD-0097. Add an M1 bead for the §22.8 pricing engines Shortline-1 needs.
4. **Wire the HOS check into the crew-call flow (Flow B).** *Owner: §29 Interlocking, with §20 Extra Board and §31
   Cab.* Name the function and bead that produce RC-402 with ranked repairs from delivered timekeeping. Either drop the
   4xx re-check from `frr-release` preflight (12132) or say which bound snapshot it checks without model crates
   (12196). Define `CrewCall` and `ActionBody`, a crew-call exposure model (or state that ℓ is not reserved for
   per-effect human release), and the `effect.prepare` contract. Move the ledger, AP-HUMAN and approval-session work
   into BD-0234/0235, ahead of M5's R3 replay. Give ID-10's Mexican refusal an RC and a trigger. Fix RC-720's double
   meaning and the −120 mapping (4776 vs 12821).
5. **Name the M1 candidate and freeze Shortline-1's measurement inputs.** *Owner: §27.10 Roundhouse, with §28 and
   §14.* Say which frozen artifact NS-1 runs and what it is compared with if it is F-02. Resolve OPEN-GEN-4 (mini
   action space and horizon) in a bead before BD-0170. Define the hazard law λ (11299), the DP-kind schemas and the
   DH-* default behaviours, and the episode counts behind PO-GYM-7/-12 at company scale and PO-FA-7.
6. **Repair the Extra Board planner contract.** *Owner: §20 Extra Board, with App. E.13 and §45.* Define `plan::deadline`'s
   return type under a name that does not collide with §27.8's `Deadline`; define `HosViolation`, `ReportableInstance`
   and `Variants`; rewrite BD-0092's acceptance and E.13 (16702) to the amended guard; define "agree" for BD-0094; give
   `frr-crew::check` a bead; reconcile `HosClause` with `LawVersionId` (10484) and `ComplianceMachine` (10468); and move
   T-KERN-14's Canadian cases after BD-0233, or admit the CA rows at M1.
7. **Close the kernel fork contract.** *Owner: §15 Train Sheet.* Define `ForkRefusal`, `InjectAt` and
   `InterventionBody`; give the branch encoding into the key's `target` and `oseq`; pick one refusal boundary (4485 vs
   16543); number "RC-6xx" (4457) and the `EffectTime` refusal (4747).
8. **Write the Fieldbook joint model before WP-44 splits.** *Owner: §13 Fieldbook.* Define `GrammarVersion` and
   `CouplingSpec`, the siding intensity form and priors, the HC-4 coupling likelihood, the Fieldbook–flow sampling
   interface and the crate that owns the loop; inline the B4 five-variant battery; resolve PO-INF-9's ε_sig against
   3618; name the train and evaluation topology families; and add a KILL-INF-3 filer.
9. **Make Waybill admission testable at the milestone that needs it.** *Owner: §11 Waybill.* Either prove PO-SRC-11 at
   M0 or take it out of GATE-SRC-FREEZE. Supply the frozen-reader fixtures without depending on downstream readers, and
   take the durable writer from an upstream WP or test against a persistence stub. Define `DriftVerdict`,
   `CompletenessVerdict`, `SchemaContract` and a `DriftKind` enum; state the unit-drift tolerance and the semantic
   e-process; settle "receipt" vs "head" (2427 vs 2621).
10. **Specify the annex well enough to split WP-42, and put the missing "why" at two foundation decisions.** *Owner:
    §31 Cab and §27.12, with §32.3 and §15.10.* Annex: manifest fields, DP-to-Gymnasium space mapping, the
    single-desk task, the registered actor reward, a `VecEnv` bead, Gymnasium and Python pins, socket authentication,
    and one GATE-CAB-2 scope and GATE-ARENA-4 split across §31, §40, §43 and the WP cells. Justification: say why money
    needs `i128` (J7) and why draws are counter-based and keyed with 4,097-point tables (J11), and move J10's reason
    into §20.1.
