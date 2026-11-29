# Polish round 1 — D-roadbed-tt (WP-08 Roadbed v0, WP-52 Roadbed v1, WP-15 Test Track)

Actor: `polish-r1-D-roadbed-tt`. Every mutation used `--lock-timeout 30000 --no-auto-flush`. Descriptions were written to scratch files with Write, then applied with `br update <id> --description-file <file> --if-unchanged <updated_at>` through a guarded helper. Before each apply, the helper checked:
- all 13 headings present and in order;
- no placeholder words;
- the plan acceptance quote kept verbatim;
- the live text unchanged since the snapshot.

No seed title or `acceptance_criteria` field was changed. Criteria added this round sit in each description's checklist. Every epistemic label was kept. `br dep cycles` reported no cycles after each batch.

Scope at start: 81 issues (3 WP epics, plan beads, elab children, conversion-added BDX beads).

## Counts
- Descriptions revised: 27 (26 beads plus the WP-15 epic).
- Children created: 1 (BD-0328.1).
- Dependency edges added: 4, plus the parent edge that `--parent` created for BD-0328.1.
- Comments added: 0.
- Edges removed: 0. Status changes: 0. No forbidden verb was used.

## Changes (key, tracker ID, what, why)

### WP-15 Test Track
| Key | ID | What | Why |
|---|---|---|---|
| BD-0328 | frr-x0j.10 | Tests 9→12, each with input, expectation and failure meaning: a real-fragment mutant, seed potency, a no-receipt lineage. New scope item 5 registers `TopologyGrammarId` v1 and the `TopologyParameterCardId` rows `shortline/v1` and `shortline-mini/v1`. Grammar v1 rule list marked HYPOTHESIS. E2E has 6 steps: `check-deps` and the rule-34 check became `artifact_step`s, with CV-3, CV-4 and CV-7. The full consumer list is now stated. Ordering risk added (HYPOTHESIS). | Tests had no expectations. `xtask` is not a Cab verb: a `cab_step` with exit 1 breaks BD-0048 rule V8. The M0 acceptance names worlds whose world cards BD-0082 only authors at M1 (see Proposals). |
| BD-0328.1 (new) | frr-x0j.10.1 | Child: a family-agnostic, train-level movement generator for inference truth (§14.4 step 4, T-YC-5), inside the parser-free closure. 10 unit tests. E2E: not applicable standalone; BD-0066 step 5 exercises it. | BD-0066 owned the generator. Generated inference worlds (GATE-INF-SYN, GATE-YC-SYN-01, BD-0158) would then inherit BD-0036 and break §44.4 rule 34. |
| BD-0329 | frr-x0j.11 | Now owns the family-agnostic isolation fixture harness (`frr-gen::isolation_fixtures`, name HYPOTHESIS). Tests 9→12: mask and reward mutants, a wall-location matrix, privileged channels. E2E has 6 steps under CV-3, CV-4 and CV-7. | The plan reruns "BD-0067's fixtures" here, but BD-0067 is outside the rule-34 closure. Without this change the generated seal waits on the Roadbed ledger. |
| BD-0330 | frr-x0j.12 | CV-1 receipt `docs/delivery/gates/GATE-GEN-SEAL/<date>-generated.md`, with all §40.2 `GateReceipt` fields, the `GateUseDecision` path, the register row and ER-017. States the boundary with BDX-0006 (its parser rerun is not cited, to keep the closure parser-free). OPEN-GEN-2 text inlined. Tests 5→9. E2E 4 steps. Consumers completed. | The gate bead had no record path and no receipt shape. |
| BD-0084 | frr-x0j.6 | CV-1 receipt `<date>-roadbed-derived.md` with GateReceipt fields. BDX-0006 is now cited evidence; the edge already existed but the text did not mention it. Cross-family rule and test (neither family's pass admits the other). Tests 4→7. E2E 4 steps. Each consumer listed with what it reads. | Same gate-record gap. The text and the edge disagreed. |
| BD-0273 | frr-x0j.7 | Producer BD-0082.3 added (edge). The micro-fixture enumerator run moved to BDX-0021, which builds the enumerator downstream; BD-0273 commits the hand-scored fixture. Record path `docs/delivery/events/<date>-open-gen-4-resolved.md` (HYPOTHESIS). Regimes and the DP fallback clause stated. Tests 8→10. E2E 5 steps (edit under the same version refused). | The freeze needs the mini card's digest. A test ran code that is built downstream. |
| BD-0082 | frr-x0j.4 | Parent tests added: `clean_checkout_complete_cards`, `closure_rule_34_parent`, `same_yard_digest_across_worlds`. E2E 5→7 steps, including a tamper refusal and a clean-checkout rebuild on the complete cards. Consumers stated with what they consume. | The parent had no tests of its own. Rule 34 had to be rechecked once the M1 cards exist. |
| BD-0082.1 | frr-x0j.4.1 | Tests 11→14, all rewritten as input, expectation, failure meaning (several were bare names). Added: the run-around cost reaching HOS and Paymaster, the DST zone, the tariff instrument citation, the single-currency FX card, a sealed hazard card with ARH-09 variants, and the desk trail. E2E step under CV-4. | Several scope items had no test. |
| BD-0065 | frr-x0j.1 | `_slice_notes.md` pointer removed. A-GEN-4, GB-GEN-2, KILL-GEN-1 and KILL-GEN-2 inlined. Parent `check_deps_rule_34` test added. E2E 6 steps (a synthetic-origin admission is refused) under CV-4 and CV-7. | Self-containment. |
| BD-0065.1 | frr-x0j.1.1 | Tests 8→11 (trainer-only data absent, canonical address, belief fork). A-GEN-6 inlined. | Untested scope. |
| BD-0065.2 | frr-x0j.1.2 | Tests 8→10 (unpinned and out-of-scope cases, Budget). Budget no-render case added. | Untested branches. |
| BD-0065.3 | frr-x0j.1.3 | Tests 14→18: tariff/FCS and anchors had no test; added Form 71 zero and 1 mph, and i128 accumulation. Every test names its input. | Untested operators. |
| BD-0066 | frr-x0j.2 | Calls BD-0328.1 for movement (edge). `_slice_notes.md` pointer removed. Tests 9→11 (footprint strata, Open lane only). E2E under CV-4 and CV-7. BD-0154's consumption stated. | Rule-34 fix. Self-containment. |
| BD-0067 | frr-x0j.3 | Uses BD-0329's harness (edge). Tests 9→10, all with inputs (adds `missed_junction_unsealed_mutant_fails`). A-GEN-1 inlined. E2E under CV-3 and CV-4. | Harness ownership. Bare tests. |
| BD-0083 | frr-x0j.5 | `_slice_notes.md` pointer removed. The parser-parity placement is stated in full: the canonical-row decoder here, the real parsers in BDX-0006. Roles of BD-0328.1 (edge) and BDX-0020 stated. Parent `closure_rule_34_bd0083` test. E2E 3 steps under CV-4 and CV-7. | Self-containment. The generator dependency was missing. |
| BD-0083.1 | frr-x0j.5.1 | All 13 tests now keyed to their cases, with expectation and failure meaning. The real-parser rerun pointer now names BDX-0006. | Bare test names. |
| BD-0083.2 | frr-x0j.5.2 | Tests 12→13 (`replays_add_no_worlds`), all with input, expectation and failure. Cumulative spending bound α(1 − 1/(n+1)) < α stated and tested. | Bare tests. The cluster rule was untested. |
| BD-0291 | frr-x0j.8 | Parent tests `closure_parser_free` and `manifest_cites_seal`. E2E 7 steps with expectations, CV-3 (mismatched twin pair, exit 8), CV-4 and CV-7. Seal-receipt citation via the CV-1 path. | The e2e had no exit semantics. The rule-34 property was unchecked. |
| BD-0321 | frr-x0j.9 | Parent `closure_parser_free` test. E2E 5 steps with expectations, CV-3 (unsealed scored run, exit 3), CV-4 and CV-7. `NotRun` filed under the CV-1 events directory. Consumer reads stated. | Same. |
| BD-0321.2 | frr-x0j.9.2 | Tests 6→8 (crew-blind planner potency; disruption leaves λ0 and θ unchanged), all with input, expectation and failure. Replayability stated. Hazard card attributed to BD-0321.3. | The potency case was untested. |
| BD-0321.3 | frr-x0j.9.3 | Tests 5→7 (sign constraints, retired audit), all with input, expectation and failure. Sign-constraint list inlined. Seal citation via the CV-1 path. | Bare tests. |
| WP-15 epic | frr-x0j | Scope and bead map now include BD-0328.1, BD-0329's harness, BD-0273 after BD-0082.3, BDX-0006 and the conversion-added beads. The two GATE-GEN-SEAL CV-1 paths and the ordering HYPOTHESIS added to Notes. | The epic no longer matched the graph. |

### WP-08 Roadbed v0
| Key | ID | What | Why |
|---|---|---|---|
| BD-0042 | frr-ur0.7 | CV-1 receipt paths per gate and check key, with kinds (DESIGN defaults, HYPOTHESIS). GATE-NET-CARRIER has a coverage receipt per country plus a *separate* NARN-parity receipt. All `GateReceipt` fields. Events files for fallbacks and kills. BD-0068 writes the use records. Tests 7→12: US failure blocks; parity separate from coverage; the `StructuralOnly` ceiling; KILL-SUITE-2 fired; receipts immutable. The `xtask plan-check` `cab_step`s became `artifact_step`s. CV-4 and CV-7 added. BD-0037 and BD-0040 are explained as transitive through BD-0041. | Gate records had no path or shape. `xtask` exit 1 would break rule V8. |
| BD-0079 | frr-ur0.12 | CV-1 paths and check keys; all GateReceipt fields. KILL-NET-1 is now judged from **BDX-0004's measured E-NET comparison**: the existing qualification edge was not reflected in the text, which still said no baseline bead existed and pointed to `_slice_notes.md`. A missing BDX-0004 receipt gives `NotRun`, never an estimate. Tests 7→12 (unresolved pairs counted, no pooled PT pass, the proximity-only transfer refused, warm and incremental roots, the KILL-NET-1 two conditions). The `xtask` steps became `artifact_step`s. CV-4 and CV-7. | A stale HYPOTHESIS. Self-containment. Gate-record shape. |
| BD-0325 | frr-ur0.14 | The Out-of-scope "no bead in the seed; recorded in `_slice_notes.md`" now names **BDX-0005**, which runs the T-NET-10 census and files the OD-09 decision and already depends on BD-0325. BDX-0005 added as a consumer. The census capability is separated from the census run. E2E steps inlined with CV-3 (capability mutation, exit 7), CV-4 and CV-7. | A stale pointer contradicted the graph. |

### WP-52 Roadbed v1
| Key | ID | What | Why |
|---|---|---|---|
| BD-0223 | frr-40q.2 | CV-1 receipt paths for GATE-NET-LRS (per country) and GATE-NET-IDFREEZE. All GateReceipt fields. The ADR draft at its CV-2 path (`ADR-TBA-identity-contract-v1`, HYPOTHESIS: no number assigned). Events for the single-release decision and for reopening. Tests 7→10 (all three LRS criteria required; exact bound at n = 299 vs 298; Mexico scope). The `xtask` step became an `artifact_step`. CV-4 and CV-7. | Gate-record shape. The 299-case arithmetic was untested. |
| BD-0238 | frr-40q.4 | CV-1 receipt paths and kinds. KILL-NET-3 and KILL-SUITE-1 events files. Census refresh files a new GATE-NET-BORDER receipt. OPEN-INF-7 and OPEN-INF-10 inlined from §13 (was "full text in BD-0237.4 / BD-0305"). BDX-0005 (OD-09 decision) stated as a producer: the edge existed, the text lacked it. Tests 7→13. The `xtask` step became an `artifact_step`. CV-4 and CV-7. | Self-containment. Gate-record shape. The text and the edge disagreed. |
| BD-0237 | frr-40q.3 | `_slice_notes.md` pointer replaced by the placement rationale for the synthetic Open micro projection. E2E steps itemized with expectations under CV-4 and CV-7. Parent `bundle_complete` test. BDX-0005 named in Out of scope. | Self-containment. The e2e had no exit semantics. |

## Edges added (all `{"plan":"polish round 1", ...}`)
| Dependent | Dependency | Purpose | Why |
|---|---|---|---|
| BD-0067 (frr-x0j.3) | BD-0329 (frr-x0j.11) | build | Reuses the parser-free isolation fixture harness that BD-0329 now owns. |
| BD-0273 (frr-x0j.7) | BD-0082.3 (frr-x0j.4.3) | build | The freeze commits the mini world card's digest and rosters. |
| BD-0066 (frr-x0j.2) | BD-0328.1 (frr-x0j.10.1) | build | Calls the family-agnostic movement generator. |
| BD-0083 (frr-x0j.5) | BD-0328.1 (frr-x0j.10.1) | build | BD-0083.1's PO-GEN-3 traces score movement truth from BD-0328.1. Rule 34 still holds because the generator is parser-free. |

None of these edges makes an earlier milestone wait on a later one: all are M0→M0 or M1→M0/M1. No e2e edges to BD-0048 or BD-0049 were added (CV-5: the operator adds them in one batch).

## bv hints
- BD-0284 → BD-0237 and BD-0284 → BD-0238: **rejected**. BD-0284 is the WP-50 Rule Book §213.237/§213.240 predicate bead. Its text never references OSM conflation, the M3 Roadbed gates or the micro projection; the hint rests on keyword overlap only. BD-0284 is also out of scope. No edge is proposed.

## Proposals for the operator
1. **Plan erratum (ordering).** BD-0328 (M0) acceptance names `gen:shortline/v1` and `gen:shortline-mini/v1`, but BD-0082.1 and BD-0082.3 author those world cards at M1, downstream. Round 1 reads the M0 obligation as registering the two topology parameter cards, and BD-0082's e2e reruns the clean-checkout build on the complete cards. The plan text should say so.
2. **Plan erratum (PO-GEN-1 fixtures).** §14.9 says BD-0329 reruns "BD-0067's fixtures", but BD-0067 is outside the rule-34 closure. Round 1 moves the harness to BD-0329, and BD-0067 reuses it. The plan wording should follow.
3. **Plan erratum (movement generator).** §14.4 step 4's movement generator was placed in BD-0066, the Roadbed-derived family. It now lives in BD-0328.1, inside the parser-free closure. Please confirm, and amend §45 so BD-0066 and BD-0083 list it.
4. **PO-GEN-3 "ordinary ingestion".** Is it the `SchemaContract` canonical-row decoder (BD-0083, parser-free) or BD-0032's parsers (BDX-0006)? Round 1 keeps both: BD-0083 runs the decoder, BDX-0006 runs the real-parser qualification receipt, BD-0084 cites both and BD-0330 cites only BD-0083. A plan sentence would settle it.
5. **CV-1 check keys.** BD-0042, BD-0079, BD-0223, BD-0238, BD-0330 and BD-0084 now name check keys as DESIGN defaults (HYPOTHESIS). The operator may want one registry of check keys per gate (BD-0005's templates).
6. **`xtask` steps in e2e scripts.** BD-0048's rule V8 rejects a `cab_step` with exit 1, and `xtask` is not a Cab verb. This round converted the `xtask check-deps` and `xtask plan-check` `cab_step`s to `artifact_step`s in the beads it revised. The same pattern remains in BD-0037 (frr-ur0.2) and BD-0327 (frr-ur0.15), and probably in other slices. A CONVENTIONS row would settle it project-wide.
7. **BD-0065 ↔ BD-0025 edge.** HYPOTHESIS, left unchanged; carried from the earlier session's notes for operator review.

## Left for round 2 (reviewed, not revised this round)
These issues were read and their defects recorded, but not rewritten because of time. None has a correctness conflict with the graph, except where noted.
- **E2E without CV-4/CV-7 or runner/validator wording; scripts otherwise complete:**
  - BD-0036, BD-0037 (also `xtask` `cab_step`s), BD-0038, BD-0039, BD-0040, BD-0075, BD-0076, BD-0077, BD-0305, BD-0327 (also `xtask` `cab_step`s);
  - BD-0041 and BD-0078 (parents);
  - BD-0222 (parent) and its children BD-0222.1 to BD-0222.4.
- **Unit tests named without input, expectation or failure meaning:**
  - BD-0041.1 to BD-0041.6;
  - BD-0078.1 to BD-0078.4;
  - BD-0082.2, BD-0082.3, BD-0082.4;
  - BD-0222.1 to BD-0222.4;
  - BD-0237.1 to BD-0237.6;
  - BD-0291.1 to BD-0291.4;
  - BD-0321.1;
  - BD-0325.1 to BD-0325.3.
- **Pointers:**
  - BD-0237.2 still says "see `_slice_notes.md`". The rationale is now inlined in BD-0237's Risks, but the child should get the same sentence.
  - BD-0327 says "(see the slice notes)" after a sentence that already gives the reason; only the pointer should go.
  - BDX-0006, BDX-0013, BDX-0022, BDX-0024 and BDX-0025 cite slice notes as provenance in Plan references. Their content is inline, so these are acceptable.
- **WP-08 and WP-52 epics:** their bead maps do not yet mention BDX-0004, BDX-0005 or BDX-0022.

## Process notes
- Concurrent forks were refused ("subagent limit reached"), so all work was done inline. Nothing was retried.
- A rate-limit stop interrupted the run. After restart, every earlier change was confirmed read-only with `br show --json` before work continued; nothing was redone.
- Scratch slip: at the start, the full `br list` output (about 8.6 MB) was written to the session scratchpad as `all.json` by a shell redirect, not by Write. It could not be shrunk afterwards, because Write needs a prior Read and the file is too large to read. It was not deleted (no-delete rule). It is still in the session scratchpad and can be removed by the operator.
- No web access. No RC numbers invented: no new refusal codes were needed, and the expected refusals use CV-3 exit classes only.

## Self-assessed round size
**Large.** The round fixed:
- two rule-34 closure conflicts, one of which needed a new child;
- one ordering defect and one missing producer edge;
- two stale HYPOTHESIS or pointer texts that contradicted existing edges (KILL-NET-1 and BDX-0004; OD-09 and BDX-0005);
- missing CV-1 gate-record shapes on six gate beads;
- a project-wide `xtask` `cab_step` pattern that BD-0048's validator would reject.

About 35 in-scope issues still need test-shape and CV-4 work, so round 2 should still be at least medium.
