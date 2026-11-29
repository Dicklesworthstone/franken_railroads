# Polish round 1 — K-gym-agent (WP-11, WP-23, WP-24, WP-25, WP-42, WP-47, WP-51, WP-59, WP-60, WP-63)

Actor `polish-r1-K-gym-agent`. Every mutation used `--lock-timeout 30000 --no-auto-flush --actor polish-r1-K-gym-agent`. Descriptions were written in full with the Write tool to the session scratchpad (`…/scratchpad/kpol/L/<key>.md`), checked by a read-only precheck (13 headings in order, no plan ID dropped, no EC-5 statement removed, no placeholder text, label counts, new RC codes), applied with `br update --description-file`, and post-checked against the tracker.

**Helpers.** The brief allowed two helpers on disjoint WPs. Both launches were refused by the harness ("Concurrent subagent limit reached … Do not retry"), because other slices' agents held all slots. I did not retry and did the scope alone. The helper brief I wrote is kept in the scratchpad (`kpol/HELPER_BRIEF.md`); no helper section exists.

**Method.** The main finding of the round: the conversion rulings (CX-x2-*, CX-x3-*, CX-x5-*, CA-*) were applied to this scope only as comments, and many supersede the description text (a gate that now can pass, producers that now exist, a wrong crate home, a resolved contradiction, assigned fixtures and tests). From round 1 the tracker is the source of truth, so I folded the rulings into the descriptions, starting with those that change behaviour or tests, then the refusal-code rulings.

## Changes

| Key | Tracker ID | What changed | Why |
|---|---|---|---|
| BD-0126.3 | frr-93e.1.3 | Itinerary refusal is code 156 and a foreign repair is code 332 (BDX-0010, conversion-proposed, written without `RC-`); a stale repair on a newer revision is RC-608 (reuse ruling). Added tests `repair_ref_foreign`, `e1_ended_world_step_refused` and `e5_nonfinite_refused_before_mutation` with mutants; E-1 and E-5 analogue rules quoted; ended-world row names `Closed`/`Truncated`; child acceptance quoted from the tracker field instead of pointing at the frozen `BD-0126.children.json`; failure meanings added to tests; BDX-0010 listed as a [contract] producer | CX-x3-16 and CX-x3-110 assign these codes and the GATE-GYM-1 E-1/E-5 fixtures to this bead; the description was not self-contained |
| BD-0126.4 | frr-93e.1.4 | Sealed-open refusal is code 860 with `basis` GATE-GEN-SEAL (BDX-0010); `sealed_open_gate` strengthened (bad signature, mutant `open-then-verify`); new E-2 analogue section and test `e2_final_obs_preserved` (three mutants); `WorldStep`/`ActorEpisodeEnd`/`AuthorizedCutoff` copied verbatim from BD-0126.1; PO-GYM-12 statement copied in (was "statement in the parent"); child acceptance quoted; review-history sentence moved to Plan references | CX-x3-17 and CX-x3-110 |
| BD-0131 | frr-93e.6 | E-3 analogue section (robotics rule quoted, §27.6 rule 4 closure-before-cap quoted) and new test `e3_closure_controls_at_cap` with mutant `cap-before-closure` and a control; ownership map of all E-analogues; stale "E-1, E-2, E-3 and E-5 are undefined" risk replaced | CX-x3-110 assigns E-3 here; the old risk contradicted the ruling |
| BD-0134 | frr-93e.9 | GATE-GYM-1 is now evaluable: the `Fail (analogue undefined)` verdict rule is replaced by the ruling's rule (16 threshold rows S-1…S-11 and E-1…E-5, FX exact, E-7 extra outside the threshold, `NotRun` is Fail); fixture map completed with the E-1/E-2/E-3/E-5 fixtures; robotics rule text quoted. Corridor census bound to BDX-0024's `census.toml` (≥ 4 sealed addresses, horizon, desk set, operating-plan digest, seal record; reduced horizon recorded, never a shrunk card). Producers BD-0126.3/.4, BD-0272 and BDX-0024 listed; stale "no producer" and "proposed edge" risks replaced. New unit tests `kill_census_material_desk_rule` and `gate_gym_1_record_complete` and two aggregation mutants; e2e steps 2, 4 and 10 updated | CX-x3-110 and CX-x5-01 superseded the gate's verdict rule and its corridor-world risk |
| BD-0235 | frr-82m.2 | Folded CX-x5-06: the `ApprovalSession`/`AuthorityHeads` shape the batteries test, and the fail-closed R3 reading of "stale epoch" (bound `AuthorityHeads`, RC-310 at `begin_send` and `resume_send`, no reservation/nonce/rate slot, reconciliation proceeds under old heads, hence `reject-old-epoch-receipts` must fail); explicit EC-5/ID-51 statement; three `ApprovalSession` shape cases; integration receipt path; e2e section states the §45.2 fields and CV-4 codes; static check that no R3 test constructs a `DelegationEpoch` or movement effect; pointer to the frozen children file removed | The description carried the unresolved "superseded registry heads (slice notes)" reading; the ruling settles it fail-closed |
| BD-0235.3 | frr-82m.2.3 | Stale-head rule written out; test 10 now asserts RC-310 and an unchanged ledger; new tests 11–13 (`stale_head_resume_refused`, `stale_head_no_reservation_no_nonce`, `unrelated_head_change_needs_fresh_preflight`) and 14 (`no_r3_delegation_epoch`); e2e step 8 (stale-head resume) added, summary denominator 8, §45.2 fields and exit codes stated | CX-x5-07 |
| BD-0234.3 | frr-82m.1.3 | `ApprovalSession` and `AuthorityHeads` structs; rules: not `Serialize`/`Clone`, never leaves the region, OB-EFFECT, DoA head re-read before every mint, token expiry = min(15 min, session expiry, DoA `valid_until`); new tests `token_expiry_is_minimum`, `role_withdrawn_mid_session`, `session_not_serializable_or_clone`, `every_reviewed_draft_ends` with mutants; ID-51/EC-5 statement; downstream listed; receipt path | CX-x5-06, CX-x5-08 |
| BD-0234.4 | frr-82m.1.4 | Producer side of the R3 stale-head rule (the ledger said only "a changed relevant head needs a new preflight"): RC-310 at `begin_send` and `resume_send` with no nonce, rate slot or reservation consumed; reconciliation under old heads; the R3 cap-row epoch is a fence only (HYPOTHESIS). Test `head_change_needs_preflight` became `head_change_refused_rc310` with mutant; new `resume_stale_head_refused` and `reconcile_under_old_heads`; codes listed; ID-51 statement; receipt path | Hand-off with BD-0235.3's new tests would otherwise not match |
| BD-0225.2 | frr-swz.1.2 | Wrong crate home fixed: the ledger is written through BDX-0027's `frr-daemon::qual_host` (`QualStore::reserve`/`publish`, feature `qual-service`, binary `frr-qualsvc`) instead of the HYPOTHESIS `frr-eval-host::qual_ledger`; host API quoted; split of duties (host enforces fence/predecessor/append, this bead owns schema, canonical encoding and index/α checks); §28.7 placement and §35.2 actor-surface ban quoted; custody holder named (`EvaluatorCompartment`); RC-615 stale fence; new tests 11 `ledger_view_pinned_prefix` (mutant `view-reads-uncommitted`) and 12 `record_canonical`; acceptance adds `frrd` closure check (BDX-0027 test 1) | CX-x5-05 |
| BD-0267.2 | frr-swz.4.2 | Family bound to `gen:regional/v1` (BDX-0025) with the four things it supplies (seal commitment, frozen limits card, per-address lineage record, discovery recipe incl. `regional-ka`); "plan defect / absent family" text turned into the while-BDX-0025-is-open path; tests 1, 3, 4, 6, 7 sharpened; failure meanings; dependency and downstream (BD-0227.2, BDX-0026) listed | CX-x5-02 |
| BD-0267.3 | frr-swz.4.3 | Selection-family ruling written into the decision-program template (separate family default: first regional request α_1 = 0.025; shared-family alternative worked: α_4 = 0.0025); M4 hand-off to BDX-0026; new test 8 `family_ruling_recorded` (mutant `ruling-unrecorded`); acceptance item for the ruling | CX-x5-04 |
| BD-0227.2 | frr-swz.3.2 | TASK-REGIONAL-E2E family now runs (F-01 on `regional-ka`, F-04/F-05/F-11/F-12/F-03 on the discovery lane) instead of `NotApplicable`; KILL-ARENA-TV judgement is a pre-campaign screen, disposition by BD-0242; new tests 10–12 (`regional_family_runs_when_sealed`, `discovery_only`, `screen_not_disposition`); new e2e `e2e/m3_gate_gym4_families.sh` (8 steps, §45.2 fields, CV-4 exits); edge to BDX-0025 (below) | CX-x3-109, CX-x5-03; the gate's own acceptance field requires a regional record |
| BD-0135.3 | frr-wab.1.3 | `Signer` port's production host is BDX-0027's `EvaluatorCompartment`; `frr-core` types imported from BDX-0012, never redeclared; incomplete-ledger refusal is code 863 (842 kept distinct); tests 10 (code 863, both arms, mutant), 12 `frr_core_types_imported`, 13 `signer_port_public_bytes`; acceptance items; edge to BDX-0012 (below) | CX-x2-25, CX-x3-22, CX-x5-09 |
| BD-0135.6 | frr-wab.1.6 | Kernel input is BDX-0023's `ExposureStream` (`ExposureRecord`, `ExposureCoverage` quoted); coverage checks before folding; F1–F8 mapped to fixture set (e); range-receipt mismatch is code 862; above-M failure keeps the CV-6 wording (no ruling); new tests 14 `kernel_stream_f1_f8` (mutant `fold-without-coverage-check`) and 15 `coverage_record_required`; edge to BDX-0023 (below) | CX-x2-31, CX-x3-25 |
| BD-0136 | frr-wab.2 | Reference newtypes (`PairedRunRef` … `DisposalMarketRef`) imported from BD-0012.1, only terminal records, `PairedAmounts` and `DiagnosticStatus` declared here; proxy-as-reference / receipt-bound-elsewhere is code 862; test 3's "refused" corrected to "not admitted, fallback used, no refusal code" (it contradicted the design text); new tests 13 `receipt_bound_elsewhere_862`, 14 `refs_single_definition`; KILL-ARENA-TV owner updated (BD-0227.2 screen, BD-0242 disposition); edge to BD-0012.1 (below) | CX-x2-26, CX-x3-26 |
| BD-0122 | frr-23h.1 | Owns the M1 R0–R1 operation-manifest rows of `policy_matrix.toml` (BD-0064 keeps the rest); import producers named (BDX-0012, BD-0012.1); explicit exhaustive `claim_kind_covers` (no derived `Ord`; §29.7 "at least" quoted; false → RC-321); new tests `claim_kind_covers_table` (mutant `derived-ord-compare`), `m1_operation_rows_owned`, `frr_core_imports_single_definition`; receipt path; edge to BD-0012.1 (below) | CA-009, CX-x2-24 |
| BD-0053, BD-0056, BD-0127, BD-0129, BD-0133, BD-0135.2, BD-0135.4, BD-0135.5, BD-0138.1, BD-0138.3, BD-0214.3, BD-0225.1, BD-0225.3, BD-0225.5, BD-0225.6, BD-0234.1, BD-0250.1, BD-0251.1, BD-0252.2, BD-0257.1, BD-0267.1, BD-0276.1, BD-0343, BDX-0026 | frr-98u.2, frr-98u.5, frr-93e.2, frr-93e.4, frr-93e.8, frr-wab.1.2, frr-wab.1.4, frr-wab.1.5, frr-wab.4.1, frr-wab.4.3, frr-pss.2.3, frr-swz.1.1, frr-swz.1.3, frr-swz.1.5, frr-swz.1.6, frr-82m.1.1, frr-tgt.1.1, frr-tgt.2.1, frr-tgt.3.2, frr-a5v.1.1, frr-swz.4.1, frr-swz.5.1, frr-wab.6, frr-swz.6 | Every CV-6 placeholder that a ruling numbers was replaced in place by its code, meaning, family and exit: 543 (BD-0053), 632 (BD-0056), 631 and 332 (BD-0127, BD-0129; forged cursor RC-525), RC-608 reuse (BD-0133), 864 and 865 (BD-0135.2), 866 and RC-302 reuse (BD-0135.4), 867 (BD-0135.5), 862 (BD-0138.1), 863 (BD-0138.3), 332 (BD-0214.3), 868 (BD-0225.1, BD-0225.5), 869 (BD-0225.3, 842 kept), 870 (BD-0225.6), 333 (BD-0234.1, BD-0250.1, BD-0252.2; RC-306 not reused), 330 and 267 (BD-0251.1), 334 (BD-0257.1; RC-308 not reused), 865 (BD-0267.1), 860 (BD-0276.1, BDX-0026), 266 (BD-0343). Risk lines that said "left to BD-0014's process" updated; each Plan references line names its ruling. Every replacement keeps the word HYPOTHESIS ("the number is HYPOTHESIS until BD-0014's registry review"), so no label count fell | CX-x3-07, -08, -18, -19, -20, -21, -23, -24, -27, -28, -39, -41, -42, -43, -44, -46, -47, -48, -49, -50, -51, -53, -59, -91. Applied as exact-substring folds through `br update --description-file -` with pre-checks and a post-check per bead |
| BD-0125, BD-0134, BD-0139, BD-0215, BD-0215.3, BD-0227, BD-0227.1, BD-0227.2, BD-0227.3, BD-0227.4, BD-0236, BD-0236.2, BD-0252, BD-0252.1, BD-0252.2, BD-0252.3, BD-0254, BD-0259 | frr-23h.4, frr-93e.9, frr-wab.5, frr-pss.3, frr-pss.3.3, frr-swz.3, frr-swz.3.1, frr-swz.3.2, frr-swz.3.3, frr-swz.3.4, frr-82m.3, frr-82m.3.2, frr-tgt.3, frr-tgt.3.1, frr-tgt.3.2, frr-tgt.3.3, frr-oum.2, frr-a5v.3 | CV-9: every gate bead in scope now lists its lower-case kebab-case check keys at the top of "## Proof obligations, gates and kills" (one per filed record: `single-source-authority`, `proof-pattern-admission`, `api-semantics`, `leak-battery`, `t-gym-1`, `native-projection`, `fixtures`, `surface-parity`, `surface-compatibility`, `licence-enforcement-m2`, `decision-boundary-m2`, `oneasup-exception`, `machinery`, `foils-task-{shortline-e2e,capital,regional-e2e}`, `families-task-{…}`, `readiness-shortline-reference-dispatcher`, `readiness-shortline-sl1-m1-cand`, `scheduled-allocation`, `no-movement-effect`, `isolation`, `pre-ingress-custody`, `partner-dialect`, `regional-rec-scoring`, `identification`, `demotion`, `detection-time`, `caps-under-concurrency`); every `<check-key>`/`<dialect>` record path replaced by its key; gate folders stated as the upper-case gate ID (CV-1 ruling). BD-0227.4's per-candidate file name became a per-route key with the candidate inside the record | CV-9 and the CV-1 folder ruling (operator, mid-round). Keys are named after each owner row's claim column |
| BD-0267.3, BDX-0026 | frr-swz.4.3, frr-swz.6 | Regional readiness file names no longer embed `<candidate>`; they use a check key that BD-0227.4 must declare (CV-9) | CV-9 |
| BD-0227.2, BD-0137, BDX-0027 | frr-swz.3.2, frr-wab.3, frr-swz.7 | CV-8: the record validator, the `xtask arena-session` runner, the `cargo test` helpers and `xtask check-deps` run as plain children whose report files are logged with `e2e_artifact_step`, digest and declared predicate; their exit codes are never checked against CV-3 (BD-0137's "exit 1 from any child" catch replaced by a failed predicate). BD-0227.2's CV-5 line now names only the BD-0049 edge | CV-8 and the operator's BD-0048 note. A scan found no `e2e_cab_step` on a non-`frr` command elsewhere in scope |
| BD-0272, BD-0132, BD-0234 | frr-93e.10, frr-93e.7, frr-82m.1 | Stale "proposed edge (slice notes)" sentences replaced: the edges BD-0134 ← BD-0272 and BD-0132 ← BD-0127 are in the tracker (checked); BD-0234's "(see BD-0234.3)" now states what BD-0234.3 defines | The text contradicted the tracker |
| WP-24 | frr-93e | GATE-GYM-1 line now states the adopted analogues and their owning beads; WP-15 dependency names BDX-0024; WP-03/BDX-0010 code dependency added; build order shows BD-0132 after BD-0127 and BD-0134 after BD-0272 and BDX-0024; BDX-0017 added to consumers | Epic was stale against CX-x3-110, CX-x5-01 and the edges already in the tracker |

## Edges added

| Dependent | Dependency | Purpose | Why |
|---|---|---|---|
| BD-0227.2 (frr-swz.3.2, M3) | BDX-0025 (frr-x0j.17, M2) | qualification | GATE-GYM-4 holds "on every company task's registered known-answer world" before the first campaign, and the acceptance field asks for a TASK-REGIONAL-E2E record; BDX-0025 produces that family and `regional-ka` (CX-x5-03) |
| BD-0227.2 (frr-swz.3.2, M3) | BD-0225.6 (frr-swz.1.6, M3) | build | The gate runs `frr eval audit-task`, which BD-0225.6 builds; BD-0225.6 had no dependents |
| BD-0135.3 (frr-wab.1.3, M1) | BDX-0012 (frr-877.14, M1) | contract | CX-x2-25: the imported `frr-core` types are BDX-0012's; the edge was only on parent BD-0135 |
| BD-0135.6 (frr-wab.1.6, M1) | BDX-0023 (frr-u6r.19, M1) | build | CX-x2-31: the reducer reads BDX-0023's `ExposureStream`, and BDX-0023's acceptance is shown on this bead; the edge was only on the parent |
| BD-0136 (frr-wab.2, M1) | BD-0012.1 (frr-877.1.1, M0) | contract | CX-x2-26: the terminal reference newtypes are declared once in `frr-core::key` |
| BD-0122 (frr-23h.1, M1) | BD-0012.1 (frr-877.1.1, M0) | contract | CX-x2-24: `DecisionCardRef` and `AltId` |

Each edge carries `{"plan":"polish round 1","purpose":…,"why":…}` metadata. `br dep cycles` reported no cycles after every edge. No edge makes an earlier milestone wait on a later one. No edge to BD-0048 or BD-0049 was added (CV-5).

## Children created

None. No bead in scope was too large to test as written; the new tests and the e2e script fit the existing beads.

## Comments added

None. Every ruling that was only a comment is now folded into its description, and the comments stay as provenance.

## Proposals for the operator

1. **BDX-0026's milestone.** BDX-0026 is M4, but its parent epic WP-47 is M3. Either label the epic M3–M4 or move BDX-0026 under an M4 parent.
2. **Regional readiness keys (CV-9).** BD-0227.4 declares the two Shortline-1 routes. BDX-0026's TASK-REGIONAL-E2E routes need keys added to BD-0227.4's list once its candidate routes are fixed; until then no regional readiness record can pass BD-0005's ledger check. BD-0267.3 and BDX-0026 now say this.
3. **Campaign coupling.** Through the new BD-0227.2 → BDX-0025 edge and BD-0227.4 → BD-0227.2, the first Shortline-1 campaign (BD-0276) now waits for the regional family (M2). This follows the plan, which applies GATE-GYM-4 to "every company task" before the first campaign. If the owner wants Shortline-1 to go first, the gate needs a per-task split ruling.
4. **BD-0227.4 ← BD-0227.1?** Readiness (GATE-ARENA-3) does not depend on the GATE-ARENA-1 machinery disposition. I did not add the edge, because the plan's readiness items do not name GATE-ARENA-1; please rule on it.
5. **Above-M admission failure (BD-0135.6).** "A trace whose I exceeds the proved M fails admission" has no code. It keeps the CV-6 wording. It needs a BDX-0010 row or BD-0014's decision.
6. **CV-5 batch.** The new script `e2e/m3_gate_gym4_families.sh` (BD-0227.2) needs its BD-0049 runner edge.
7. **BD-0257 children and `claim_kind_covers`.** BD-0122 now owns the explicit claim-kind comparison. BD-0257's standing-release recheck should cite it in round 2. I did not revise BD-0257.x beyond BD-0257.1's code fold.
8. **Pointers to frozen artifacts.** Many parent descriptions still cite `BD-nnnn.children.json` files (BD-0135, BD-0213, BD-0214, BD-0215, BD-0234, BD-0236, BD-0250–BD-0253, BD-0257, BD-0258, BD-0326), and many Risks lines say "slice notes". Round 2 should replace each pointer with the quoted text it stands for.
9. **TASK-CAPITAL's family name.** The plan gives no family slug, so the CV-9 keys use the task name (`foils-task-capital`, `families-task-capital`).
10. **Untouched beads.** About 84 of the 145 issues got no change this round, because the round went to folding rulings. They need the general checklist (tests, e2e, edges, granularity) in round 2.

## Precheck warnings justified

- New RC codes. RC-601 and RC-604 (BD-0134, WP-24), RC-608 and RC-525 (WP-24, BD-0129), RC-310 (BD-0234.3), RC-304 (BD-0235.3), RC-615 (BD-0225.2; the plan has it 3 times), RC-302 (BD-0135.4) and RC-522…RC-524 (BD-0053; 20 hits) are all plan-registered codes. Conversion codes are written without the `RC-` prefix (BDX-0010 rows checked).
- Bead references dropped.
  - BD-0235.3 dropped BD-0258; it is now cited as BD-0258.3.
  - BD-0136 dropped BD-0227; it is now cited as BD-0227.2 and BD-0242.
  - BD-0135.6 dropped BD-0149, BD-0150 and BD-0342. My first apply had listed them as downstream by mistake (they are BDX-0012's dependents), and the second apply removed them. They were never in the original text.
- Label count. BD-0136's HYPOTHESIS count fell by one on the first apply, because the CV-6 placeholder carried the label. I restored the count in the same session by stating the code number as HYPOTHESIS. Every fold replacement keeps the label.
- "EC-5 mention without absent/never context" on BD-0122. The first, second and fourth mentions are original text. I reworded the new test so that it states the slot is absent.

## Process notes

- **Scratch writes outside Write/Edit.**
  - Before the binding rule was applied, the shell wrote three things to the session scratchpad: the snapshot `all.json`, `kpol/scope.txt`, and the directory `mkdir kpol`.
  - Once mid-round, a `python3 -c` one-liner wrote `kpol/L/BD-0135.3.orig.md` (a copy of the tracker text, later edited with Edit and applied).
  - All other files were written with Write and Edit. Nothing was deleted.
- **Fold tool.** The bulk folds (code numbers, CV-8/CV-9, stale text) used `kpol/fold.py`.
  - It applies exact-substring replacements and refuses any replacement whose old text does not occur exactly once.
  - Before writing, it runs the heading, plan-ID, label, EC-5 and placeholder checks.
  - It pipes the text to `br update --description-file -` and then re-reads the tracker to confirm. It writes no file.
  - The plans are `kpol/codes.json`, `kpol/cv89.json` and `kpol/stale.json`.
- **Mid-round rulings applied.** CV-8, CV-9, the upper-case gate-folder rule and "no BD-0048 edges" were applied across the whole scope, not only to beads revised after the notes arrived.
- **Authority beads.** BD-0122, BD-0234.3, BD-0234.4, BD-0235 and BD-0235.3 each state that EC-5 is absent and that no rung, token, session, cap or ledger state unlocks a movement effect (ID-51).

## Totals

61 distinct issues revised:
- 17 full rewrites;
- 24 code folds;
- 17 more issues covered only by the CV-8/CV-9 pass;
- 3 stale-text fixes.

Also 6 edges added; no children; no comments.

## Self-assessed size of the round

**Large.** Behaviour changed in several places:
- GATE-GYM-1 became evaluable.
- The R3 stale-head rule is now fail-closed on both the producer and the battery side.
- The ledger moved to its real host.
- The regional family now feeds the M3 gates.
- `claim_kind_covers` replaces a derived ordering.

Many tests and one e2e script were added, and the 24 code folds plus the CV-9 sweep touched about 40% of the scope.
