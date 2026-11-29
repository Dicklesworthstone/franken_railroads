# Polish round 2, scope W0-M0-a (actor `polish-r2-W0-M0-a`)

Scope: 94 issues (`ms:W0` or `ms:M0` × WP-01, WP-02, WP-07, WP-08, WP-09, WP-11, WP-12, WP-14), 45 untouched by round 1. All mutations carried `--lock-timeout 30000 --no-auto-flush --actor polish-r2-W0-M0-a`. After every batch: `br dep cycles` (none) and `check_tracker.py --from-db` (0 errors, 0 warnings).

## W0 check (scope note)

- No W0 issue waits on an M0 issue, directly or through an ancestor's blocker (scratch check over br semantics). BD-0001 has no predecessor.
- The chain BD-0001 → BD-0007 → BD-0008/BD-0009 → BD-0010 → BD-0011 (+ BD-0005) is all seed edges. The one avoidable wait: under epic containment BD-0008 and BD-0009 wait on BD-0007's whole subtree, including BD-0007.4 (day-one adoption), which they do not need. BD-0007.4 needs only BD-0007.2, so the cost is small. It is recorded in BD-0007 as a scheduling note; see proposal P-1.
- New child BD-0005.1 is W0 and inherits only BD-0005 → BD-0001.

## Changes

### Batch 1 (W0)

| Key | Tracker ID | Change | Why |
|---|---|---|---|
| BD-0005 | frr-6sf.5 | Full rewrite (untouched in r1) | CV-1 (upper-case `<GATE-ID>`), CV-7, CV-9, CV-10, CV-11, CV-12 and OR1-18 (`_repeats.log`) folded in; kill-judgment, receipt-schema and gate-keys templates; test table (10 cases with input, expectation, failure meaning) plus mutants; milestone label W0 stated; downstream list completed (BD-0062, BDX-0002, BDX-0018, BDX-0019) |
| BD-0005.1 | frr-6sf.5.1 | **New child** (task, P0, W0) | About 70 beads cite "BD-0005's ledger check" (CV-9 key rejection, `undeclared_keys`/`template_violations` predicates), but no bead built it, and BD-0011 needs it at W0, before BD-0003.3's M0 `registry-check`. It owns `cargo xtask registry-check docs/delivery`, `registries/gate_keys/<GATE-ID>.toml` (the path BDX-0007 already uses) and an append-only ledger index; 16 tests and 6 mutants |
| BD-0001 | frr-6sf.1 | Edits (untouched in r1) | CA-013 folded in (W0, do first); the dispatcher becomes a registered table (later beads add `deny`, `selftest`, `check-kernel-closure`, `waybill-audit`, `gen-authz`, `release-receipt`); W0 routing of `registry-check docs/delivery` to BD-0005.1; full registry owner list; CV-2 ADR path; 8-case test table and mutants; E2E handed to BDX-0002's `toolchain_pin`/`workspace_metadata` steps (CX-x1-05); CV-7 receipt |
| BD-0007 | frr-35w.1 | Edits | CV-11: `e2e/week0_snapshot_tool.sh` summary and receipt name BD-0007.2 (it named the parent); scheduling note on the subtree wait |
| BD-0008 | frr-35w.2 | Edits | Close-order deadlock: acceptance and close evidence cited BD-0010's run, but BD-0010 blocks on BD-0008. Replaced by the capture report receipt; BD-0010 stays the downstream proof |
| BD-0009 | frr-35w.3 | Edits | Same deadlock fix; parser hand-offs named by child (BD-0032.5.1, BD-0032.3.2, BD-0032.3.3; Form 55 in BD-0032.4); CV-11 child receipts |
| BD-0010 | frr-35w.4 | Edits | `digest` was an object `{expected, actual_primary, actual_restored}`, which BD-0048's rule V6 (one well-formed digest per `digest` field) rejects on BDX-0002's port. `digest` is now the restored blob's sha256 and the three hashes move to `hashes`; predicate updated |
| BD-0011 | frr-35w.5 | Edits | CV-9 key file `registries/gate_keys/GATE-SRC-EP724-ARCHIVE.toml`; test 8 names BD-0005.1's command and predicate; new test 9 (indexed, immutable, CX-x1-04); "INT (integration)" corrected to [INT] integrity |

### Batch 2 (WP-01, M0; all untouched in r1)

Common to every bead in this batch: the test list became a table (input, expectation, failure meaning) with named mutants; the E2E section hands runner-grade e2e to BDX-0002's `e2e/w0_workspace_checks.sh` (CX-x1-05) with the exact step names (`xtask_clean`, `xtask_plant/<check>`, `dep_gate_potency`, `plan_check_clean`, `plan_plant/<id>`), CV-8 (cargo/xtask as artifact steps) and CV-11 (`BDX-0002` in the summary); close evidence became CV-7 receipts under `docs/delivery/receipts/<bead-key>/`. Acceptance-checklist lines were renumbered to match (the pinned `acceptance_criteria` fields are untouched).

| Key | Tracker ID | Bead-specific change |
|---|---|---|
| BD-0003 | frr-6sf.3 | "Slice notes" pointer replaced by the erratum text (rule-34–37 plants counted in BD-0003 but implemented by BD-0333; resolved by BD-0003.11's expected-red markers, retired by BD-0333.1/.3); BDX-0002 and BD-0005.1 hand-offs; acceptance-level cases 1–6; tracker FACT (types, unique `external_ref` index) added beside the HYPOTHESIS, label kept |
| BD-0003.1 | frr-6sf.3.1 | Case `det_registry_not_hardcoded` |
| BD-0003.2 | frr-6sf.3.2 | Cases `caps_env_read`, `caps_output_stable` |
| BD-0003.3 | frr-6sf.3.3 | Ledger-mode boundary with BD-0005.1; W0 registries in the schema list; cases `registry_w0_files_checked`, `ledger_mode_untouched` |
| BD-0003.4 | frr-6sf.3.4 | Cases `loc_generated_unmarked`, `loc_output_stable` |
| BD-0003.5 | frr-6sf.3.5 | Offline advisory snapshot; cases `deny_rider_exception_scoped`, `deny_ignore_expired`, `deny_offline_snapshot` |
| BD-0003.6 | frr-6sf.3.6 | Case 12 `reported_not_failing` |
| BD-0003.7 | frr-6sf.3.7 | Case 11 `exemptions_are_data` |
| BD-0003.8 | frr-6sf.3.8 | Cases `calendar_matches_43_2` (all §43.2 windows written out), `history_notes_ignored` |
| BD-0003.9 | frr-6sf.3.9 | Cases `rule15_same_id_not_denied`, `denylist_loaded_from_appendix` |
| BD-0003.10 | frr-6sf.3.10 | Cases `close_rule_evidence_resolves` (CV-7 receipts must exist), `live_tracker_untouched`; FACT on the converted tracker beside the kept HYPOTHESIS |
| BD-0003.11 | frr-6sf.3.11 | Corpus manifest `tools/plan-check/fixtures/corpus.toml` (ids, corpus, rule, source, patch, part, marker) and `known_answers_r7.toml`, the inputs BDX-0002's steps read (19 + P); `ExpectedRed` per BD-0047; the duplicate rule-10 construction (Corpus C = r4 R18) registered once; cases `corpus_one_rule_each`, `corpus_manifest_complete` |
| BD-0006 | frr-6sf.6 | BD-0002's rule names bound per case (`asup/count`, `source/identity`, `ban/open-sharealike`, `ban/release-inbound`, `units/test-root-for-production`, `units/incomplete-evidence`); new case `po_suite_1_incomplete_evidence`; E2E = BDX-0002's `dep_gate_potency` |
| BD-0333 | frr-6sf.7 | Acceptance-level table; erratum resolution stated; rule 34's tracker twin (`check_tracker.py`, OR1-09) |
| BD-0333.1 | frr-6sf.7.1 | Cases `contracts_no_wildcard_arm`, `rule36_expected_red_retired` |
| BD-0333.2 | frr-6sf.7.2 | Cases `oracle_production_path_fails`, `registries_schema_registered` |
| BD-0333.3 | frr-6sf.7.3 | OR1-09 folded in (parser-free type homes BD-0327/`frr-core`); case `rule34_schema_home_allowed` |
| BD-0333.4 | frr-6sf.7.4 | Case `admission_wrong_package_fails` |
| WP-01 | frr-6sf | Bead map lists BD-0005.1; Week-0 note (BD-0001, BD-0005, BD-0005.1 at W0; BDX-0002 reruns at M0) |

### Batch 3 (WP-08, M0; all untouched in r1)

Common: test tables with failure meanings and mutants; every E2E written out step by step under `e2e/lib/runner.sh` and BD-0048, with the full §45.2 field list, CV-4 exits, CV-8 (every `cargo`/`xtask` run is an artifact step; round 1 left `cab_step`s on `xtask check-deps` in BD-0037 and on `cargo test` suites in BD-0041 and its children) and CV-11; CV-7 receipt paths; gate-record citations use BD-0042's CV-9 keys.

| Key | Tracker ID | Bead-specific change |
|---|---|---|
| BD-0036 | frr-ur0.1 | Verb row `net.project` (HYPOTHESIS, owner-proposed under §31.3); lane-ceiling refusal stated as 3xx, exit 7, code per CV-6 (no RC invented); manifest names aligned to BD-0032.2 (`ReleaseSetManifest.members: MemberRole → AdmissionId`, receipt `admitted_inputs: InputManifestRef`); cases 15–17 (admitted inputs, `IdContract::InternalOnly`, no schema redefinition); e2e step 7 (`StructuralOnly` join stays unresolved, the acceptance's key point); edges below |
| BD-0037 | frr-ur0.2 | Scope item 7 now registers topology rows for BD-0002's `ban/open-sharealike` (it described a new rule); case 8; e2e rebuilt (8 steps: `xtask` as artifact steps, Open roots equal with `store/sharealike/` absent, could-read taint, API snapshot) |
| BD-0038 | frr-ur0.3 | Verb `net.replay` (BDX-0004's "BD-0038's replay verb"); case 12 (`FirstKnown.reconstructed`); BDX-0004 listed as consumer |
| BD-0039 | frr-ur0.4 | Receipt `coverage_rows.json`; the GATE-NET-CARRIER records and fallback event are BD-0042's (keys `coverage-us/ca/mx`, `narn-parity`), not written here; verb `net.coverage`; cases 10–11 |
| BD-0040 | frr-ur0.5 | Verb `net.rights` (`query`, `parity`) to stay within the seven-verb cluster cap; BD-0039 hand-off names; cases 13–14 (unavailable-coverage class, MF-1 wording lint) |
| BD-0041 | frr-ur0.6 | E2E steps 1–6 are artifact steps over each child's test report; bundle cases 1–3 |
| BD-0041.1 | frr-ur0.6.1 | Standalone `e2e/net_licence_firewall.sh`: summary bead corrected to BD-0041.1 (CV-11; it named the parent); its mutation step is an artifact step |
| BD-0041.2–.6 | frr-ur0.6.2–.6 | Test tables; artifact-step e2e; receipts cited by BD-0042's keyed records |
| WP-08 | frr-ur0 | WP-11 (e2e only) and WP-01 (rule 34) dependencies; the `net` verb cluster (seven verbs, the §31.3 cap) |

### Batch 4 (operator ruling OR2-01, and a repair)

| Key | Tracker ID | Change |
|---|---|---|
| BD-0327 | frr-ur0.15 | OR2-01: the schema is its own crate `frr-net-schema` at `crates/frr-net-schema/`, re-exported unchanged as `frr_net::schema` (consumer paths unchanged); schema-only consumers depend on it alone; topology rows named; `Ledger`/`Graph` keep pure constructors here and BD-0036's behavior becomes a trait in `frr-net` (Rust allows inherent impls only in the defining crate); purity rule now crate level. Tests became a table; `profile_digest_and_control_state_homed_here` runs at crate level with `cargo metadata` (it sat under the E2E heading); new `schema_closure_excludes_net_ingest_infer` and `reexport_path_identity`. E2E: the two `cab_step`s over `xtask check-deps` became artifact steps (CV-8), plus a `cargo metadata` closure step (5 steps). The placement HYPOTHESIS is now the operator's DESIGN decision (recorded, not upgraded by me). Title is plan-pinned and still says `frr-net::schema`, which stays a valid path |
| BD-0333.3 | frr-6sf.7.3 | OR2-01: rule 34 gains a crate-level half over `cargo metadata` (data file `tools/plan-check/rule34_crates.toml`, HYPOTHESIS name; forbidden packages `frr-net`, `frr-ingest`; absent packages reported, never passed); cases 16–19 and two mutants |
| BD-0036 | frr-ur0.1 | OR2-01 consequence: `Ledger`'s admission and `claims(subject, attr, as_of)` read path are a `frr-net` trait (`LedgerStore`, HYPOTHESIS) over `schema::Ledger` |
| WP-08 | frr-ur0 | Scope bullet names `frr-net-schema` and the re-export |
| BD-0036, BD-0038, BD-0039, BD-0040 | | Repair: my scratch applier dropped a second `APPEND_TO` block (a loop-variable clash); the four missing Plan-references lines were re-added once. Every other applied spec was rechecked against the live text: no other block was lost and no change is duplicated |

### Batch 5 (WP-09, WP-12, epics, pointers, gate keys)

| Key | Tracker ID | Change |
|---|---|---|
| BD-0043.1 | frr-wiw.1.1 | Untouched → table (10 cases), mutants; constructors registered in BD-0003.2's `registries/regions.toml`; plant named `caps/unregistered-constructor`; CV-7 |
| BD-0043.2 | frr-wiw.1.2 | Untouched → table (8 cases, new terminal-denial case), mutants; RC-617's consumer is BD-0164.3; CV-7 |
| BD-0044 | frr-wiw.2 | Untouched → table (7 cases), mutants; the closure plant names BD-0002's `asup/count` and `topology/undeclared-edge`; "(slice notes)" pointer replaced by the erratum text; CV-7 |
| BD-0046 | frr-wiw.4 | `children.json` pointer removed; acceptance-level cases (PO registry, durability cost kept separate); CV-11 owner of the script named |
| BD-0046.1 | frr-wiw.4.1 | CV-11: the summary named the parent `BD-0046`, now `BD-0046.1`; CV-8 and CV-4 exits stated; table with case 8 (fault models reported separately) |
| BD-0046.2, BD-0046.3 | frr-wiw.4.2, .3 | Tables with failure meanings; CV-7 |
| BD-0057 | frr-0ln.1 | polish-r1 comment folded in (CV-7 filed copy, CV-9 key `m0-spike`, CV-8 predicates); table and mutants |
| BD-0058 | frr-0ln.2 | polish-r1 comment folded in (dated CV-7 path, CV-8 artifact step, BD-0059's `purity_failure_invalid`); new case `planted_solver_dep_fails` (ID-57); table and mutants |
| BD-0035, BD-0042, BD-0059 | frr-880.4, frr-ur0.7, frr-0ln.3 | Hand-off to BD-0005.1: each gate bead now commits `registries/gate_keys/<GATE-ID>.toml` with its CV-9 keys. Without the file, BD-0005.1's `ledger/undeclared-key` rule rejects the record. All three already reach BD-0005.1 in the graph |
| BD-0041, BD-0327, BD-0333.1 | | Pointers to `children.json` and "slice notes" replaced by content (OR1-09 text; "report the difference in the CV-7 receipt and as a plan erratum") |
| WP-09, WP-11 | frr-wiw, frr-98u | Untouched epics: round-2 notes. WP-11 records the WP-08 e2e Cab edge, the `net` cluster, and codes 543 (CX-x3-07) and 632 (CX-x3-08) |

Conversion comments CX-x1-08 (BD-0002), CX-x1-05 (BD-0004), CA-007 (BD-0034), CX-x3-07 (BD-0053), CX-x3-08 (BD-0056), CA-012 and CX-x1-03 (BD-0010) and CX-x1-04 (BD-0011) were checked: each is already in its description. No OR1-C item names a bead in this scope; OR1-C12 (fold comment-only rulings) is done for BD-0057 and BD-0058, the only in-scope beads whose rulings lived only in comments.

## Edges added (2)

| From | To | Purpose | Why |
|---|---|---|---|
| BD-0036 (frr-ur0.1) | BD-0053 (frr-98u.2) | contract | The WP-08 M0 e2e scripts' `cab_step`s run `frr net …`; `frr` is BD-0053 and the verb-row format is BD-0052, reached through it. Only BD-0052 and BD-0053 are new to WP-08's closure; BD-0037–BD-0042 inherit the edge. Acyclic, M0 → M0, rule-34 clean (BD-0036 is already outside the rule-34 closures) |
| BD-0036 (frr-ur0.1) | BD-0333.3 (frr-6sf.7.3) | qualification | BD-0036's acceptance item "no generated-family bead lists this bead in its closure" is evidenced by rule 34, which BD-0333.3 implements |

## Children created (1)

BD-0005.1 (frr-6sf.5.1), batch 1.

## Comments added

None.

## Proposals (for the operator or other scopes)

- **P-1 (BD-0007 subtree wait).** BD-0008 and BD-0009 wait on BD-0007.4 (day-one adoption) through epic containment. Option: retarget the seed edges to BD-0007.2. This is a seed-edge change, so it goes to the errata. The cost is small.
- **P-2 (BDX-0002, WP-10).** (a) `w0_record_parity` should read BD-0010's new `hashes.{expected, actual_primary, actual_restored}`. V6 rejects an object in `digest`. (b) Add a `ledger_check_plants` step for BD-0005.1. (c) Read P from BD-0003.11's `corpus.toml` and the known answers from `known_answers_r7.toml`. (d) Add a qualification edge BDX-0002 → BD-0333, so that the M0 receipt shows the rule-34–37 markers retired.
- **P-3 (BD-0293, WP-10).** The path `docs/delivery/GATE-HARN-1/2026-12-07.md` is not CV-1, and the bead declares no CV-9 keys or key file.
- **P-4 (CONVENTIONS.md).** Add a CV-9 addendum: every gate bead commits `registries/gate_keys/<GATE-ID>.toml`, which BD-0005.1 reads. Gate beads outside this scope need the line that BD-0035, BD-0042 and BD-0059 now carry.
- **P-5 (cab-step edges, CV-5 pattern).** Beads outside WP-08 whose e2e uses `e2e_cab_step` have no path to BD-0053 (for example BD-0305 and BDX-0022 with `net.rail_profile`). The operator could batch-add X → BD-0053 like CV-5, where it is acyclic and milestone-consistent.
- **P-6 (verb registry, OR1-C04 path).** Register the HYPOTHESIS `net` verbs (`net.project`, `net.replay`, `net.coverage`, `net.rights` with `query`/`parity`), beside BD-0305's, BD-0222.4's and BDX-0005's, at the seven-verb cap. Record BD-0036 as a candidate emitter for BDX-0010's proposed 330 ("export closure breach") or a new 3xx lane-ceiling code. No number is assigned here (CV-6).
- **P-7 (OR2-01, round 3, other scopes).** Consumers that need only schema types should name `frr-net-schema`: BD-0108.1, BD-0108.2, BD-0161.1, BD-0305, BD-0328–BD-0330, BD-0082 and BDX-0030. BD-0161 and other callers of `Ledger::claims` should call `claims` through BD-0036's `frr-net` trait. BD-0120 adds `m1-floor` to `registries/gate_keys/GATE-KERN-1.toml`. §35.1's crate map gains a `frr-net-schema` row (plan errata).
- **P-8 (errata for the plan owner).** These are carried in the bead text, and the plan is unchanged. BD-0003/BD-0333: the rule-34–37 plants are counted in BD-0003 but implemented by BD-0333. BD-0044: the "Appendix H.2" citation should be App. K.4 row 41. BD-0333's text notes that BD-0344 calls the equation lint "rule-35".

## Notes

- **Scratch.** Early in the session I wrote `scratchpad/q.py` in the shared root, and another agent's file of the same name replaced it. I then worked in `scratchpad/W0-M0-a/`. Under OR2-02 all later scratch is in `scratchpad/r2-W0-M0-a/`. The earlier `W0-M0-a/` folder is left in place, because nothing is deleted.
- **Heredoc.** Once, early on, I ran a heredoc into python that created no file. All files were written with Write and Edit.
- **Labels.** No epistemic label was upgraded. The tracker FACT in BD-0003 and BD-0003.10 sits beside the kept HYPOTHESIS. BD-0327's placement HYPOTHESIS became DESIGN by operator ruling OR2-01, which is recorded as the operator's decision.
- **Pinned fields.** No plan-seed title or `acceptance_criteria` was changed. Only description checklists were renumbered.

## Round size

**Large.** 54 of the 94 in-scope descriptions were revised: all 45 untouched issues, plus 9 touched ones (BD-0007…BD-0011, BD-0327, BD-0035, BD-0042 and BD-0059). The round also created 1 child, added 2 edges and added 0 comments. After every batch, `br dep cycles` found no cycles, `check_tracker.py --from-db` reported 0 errors and 0 warnings, and the W0 check found 0 violations.
