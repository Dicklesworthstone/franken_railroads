# R1 validation: fresh-eyes checks on PLAN_round1.md

Reviewer: a fresh implementer with no prior context, using only `PLAN_round1.md` (15,786 lines, dated 2026-11-27).
Line numbers refer to that file. Quotes are verbatim and kept short. External files the plan cites (the spine,
B1–B8, D1–D10, `_ID_INDEX.md`, `INTEGRATION_DECISIONS.md`, the mining plan) were deliberately **not** opened: a gap
that only an external file fills counts as a missing input.

Method. Six work items were drawn with a seeded RNG (seed 20261127) from BD-0011…BD-0256 and from the non-review
WPs, then the more obscure draws were kept. The self-containment passes ran as three parallel fresh-reader reviews (two items each, none of them shown the others' findings). Every quote below was then re-checked against the file:

| Kind | Item | Plan line | Why picked |
|---|---|---|---|
| Seed bead | BD-0077 PT snapping and the 32 border anchors | 14140 | Obscure Roadbed data task with a one-line acceptance |
| Seed bead | BD-0162 test: class III, PTC fixture, perturbation check, ethics guard | 14225 | A test bead naming six POs |
| Seed bead | BD-0225 α-spending engine (M3 outline epic) | 14298 | An outline bead; checks whether the split can be done without asking |
| Work package | WP-17 Rule Book v0 | 13890 | Law-as-data, external text sources |
| Work package | WP-19 Hump | 13892 | Kernel-phase domain leaf |
| Work package | WP-27 Paymaster ledger | 13900 | Finance projection, one gate |

## 1. Self-containment check

### 1.0 Results at a glance

| Item | Rating | Missing inputs found (the most serious are tabled below) | Biggest blocker |
|---|---|---|---|
| BD-0077 PT snapping and border anchors | **Implementable with guesses** | 13 | No ambiguity rule, no border match tolerance, no ATTRAPI schema; the two GATE-NET-BORDER texts disagree |
| BD-0162 Fieldbook test bead | **Not implementable** | 15 | Four of its six POs need work packages that are not upstream (WP-17, WP-29, WP-42, WP-44/56) |
| BD-0225 α-spending engine (outline) | **Implementable with guesses** | 12 | No default decision test, five undefined receipt types, GATE-ARENA-1 power parameters unstated |
| WP-17 Rule Book v0 | **Implementable with guesses** | 13 | Claims two gates that WP-40 files; the HOS part of its gate depends on WP-20, which comes after it |
| WP-19 Hump | **Implementable with guesses** | 15 | The crate boundary contradicts itself; PO-YARD-2's fixture needs the kernel (WP-22), which comes after WP-19 |
| WP-27 Paymaster ledger | **Not implementable** | 11 | No contract from kernel `UsageEvent` to priced `TypedEvent` to cash timing; three of its five POs cannot close at M1 |

None of the six is "implementable as written". The data models are often excellent (typed, with integer units and
worked numbers). What fails is the **wiring**: which bead has the inputs a test needs, which WP files which gate, and
which number a "within margin" means.

### 1.1 BD-0077 · PT snapping and the 32 border anchors (line 14140; WP-08; M1)

**Asks.** Two stages of §12.6. A5 (2702–2708) snaps crossings, mileposts, bridges and yards to (link, s, track) in
IA, NC, WA and IL. A7 (2716) runs a two-way coverage census of NARN Mexico against the ATTRAPI RFN 2025 layers and
records the 32 international `BNDRY` nodes. Acceptance is only "Coverage and ambiguity measured". The verdict is filed
in BD-0079 against GATE-NET-PT and GATE-NET-BORDER.

**Well specified.** Deterministic candidate order by (distance_mm, LinkId), with ties going to `Conflicted`
(2703–2704). Typed `LinkageDenominators` (2621–2626) with PO-NET-18's negative fixture (2905). GATE-NET-PT's numbers:
"≥ 97% within 30 m; ambiguity ≤ 1% (≤ 5% in terminals)" (2918). An Iowa baseline (2439). Source rows for NARN nodes
"international 32" (15531) and ATTRAPI (15557).

| # | Missing input | Line · quote | Why it blocks |
|---|---|---|---|
| 1 | Unstated threshold | 2704 "Ambiguity is recorded as `Conflicted`, never broken by guesswork." | There is no search radius and no rule for when two candidates are "ambiguous", so "ambiguity ≤ 1%" cannot be computed |
| 2 | Undefined term | 2918 "(≤ 5% in terminals)" | "Terminal" has no spatial definition |
| 3 | Ambiguous acceptance | 2702 snaps four object kinds; 2622 `LinkedObject` is only "Crossing \| Yard" | Mileposts and bridges have no type. Yards are polylines, so "within 30 m" is undefined for them. It is not said whether 97% is per state or pooled |
| 4 | Contradiction between section and register | 2919 "record B1's 32 border anchors as a pinned-release figure" vs 12988 "32 border anchors; NARN Mexico main ≥ 95% covered by ATTRAPI" | One reads as a record, the other as a pass criterion. Scope differs (by NET class vs main track only), and so do the fallbacks: "provisional source-local identities" (2919) vs "Mexico meso from NARN only, labelled" (12988) |
| 5 | Data source with no schema | 15557 ATTRAPI described only by layer names; `AttrapiFeature(SmolStr)` (2456) | No field names, CRS or feature-ID field. ID stability is still OPEN (2941) |
| 6 | Unstated threshold | 2716, 2919 "independently review representative ambiguous and unmatched border candidates" | No NARN↔ATTRAPI match tolerance (lineage uses 20 m, PT uses 30 m) and no review sample size |
| 7 | Unnamed dependency | BD-0032 (14090) parsers: "EP 724, NARN, Form 71, R-1 …, Form 55, AgTransport" | There is no ATTRAPI parser and no NTAD milepost, bridge or yard parser, and BD-0077 depends only on 0039 |
| 8 | Duplicate ownership | 2716 "The first census runs at the M1 gate (GATE-NET-BORDER)" vs BD-0237 (14310), M2–M3, also owning "the NARN–ATTRAPI overlap census for Mexico (MF-16)" | Two beads own the same census in different milestones |
| 9 | External-only | 2148 "Flag ambiguous extremes under B1 AN-008"; 12987 "Point-conflation audit (T-NET-2)" | The speed-flag rules and the audit procedure live only in B1. No point holdout manifest exists in BD-0027 (14085) |
| 10 | Undefined types | `Border(BorderKind)` (2463); `MatchQuality`, `ExclusionReason`, `PrecisionAudit`, `Side` (2478, 2624–2625) | Not defined anywhere in the plan |

**Rating: implementable with guesses.** The snapping and census code can be written. But §40.1 forbids changing a
denominator after results are seen, so the invented ambiguity rule, terminal areas and border tolerance would have to
be approved before BD-0079 can be defended.

### 1.2 BD-0162 · test: class III, PTC fixture, perturbation check, ethics guard (line 14225; WP-30; M1)

**Asks.** Prove PO-INF-2 (§236.0 PTC applicability), PO-INF-3 (class III returns a `ScenarioAxis`, never a number),
PO-INF-4 (identification needs a certificate), PO-INF-7 (three Form 71 dates kept apart), PO-INF-8 (planted stale
batch flagged) and PO-INF-12 (ethics guard). It feeds the gate bead BD-0163 (GATE-INF-RULES).

**Well specified.** The F-ID-1 fixture with δ = 0.9704 (3089) and F-ID-2/3 (E.6, 15054). The PO-INF-2 case list with
boundary speeds (3268) and both §236.0 clauses quoted (3027). `HardConstraint`, `IdClass` and `ScenarioAxis`
(3038–3150). ε_L = 0.5 nat (3080).

| # | Missing input | Line · quote | Why it blocks |
|---|---|---|---|
| 1 | Gate needs POs proved later | 3284 GATE-INF-RULES (M1): "PO-INF-1, -2, -4, -7, -10 green"; BD-0220 (14288, WP-44, M2) "Proves PO-INF-1, … PO-INF-10" | The M1 gate cannot pass until an M2 bead closes |
| 2 | PO verified only at M2/M4 | 3274 PO-INF-8: "Negative control in GATE-INF-H2H and its M2 rehearsal" | An M1 test bead in WP-30 cannot prove it. The planted-batch mixture model (3017) has no likelihood or priors |
| 3 | Unnamed dependency | 3269 PO-INF-3: "MCP and TUI contract tests" | `frr-mcp` and `frr-tui` are WP-42 at M2, which is not upstream of WP-30 (WP-30 ← 04, 08) |
| 4 | Unnamed dependency | 3268 PO-INF-2: "Fixture battery against dated §26 rule snapshots" | Those snapshots are WP-17 / BD-0088, which is not a predecessor |
| 5 | Unnamed dependency / contradiction | 3078 "Fieldbook calls it directly" vs 3189 "without mutual Cargo dependencies (§35.2)" | The certificate comes from `frr-recon::ident` (WP-29), which is not upstream, and the call path contradicts itself |
| 6 | Undefined types | 3083 class III "levels drawn from the grammar's support"; `AxisLevel`, `NonIdReason` (3125); `LawRef` (3041) | The grammar belongs to the ACTIVE joint model (WP-44, M2). M1 has only the baseline |
| 7 | Type too weak for the PO | 3268 "installed, operational and approved PTC are distinguished" vs `ptc_overlay: bool` (3102) | One boolean cannot hold three states |
| 8 | Ambiguous acceptance | 3278 PO-INF-12 verified by "Schema audit; red-team fixture" | No fixture contents. PIH/TIH is not in the glossary. §11.7 points to "§13.6" (2241) for a guard that lives in §13.10 |

**Rating: not implementable.** About half is buildable (the F-ID fixtures, the PO-INF-2 cases, PO-INF-7). But four
POs need artifacts from WPs that are not upstream, and the gate this bead feeds also needs POs that are proved at M2.
The owner must either add dependencies or move PO-INF-3, -4 and -8 to later beads.

### 1.3 BD-0225 · α-spending engine (line 14298; WP-47; M3 outline epic)

**Asks.** In `frr-arena`: give each committed request its α_i, draw fresh sealed clusters per request, wall off
confirmation scores, run the full ARH battery and the foil audit, and emit receipts carrying `alpha_spent`. §45.1 says
an outline bead must be split into full-detail beads before M3 opens, so the question is whether the plan supports
that split without asking.

**Well specified.** α = 0.05 with α_i = α/[i(i+1)], and an index that advances on every committed request, including
refused ones (10325, 15061–15062). The six-step commit, spend, draw, run, answer and close protocol (10324–10329).
`CampaignRequest` and `Receipt` with `alpha_spent: Rational` (10307–10318). RC-840…848 (11440). Every ARH, foil and
NC ID (10180–10243). GATE-ARENA-1's null bound of ≤ 123 of 2,000, with its derivation (10493).

| # | Missing input | Line · quote | Why it blocks |
|---|---|---|---|
| 1 | Unstated decision test | 10324 "one registered **decision program**: the primary decision rule with its operational margins"; 10437 "a valid cluster-level test" | No default test statistic, so the engine cannot compute a promotion |
| 2 | Undefined types | 10309–10318 `QualificationProgramRef`, `StudyType`, `ClaimText`, `DispositionCounts`, `Signature` | About half the receipt schema is opaque |
| 3 | Unstated threshold | 10493 "a planted gain promoted within 10 requests in ≥ 80%, under a stated gain, cluster law and budget" | The gain, cluster law and budget are never stated |
| 4 | Ambiguous acceptance | 10493 "500 adaptive null requests each by a scripted adversary" | The adversary's strategy is undefined. It is unclear whether this simulates p-values or runs worlds (about 10⁶ requests) |
| 5 | Unnamed dependency | 10257 "`frr-arena` is pure" vs 15062 "Persist the index, level, candidate and cluster reservation atomically" | No crate is named to persist the ledger or hold the signing key and "evaluator-held secret material" (3651) |
| 6 | Unstated thresholds | ARH-07, -08, -10, -16 and -17 (10189–10199) name flags with no criterion; 10209 "beyond paired noise" | The audit cannot raise those flags |
| 7 | External-only | 10323 INV-QUAL-01…04 "robotics §24.13 transplanted" | Invariants are cited, never stated |
| 8 | Scope with no bead | WP-47 scope includes TASK-REGIONAL-E2E (13920) | None of BD-0225…0227 covers it |
| 9 | Stale ID / mismatch | 10210 "§23's PO-MONEY-2" (renamed PO-ECON-2, §22 at 8002); GATE-ARENA-3 "paired precision measured" (10495) vs "ρ measured" (13082) | The renamed ID and the two gate texts disagree |

**Rating: implementable with guesses.** The spending arithmetic, the ledger semantics and the check lists are precise
enough to split the epic. The decision test, the receipt types, the power parameters and most ARH thresholds are
statistical-policy choices that the owner, not an implementer, should make.

### 1.4 WP-17 · Rule Book v0 (line 13890; `frr-regime`; M1; BD-0087…0091)

**Asks.** Versioned `LawVersion` rows with `LawStatus`, source URL, retrieval date and digest; HOS clauses US-A1…US-E
and the §236.0(d)(2) PTC predicate; a register-audit skeleton with a planted Part 1145 `InForce` row; and GATE-REG-3
(HOS, PTC), "GATE-REG-2 (M1 part)" and "GATE-REG-1 (before M2)".

**Well specified.** `LawVersion`, the six `LawStatus` variants, `RemandState`, `DocketAction`, `RegimeVersion`, and
`operative`/`resolve` (9147–9179). Seeded rows with anchors (9196–9225). The 90-day freshness rule (9188). The HOS
clauses with statute subsections and FRA examples (6556–6596).

| # | Missing input | Line · quote | Why it blocks |
|---|---|---|---|
| 1 | WP claims gates it does not file | 13890 "GATE-REG-2 (M1 part), GATE-REG-1 (before M2)"; filed by BD-0208 in WP-40 (14276); BD-0091 says only "GATE-REG-1 audit scheduled before M2" (14154) | "M1 part" is never defined, and no WP-17 bead touches MRE or interswitching |
| 2 | Gate depends on a later WP | 9339 HOS "(fixtures owned by §20)" vs 9127 "Rule Book registers each machine and owns its regime rows and fixtures" | The HOS automaton is BD-0092/0093 in WP-20, which comes after WP-17, yet BD-0091 files the HOS part of GATE-REG-3 |
| 3 | Two status systems | 6561 `HosClause { status: RuleStatus /* Fact{anchor} \| Hypothesis \| Open */ }` vs `ComplianceMachine::rows()` returning `LawVersionId`s (9325) | No link between them, and no statement of whether `HosRegime` lives in `frr-regime` or `frr-crew` |
| 4 | Data source not registered | BD-0087 "Every row resolves to a snapshot" (14150) | App. J registers eCFR and STB dockets, but not the US Code (§21103), 77 FR 12408, Transport Canada's Duty and Rest Rules or Mexico's LFT |
| 5 | Missing variant | 9408 PO-REG-2 needs "a stayed order" fixture | `LawStatus` has no stay variant |
| 6 | Ambiguous mechanism | 9191 the audit "re-fetches every row from its primary source"; 9113 `frr-regime` is pure | No fetch interface, and no rule for deriving a status from a re-fetched page |
| 7 | Contradiction (limbo) | Glossary 14470 "limbo ≤ 30 h a month following 12 consecutive hours on duty" (literal reading) vs 13499 "settled by ID-52" (FRA elapsed-tour default) | ID-52 is also the Trip Plan package split (12183) |
| 8 | External-only | 14151 "FACT rows from the LII text read 2026-11-27"; 9339 "§20.4 and ID-28 are the authoritative mapping" | The text and ID-28 are outside the plan |

**Rating: implementable with guesses.** The register types are codeable as written. But WP-17 cannot close the gates
its row lists, and the PTC predicate's input type and the audit's status-derivation rule must be invented.

### 1.5 WP-19 · Hump (line 13892; `frr-yard`; M1; BD-0100, BD-0101)

**Asks.** `frr-yard` handlers for kernel phase 5 ("arrive, inspect, classify, pull, depart") that emit per-car-visit
stage durations, plus a queue-only yard. BD-0101 proves PO-YARD-1…5. GATE-YARD-1 closes later in WP-32.

**Well specified.** Unusually concrete. The event key and phase order (3944–4007). The pure handler contract and
integer units (4086–4126). `YardSpec`, `SortSpec`, `ServerPool` and `BlockToTrackPlan` (5337–5356). `YardEvent`
(5363–5382). `Stage`/`VisitDwell` with exact sums (5393–5402). Reserve-before-grant with a race fixture (5386–5388).
GB-YARD-1/2 with hand-checkable numbers (5520–5536).

| # | Missing input | Line · quote | Why it blocks |
|---|---|---|---|
| 1 | Crate boundary contradiction | 12182 `frr-yard` "(pure; no kernel dependency)" vs 3967–3969 `EntityKey` under "// frr-kernel::queue", 4089 `fn prepare(view: &EventView, ev: &Event, txn: &mut EventTxn)` (kernel types) and 4070 `yards: Arena<frr_yard::YardState>` | No crate is named for the shared handler and key types, and WP-19's dependencies (WP-03, WP-18) do not supply them |
| 2 | Undefined types | `YardState` (4070); `TrackRole`, `ServerRole`, `CutTimeTable`, `TerminalComplexId`, `ServiceRun`, `ShiftSpec`, `CutId` (5340–5411) | Not defined anywhere |
| 3 | Test needs a later WP | 5543 PO-YARD-2: "Kernel assert (extends PO-KERN-7); the §17.4 race fixture" | Grants belong to the kernel (WP-22), and WP-22 depends on WP-19 (13895), so BD-0101 cannot run this fixture |
| 4 | Scope mismatch | BD-0100 "arrive, inspect, classify, pull, depart" (14163) vs phase 5 "Inspect, hump, pull, assemble, air test, interchange delivery" (3957) | It is unclear whether assembly, air test and interchange delivery are in scope |
| 5 | Unstated threshold | 4612 "a decision-calibrated equivalence margin"; 5544 Little's law "≤ 1% over steady windows" | No margin value, replication count or confidence level, and "steady window" is undefined |
| 6 | Ambiguous acceptance | PO-YARD-5 (5546) "the independent M/G/c reference simulation. One server fewer is flagged" | It does not say which quantity is compared (wait, dwell or P(wait)), what c counts (receiving tracks or sort servers), or who owns the reference simulation |
| 7 | Contradiction | 5345 `EvidenceColour, // Synthetic \| Estimated (digitized) \| Partner` vs §7's Verified, Validated, Estimated, Unrated (1305–1310) | Same type name, different variants |
| 8 | Dangling pointer | 4167 "yard-throat conflicts are route locks (§17.7)" | §17.7 says nothing about throats or route locks |
| 9 | Unnamed fixture | 5551 GATE-YARD-1 "on Shortline-1's yard and a synthetic hump yard" | Shortline-1 has no yard spec (3674–3677), and no bead generates a hump yard |

**Rating: implementable with guesses.** The model is ready, but the crate boundary must be decided, about eight
types must be invented, and PO-YARD-2 must move to WP-22 or get a stub kernel.

### 1.6 WP-27 · Paymaster ledger (line 13900; `frr-ledger`; M1; BD-0147, BD-0148)

**Asks.** The truth economic-event stream, the pure `project()` statement projection and a total map from each
`TypedEvent` variant to a posting family. BD-0148 proves PO-FA-4, -7, -8, -9 and -10. GATE-FA-7 is listed as closed.

**Well specified.** `TruthEconomicEvent` with `Recognized`, `CashMoved` and `NonCashResolution`, and the rule that
K-EV reads only `CashMoved` (8117–8131). `project()`, `ProjectedStatements`, `ReportingBasis` and the G-FA-5 ceiling
(8137–8149). `PostingKey`, `DetailRow`, the 128/32/8192 partitioner and the idempotency-key grammar (8153–8181).
`KpiDef` and the KPI table (8331–8362).

| # | Missing input | Line · quote | Why it blocks |
|---|---|---|---|
| 1 | Open enum | 8115 "// … one variant per owner event family; adding a variant fails PO-FA-10 until it is mapped" | PO-FA-10's exhaustive match has no closed target. `AccountFamily` members, `ResolutionReason` "Offset \| Netting \| WriteOff \| …" (8125), `PayKind`, `PolicySet`, `StatementLine` and others are undefined |
| 2 | Missing input contract | 8101 owners "emit **detailed typed events**" with `amount: Money` vs 6692 "§23 Paymaster prices them with the agreement's rates (CF-06). No money enters the kernel." | No `UsageEvent` → `TypedEvent` mapping, no rate tables. `Fuel` is keyed by `loco` in the kernel (4710) but by `train` here (8108) |
| 3 | Missing content | The posting-family map itself | Which family each variant goes to is never given. USOA numbers are OPEN (8514) |
| 4 | Missing timing rules | — | When `CashMoved` fires for fuel, crew pay, maintenance and capital (payment terms), and who emits write-offs, are never stated |
| 5 | PO needs an M2 artifact | 8481 PO-FA-4 "every part balances under the pinned FA validator" vs 8051 "Zero FA crates in the Cargo graph" | The validator arrives with the bridge (WP-41, M2) |
| 6 | PO needs another WP | 8484 PO-FA-7 "End-of-horizon deferral, redundant-capex and disposal foils gain no K-EV" | It needs terminal value and foils F-04, F-11 and F-12 from WP-25, which is not a dependency |
| 7 | No implementing bead | BD-0148 proves PO-FA-8/-9 (the metric engine), but WP-27's scope (13900) and BD-0147 do not build it; the OR-walk factor structure is "the pattern of mining PO-PUSH-10" (8328) | It is tested but never built, and its factor structure is defined only in the mining plan |
| 8 | Ambiguous gate | 8497 GATE-FA-7 "management cash reporting from the projection, reconciled to truth cash exactly"; filed by BD-0175 in WP-32 (14238) | "Management cash reporting" is not a defined output. Basis, lines, periods and episode count are not stated. |
| 9 | Contradiction | 8143 projection: "(leases, group depreciation…), never guessed" vs 8307 pack part 8: `frr` computes "Rate × average gross plant" | This decides whether the ARH-06 depreciation variants exist |

**Rating: not implementable.** The skeleton types can be built, but the input contract (usage → priced event →
cash timing) and the content of the family map are missing, and three of the five POs cannot close at M1.

### 1.7 Cross-cutting patterns

1. **Schedule wiring is not checked.** §44.4 checks only that "every bead's predecessors lie in the same WP or an
   ancestor WP" (13990). It never checks that a PO's *verification method* has its inputs upstream, or that a WP's
   "Gates closed" cell is filed by a bead in that WP. That gap produced the blocking faults in BD-0162, WP-17, WP-19
   and WP-27. The check script also lives "in the session scratchpad" (13982), not in the repository.
2. **Types are named but not defined.** Across five items, about 30 type names appear in Rust sketches with no
   definition anywhere in the plan.
3. **"Within a margin" without the margin.** Most numeric gates are stated. The unstated ones cluster in matching
   tolerances and statistical equivalence (PT ambiguity, the border tolerance, PO-YARD-5, the GATE-ARENA-1 power
   parameters, the ARH flag criteria).
4. **Section tables and §40 disagree.** GATE-NET-BORDER (2919 vs 12988), GATE-ARENA-3 (10495 vs 13082) and
   GATE-GYM-5 (10014 vs 13084), although §40 calls itself "the single register" (12832).
5. **Load-bearing rules live outside the plan.** Every item hit at least one: B1 AN-008, B1 T-002, robotics
   INV-QUAL-01…04, mining PO-PUSH-10, ID-28, the LII text. The plan has 550 `ID-n` references to 52 rulings with no
   in-plan register, 126 "spine §" references, about 500 `Dn:line` references and about 700 B-file references.

## 2. Justification check

The plan's own rule is that a **DESIGN** statement needs "Its rationale, plus the B8 verdict where one exists"
(line 58). For scale: the file carries 1,014 bold **DESIGN** labels and 66 bold "**Why**" paragraphs; many rationales
are inline, so that ratio is context, not a verdict. Six decisions, one per area:

| # | Decision ("we will do X") | Where decided | Where the "why" is | Verdict |
|---|---|---|---|---|
| J1 | **Crate boundaries.** A 47-crate map in seven layers with LOC caps; Trip Plan split into `frr-plan` and `frr-plan-solve` (ID-52) | §35.1 table 12165–12212; §35.2 layers 12219–12227 | Map as a whole: only doctrine rules, e.g. 12156 "Dependency direction follows ownership. Engines return typed records, never service handles", and 12161 "The map implements spine §8"; LOC: "Each LOC entry is the spine cap". ID-52: strong, 14007 "a package boundary is enforceable and a feature flag is not", backed by the Cargo fact at 4100 | **Thin** for the map (the reasons live in the external spine §8; nothing says why, for example, `frr-assets`/`frr-degrade`/`frr-mow` are three crates or why `frr-flow` is split from `frr-recon`). **Strong** for ID-52, but contradicted by stale text: 3927 "`frr-plan::dispatch` behind the `solve` feature until the operator rules on it", 5052 "ID-31 layout (binding today)… `solve` behind a feature", 5054 "proposed, pending the operator's ruling" |
| J2 | **Kernel design.** One pure integer mesoscopic DES on an `i64` ms tick, committed frontier, world (never entity) as the parallel unit | §15.1 3830–3843 | 3859 "**Why each alternative lost**", then quantified reasons per alternative: 3869 "The binding reasons are causal ordering, D0 trajectory determinism and replay"; H-006 "8.6×10⁵ train-updates against 3.8×10³ events per subdivision day, a ratio of about 227×"; H-001 "3.4×10⁵ s, or 3.9 core-days per sim-day" | **Strong.** The best-argued decision in the plan. Only caveat: the EV-/A- IDs it leans on are B2-local and external |
| J3 | **Authority matrix.** One exhaustive `policy_matrix.toml` (mode × rung × class slot × release type) generates constructors, router, envelope rules, receipts, docs and tests | §29.4 10571–10592 | 10594 "**Why one matrix.** B3 stated authority in four places… They disagreed… Generation from one file removes the possibility rather than the instance." Separate release process: 10849 "Building the split first costs one more binary…" | **Strong.** Problem, failed alternative and cost are all stated |
| J4 | **Data posture.** Physically separate licence-lane stores (Open, ShareAlike, Private) with taint by read-set, instead of per-row licence tags | §11.6 2192–2203; LIC-2 2208; LIC-3 | §11.6 itself gives no reason. The verdict row 1898 only records the outcome: "H-008 (licence tags per row in one store)… **Refuted** \| Row tags are kept as obligation sets; the boundary is physical" (citing B1:628). The reasons surface elsewhere: 2779 "The ODbL §4.6 offer duty kills partner data. Publishable gym benchmarks need an Open lane" (this argues for several lanes, not for *physical* separation) and a galaxy-brain card, 2872 "Taint spreads through what a principal *could* read, so it is a graph property, not a row property. Per-row tags (H-008) cannot see it." | **Present but thin and scattered.** The decisive argument sits in an illustrative card in §12, not where the decision is made in §11 |
| J5 | **Finance bridge.** FA stays out of the training loop; certification through a subprocess bridge to a pinned FA rev, monthly summaries only | §23.1 items 2–3, 8057–8059; §23.5.1 8187 | 8058 "Throughput refutes putting it there (A-FA-1…)". But A-FA-1's only input is 0.5 s/post, and 8447 says "The 0.5 s/post input is A-FA-1's assumption, not a measurement (MF-7)". Subprocess versus embedded books: §23.5.1 says only "DESIGN; mining §21.3.1–21.3.2 pattern". The real reason appears once, inside GB-FA-1's "Flip" bullet (8447: "embedded books would impose FA's nightly toolchain (R3 §3.7), so the subprocess seam stays") and in a §34 table cell (12071 "separate binary and toolchain") | **Thin.** The load-bearing reasons (FA's nightly toolchain, one writer per book at 8082, the training loop needing a pure fold) exist but are never put together where the decision is made, and the quantified argument rests on a number the plan itself calls unmeasured |
| J6 | **Other: the Gymnasium annex across a process boundary.** "Python never links into a Rust process of this workspace" (9923; BD-0213 acceptance "No Rust process links Python") | §27.12 9920–9930 | None in the plan. The section header cites "robotics ADR-CORTEX-02, §23.18; B3 §9.11" (external). The paragraph justifies the *feedback-scope* split at length, but not the process boundary itself | **Missing.** The reader can guess (pure-Rust workspace, crash isolation, determinism), but the plan does not say. A neighbouring decision, `frr-mcp` as its own binary, has an adequate proximate reason (340, 12059: fastmcp_rust "declares exact `=0.6.2`"), but the root rule that a binary may hold only one asupersync package id (11381, PO-CAB-11 at 11638) rests only on the external E041 |

**Pattern.** Decisions that B7 attacked (kernel, authority) carry excellent "why" paragraphs, because the attack
forced them. Decisions that were never attacked (the crate map, the Python boundary, the subprocess seam) inherit
their reasons from external files (spine §8, robotics ADRs, R3 §3.7), and the plan records only the verdict.

## 3. Reader test (§0.4 reading guide, then Part I, lines 227–1075)

### 3.1 The five sentences

1. FrankenRailroads is a planned (no code exists yet, line 15) pure-Rust, deterministic simulation, agent gym and
   agent-management platform for the freight railroads of the US, Canada and Mexico: it models a railroad bottom-up
   in five layers (physical track, operating rights, service, traffic and money) on one integer discrete-event
   kernel, and every number it emits says how it is known.
2. Its users are AI agents (and human or operations-research policies) that run whole simulated railroad companies
   through a robot-first CLI, daemon and MCP surface and are scored on them. Behind them are the owner and
   researchers, and later railroad officers, short lines, regulators and one design partner, who read its
   decision cards and public products. It is never a dispatch, PTC or safety system: there is no movement-authority
   effect type at all, and real-world effects stop at drafts that a human executes (R3).
3. In its first six months it produces, by 2026-12-31, a hashed archive of the perishable STB EP 724 workbooks. M0
   (Dec 2026–Feb 2027) adds a frozen provenance and licence registry, an internal-ID network and rights twin built
   from NARN and checked for parity against R-1, holdout manifests hashed before any model, an acceptance harness that
   is red in CI with its missing capabilities named, a `frr robot-docs` / `frr doctor` CLI skeleton and a measured
   kernel spike.
4. M1 (Mar–May 2027) adds the D0 kernel, the domain leaves it calls, the gym, the authority matrix and Shortline-1,
   a synthetic short line of about 60 route-miles with about 12 customers and one interchange. A frozen agent runs it
   through every desk for ten simulated years, and every output is labelled `reality: no-claim`.
5. You know it works when the gate records pass. Examples: GATE-KERN-3 (causal frontier, blocking); GATE-KERN-1
   (≤ 2 µs/event floor on a scheduled allocation); NS-1/GATE-GYM-SHORTLINE (requirements met in every episode,
   hazard ≤ 1.05× the default, ten-year EV above the F-02 default with a paired 80% interval excluding zero);
   GATE-CAB-1 (a fresh agent scores ≥ 18 of 20 tasks using only `robot-docs`, with zero authority writes);
   GATE-AUTH-MATRIX (all four consumers agree on all 138,240 matrix vectors); and the same digest when any
   Shortline-1 episode is replayed at D2.

**Could I write these from §0.4 and Part I alone?** Sentences 1, 2 and 5: yes. Sentences 3 and 4: only partly.
Part I gives NS-1 and NS-6 and the Week-0 date (line 22), but not the M0 deliverable list, the calendar ("month 0 =
December 2026" first appears in §43.2, line 13621) or what "M1" means in months. I had to read §43.2–§43.6
(13615–13725) to write them. Part I has no "first six months" paragraph.

### 3.2 What confused me, or contradicted later parts

| # | Kind | Part I text (line) | Later text (line) | Problem |
|---|---|---|---|---|
| R1 | Contradiction | 661–662 "defended by 22 audits, 10 foils and 5 negative controls" | §28.6 lists F-01…F-12 (10231–10232: F-11 and F-12 "new, C-B3-03"); BD-0135 "foils F-01…F-12" (14198) | 12 foils, not 10. The count went stale when C-B3-03 added F-11 and F-12 |
| R2 | Contradiction | NS-1, 879 "The foil audit (F-01, F-04, F-05, F-07–F-10) runs before any campaign" | 10245 "`eval.audit-task` runs F-01, F-04, F-05, F-07, F-08, F-09, F-10, F-11 and F-12" | NS-1 leaves out the two terminal-value foils, which are the ones that matter for a ten-year run |
| R3 | Ambiguous acceptance test | NS-1 TARGET, 886 "No foil ranks above F-02." | 10224 "F-03 \| Omniscient planner with evaluation-only access \| The value ceiling" | F-03 is a foil and by design ranks above F-02, so the TARGET cannot pass as written. It should name the adversarial foils (F-01, F-04, F-05, F-07–F-12) |
| R4 | Two forms of one gate | NS-1, 887 "≥ 10³ simulated years per hour… (`GATE-GYM-5`)"; same in §40 at 13084 | §27.17, 10014 "TARGET 129.6 core-seconds per simulated year, translated from the original…" | The forms are arithmetically equivalent, but the gate register and the owning section state different pass criteria. Pick one (the core-seconds form matches ID-44) |
| R5 | Mislabelled lane | — (affects "what the first 6 months produce") | §43.6 lists "Synthetic coverage gate" and "Interlocking policy matrix R0–R1" under "Deliverables, parallel lanes" (13708–13709); yet GATE-GEN-COVERAGE and GATE-AUTH-MATRIX are M1 exit gates (§43.3 table; BD-0176 depends on 0125 and 0160) | A "parallel lane" that blocks the milestone exit is not parallel. A planner would schedule it wrongly |
| R6 | Undefined in Part I | 236 "Standing delegation covers only EC-2 and an approved EC-4 subset, at R4 or above"; 737 "standing EC-3 release without OD-03" | EC-0…EC-6 are defined at 10550–10556; rungs R0–R5 at §29.8 | Part I uses EC-2/3/4 and R0–R5 as if known. Only EC-5 and R3 get a gloss. A one-line table in §0.4 would fix it |
| R7 | Term collision | BET-1 728 "CP as amended by C-B4-01"; BET-2 729 "CP amended" | Glossary 14423 "Control point (CP)"; App. B.1 14629 "'CP' is confirmed-provisional" | Part I uses CP without defining it, and the glossary defines a different CP. §0.3 (which owns ID collisions) does not list it |
| R8 | Jargon in the reading guide | 255 "Cost refutes only the task tier, about 44–107 s per 10⁷ events, and not the fiber tier at about 2.7–6.9 s per 10⁷ children" | Explained only at 3854 and 3868–3873 | One of the fourteen "most important sentences" cannot be parsed without §15.2. "Task tier" and "fiber tier" are never glossed |
| R9 | Reading path skips Part I | 282: an implementing AI agent reads "§0.1–§0.3, §0.7; Part II (§6–§10)" first | — | The implementer's path never sends an agent through Part I (bets, goals, non-goals), so it misses ANTI-05, NONGOAL-01 and the bets that justify gates it must build |
| R10 | Unexplained number | NS-4, 946 "if T is not congested, S1 alone is worth $29.9M" | 8868 "the same siding is worth +$5.1M, +$18.4M or +$29.9M depending on the terminal state" | Part I gives +$5.1M (network) and +$18.4M (segment-local) at 537, then a third value with no derivation in either place. It reads as a typo until §25 |
| R11 | Unit switch | §1.3(a) 509–521 works per day; NS-10 1059 "a break-even near $76,600 per round trip" | 7707 same | Correct, because X is one round trip a day, but the switch is unflagged |
| R12 | Stale ID range | Header 18 and 390: "INTEGRATION_DECISIONS.md (ID-1…ID-49" | App. K 15761 "ID-1…ID-53"; ID-50…ID-53 are used at 819, 12161, 13268, 13405 | The header understates the binding ruling set. ID-52 also bundles two unrelated rulings (the Trip Plan package split and the FRA limbo-cap reading, 15761), so "ID-52" in BD-0094 (14157) and in BD-0095 (14158) means different things |
| R13 | Not in Part I | "four clocks" (597, 619, 645, 793, 841) | Named only in §6.3 (1109) | Used five times in Part I and never named there |
| R14 | Calendar overlap | Status 21–22 "first checkable outputs are due in Week 0… and in M0 (months 0–3)" | 13625 Week 0 "before month 0", window 2026-11-27 → 2026-12-31; M0 2026-12-01 → 2027-02-28; 13660 "Week 0 can overlap M0 in December" | "Before month 0" and "overlaps M0" both appear. §40.3.2 is headed "Week 0 and week 1 (to 2027-01-31)", a third reading |

Part I's arithmetic checks out. §1.3(a): 41.75 × $1,500 = $62,625; +$14,000 = $76,625; $25,000 − $76,625 =
−$51,625. §1.3(b): 52.5/90 = 58.3%. §1.3(c): 16.7 cars × $1,000 × 12 ≈ $200k. §1.3(d): 26.4 − 5.1 + 3.5 = 24.8 and
26.4 − 5.1 = 21.3. §1.4 item 6: 2,000 × 10⁵ × 365 = 7.3 × 10¹⁰. BET-2's thresholds match §15.17's M1 floor (4663–4664).

## 4. The ten most valuable fixes, ranked

Ranked by how many implementers each fix unblocks, times how likely the problem is to cause wrong work rather than
a question.

1. **Extend `plan-check` to check verification wiring, then fix what it finds.** Add two rules to §44.4 and BD-0003.
   (a) Every PO that a test bead proves has its verification method's inputs (crates, fixtures, gates) produced by
   an ancestor bead. (b) Every gate in a WP's "Gates closed" cell is filed by a gate bead in that WP, or the cell
   says "closed in WP-nn" (as WP-19's already does).
   Known violations:
   - BD-0162: PO-INF-3 needs WP-42; PO-INF-2 needs WP-17; PO-INF-4 needs WP-29; PO-INF-8 needs WP-44/56.
   - GATE-INF-RULES (3284) needs PO-INF-1/-10, which BD-0220 proves at M2.
   - BD-0101: PO-YARD-2 needs the WP-22 kernel (5543).
   - BD-0148: PO-FA-4 needs the FA validator (WP-41); PO-FA-7 needs WP-25.
   - WP-17 lists GATE-REG-1/-2, which BD-0208 files in WP-40, and the HOS part of GATE-REG-3 depends on WP-20.
   Also commit the checker to the repository (13982 keeps it "in the session scratchpad"), and regenerate
   `_ID_INDEX.md` (14364–14367 report PO-SRC-10…12, PO-NET-17…18 and PO-NET-16 missing from it).
2. **Bring the binding rulings into the plan.** Add an appendix register of ID-1…ID-53 with one line per ruling and
   the sections it binds. The plan cites them 550 times and defines none. Split ID-52, which today means both the
   Trip Plan package split (12183) and the FRA limbo reading (13499). Fix the header range "ID-1…ID-49" (18, 390).
   Inline the external rules that gates depend on: B1 AN-008 (speed flags), B1 T-002 (the point audit), robotics
   INV-QUAL-01…04 (10323), the OR-walk factor structure from mining PO-PUSH-10 (8328) and the ID-28 HOS mapping
   (9339).
3. **Define every type a data model names.** Add a lint: every identifier used as a type in a Rust block must be
   defined in the plan or in a named registry with its schema. The sampled items alone found about 30 gaps:
   - Hump: `YardState`, `TrackRole`, `CutId`, `ServiceRun`, …
   - Fieldbook: `AxisLevel`, `NonIdReason`, `LawRef`
   - Roadbed: `BorderKind`, `MatchQuality`, …
   - Arena: `QualificationProgramRef`, `StudyType`, `DispositionCounts`, …
   - Paymaster: `AccountFamily`, `ResolutionReason`, `PolicySet`, …
   Close open enums, such as `TypedEvent`'s "// … one variant per owner event family" (8115). Fix type-name
   collisions such as `EvidenceColour` at 5345 against 1305–1310.
4. **Make §40 the generated or diff-checked view of the section gate tables.** §40 says it is "the single register"
   (12832), but its text differs from the owning sections for GATE-NET-BORDER (2919 vs 12988; different pass
   criteria and fallbacks), GATE-ARENA-3 (10495 vs 13082) and GATE-GYM-5 (10014 vs 13084 and NS-1 at 887). Make a
   CI diff fail on any divergence.
5. **State the missing numbers before M1 opens.** §40.1 forbids changing a denominator after results are seen, so
   these must be fixed in advance:
   - PT ambiguity rule and search radius (2704);
   - the "terminal" area (2918);
   - the NARN↔ATTRAPI match tolerance and review sample size (2919);
   - PO-YARD-5's compared quantity, c and margin (4612, 5546);
   - the "steady window" (5544);
   - the PO-INF-8 mixture model (3017).
   For M3, before WP-47 is split: the default decision test (10324, 10437), GATE-ARENA-1's gain, cluster law and
   budget (10493), and criteria for ARH-07/08/10/16/17 and "paired noise" (10209).
6. **Write the missing input contracts and source schemas.**
   (a) Paymaster: the `UsageEvent` → priced `TypedEvent` → `CashMoved` contract, covering rate tables, payment
   timing and write-off ownership. Resolve 6692 against 8101, and `Fuel` keyed by loco at 4710 against train at 8108.
   Supply the posting-family map's content.
   (b) Roadbed and Rule Book: ATTRAPI field names, CRS and feature ID (15557, 2456); the NTAD milepost, bridge and
   yard layers in BD-0032's parser scope (14090); per-state reference sources for the IL, NC and WA PT audit; and
   `SourceEntry` rows for the US Code, 77 FR 12408, Transport Canada's Duty and Rest Rules and Mexico's LFT, which
   BD-0087 requires (14150).
7. **Purge stale round-0 text, and lint for it.**
   - §15.3 (3927) and §16.4 (5052–5055) still present the ID-52 package split as "proposed, pending the operator's
     ruling", with `solve` "behind a feature".
   - PO-MONEY-1 (5195) and PO-MONEY-2 (10210) were renamed PO-ECON-1/-2.
   - T-YC-10 (3284) vs T-NET-10 (12989).
   - The glossary limbo reading (14470) contradicts the ID-52 default.
   - §11.7's pointer to "§13.6" (2241) should be §13.10.
   - "yard-throat conflicts are route locks (§17.7)" (4167) points at nothing.
   Use the App. B.5 crosswalk as a deny-list: an old ID may appear only inside a "was" note.
8. **Repair Part I so a cold reader can trust it.**
   - Change "10 foils" to 12 (661).
   - Add F-11 and F-12 to NS-1's foil audit (879).
   - Rewrite "No foil ranks above F-02" (886) to name the adversarial foils, because F-03 is the oracle ceiling.
   - Add a five-line EC-0…EC-6 and R0–R5 table to §0.4.
   - Define CP, and resolve its collision with "Control point (CP)" at 14423.
   - Gloss "task tier" and "fiber tier" (255).
   - Add a "first six months" paragraph with the calendar (month 0 = December 2026; 13621) and the M0/M1 demos.
   - Route the implementing-agent reading path (282) through §2 and §4.
9. **Put the "why" where each unattacked decision is made.**
   - §11.6: why stores are physically separate rather than row-tagged. Move the argument from 2872.
   - §23.5.1: why a subprocess. Name the nightly toolchain and one writer per book (8082, 8447), and say that
     A-FA-1's 0.5 s/post is unmeasured.
   - §27.12: why Python stays out of process.
   - §35.1: one paragraph on the decomposition principle and how LOC caps were set, instead of "implements spine §8".
   - §31.4: why one asupersync package id per binary, which today rests only on E041.
10. **Fix scope and ownership labels in delivery.**
    - §43.6 lists GATE-GEN-COVERAGE and the Interlocking matrix under "parallel lanes" (13708–13709), yet both are
      M1 exit gates (BD-0176).
    - WP-47 lists TASK-REGIONAL-E2E (13920) with no bead.
    - The metric engine has tests (BD-0148: PO-FA-8/-9) but no implementing bead.
    - The NARN–ATTRAPI census has two owners in different milestones (2716 with BD-0077/0079 at M1; BD-0237 at
      M2–M3).
    - The bead list for Hump omits assembly, air test and interchange delivery, which phase 5 includes (3957 vs
      14163).
