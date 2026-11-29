# Polish round 1: operator rulings

These rule on proposals in the round-1 slice logs. Edges and comments are applied with:

    apply_rulings.py --rulings polish/round-1/_operator_rulings.json \
                     --report polish/round-1/_operator_applied.md \
                     --plan "polish round 1 (operator ruling)" --actor polish-r1-operator

Every edge is checked under br's cycle semantics (epic containment counts) and the milestone order (W0 < M0 < … < M6) before it is added. Round-2 agents must read this file and apply the description-level rulings in their scope.

## Conventions changed during round 1

| ID | Ruling |
|---|---|
| OR1-01 | **CV-8 adopted** (D-roadbed-tt). Only `frr <verb>` steps are `e2e_cab_step`s. Steps that run `cargo`, `xtask` or `plan-check` are `e2e_artifact_step`s over their report, with a digest and a predicate |
| OR1-02 | **CV-9 adopted.** Each gate bead declares its kebab-case check keys, and CV-1 receipt file names use exactly those keys |
| OR1-03 | **CV-1 folder case** (G-ops). `<GATE-ID>` is the gate ID verbatim and upper case |
| OR1-04 | **CV-5 batching** (G-ops item 10, K). BD-0049 blocks on BD-0048, so one edge to BD-0049 suffices. The operator re-runs the CV-5 batch after every round, as `e2e_rule` in this file. Agents never add these edges |

## Milestone and scope questions

| ID | Question (source) | Ruling |
|---|---|---|
| OR1-05 | BDX-0026 is M4 under WP-47, which is M3 (K) | **Keep M4.** A WP's `ms:` label is the milestone the WP starts in. 71 issues already sit at a later milestone than their WP epic (for example BD-0379…0384, M4, under WP-66, M3), and no issue blocks on a WP epic directly. §30.12's regional company campaign is the M4 scaling claim |
| OR1-06 | The first Shortline-1 campaign now waits for the regional family (K) | **Keep.** This matches the seed edge BD-0227 → BD-0267 and GATE-GYM-4's owner row, under which F-01 must fail "on every company task's registered known-answer world". Running Shortline-1 first would need a plan change, which polish cannot make |
| OR1-07 | Should BD-0227.4 (GATE-ARENA-3 readiness) wait on BD-0227.1 (GATE-ARENA-1 machinery)? (K) | **No edge.** Readiness concerns the task, candidate, baseline, family and budget of each route. The campaign BD-0276 already waits on BD-0227's whole subtree under br's epic containment, and so on BD-0227.1 |
| OR1-08 | Add the BD-0175 → BD-0099 edge (G-ops item 5) | **Add (qualification).** GATE-PLAN-4, at the M1 exit, needs a full operating plan "with checker receipts", and those receipts come from the checker families BD-0099 admits under GATE-PLAN-1, GATE-PLAN-2 (i) and GATE-SUITE-4. Both beads are M1 |
| OR1-09 | §44.4 rule 34 broken in round 1 (found by the operator; B's structural check). The F-kernel edges BD-0108.1 → BD-0161.1 and BD-0108.2 → BD-0305 put WP-07 parsers, BD-0036 and BD-0305 into the earliest loop's closure (BD-0331, BD-0332) | **Fixed by the operator.** Both edges are removed. Their [contract] needs (`ControlState`, `ProfileDigest`) are types, and BD-0305 itself says "Types (defined in BD-0327's schema; produced here)". `ProfileDigest` and the §13.8 control-state family are homed in BD-0327 `frr-net::schema`; `frr-infer` re-exports them. New [contract] edges: BD-0108.2 → BD-0327, BD-0161.1 → BD-0327 and BD-0305 → BD-0327. The descriptions of BD-0327, BD-0108.1, BD-0108.2 and BD-0161.1 are revised, with new tests `profile_digest_and_control_state_homed_here` and `control_state_reexported_not_redefined`. `check_tracker.py` now enforces rule 34 and milestone order on every run |
| OR1-10 | P-1 (B): no parser-free bead registers the TASK-SHORTLINE-E2E task programs. BD-0169.1 inherits BD-0169 → BD-0146 → BD-0145 → BD-0142 → BD-0032 | **Confirmed. New conversion bead BDX-0030** (author x6): parser-free task-program registration for TASK-SHORTLINE-E2E and its `shortline-mini` variant, under the WP-32 epic and outside BD-0169's subtree. Producers BD-0126.1, BD-0134, BD-0135, BD-0136 and BD-0273 are all parser-free. Dependents are BD-0331, BD-0169.1 and BD-0271 |
| OR1-11 | Remove BD-0033 → BD-0032 and BD-0290 → BD-0032 (C) | **Keep.** Both are plan seed edges (`§45 Depends on`, pinned by `verify_seed.py`). Under br semantics they make the EP 724 crosswalk wait on all of BD-0032's children. That is a scheduling cost, not a correctness defect, and it is recorded in the errata for the plan owner. The precise edge BD-0033 → BD-0032.3 stays |
| OR1-12 | BD-0189.7 → BD-0220.3 (C) | **Add (qualification)**: GATE-YARD-2 cites the OPEN-INF-6 decision record |
| OR1-13 | BD-0091 → BD-0162 and BD-0091 → BD-0157 (I, P1) | **Add both (qualification)**: GATE-REG-3's PTC part reads Fieldbook PO-INF-2 and Yard Check PO-YC-8 |
| OR1-14 | BD-0271 → BD-0273 (B) | **Add (contract).** `SL1-M1-CAND@1`'s `mini_leaf_membership` reads the filed `gen:shortline-mini/v1` menus. Round 2 points the text at them |
| OR1-15 | BD-0175 → BD-0084 (B) | **Keep** (CA-010): BD-0084's battery is still read, and BD-0330 seals the family |
| OR1-16 | Kill records differ between exits (B) | **CV-10 (new).** At every exit, a kill that has no register filer gets a dated record `docs/delivery/gates/<KILL-ID>/<YYYY-MM-DD>-m<n>-exit-kill-judgment.md`. The exit review registers its reliance on it at `docs/delivery/uses/M<n>-exit/<KILL-ID>.md`, and a fired kill also writes `docs/delivery/events/<YYYY-MM-DD>-<kill-id>-fired.md`. M0–M2 add the use file; M3–M6 add the record |
| OR1-17 | E2E summary IDs (I, P9) | **CV-11 (new).** The runner summary's `bead` field and the CV-7 receipt folder name the bead that ships the script: the child key when a child owns it |
| OR1-18 | Two dated records in one gate folder (I, P8) | **Allowed.** CV-1 already means one immutable file per filed receipt; distinct CV-9 keys give distinct file names. For repeats of the same gate, key and date, BD-0005 files the first evaluation as the record and appends repeats to `docs/delivery/gates/<GATE-ID>/_repeats.log` (C item 4, BDX-0007) |
| OR1-19 | Gate beads typed `epic` with `kind:gate` (B) | **Intended.** They are §45.1 outline beads (M2+), which are imported as epics because they have children |
| OR1-20 | Missing `### E2E script` headings and two edges without origin metadata (found by `check_tracker.py` after round 1) | **Fixed by the operator.** The baseline "Not applicable …" E2E sections of BD-0368.1/.2, BD-0369.1/.2 and BD-0301 are restored (the scripts they cite still exist). BD-0263's two edges to BD-0260.5 and BD-0261.3 are re-added with `plan: polish round 1` metadata |
| OR1-21 | Refusal conditions without codes (A, B, C, J, K, L) and emitter lists (C, E, I) | **Consolidated on BDX-0010** as comment OR1-21 for BD-0014's registry review. No number is assigned here (CV-6) |
| OR1-22 | Seed-bead fields polish may not edit (B: BDX-0018, BDX-0019 and BD-0175.4 acceptance; F: BD-0280; A: BD-0344; G: BD-0095.1) | BDX and child acceptance fields are operator-authored, not plan-pinned. **Round 2 may correct them** with `br update --acceptance-criteria` (lower-case gate folders, stale oracle reference). Plan-seed `BD-nnnn` acceptance fields stay pinned, and their defects go to the errata |
| OR1-23 | BD-0111.5 → BD-0103 (H, proposal 2) | **Add (contract)**: BD-0111.5 uses `frr-mow`'s `SlowOrder`. The applier now also refuses any edge that would break §44.4 rule 34 |
| OR1-24 | Filing path for upstream asks (H, proposal 9) | **CV-12 (new).** An upstream ask (FD-*) is a dated CV-7 receipt `docs/delivery/receipts/<bead-key>/<YYYY-MM-DD>-<fd-id>-filing.json`, with one new dated receipt per response (`…-<fd-id>-response-<n>.json`). The current status of each ask is the latest receipt |
| OR1-25 | No bead owns the span-placing generator or the bridge-details generator that would consume BDX-0003's leaf (H, proposals 7 and 8) | **Round 2 investigates** (M1–M2 layer). If the plan requires them, the M2 agent creates a child under the consuming bead (BD-0082 or BD-0328) or proposes a BDX bead. If not, it records the leaf as consumed only by tests |

## Carried to round 2 (the agent whose scope holds the bead acts; otherwise it proposes)

| ID | Item (source) |
|---|---|
| OR1-C01 | CV-11 parent names left in BD-0138.3, BD-0225.5, BD-0250.1, BD-0251.1 and BD-0252.2 (K-b 1) |
| OR1-C02 | Split steps that run more than one verb: BD-0225.5 step 9 and BD-0251.1's custody battery (K-b 2) |
| OR1-C03 | `effect.status` of a refused standing release, read as `Rejected` (HYPOTHESIS; K-b 3). Keep the label and add a plan erratum |
| OR1-C04 | A campaign-close verb is missing from the `eval` row, and `econ.window --admit-rank` (I P5) needs registering. Both go to BD-0014's verb registry as HYPOTHESIS names, listed beside OR1-21 (K-b 4) |
| OR1-C05 | Where a `CalibratedRiskLimit` claim's level lives: `StandingDelegation` has no level field (K-b 5). The M3+ agent decides it as DESIGN in BD-0257.2 and records it |
| OR1-C06 | The test-profile hooks in BD-0234.5 and BD-0257.5 need an owning bead (K-b 6) |
| OR1-C07 | Pin the argument shapes of the `frr run batch` and `frr decide propose` steps, and map BD-0251.2's 14 fixtures to one code each (K-b 8, 9) |
| OR1-C08 | BD-0169.1 and BD-0271: reconcile their task-program text with BDX-0030 per CX-x6-01/03. This includes BDX-0030's `Agent(0)` ownership fix for F-02/candidate pairing (x6 defect 1). Also BD-0331's test 14 per CX-x6-02 (x6) |
| OR1-C09 | BD-0273 confirms the two readings BDX-0030 labels HYPOTHESIS: the mini compiles the full inherited requirement set, and non-enumerated kinds are fixed through the mask. A parser-free F-01 vacuity check on the mini is needed (x6 defects 4, 5) |
| OR1-C10 | KILL-REG-1 has no executor for its consequence (J-b P-B6). BDX-0008's codes 168 and 256 move from the comment into the description (J-b P-B3) |
| OR1-C11 | The real-data p_det and Form 54 fits at M2, and enforcing the GATE-INF-RULES and GATE-INF-SYN fail consequences, have no owning bead (C). The M2 agent creates children or proposes BDX beads |
| OR1-C12 | Fold comment-only failure meanings and rulings into descriptions everywhere (J-b P-B9; brief item 8) |
