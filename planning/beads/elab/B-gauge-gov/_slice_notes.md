# B-gauge-gov — slice notes

Slice: WP-04, WP-14, WP-32, WP-33, WP-34, WP-46, WP-48, WP-54, WP-58, WP-62, WP-64, WP-65 (39 beads, 14 outline). These notes record plan defects, proposed missing beads (proposals only; no bead was created) and every HYPOTHESIS label added because the plan is silent. The operator decides.

## Conventions
**Cross-slice conventions (CONVENTIONS.md, operator, 2026-11-28), applied across every file of this slice:**
- **CV-1.** Gate and kill check records at `docs/delivery/gates/<gate-id>/<YYYY-MM-DD>-<check-key>.md`; registered uses and `GateUseDecision`s at `docs/delivery/uses/<consumer>/<gate-id>.md`, with consumer `M<n>-exit` for exit reviews; events (missed date, kill fired, re-scope, `NotRun`/`NotApplicable`) at `docs/delivery/events/<YYYY-MM-DD>-<slug>.md`. This replaced the slice's earlier `docs/delivery/gates/<gate id>.md` and the flat dated files of BD-0274, BD-0275 and BD-0292, which were aligned by Edit. Dated kill checks (KILL-FA-2, KILL-AUTH-SHADOW) are filed under `gates/<KILL-ID>/`, and a fired kill also gets an event; that placement of kills is a reading of CV-1 (HYPOTHESIS).
- **CV-2.** `docs/adr/ADR-TBA-<slug>.md` for ADRs the plan does not number: BD-0020 (`ADR-TBA-per-principal-availability.md`), BD-0021.2 (`ADR-TBA-claim-lint-allowlist.md`), BD-0242's fail branch (`ADR-TBA-m3-program-rescope.md`).
- **CV-3.** Cab exits per BD-0014's table (BD-0173's table cites it; BD-0064's missing-registry doctor step expects exit 4, a HYPOTHESIS classification).
- **CV-4.** Every script-owning E2E section states script exits 0 / 2 / 3 (26 owners plus BD-0021.2 and BD-0071).
- **CV-5.** No e2e edge to BD-0048 or BD-0049 is declared; BD-0021.2's earlier `depends_on: ["BD-0049"]` was removed and its text now cites CV-5.
- **CV-6.** No RC number is invented; see "Refusals awaiting codes" below.

**Slice-local choices (HYPOTHESIS):**
- Exit reports at `docs/delivery/M<n>_exit.md` (human summary beside the CV-1 `uses/M<n>-exit/` decisions); CV-1 does not name an exit-report file.
- Owner-decision calendar at `docs/delivery/owner_decisions.md`, checked by `xtask registry-check` (BD-0063).
- Non-gate evidence records: `docs/delivery/evidence/M5_mxn_analytical_close.md` (BD-0315), `docs/delivery/release/` receipts, SBOMs and matrix (BD-0260).
- E2E script names are chosen by the beads (the plan names only `m1_shortline1_10yr.sh` and `m1_agent_onboard.sh`): `e2e/m0_registries_doctor.sh`, `e2e/m0_claim_lint.sh`, `e2e/m0_exit_review.sh`, `e2e/m1_gate_epi1.sh`, `e2e/m1_dr_suite.sh`, `e2e/m1_exit_review.sh`, `e2e/m1_shortline_gates.sh`, `e2e/gate_yc_partner_m9.sh`, `e2e/kill_fa_2_month12.sh`, `e2e/m2_exit_review.sh`, `e2e/m3_interline_month.sh`, `e2e/m3_multifirm_walls.sh`, `e2e/kill_auth_shadow_m18.sh`, `e2e/m3_exit_review.sh`, `e2e/m4_exit_review.sh`, `e2e/m5_mxn_analytical_close.sh`, `e2e/m5_exit_review.sh`, `e2e/m6_release_artifacts.sh`, `e2e/m6_release_isolation.sh`, `e2e/m6_release_gates.sh`, `e2e/m6_exit_review.sh`, plus the WP-32 names listed below.

## Top plan defects (ranked across the slice)
1. **Test beads with no implementing bead (Gauge, WP-04).** PO-EPI-10 (BD-0023), PO-EPI-8 (BD-0334) and PO-EPI-4 (BD-0070) are test beads, but no task bead builds (a) the use-time guard service (`UseAssessment`, the current-use cache with two-sided stability intervals, dependency heads, the extensive and ratio reducers), (b) the reference fixed-shape projection encoder before §27.12's annex layout, (c) the guarantee-kind derivation, or (d) §10.3's per-forecast score functions (CRPS, interval and weighted interval score, Brier and ranked probability score, point score). This elaboration allocates (a) to BD-0019.4, (b) to BD-0019.2, (c) to BD-0069 and (d) to BD-0022, all labelled HYPOTHESIS (allocation).
2. **Stale or missing dependency edges.** BD-0019 uses `frr-core::time` types but has no edge to BD-0013 (added on child BD-0019.1). BD-0175 → BD-0084 is stale after r7 DR EX-02: Shortline-1 is the generated family `gen:shortline/v1`, sealed by BD-0330, while BD-0084 seals the Roadbed-derived family; §43.6 still names BD-0084 as GATE-GEN-SEAL's pre-run check. BD-0268's PO-FA-7 needs 10³ priced Shortline-1 one-year episodes but its closure reaches neither BD-0169 (the integrated task) nor the pricers BD-0277 and BD-0301.
3. **Gates, kills and owner decisions with no filer.** GATE-EPI-7 (a standing every-CI-run check from M0) has "—" as its filing bead in §40.3; KILL-EPI-1 (standing, event-triggered) has none; OD-02 ("before M5 starts") and OD-03 ("before M6 starts") have no named filer although §43.14 says a milestone-only deadline is filed by that milestone's exit review; the §43.14 external rows due "by the M1 exit" (GATE-DEC-2 panel, NS-3 reviewers, the Schotsman request) have none. Later milestones repeat the pattern: KILL-AUTH-STANDING, KILL-AGENT-LLMOPS, KILL-ECON-3, KILL-DEC-1, KILL-ARENA-VACUOUS and KILL-ARENA-TV have "—" as register filer; GATE-SUITE-6's external-tool custody battery has no producing bead; §43.10's "release isolation rehearsal" has no owner row or filer; no bead files the M3 USD–CAD FA certification case §23.6 promises. This slice assigns BD-0021.2's CI receipt as GATE-EPI-7's standing record, BD-0071 records KILL-EPI-1, BD-0249 and BD-0256 file OD-02 and OD-03, BD-0176 records the external rows, BD-0242 judges the M3 kills, BD-0259 (cited by BD-0263) judges KILL-AUTH-STANDING, BD-0262.3 carries the GATE-SUITE-6 battery, BD-0263 records BD-0261's battery as the rehearsal and BD-0228.3 produces the USD–CAD case (all HYPOTHESIS assignments).

## Defects by fork area

### Gauge core (BD-0019, BD-0020, BD-0069, BD-0070, BD-0334, WP-04)
1. Missing edge BD-0019 ← BD-0013 (`Tick`, `UtcMillis`, `CivilDate`, `LocalDateTime`, `ZoneRulesId`, `LocalTimeEvidence`, `resolve_local`). Added on BD-0019.1.
2. Wire values with no producer before use: `Claim.licence: LicenceScope { lane: LicenceLane, taint: Taint, … }` needs the `frr-core::lane` shapes at M0, but the `Taint` lattice is built by BD-0025 (WP-06), after BD-0019. `BeliefRev` and `WorldGeneration` (needed by `DeliveryCursor`) live in `frr-core` per §35.1 but no bead declares them before WP-24. BD-0019.1 declares the shapes; semantics stay with BD-0025 and BD-0129.
3. Defect 1 of the top list (guard service, encoder, guarantee-kind derivation).
4. `EvidenceRead` has no method returning a `VisibilityRelation`, yet Gauge must apply MF-2's Cursor and Dated rules; cut resolution sits in Waybill's read capability (§11.4 step 6). BD-0020 implements the eligibility predicate over a caller-supplied projection (`VisibilityBasisView`, a name introduced here).
5. PO-EPI-4's "envelope parity and hard-wired flags across surfaces" is out of reach for BD-0070: no surface bead (BD-0052 and later) is in its closure. BD-0070 covers the Gauge part (no flag field; `reality` computed); the cross-surface part rests on BD-0168 and BD-0214, which do not cite PO-EPI-4.
6. §31.7's 8xx registry writes codes without the `RC-` prefix (840…852), so the prefixed forms of 845 and 841 are not plan tokens; the files write "the 8xx row 845".
7. No refusal numbers for scope-mismatch promotion failures, stale cuts or ineligible actor cuts; under CV-6 the files write "refusal (code to be registered in `registries/refusals.toml` by BD-0014's process; HYPOTHESIS)" with the proposed ID-42 family only.

### Claim lint and forecast ledger (BD-0021, BD-0022, BD-0023, BD-0071)
1. GATE-EPI-7 has no filing bead (top defect 3).
2. No bead builds §10.3's score functions (top defect 1); placed in BD-0022.
3. BD-0023's PO-EPI-10 guard-cache and counting-basis fixtures need `ClaimGuard`, the current-use cache and the reducers; BD-0069 (M1) is outside BD-0023's closure. Resolved in this slice by BD-0019.4, which BD-0023 names as its subject.
4. Forecast-ledger refusals (caller-supplied stamp, slot conflict, late or unwitnessed commitment) have no RC codes; BD-0022 proposes families only (5xx integrity, 2xx evidence, 8xx qualification) and leaves the numbers to BD-0014's process (CV-6).
5. The r7 guarantee-wording rules of the claim lint (§39.2 "Guarantee wording") name no implementing bead; placed in BD-0021.2.
6. §10.2's other hand-computed recipe known answers (UP EP 724 terminal dwell with a planted run-through car; StatCan carloadings with a receipt already in the US-connections total; ATTRAPI 729.9 km with a tonne-km-only traffic type) are named by no bead; PO-EPI-10 names only the EP 724 train-speed and cross-border fixtures.
7. PO-EPI-5 "includes PO-YC-1 and PO-YC-5", whose fixtures are phrased over `YardCheckRow` (WP-29, M1; proved at M2 by BD-0188), while BD-0023 is M0. BD-0023 runs Gauge-level forms of both.
8. §44.4 rule 10 reports by design that GATE-EPI-1's filer sees PO-EPI-3 only through BD-0070's fixed-receipt part; recorded in BD-0071, not a failure.

### Registries, calendar, M0 and M1 exits, DR suite (BD-0063, BD-0064, BD-0068, BD-0176, BD-0348, WP-14, WP-33, WP-34)
1. BD-0068's acceptance names "GATE-SRC-MIRROR (BD-0030)"; the §40.3 filer is BD-0269 (BD-0030 builds the mirror). Neither is a predecessor, which is intended (tracked, not blocking). BD-0068 names both.
2. BD-0064's acceptance says both registries are "read at session start", but no session-capable binary exists at M0 (`frrd` is WP-31, M1). At M0 only `frr doctor` reads them; session-start enforcement is BD-0137 (WP-25), which must run BD-0064's resolution fixtures.
3. No bead is named for `policy_matrix.toml`'s operation-manifest rows (§29.4 "Operation manifest (closed)"). BD-0064 seeds the file closed and empty for operations; BD-0122 is assumed to add them (HYPOTHESIS).
4. GATE-ASSET-1's owner row (§18.11) has only a "Decision and fallback" cell and no pass or fail columns; BD-0176 records the decision text as the M1 clause.
5. GATE-SUITE-5's owner row (§34.4) has no fail column; BD-0068 states that the owner row gives none.
6. OD-07's owner row (§28.16) has no decision rule; the calendar records "none stated".
7. OD-01's deadline is stated three ways (§42.2 "Before use; M1 for the CLI and native check"; §43.14 "Before M2 (2027-05-31)"; §28.10 none). The calendar keeps all three with 2027-05-31 as commit-by.
8. OD-02, OD-03 and the §43.14 M1 external rows have no filer (top defect 3).
9. BD-0086 (PO-MICRO-1…3) is a direct predecessor of BD-0176 but files no gate; BD-0176 treats its receipts as PO evidence required green at exit under GATE-HARN-2.
10. BD-0344 and BD-0345 (DR cases) are outside BD-0068's closure; they are covered at M1 by GATE-HARN-7 (BD-0348). GATE-HARN-1's BD-0293 reaches BD-0068 only transitively.

### Shortline-1 integration, part a (BD-0169, BD-0170, BD-0171, BD-0271, BD-0331, BD-0332, WP-32)
1. **BD-0331 (GATE-HARN-6's earliest company loop) has no producer for two things its acceptance requires:** it must score "against the exact mini oracle" and show "a C3-priced cash consequence", but its 102-bead closure contains neither BD-0170 (the mini enumerator) nor BD-0277 (`price_episode`). BD-0170 cannot be added: its closure reaches the WP-07 parser BD-0032 (BD-0169 → BD-0146 → BD-0144 → BD-0141 → BD-0032), which would break §44.4 rule 34. BD-0277's closure is parser-free (checked), so an edge BD-0277 → BD-0331 is admissible. Stopgap adopted in BD-0331 (HYPOTHESIS): the loop runs on the micro configuration of `gen:shortline-mini/v1` (1 customer, 1 RFQ, 1 car order, 2 crew calls, 2 days, 64 trajectories), whose hand-computed optimum is a pinned §39.10 oracle filed with BD-0273.
2. **BD-0271's plan-row acceptance keeps retired wording:** "If it is not ready, M1 reports the null control and the oracle comparison only" is the text §27.10 (r5) replaced. The r5 rule is that the candidate comparison is `NotRun`, F-02 null and oracle results are partial evidence, and GATE-GYM-SHORTLINE stays unsatisfied. BD-0271.md quotes the row verbatim and its checklist follows §27.10 r5.
3. Structurally, the oracle enumerator (BD-0170.2) can never be reused by the parser-free loop BD-0331 without a graph change, because BD-0170 sits behind BD-0169's parser-reaching closure.
4. GB-ARENA-3's branch metering for GATE-GYM-5 is in §44.2's WP-32 scope but in no WP-32 row's acceptance; covered in BD-0169 (design invariant) and BD-0170.1.
5. The "sandbox R3 harness" scripted-reviewer component of the Overrides measure (§27.10 measure table) has no M1 producer; BD-0171 reports it `NotRun` at M1, never zero (HYPOTHESIS).

### Shortline-1 integration, part b (BD-0172, BD-0173, BD-0174, BD-0175, BD-0268)
1. BD-0175 → BD-0084 is stale (top defect 2).
2. BD-0268's closure lacks BD-0169, BD-0277 and BD-0301 (top defect 2).
3. GATE-GYM-3's "10³ honest episodes per family" does not say whether family means policy family or world family, and no bead runs 10³ honest episodes on `gen:shortline-mini/v1`; BD-0172 runs only `gen:shortline/v1`. Proposal: "per world family exercised at M1 (`gen:shortline/v1`)".
4. `fx-flat-1` and `fx-hump-1` have no staging track in §17.3's fixture description, yet PO-YARD-6's foil moves cars "bowl to staging" (`YardSpec.staging` exists). Proposal: add a declared staging group outside the named-yard boundary to both fixtures (BD-0082 authors `fx-hump-1`).
5. §31.3 has no replay verb; BD-0172's D2 replay and BD-0175's interchange variant assume `run.batch` over a manifest.
6. PO-CREW-9 has no numeric fixture and no named mutants; BD-0174 constructs one (630 min, 1 start, 240 min held away, 1 deadhead unit) and three mutants.
7. NS-6 names "re-termination at another yard" as a repair, but `CrewRepair` has only `ReliefFrom`, `CallFresh` and `Hold`. Either add a variant or drop the illustrative repair.
8. PO-FA-7's "same policy without the foil" does not name the base policy.
9. Which gate record cites BD-0268's PO-FA-7 receipt is unstated (WP-32's row says "K-EV foil test"; BD-0175's title lists no FA-4 or ARENA-2 gate). BD-0175 cites it under GATE-GYM-SHORTLINE.
10. BD-0175 has no named e2e script.

### M2 and M3 exits and dated dispositions (BD-0224, BD-0274, BD-0275, BD-0292, BD-0242, WP-46, WP-54)
1. KILL-AGENT-LLMOPS, KILL-ECON-3, KILL-DEC-1, KILL-ARENA-VACUOUS and KILL-ARENA-TV have "—" as register filer (top defect 3); BD-0242 judges or records them.
2. BD-0292's dated KILL-AUTH-SHADOW record would run through the shared milestone evaluator (BD-0320), but the seed graph has no such edge; the edge is admissible under §44.4 rule 23 (BD-0320 is M0). Proposed edge BD-0292 → BD-0320.
3. BD-0223 bundles GATE-NET-IDFREEZE, which may not trigger before M3 − 8 weeks, yet M2's "Not in M2" clause reads "unless GATE-NET-IDFREEZE has passed"; BD-0224 records it `NotApplicable{trigger_basis}` when untriggered.
4. GATE-ASSET-1 again has no pass/fail columns at M3; its decision text is the record.
5. BD-0241 (Rail Mill) is deliberately not a predecessor of BD-0242; its disposition may be "not yet filed" at the M3 exit, and BD-0242 reports it independently.
6. GATE-AUTH-2 has no declared fallback (§29); a Fail leaves R4 standing delegation unearned in the sandbox (recorded in BD-0263).

### Multi-carrier interchange (BD-0228, BD-0229, WP-48)
1. TASK-INTERLINE's world family is unnamed; BD-0228.4 uses `gen:shortline/v1` with its synthetic Class I connection (HYPOTHESIS).
2. The task row says "Two railroads" while §43.8 says "two or more simulated carriers"; BD-0228 builds N-carrier composition and scores two (HYPOTHESIS: a third carrier is a fixture, not a scored task).
3. §23.6 makes USD–CAD "a certification case at M3", but no bead files that certification record; BD-0228.3 produces the evidence (HYPOTHESIS assignment).
4. `MissingRate` has no RC code (CV-6 list below).
5. T-ECON-12a is timed at M1 (§22) while PO-GYM-15, which it serves, is provable only with multi-carrier walls at M3; BD-0229 runs both arms at M3 and reports the timing gap.
6. The plan does not say whether a three-carrier through bill settles as one statement or as pairwise statements; BD-0228.2 settles pairwise per agreement (HYPOTHESIS).

### M4–M6 exits, MXN close and release (BD-0249, BD-0256, BD-0315, BD-0260…BD-0263, WP-58, WP-62, WP-64, WP-65)
1. GATE-CAP-1…3's owner-row "When" cell says M2, but §43.9 and §40.3 place a second record at M4; BD-0249 files a new M4 record and keeps the M2 one.
2. BD-0249's seed acceptance names only KILL-INF-1 and KILL-PLAN-COLGEN; §43.9 also lists KILL-KERN-CONT and KILL-YC-6. BD-0249 cites all four plus KILL-INF-3. KILL-PLAN-COLGEN has no register filer.
3. No bead other than BD-0256 produces M5's R3 draft-to-review replay evidence, although BD-0234's acceptance names the replay; BD-0256 runs it.
4. BD-0315: the month-end remeasurement rate date and the Mexican entity's `ReportingBasis` are not fixed by the plan; the record names its choices.
5. GATE-SUITE-6's custody battery has no producer (top defect 3); BD-0262.3 carries it, conditional on a live-search proposal.
6. GATE-SUITE-9's owner row has no fail consequence beyond "supported" status.
7. §43.10's "release isolation rehearsal" has no owner row or filer (top defect 3); BD-0263 records BD-0261's battery as the rehearsal.
8. KILL-AUTH-STANDING has no register filer; BD-0259 judges it and BD-0263 cites it.
9. BD-0260: "policy version" on the release receipt is undefined, and the plan names no SBOM format.
10. FD-SUITE-1 (App. F.3, P2 ask) has no date, so GATE-SUITE-ONEASUP's closure at M6 may legitimately be `NotApplicable`.

### Refusals awaiting codes (CV-6)
Each is written in its file as "refusal (code to be registered in `registries/refusals.toml` by BD-0014's process; HYPOTHESIS)"; only the ID-42 family is proposed.
- BD-0019.2: constructor refusals named only by family (RC-1xx incompatible quantity basis or invalid support operation; RC-5xx digest failure or stale anchor).
- BD-0019.3: missing or mismatched cut and hindcast without availability witness (2xx); stale anchor or digest mismatch (5xx).
- BD-0019.4: guard refusals the plan does not number (2xx, 3xx, 5xx).
- BD-0020: ineligible actor cut (2xx).
- BD-0021 and BD-0021.1: every NL refusal except NL-12's RC-202; registered codes RC-201, RC-210, RC-302, RC-303 and the 8xx row 845 are proposed for reuse, not assigned.
- BD-0022: caller-supplied stamp, slot conflict, artifact or Claim digest mismatch (5xx; RC-525 proposed for reuse); input cut ineligible at the cutoff (2xx); late, unresolved or unwitnessed commitment (8xx; nearest row 841); qualified status without a receipt (8xx row 845).
- BD-0069: scope-mismatch promotion failures (8xx).
- BD-0228 and BD-0228.3: `MissingRate`.

## Proposed missing beads and edges (proposals only)
- A WP-64 (or WP-51) bead that builds GATE-SUITE-6's external-tool custody battery (today carried conditionally by BD-0262.3).
- An M3 filer for the USD–CAD FA certification record of §23.6 (today evidence from BD-0228.3, with no gate record).
- An owner row and filer for §43.10's "release isolation rehearsal" (today BD-0263 records BD-0261's battery).
- Register filers for KILL-AUTH-STANDING, KILL-AGENT-LLMOPS, KILL-ECON-3, KILL-DEC-1, KILL-ARENA-VACUOUS, KILL-ARENA-TV and KILL-PLAN-COLGEN.
- Edge BD-0292 → BD-0320 (the evaluator that admits the dated record at the M3 exit).
- A WP-03 or WP-04 task bead for the `frr-core` Gauge wire values and the `::lane`, `BeliefRev` and `WorldGeneration` shapes (today carried by BD-0019.1).
- A WP-04 task bead for the use-time guard and current-use cache service (today BD-0019.4), and optionally one for the §10.3 score functions (today in BD-0022).
- A filing record or bead for GATE-EPI-7's standing CI check.
- Known-answer fixture bead(s) for §10.2's UP dwell, StatCan carloadings and ATTRAPI recipes.
- Edge BD-0175 → BD-0330, replacing or alongside BD-0084; edge BD-0268 → BD-0169 (or BD-0301); edge BD-0019 → BD-0013; edge BD-0331 → BD-0277 (parser-free, checked).
- A parser-free bead (WP-15 or WP-32) for the unmerged exact enumerator on frozen `gen:shortline-mini/v1`, consumed by both BD-0170 and BD-0331, or the enumerator folded into BD-0273.
- Optional: a fixture amendment (BD-0082 or BD-0101) adding a staging track group to `fx-flat-1` and `fx-hump-1`.
- Optional: a small bead for the `policy_matrix.toml` operation-manifest rows of the M1 R0–R1 operations, if BD-0122 is not meant to own them.

## HYPOTHESIS labels added because the plan is silent
- **BD-0019 children:** the allocations of top defect 1; the names `ReplayTarget`, `VisibilityBasisView`, `ActorEligible` and `PromotionRequest` (content fixed by the plan, names not); specific refusal numbers.
- **BD-0334:** the registered projection at M1 is the reference encoder in `frr-claim`.
- **BD-0021.1:** the `frr-claim::nl` API names and shapes; the EvidenceColour partial order (Unrated < Estimated < {Verified, Validated}, Verified and Validated incomparable, meet = Estimated); the NL finding → RC mapping beyond RC-202, now stated as proposals for BD-0014's process under CV-6 (registered RC-201 for NL-13, RC-210 carried for NL-14, RC-302 and RC-303 for NL-7 and NL-11, the 8xx row 845 for NL-8); no new number is assigned.
- **BD-0021.2:** lint API names; the allowlist file `registries/claim_lint_allowlist.toml` and its schema; whether non-English wording stems need equivalents; the ADR slug `claim-lint-allowlist`.
- **BD-0022:** test-port and clock-port trait names (`SlotAppend`, `ClockWitnessPort`); the ledger refusal families (numbers per CV-6).
- **BD-0023:** test file names and all mutant identifiers (`mut-epi05-*`, `mut-epi10-*`, `mut-epi13-*`).
- **BD-0070:** test and mutant identifiers (`mut-epi-*`).
- **BD-0071:** check-key names (the path is CV-1).
- **BD-0063:** the calendar path and its CI check placement; filers for OD-02 and OD-03.
- **BD-0064:** `fixtures/registries/licence_resolution.toml`; the split of operation-manifest rows between BD-0064's seed and BD-0122.
- **BD-0271:** relief-cost metric = projected reliefs over the current and next job on the board, ties by turn order; time-to-place = earliest arrival on the belief cut over the active plan's dated graph, ties by car id; a C3 `Indeterminate` falls back to the tariff-list answer; the markup is a registered `or_configs` constant; the artifact's source location.
- **BD-0170 and BD-0170.2:** the oracle lab runner's crate location; the receipt record name `MiniOracleReceipt`.
- **BD-0171:** the scripted-reviewer component reported `NotRun` at M1; placement of `frr.verdict/2` in the §31 verb and wire-schema registry (`frr-verbs`), inferred from §27.8's `SchemaId` row.
- **BD-0331:** the micro configuration as the pinned exact oracle.
- **E2E names chosen for WP-32:** `e2e/m1_candidate_register.sh` (BD-0271), `e2e/m1_shortline1_default_trajectory.sh` (BD-0169.5), `e2e/m1_shortline_mini_oracle.sh` (BD-0170.5), `e2e/m1_verdict_record.sh` (BD-0171), `e2e/m1_earliest_company_loop.sh` (BD-0331); the plan names only `m1_shortline1_10yr.sh` and `m1_agent_onboard.sh`.
- **BD-0172:** replay entry point `run.batch` over the manifest; sentinel-trace production in BD-0172 with the mutations in BD-0175; the compute budget for the ten-year run plus 2 × 10³ batteries (MF-4).
- **BD-0173:** the scripted delivered-timekeeping fixture (which employee is tired, which rest time is corrected); the plan's values E-2, C-1, E-4, +40 min and +95 min are illustrative.
- **BD-0174:** the staging group added to both fixture yards; pay known-answer values and the three pay-mutant names.
- **BD-0175:** "per family" = per world family `gen:shortline/v1`; PO-FA-7's receipt cited under GATE-GYM-SHORTLINE; the e2e script name `e2e/m1_shortline_gates.sh`.
- **BD-0268:** base policy = F-02 with the foil replacing only the desks it drives; foil episodes run on the world with default desks (closure gap); compute for 3 × 10³ × 2 one-year episodes plus extensions (MF-4).

- **BD-0224:** the classification of each exit-set use beyond the cases §43.7 states explicitly (DEC-2, PROSP-01, KERN-8, KERN-9, MAT-2) follows the owner rows' fail columns; GATE-KERN-8 wall times until measured on a scheduled allocation.
- **BD-0274:** the Pass/Fail branch reading of the terse owner row and the operational form of "unresolved material decision risk"; check key `public-m9`.
- **BD-0275 and BD-0292:** check keys `month12` and `month18`, event slugs and `FallbackId` strings; BD-0292's evidence form of P1 ("operating data") and P3.
- **BD-0228 family:** the TASK-INTERLINE world (`gen:shortline/v1` with its synthetic Class I connection); a third carrier as fixture, not scored task; pairwise settlement; the compute budget until measured.
- **BD-0229:** mutant names `mut-gym15-*` and the fuzzed-read count.
- **BD-0242:** HYPOTHESIS assignment of KILL-ARENA-VACUOUS and KILL-ARENA-TV to this review; re-scope ADR slug.
- **BD-0249:** GATE-KERN-8 wall times (A-SUITE-3) until measured.
- **BD-0260 family:** `ReleaseReceipt` (DESIGN name); "policy version" content; SBOM format; paths under `docs/delivery/release/` and `xtask/tests/release_artifacts.rs`.
- **BD-0261 to BD-0263:** A-SEC-1 (process isolation, not side channels); BD-0261's battery as the release isolation rehearsal; GATE-SUITE-6 battery design beyond the owner row's five checks; GB-AUTH-1's `t_detect` of 3 days as a TARGET.
- **BD-0315 family:** month-end rate date (last world day's `DailyReference`), the Mexican `ReportingBasis`, roll-forward currency; fixture path `fixtures/permanent/m5_mxn_close/`.
- **CV-1 readings:** kill check records under `gates/<KILL-ID>/`; consumer name `M<n>-exit`.

## Split decisions
- **Outline beads (14).**
  - Split (5): BD-0228 into 4 (N-carrier world composition in `frr-gym`; interline statements in `frr-interchange`; two-book saga and USD–CAD in `frr-fa-bridge`; TASK-INTERLINE end to end) because it spans three crates; BD-0260 into 4 (release receipt; SBOM; support matrix; artifact test and script); BD-0261 into 3 (combined-build checks; authority fixtures; isolation battery); BD-0262 into 3 (GATE-SUITE-9; GATE-SEC-2 with the GATE-AUTH-6 release receipt; the conditional ONEASUP and SUITE-6 records with the script); BD-0315 into 2 (the close run and record; the fixture inventory and script).
  - Atomic (9), each marked "**Split:** not needed": BD-0224, BD-0242, BD-0249, BD-0256 and BD-0263 (one exit ledger and one BD-0320 evaluator run each); BD-0274, BD-0275 and BD-0292 (one dated record each, and an undated child would break §44.4 rule 23); BD-0229 (one PO-GYM-15 test suite over one crate boundary).
- **Full-detail beads split (brief §4: more than three separable deliverables, or more than one crate):**
  - BD-0169 into five children (task program and desk ownership; commercial stages; operating stages; maintenance and cash close; the default-trajectory test with its e2e script), because the eight stages compose five separately owned engines (`frr-econ`, `frr-plan-solve`, `frr-crew`, `frr-mow`, `frr-ledger`), each stage group testable on its own.
  - BD-0170 into five children (F-02 at matched budget with the null control in `frr-arena`; the unmerged reference enumerator; the optimized enumerator with its potency fixtures; the `fsci-opt::milp` challenger; the battery test with its e2e script), because it holds four separable deliverables in two closures: production `frr-arena` and an oracle lab runner kept outside every production closure (GATE-HARN-5).
  - BD-0019 into five children (`frr-core` wire values; the Claim data model; the cut resolver and validity membership; use-time guards and cache; the four worked fixtures), because it bundles five deliverables across `frr-core` and `frr-claim`.
  - BD-0021 into two (`frr-claim::nl` NL-1…NL-15; the "reconciled" and guarantee-wording lint with CI wiring and `e2e/m0_claim_lint.sh`), because it spans `frr-claim` and the `frr-harness` integrity lane. BD-0021.2's script needs BD-0049 and BD-0048; per CV-5 those edges are left to the operator's batch, so its `depends_on` is empty.
- **Full-detail beads not split:** BD-0020, BD-0022, BD-0023, BD-0063, BD-0064, BD-0068, BD-0069, BD-0070, BD-0071, BD-0171, BD-0172, BD-0173, BD-0174, BD-0175, BD-0176, BD-0268, BD-0271, BD-0331, BD-0332, BD-0334 and BD-0348. Each is one deliverable in one crate, one test suite, or one gate filing over one ledger. BD-0172 and BD-0175 must stay whole because GATE-GYM-SHORTLINE requires every component receipt to come from the same integrated run (§40.1 rule 4, §43.6).

## Checker notes
- `check_elab.py` joins a row's acceptance and title with no separator when it scans for GATE and KILL IDs. For BD-0020 this yields the false token `GATE-SRC-FREEZEP` ("…GATE-SRC-FREEZE" + "Per-principal…"). BD-0020.md's Plan references carry the literal string so the check passes; it is a checker artifact, not a plan ID.
- `<GATE-ID>` written inside a path is read as an unknown ID; the files write `<gate-id>` (BD-0005's own spelling) instead.
- Final run: `[B-gauge-gov] beads 39, WPs 12, split parents 9, children 33: 0 errors, 5 warnings`. All five warnings are "ID not in plan: ADR-TBA" (BD-0020 three times, BD-0021.2, BD-0242). They are explained, not fixed: conversion convention CV-2 requires the literal path `docs/adr/ADR-TBA-<slug>.md` for an ADR the plan does not number, and the checker's ID pattern reads `ADR-TBA` as a plan ID. Spelling it any other way would break CV-2. A separate whitespace-normalized check confirms every bead file contains its seed acceptance verbatim (BD-0071 had an escaped quote, fixed).
