# Polish round 2 — scope M3-a (WP-38, WP-47, WP-48, WP-51, WP-66 at M3)

Actor `polish-r2-M3-a`. 62 issues. Focus: the hand-off audit (exact names, milestone feed, missing edges) and sense and optimality. Every mutation passed `--lock-timeout 30000 --no-auto-flush --actor polish-r2-M3-a` literally. After each batch, `br dep cycles` found no cycles. `check_tracker.py --from-db` was clean after each batch, with one exception. Twice it reported `ERROR frr:BD-0365.1: blocking edge to frr-hxt.5.3 has no origin metadata`. That edge belongs to an M2 issue outside this scope and was not made by this actor. By the final run it was gone: 1063 issues, 0 errors, 0 warnings.

Before each apply I re-read the issue's current text, so nothing was applied twice. Plan-bead titles and plan acceptance were not touched. All 13 headings are kept in order, and every epistemic label is kept. No RC number was invented.

**Totals:** 39 descriptions revised (BD-0225 and BD-0225.4 were revised twice); 0 children created; 3 edges added; 1 comment; 2 BDX acceptance fields corrected (OR1-22).

## Operator rulings applied

- **OR1-05 to OR1-07.** BDX-0026 stays at M4. The first Shortline-1 campaign keeps waiting on the regional family through BD-0227 → BD-0267. No BD-0227.4 → BD-0227.1 edge was added.
- **OR1-C01 and OR1-C02 (BD-0225.5).** The summary bead and receipt folder are now BD-0225.5 (CV-11). Step 9, which ran more than one verb, is split into 9a (the campaign close, `frr eval qualify --close`, HYPOTHESIS) and 9b. BD-0226.3's e2e reference now cites step 9a.
- **OR1-C06.** BD-0234.5 owns the `frrd` test-profile hook, and BD-0234.1 lists it out of scope.
- **OR2-02.** The earlier scratch files stay in `scratchpad/m3a/`, because the binding rules forbid moving or deleting files. Every later scratch file is in `scratchpad/r2-M3-a/`. Where an issue already revised from `m3a/` needed a second change, a fresh copy was written in `r2-M3-a/` (BD-0225, BD-0225.4).
- **OR2-04.** BDX-0028 files KILL-AGENT-LLMOPS's judgment. The M3 exit cites it under key `m3-desk-evidence` and records its use, which is the pattern BD-0242 follows.
- **ID-51.** Authority beads keep EC-5 absent, and no receipt or rung unlocks a movement effect.

## Changes

| Key | ID | What, and why |
|---|---|---|
| BD-0225 | frr-swz.1 | Child table and build order now include .6 under .4, with the §28.6 battery-before-report reason. A-GYM-4 is measured at BD-0227.4, not BD-0227.1 (stale child ref). Gate filers are exact: GATE-ARENA-1 by BD-0227.1, GATE-GYM-4 by BD-0227.2. The e2e paragraph names BD-0225.5 as the summary bead (CV-11). |
| BD-0225.1 | frr-swz.1.1 | Every test now states what its failure means. The e2e pointer names the real step: step 6, code 868 at exit 3, index unchanged. |
| BD-0225.3 | frr-swz.1.3 | **The GATE-ARENA-3 sizing filer was wrong**: BD-0227.1 (machinery) appeared in three places where BD-0227.4 (readiness) is meant. Every test now states what its failure means. |
| BD-0225.4 | frr-swz.1.4 | Added the battery-before-report rule from §28.6, tests 17–19 and the .6 edge. Second revision: A-GYM-4 now points at BD-0227.4. |
| BD-0225.5 | frr-swz.1.5 | OR1-C01 and OR1-C02 (above). Cab steps and artifact steps are separated under CV-8. |
| BD-0225.6 | frr-swz.1.6 | Added a "Caller" paragraph: BD-0225.4 calls `eval.detect` before any summary. This child owns the reducers; the caller enforces the order. |
| BD-0226 | frr-swz.2 | "Identity mutations of GATE-ARENA-3 (BD-0227.1)" is corrected to BD-0227.4. Close evidence names all five exact receipts. The downstream list says which record cites which receipt. |
| BD-0226.3 | frr-swz.2.3 | E2E cross-reference aligned with BD-0225.5's split steps (3 and 9a). |
| BDX-0027 | frr-swz.7 | Region-tree correction: `QualNodeRegion` carries RANDOM, which only `CustodyRegion` uses, because `Cx::restrict` can only narrow. |
| BD-0227 | frr-swz.3 | KILL-GYM-FA placement is exact. It is judged at each sizing (BD-0227.4, keys `sizing-…`) and at campaign close (BD-0276.3, `campaign-close-shortline`), with inputs from BD-0212.1's GATE-FA-1/-2 `m2-weekly-certified` records. The registered use is `docs/delivery/uses/BD-0276/GATE-ARENA-3.md`. |
| BD-0227.1 | frr-swz.3.1 | Cited receipts are now exact paths, replacing `…` stubs, and BD-0225.7's adversary receipt is added. It is now stated that the ledger mutants run in this bead's own batteries. Every test states what its failure means. Consumers are listed. |
| BD-0227.3 | frr-swz.3.3 | Every test now states what its failure means. |
| BD-0227.4 | frr-swz.3.4 | KILL-GYM-FA sizing keys and record paths declared, with test `kill_gym_fa_judged_per_sizing`. BDX-0026's M4 keys declared as BDX-0026 requires. |
| BD-0276 | frr-swz.5 | BD-0242 now reads the exact hand-off receipt `docs/delivery/receipts/BD-0276.3/<date>-arm-c-handoff.json` (or the pre-draw refusal). The close-time KILL-GYM-FA record is listed under BD-0276.3. The comment on BDX-0028's registration timing is below. |
| BD-0276.1 | frr-swz.5.1 | **Now writes `docs/delivery/uses/M3-exit/KILL-AGENT-LLMOPS.md` before BD-0276.2 commits**, with test `llmops_registration_before_commit`. BDX-0028 waits on BD-0276, so it could never register "before results" (§40.1 rule 3). |
| BD-0276.3 | frr-swz.5.3 | Files the close-time KILL-GYM-FA record `docs/delivery/gates/KILL-GYM-FA/<date>-campaign-close-shortline.md`. Arm (c) hand-off is explicit. |
| BD-0267 | frr-swz.4 | Child summaries and the BDX-0025 dependency (BD-0267.1 [contract], BD-0267.2 [build]) aligned with the .1 and .2 corrections below. |
| BD-0267.1 | frr-swz.4.1 | New [contract] edge to BDX-0025. Before it, the family and hazard-card endpoints could only be read through BD-0267.2, which itself waits on .1. |
| BD-0267.2 | frr-swz.4.2 | **Seal commitments moved out of `TaskSemantics` into a binding record.** Inside the semantics they would change the `TaskId` on every rotation, which breaks "a rotation inherits the ledger". |
| BD-0228 | frr-1c6.1 | CV-11 summary bead names the shipping child, not the parent. |
| BD-0228.3 | frr-1c6.1.3 | **Now writes BDX-0018's use entries** `docs/delivery/uses/M3-exit/GATE-FA-1.md` and `…/GATE-FA-2.md` before the certification-lane month runs, with test `case_waits_for_use_entries`. BDX-0018 waits on BD-0228, so it could not register before results. |
| BD-0228.4 | frr-1c6.1.4 | CV-11 bead name corrected. |
| BDX-0018 | frr-1c6.3 | Text aligned with BD-0228.3 writing the uses. Acceptance corrected (OR1-22, below). |
| BD-0229 | frr-1c6.2 | Slice-note pointer removed; its content stated in place. |
| BD-0234 | frr-82m.1 | `children.json` pointer removed. CV-11 parent name corrected. |
| BD-0234.1 | frr-82m.1.1 | Hook moved out to BD-0234.5 (OR1-C06). |
| BD-0234.5 | frr-82m.1.5 | Owns the `frrd` test-profile hook (OR1-C06). |
| BD-0235.3 | frr-82m.2.3 | Steps that ran more than one verb are split (CV-8). **RC-310 and RC-314 were cab-step expectations; they are now `artifact_step`s over frr-release's journal and ledger** (4b, 6a, 8). RC-314 and exit 9 belong to the journal, and `frr effect status` reads only the draft's state and exits 0. |
| BD-0236 | frr-82m.3 | `children.json` pointer removed. |
| BD-0236.2 | frr-82m.3.2 | CV-11 bead name corrected; steps that ran more than one verb split. RC-310 and RC-314 are now read from frr-release's journal (5a, 6a), because agents never release: an agent calling `frr release approve` gets RC-312. |
| BD-0322 | frr-xqs.8 | **The oracle receipt now has an exact name**: `docs/delivery/receipts/BD-0322/<date>-tcrew1_oracle.json`, carrying the battery, world-set and roster digests BD-0323 matches on. The default arm reads BD-0296.2's `t_crew_1.json`. The `frr world new` step is in the §31.11 form with BD-0296's families. Test failure meanings added, plus one acceptance line for the receipt (a child acceptance line; the plan acceptance quote is unchanged). |
| BD-0323 | frr-xqs.9 | Inputs are now exact files: BD-0296.2's T-CREW-1 receipt as named by the GATE-CREW-3 record, and BD-0322's oracle receipt. A digest mismatch between the gate's cited receipt and the oracle's copy makes the result unresolved. |
| BDX-0028 | frr-xqs.10 | Folder case fixed to `KILL-AGENT-LLMOPS/`, matching BD-0242. Registration moved to BD-0276.1. **Test 1 could never pass**: M2 BD-0198 receipts always predate the registration, so the date rule now applies only to M3 receipts. |
| BD-0370 | frr-idd.1 | E2E is now 10 steps (build is a `cab_step` plus a digest `artifact_step`), with RC-413 and RC-410 at exit 7 via `frr decide propose`. Summary bead is BD-0370.3 (CV-11). "9 of 9" becomes "10 of 10". Exact log receipt named. Slice-note pointers removed (verb names go to BD-0014). The CA-008 values come from BD-0366.2's receipt, and the inherited child edge is listed. Failure meanings by child added. |
| BD-0370.1 | frr-idd.1.1 | New [contract] edge to BD-0366.2 for the CA-008 midspan values. Slice-note pointers removed. |
| BD-0370.2 | frr-idd.1.2 | Slice-note pointers removed. E2E step references renumbered (3–5 and 10). |
| BD-0370.3 | frr-idd.1.3 | **RC-410 and RC-413 were at exit 3; they are 4xx actor-visible refusals at exit 7** (§31.7 rows 23079, 23082). Build split into a cab step and an artifact step. Summary bead is BD-0370.3; the denominator is 10. |
| BD-0371 | frr-idd.2 | Slice-note pointers removed. The e2e rerun's step count is stated (10). |
| BD-0371.1 | frr-idd.2.1 | Slice-note pointer removed. "Its 9 steps" becomes 10. The rerun's summary bead and receipt folder are BD-0371.1 (DESIGN reading; see proposal 7). |

## Edges added (all `plan: polish round 2`)

| Dependent → dependency | Purpose | Why |
|---|---|---|
| BD-0225.4 (frr-swz.1.4) → BD-0225.6 (frr-swz.1.6) | build | The run driver calls `eval.detect` (the full ARH-01…22 battery) before any summary. §28.6 says the battery runs before any result is reported. |
| BD-0267.1 (frr-swz.4.1) → BDX-0025 (frr-x0j.17) | contract | `TaskProgram.family = gen:regional/v1`, one `EndpointConstraint` per mandatory endpoint of the discovery hazard card, and the vacuity world `regional-ka`. Before this edge they were read only through BD-0267.2, which waits on BD-0267.1. |
| BD-0370.1 (frr-idd.1.1) → BD-0366.2 (frr-481.7.3) | contract | The equipment control logs CA-008's midspan cross-check values (8,197.7 and 6,399.1 kN·m) from BD-0366.2's influence-envelope receipt. Before this edge the bead did not wait on BD-0366 at all. |

Each edge was checked: no cycle, milestone order respected (M3 → M3, M3 → M3, M3 → M2), and rule 34 unaffected. No CV-5 BD-0049 or BD-0048 edge was added.

## Comment

- BD-0276 (frr-swz.5): "[polish r2] BD-0276.1 now also writes the KILL-AGENT-LLMOPS registration … before BD-0276.2 commits (test llmops_registration_before_commit), because BDX-0028 waits on BD-0276 and cannot register before the campaign result (§40.1 rule 3)."

## Acceptance corrections (OR1-22, BDX fields)

- **BDX-0018 (frr-1c6.3).** The use entries are now written by BD-0228.3 before the certification-lane month runs. The records are at upper-case `GATE-FA-1/` and `GATE-FA-2/`, key `m3-usd-cad`. The e2e reports 7 of 7.
- **BDX-0028 (frr-xqs.10).** The registration is written by BD-0276.1 before BD-0276.2 commits. The folder is upper-case `KILL-AGENT-LLMOPS/`, key `m3-desk-evidence`. The e2e reports 5 of 5.

## Children created

None. Every gap fitted an existing child.

## Proposals

1. **BD-0242 (M3-b).**
   - Drop the stale sentence about BDX-0028's lower-case folder; the folder is now upper-case.
   - Cite both KILL-GYM-FA judgments: BD-0227.4's `sizing-shortline-reference-dispatcher` and `sizing-shortline-sl1-m1-cand`, and BD-0276.3's `campaign-close-shortline`. Register `docs/delivery/uses/M3-exit/KILL-GYM-FA.md` (OR2-04 pattern).
   - Read arm (c) from BD-0276.3's hand-off receipt.
2. **A KILL-AGENT-LLMOPS registration bead.** Make it a new BDX that BD-0227.4 waits on. BD-0276.1 now registers after GATE-ARENA-3's company-level precision is known. That precision is not per desk, so it cannot steer the desk set, but a separate bead would remove even that exposure.
3. **BD-0257.5 (M3-b).** Reuse BD-0234.5's test-profile hook instead of defining a second one (OR1-C06).
4. **BD-0014 registry (OR1-21 and OR1-C04 lists).**
   - Codes for: a sim-only verb in real mode; NS-11's out-of-bundle read and missing-member refusals.
   - Verb names: `frr ns11 build|replay|substitute|render` and `eval.qualify --close` (all HYPOTHESIS).
5. **BDX-0010 (M0).** Its row for code 863 should list BDX-0028 as an emitter.
6. **BD-0343 (M1, frr-wab.6), cross-scope.** Out of scope reads "Campaign sizing from these measurements (BD-0227.1)". It should be BD-0227.4, the same stale child ref fixed here in BD-0225, BD-0225.3, BD-0225.4 and BD-0226.
7. **CV-11 for a rerun used as evidence.** BD-0371.1 reruns BD-0370.3's `e2e/ns11_v0.sh` as its own evidence. I set that run's summary bead and receipt folder to BD-0371.1 (DESIGN reading). Please confirm, or amend CV-11. BD-0373 at M4 has the same pattern.
8. **BD-0373 (M4, frr-idd.4), cross-scope.** Lines 26 and 66 still point at slice note D-NS-2. Drop the pointer as BD-0371 now does; the plan does not define "fresh agent".
9. **BD-0296 (M2), cross-scope, minor.** Its `frr world new` step omits `--key`, unlike the §31.11 sample. BD-0322 now uses the sample's form.
10. **Plan errata.**
    - §23.6 names no filer and no gate key for the M3 USD–CAD record; BDX-0018 is a conversion-created filer.
    - §30.14 and KILL-AGENT-LLMOPS give no list of operational desks.
    - §5 and §39.12 do not define "fresh agent" for GATE-HARN-8.
    - BD-0323's plan acceptance says "BD-0297's T-CREW-1 receipt", but the receipt belongs to BD-0296.2 and BD-0297 only names it. The wording could say "the T-CREW-1 receipt BD-0297's record names".
    - KILL-CREW-PAIRING's interval rule was already proposed in round 1.

## Round size (self-assessed)

**Medium.** No structural defect remains open. This round's substantive finds were:
- two hand-offs that could never meet "registered before results" (BDX-0018, BDX-0028);
- one test that could never pass (BDX-0028 test 1);
- a seal commitment that would have changed the `TaskId` on every rotation (BD-0267.2);
- the wrong exit for RC-410 and RC-413;
- a stale child ref spread over five beads (BD-0227.1 for BD-0227.4).

The rest were exactness fixes. A third round here should be **small**: apply rulings on the proposals above, and spot-check that other scopes' round-3 consumer text names these exact receipts.
