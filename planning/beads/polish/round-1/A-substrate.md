# Polish round 1 — A-substrate (WP-01, WP-03, WP-05, WP-09, WP-10, WP-31)

Actor `polish-r1-A-substrate`. Every mutation used `--lock-timeout 30000 --no-auto-flush`. Description files are in the session scratchpad as `desc_<key>.md`. Each was applied with `br update <id> --description-file <file>`, and each was then re-read from the tracker and confirmed byte-equal. No issue was closed or deleted, no status was changed, no edge was removed, and `br sync` was not run. No seed title or `acceptance_criteria` field was changed.

Scope: 98 issues: 6 WP epics, the plan beads and their children, and BDX-0001, BDX-0002, BDX-0010, BDX-0011 and BDX-0012.

**Method.** I read POLISH_BRIEF.md and CONVENTIONS.md, and treated `_bv_hints.md` as unverified (none of its hints touch this scope). From the read-only `.beads/issues.jsonl` snapshot I mapped every blocking edge into and out of the scope, with milestones and purposes. I also ran:
- a CV-5 transitive check, which passes: every in-scope e2e bead reaches BD-0049 and BD-0048;
- a scan for named producers that have no edge;
- a scan for stale "not in closure / not a seed edge / recorded in slice notes" claims;
- a scan for tests without failure meanings and for e2e sections not in house format.

Sub-agents could not be started because the concurrent-agent limit had been reached, so I reviewed and revised every issue myself. A rate limit interrupted the round. After resuming, I re-read each issue with `br show` before touching it again.

## Changes

| Key | Tracker ID | What changed and why |
|---|---|---|
| BDX-0001 | frr-877.12 | **Fold:** CX-x3-78 and CX-x1-02.<br>**Design:** added the exhaustive adapter-to-code map (every `MoneyFault` and admission variant to one registered code, with no wildcard arm).<br>**Dependencies:** now names the existing BDX-0010 [contract] edge for the conversion-proposed codes.<br>**Tests:** 17 named unit tests with input, expectation and failure meaning, and 6 `mut-adp` mutants.<br>**Unchanged:** the acceptance_criteria field. |
| BD-0346 | frr-877.10 | **Fold:** CX-x1-01. The adapter is now consumed from BDX-0001, not re-implemented here.<br>**Dependencies:** now names the existing edges to BDX-0001 and BD-0014.<br>**Tests:** 15 named tests with failure meanings.<br>**Close evidence:** CV-7 receipt path. |
| BD-0347 | frr-877.11 | **Fold:** CX-x1-02. Added envelope-digest equality, the guard-routed RC-533 plant and the §35.2 exemption note on Pass.<br>**Dependencies:** BD-0346 and BD-0333 [contract].<br>**Tests:** 9 named tests.<br>**E2E:** rewrote `e2e/m0_fa_money_core_admission.sh` in house format: 6 steps, BD-0049 fields, CV-4 exits, planted run `E2E_PLANT=envelope_mismatch`.<br>**Paths:** CV-1 gate path, CV-7 receipt path, and a KILL-SUITE-2 event path. |
| BD-0004 | frr-6sf.4 | **Fold:** CX-x1-05. Added the BDX-0002 wrapper slot.<br>**Downstream:** now names BDX-0019 and BDX-0002.<br>**Tests:** 8 named tests, including the mutation test `ci_lane_report_rule_names_from_output`.<br>**Close evidence:** CV-7. |
| BD-0002 | frr-6sf.2 | **Fold:** CX-x1-08. Added the `ban/fa-outside-money-core` extension point with its 4 plants, and made rule registration data, not code.<br>**Downstream:** now names BDX-0001 and BDX-0027.<br>**Tests:** 14 named tests, including `planted_daemon_fa_edge`, `extension_rule_registers_as_data` and `output_deterministic`.<br>**Risks:** added the FA-exemption risk.<br>**Close evidence:** CV-7. |
| BD-0012.1 | frr-877.1.1 | **Fold:** CX-x2-06. BDX-0011 adds TrackEnd, YardId, TrackId, BlockId and LeadId under the construction lint, and `frr-core::service` belongs to BDX-0011 and BD-0095.1.<br>**Downstream:** updated.<br>**Tests:** 7 named tests, including `key::mutant_arena_in_key`.<br>**Close evidence:** CV-7. |
| BD-0165 | frr-7hi.2 | **Stale text:** replaced a "Proposed edge" with the BD-0081 [qualification] edge that already exists.<br>**Design:** the manifest records the measured compute path (KILL-RT-1). The invented RC-617 wording was replaced with BD-0014's registry meaning: admission refused, exit 4, retry `after{ms}`.<br>**Tests:** 11 named tests, including `manifest_adopts_handoff` and `mutant_threshold_after_run`.<br>**E2E:** house format; planted run `E2E_PLANT=inline_fallback` must exit 2 at step 2.<br>**Close evidence:** CV-7. |
| BD-0043.3 | frr-wiw.1.3 | **Design:** `WorldSliceOutcome::Failed.code` is a registered `RefusalCode`, reached through the parent's BD-0014 edge.<br>**Stale text:** removed the note that BD-0014 is outside the closure.<br>**Tests:** 9 named tests, `job::reserve_before_dispatch` … `job::failed_code_registered`.<br>**Close evidence:** CV-7. |
| BD-0043 | frr-wiw.1 | **Dependencies:** BD-0014 [build] (the conversion-ruling edge, giving `RefusalCode` and RC-617) is now listed among the producers.<br>**Stale text:** replaced the Risks line that called BD-0014 "not in this bead's closure".<br>**Tests:** the two unnamed bullets became 5 named cross-child tests with failure meanings: C-B2-04 saturation, typed denial with no inline fallback, lab schedule invariance, one asupersync identity, and a shared-budget mutant.<br>**Design:** added the RC-617 meaning to the admission paragraph. Checklist items for denial and tests were added.<br>**Close evidence:** CV-7. |
| BD-0045 | frr-wiw.3 | **Stale text:** replaced "the runner is not in this bead's closure". BD-0049 and BD-0048 are reached through BD-0043 → BD-0013 → BD-0012.<br>**Downstream:** now names BD-0046.1, BD-0081.1 and BD-0081.2.<br>**Tests:** 6 named tests with failure meanings, adding `bench::byte_budget_respected` (MF-5).<br>**E2E:** `e2e/m0_bench_receipt.sh` rewritten in house format: BD-0049 field list, CV-4 exits, planted run `E2E_PLANT=drop_load`.<br>**Close evidence:** CV-7. |
| BD-0168.2 | frr-7hi.5.2 | **Stale text:** replaced the `_slice_notes.md` pointer. RC-202 is now registered by BD-0014 (HYPOTHESIS), and RC-213 stays out.<br>**Design:** added RC-610's exit and retry class.<br>**Tests:** 6 named tests with failure meanings, adding `cab3_unregistered_rc213_fails`.<br>**E2E:** `e2e/m1_cab3_registry.sh` in house format; planted run `E2E_PLANT=swap_608_610`.<br>**Paths:** CV-1 gate paths and a CV-7 receipt.<br>**Wording:** the *(H)* pass/fail consequence is now explicit. |
| BD-0168.3 | frr-7hi.5.3 | **Stale text:** replaced "RC-202 lacks a registry row".<br>**Design:** RC-202's meaning, and the distinction from BDX-0010's RC-154 for a gateway share; a KILL-EPI-3 event path (CV-1).<br>**Tests:** 6 named tests with failure meanings, adding `epi3_county_gtm_rc202_registered`.<br>**E2E:** `e2e/m1_epi3_parity.sh` in house format; planted run `E2E_PLANT=midpoint_renderer`.<br>**Paths:** CV-1 and CV-7. |
| BD-0345 | frr-877.9 | **Stale text:** replaced "the mapping test runs once BD-0014 lands (not a seed edge)". The BD-0014 [build] edge already exists.<br>**Tests:** 11 named tests with failure meanings, adding `timescale::fault_mapping_registered` and an explicit cross-ISA test.<br>**E2E:** `e2e/m0_dr_case_15.sh` in house format; planted run `E2E_PLANT=clamp_build`.<br>**Close evidence:** CV-7. |
| BD-0016 | frr-877.5 | **Stale text:** replaced the "edge is not in the seed graph; run as `cargo test`" interim. BD-0049 and BD-0048 are reached through BD-0012.<br>**Tests:** added a "Failure means" column to the 17-case table, and stated the cross-ISA digest failure meaning.<br>**E2E:** `e2e/m0_core_fixtures.sh` in house format; planted run `E2E_PLANT=leg_rounding`.<br>**Close evidence:** CV-7. |
| BD-0014 | frr-877.3 | **Stale text:** replaced "the runner from BD-0049 is not in this bead's seeded producer closure".<br>**Dependencies:** added the new BD-0013.2 edge (below) for `CalendarFault`. Corrected "their enums come from BD-0012 and BD-0345": `CalendarFault` is declared by BD-0013.2.<br>**Downstream:** now names BDX-0010, BD-0345, BD-0346, BDX-0001 and BD-0043.<br>**Design:** wrote out the registry-review process that CV-6 cites, and stated that the conversion-proposed rows are BDX-0010's, not seeded here.<br>**Tests:** 13 tests given input, expectation and failure meaning, plus mutant `mutant_wildcard_adapter`.<br>**E2E:** `e2e/m0_refusal_registry.sh` in house format; planted run `E2E_PLANT=hand_edited_table`.<br>**Close evidence:** CV-7.<br>**Risks:** the four unmapped `CalendarFault` variants. |

## Edges added

| Dependent | Dependency | Purpose | Why |
|---|---|---|---|
| BD-0014 (frr-877.3) | BD-0013.2 (frr-877.2.2) | build | BD-0014's `adapter_mapping_exhaustive` matches `CalendarFault` with no wildcard (`UndeclaredScale` → RC-530, `LeapSecondLabel` → RC-531). The enum is declared by BD-0013.2, which was outside BD-0014's closure. Both beads are M0. Before adding the edge I checked that BD-0013.2 does not reach BD-0014. |

`br dep cycles` reported no cycles before and after.

No other edges were needed:
- Named-but-unedged producers in scope are all covered by parent or child process.
- The one exception is BD-0003.4 → BD-0003.3, which that bead itself declares as "no hard edge".

## Children created

None. No in-scope bead had three or more separable deliverables that were not already split.

## Comments

- BD-0013.2 (frr-877.2.2): BD-0014 now depends on it.
  - Its downstream list should name BD-0014.
  - Its four resolution variants have no plan-assigned code (CV-6 wording).
  - Its variant names must stay stable.

## Proposals for the operator

1. **Plan erratum: `CalendarFault` codes.** BD-0013.2 declares 6 `CalendarFault` variants, and the plan assigns codes to only 2 (RC-530, RC-531). `UnknownZoneRules`, `AmbiguousLocalTime`, `NonexistentLocalTime` and `OutsideRuleRevision` need rows from BD-0014's registry review before BD-0014's exhaustive adapter can compile without a wildcard. I invented no numbers.
2. **Round-2 failure-meaning sweep.** 83 of the 98 in-scope issues still list tests without a failure meaning. 6 of those are WP epics, whose format differs. The ones revised this round are the 15 above.
3. **Round-2 e2e house-format upgrade.** These sections lack the `e2e/lib/runner.sh` reference, CV-4 exits or a planted run:
   - WP-31: BD-0164 and BD-0164.1–.5, BD-0166, BD-0167, BD-0168, and BD-0168.1, .4, .5, .6;
   - WP-09: BD-0046, BD-0046.1, BD-0081, BD-0081.3;
   - WP-03: BD-0344, BDX-0010;
   - WP-10: BD-0050, BD-0051, BD-0320, BDX-0002.

   BD-0049 builds the runner, so its own section is exempt.
4. **BD-0013.2's description.** Fold the comment above into its Dependencies section in round 2.
5. **Cross-scope, BD-0159.** Its compare-and-append credit should read BD-0044, not BD-0046.
6. **Plan erratum, BD-0344.** The seed acceptance field calls the typed-equation check "the rule-35 equation lint". §44.4 rule 35 is the DR-suite table check, and the unit check is BD-0333's `xtask plan-check` semantic-contract function. The description already flags this as a plan defect, and the seed field was left unchanged.
7. **Slice-note plan errata** that remain open:
   - BD-0044's milestone (M0 or M1) and its App. K.4 row 41 citation;
   - DrawKey versus RngCtx;
   - the two `IntQuantileTable` shapes;
   - the two refusal sketches;
   - `IdempotencyKey` versus `IdemKey`.
8. **Provenance pointers left in place.** "Recorded in slice notes" pointers remain in the beads below. They are provenance, not stale closure claims, so they were not rewritten:
   - BD-0003, BD-0012.2, BD-0013.1, BD-0015, BD-0024.1, BD-0044;
   - BD-0047.x, BD-0048, BD-0050, BD-0166, BD-0168;
   - the WP-10 and WP-31 epics.
9. **No BD-0165 → BD-0081.2 edge.** It would be redundant: BD-0165 already waits on BD-0081 [qualification], and BD-0081.2 is BD-0081's child.
10. **Seed acceptance fields with old test counts.** In BDX-0001 and BD-0347 these fields still cite the old counts. The counts are minimums, and the revised descriptions' checklists carry the new ones, so the fields were left as they are.
11. **No merges and no edge removals proposed.**

## Round size

**Medium.** This round revised 15 descriptions, added 1 edge and 1 comment, and created no children. The fixes include several closure and stale-text errors that would have misled an implementer:
- BD-0014's `CalendarFault` closure;
- RC-202's status across BD-0168.2 and BD-0168.3;
- the "runner not in closure" claims in BD-0014, BD-0016 and BD-0045;
- BD-0043's missing BD-0014 producer.

Remaining work is systematic and mostly mechanical: failure meanings and the e2e house format (proposals 2 and 3). A second round of medium size is expected.
