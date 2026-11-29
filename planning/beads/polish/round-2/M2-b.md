# Polish round 2, scope M2-b (ms:M2 × WP-07, WP-15, WP-39, WP-40, WP-42, WP-52)

**Actor:** `polish-r2-M2-b` · **Date:** 2026-11-29

**Scope:** 94 issues from `_partition.json`, now 95 with the new BD-0203.5. Fifteen of them had been left untouched by round 1.

**Checks:** after every batch, `br dep cycles` reported no cycles and `check_tracker.py --from-db` reported 0 errors and 0 warnings. The last run checked 1062 issues.

## Counts

| Item | Count |
|---|---|
| Descriptions revised | 39 |
| Children created | 1 (BD-0203.5) |
| Blocking edges added | 8 (3 for BD-0203.5, 5 to BD-0327 under OR2-01) |
| Comments added | 0 |
| Acceptance fields corrected (OR1-22) | 5: BD-0222.3, BD-0222.4, BD-0200.5, BD-0215.3, BD-0203.5 |

I made no deletes, status changes, `dep remove` calls or syncs, and I added no CV-5 edges.

## 1. Untouched issues (all 15 brought to the round-1 standard)

### BD-0222, BD-0222.1–.4 and BD-0223 (WP-52)

**Parent pointer and hand-off names**
- Removed the children.json pointer from the parent.
- Named the control sources by their producers: BD-0032, BD-0324.2, BD-0325.2 (`NrwnNid`, `Frozen`) and SRC-MX-001's placa kilométrica.
- Added BD-0012.4's `MilepostQuery` and BD-0327's LRS types.

**Tests**
- Gave every child's test its input, expectation and failure meaning.
- Added mutants:
  - `fit-reads-holdout`;
  - `real-data-labels`;
  - `ungrouped-audit`;
  - `mp_lookup_single_best`.
- Added three parent integration tests.

**E2E script**
- Wrote the full e2e `e2e/net_lrs_idfreeze.sh`, owned by BD-0222.4 (CV-11).
  - It has a denominator of 9, because T-NET-7 runs once per country.
  - It has two negative runs.

**Records**
- Added a CV-7 receipt for each child.
- Declared the CV-9 keys in BD-0223:
  - `lrs-{us,ca,mx}-{monotone,residual,equation-recall}`;
  - `idfreeze-replay-coverage`;
  - `idfreeze-f-lin-suite`;
  - `idfreeze-false-join-audit`.
- Added `_repeats.log` and the pre-trigger `NotApplicable{trigger_basis}` for BD-0224.

**Other fixes**
- Restored a lost feature: OPEN-NET-6, which compares TRACKS against Form 71 `numberofmaintracks` (BD-0222.3 item 5, test 8).
- Corrected an arithmetic error: the 1−0.05^{1/n} upper bound at n = 299 is 0.9969%.

### WP-52
- Added a "Records and scripts" section.
- Added the OPEN-NET-6 note and the KILL-NET-2 line (judged in BD-0038).

### BD-0291.1–.4 and BD-0321.1 (WP-15)
- Rewrote all five in full. Every test now has an input, an expectation and a failure meaning.
- Each child has one mutant:
  - `branch-via-f`;
  - `split-drops-240`;
  - `sampled-enumeration`;
  - `twin-check-skipped`;
  - `card-duty-limit`.
- Each child has a CV-7 receipt, and each maps to its steps in the parent's e2e (CV-11).
- BD-0291.4:
  - The family seal commitment is now kept separate from BD-0330's single `generated` receipt.
  - The use is recorded at `docs/delivery/uses/BD-0291/GATE-GEN-SEAL.md`.
  - A missing seal is refused with code 860.
  - A mismatched twin pair is refused with exit 8 under the CV-6 phrase, because no code is registered for it.
- BD-0291.3 now publishes its enumeration artifact by digest to BD-0230.

### BDX-0008, BDX-0009, BDX-0013 and BDX-0025

**Codes folded in from comments to descriptions (OR1-C10, OR1-C12)**

| Bead | Ruling | Codes |
|---|---|---|
| BDX-0008 | CX-x3-82 | 168 and 256 |
| BDX-0009 | CX-x3-83 | 162, 164, 165 and RC-840 |
| BDX-0013 | CX-x3-84 | 860 and RC-841 |
| BDX-0025 | CX-x3-90 | RC-841, 256, RC-840 (exit 7) and 860 |

**Other changes**
- Gave every test its input, expectation and failure meaning.
- Removed these pointers:
  - "x2 notes";
  - `_slice_notes`;
  - "conversion notes";
  - "elaborations";
  - J-commercial2.
- Changed `reality` to `no-claim` in BDX-0013.
- Recorded the seal citation and uses file in BDX-0013 and BDX-0025.
- Corrected a naming error in BDX-0025: the corridor family is BD-0291 and the two-district family is BD-0321.

## 2. Round-1 rulings

**OR1-C10 (KILL-REG-1 executor)**
- Created **BD-0203.5** (frr-bf5.1.5). On a CV-10 fired event for a jurisdiction J, it does three things:
  - suspends J's new public-scope regulatory-intelligence output;
  - holds J's current-use citations to 30 days (code 258);
  - lifts both only when a later audit for J passes.
- Internal scope and evidence packs stay available (MF-10).
- It has 8 tests and 2 mutants.
- It owns `e2e/m2_kill_reg_1_executor.sh` (8 steps, with a negative run).
- Edges:
  - → BD-0203.1 [build];
  - → BD-0087.2 [contract].
- I deliberately added no edge to BD-0206.4, BD-0208.2 or BD-0233.1, because the executor reads their records at run time.
- Updated the KILL-REG-1 lines in WP-40, BD-0203, BD-0206.4 and BD-0208.2.

**OR1-C11 (owners for the M2 real-data fits and the GATE-INF fail consequences)**
- The p_det and Form 54 real-data fits are now owned by M2-a's BD-0189.9, so I created nothing for them.
- The two fail consequences fall outside this scope and go to P4.

**OR1-C12 (fold comment-only rulings)**
- Folded the CX-x3 codes listed in §1.
- Cited CX-x2-40 in BD-0199.
- The round-1 path-convention comments were already folded; no pre-CV-1 path is left.

**OR1-22 (acceptance fields)**
- BD-0222.4: step count 9, plus two negative runs.
- BD-0222.3: the OPEN-NET-6 clause.
- BD-0200.5: "10 steps" changed to 13.
- BD-0215.3: KILL-CAB-ADAPTER `m2-inputs` replaces the self-written event.

**OR1-25 (span-placing and bridge-details generators)**
- No generator bead is required at M1 or M2:
  - the 25 m span is authored (plan line 8772; BD-0358, BD-0353, BD-0366);
  - the bridge-details generator is a §19.5 DESIGN row, and B1 is only a candidate pack row.
- BDX-0003's leaf is consumed only by tests: BD-0181's GATE-MAT-3 control and BD-0239.2. See P5.

## 2a. Round-2 operator rulings received mid-task

**OR2-01 (`frr-net-schema` crate)**
- The generated-family beads in this scope now take their network types from the `frr-net-schema` crate alone, imported as `frr_net_schema::…`. They never depend on the `frr-net` crate, which also hosts BD-0036's ledger and BD-0305.
- Descriptions updated:
  - BD-0291 and BD-0321: a Design-detail line, a new parent test `crate_closure_schema_only` (`cargo metadata` lists `frr-net-schema` and no `frr-net`, `frr-ingest` or parser package), and the acceptance checklist.
  - BD-0291.1 and BD-0321.1: the topology-lineage line.
  - BDX-0013: its `RailProfile` card line, and test 13 extended to the crate closure.
  - BDX-0025: the synthetic-topology line, its `RailProfile` card line, and test 16 extended.
  - BDX-0009: its corridor card and generator code. The T-ECON-5 runner stays in `frr-capital`, outside the family.
- Added a direct [contract] edge from each of BD-0291, BD-0321, BDX-0013, BDX-0025 and BDX-0009 to BD-0327 (frr-ur0.15), which builds the crate. The edges are acyclic, keep milestone order (M0 → M2) and are rule-34-clean, because BD-0327 already sits in BD-0328's checked closure.
- BD-0327 and BD-0333.3 themselves belong to W0-M0-a.
- BD-0328 (`frr-gen`, M0) should state that its own `frr-gen` → `frr-net-schema` dependency replaces "`frr-net::schema` alone". That is W0-M0-b's scope, so it is proposal P12.

**OR2-03 (one owner of the KILL-REG-1 state)**

**Read interface for M3-b (BD-0233.4):** `frr-econ::kill_reg_1::jurisdiction_standing(j: Jurisdiction, as_of: CivilDate, records: &KillReg1Records) -> JurisdictionStanding`. Records are loaded with `load_records(root)`. The result `JurisdictionStanding` has the fields `jurisdiction`, `as_of`, `suspended`, `current_use_bound_days`, `fired_event: Option<RecordRef>` and `lifting_audit: Option<RecordRef>`, where `RecordRef` is `{ path, digest }`. The names are HYPOTHESIS, because the plan is silent.

- Applied in br: BD-0203.5's description and acceptance field are updated, and the edge to BD-0089 is added (confirmed 2026-11-29).
- Rewrote BD-0203.5's description and corrected its acceptance field (child field, OR1-22).
- **Interface.** It defines the read interface `frr-econ::kill_reg_1::jurisdiction_standing(j, as_of, records) -> JurisdictionStanding`. The names are HYPOTHESIS. The result carries:
  - the jurisdiction and its as-of date;
  - whether it is suspended;
  - `current_use_bound_days` (90, or 30 while suspended);
  - `fired_event` and `lifting_audit`, each as a path plus a digest.
- **M3 outputs.** BD-0233.4 guards `frr regime show`, `frr regime branch` and regulatory `frr econ cost` by consuming this interface, and keeps no state of its own. BD-0203.5 guards BD-0203.1's M2 public renderer.
- **Lift.** The lift reads any admitted passing-audit record by path and shape, whichever milestone filed it:
  - GATE-REG-1 `row-dispositions` (BD-0208.2);
  - `KILL-REG-1/<date>-m<n>-quarterly-audit.md` (BD-0233.1 and later audits).

  The record must cite a BD-0089 `AuditReceipt`. A jurisdiction passes when at most 1 in 10 of its rows are stale and none is `PendingReview`. No edge to an M3 bead was added.
- **Tests.**
  - New test 9, `state_derived_only_from_records`, covers four cases: the same output from fresh processes and reordered listings; planted flag files and environment variables that have no effect; no residue once the event is removed; and no setter or write path in the API.
  - New test 10, `interface_fields_complete`, checks every interface field before, during and after a suspension.
  - New mutants: `cached-flag` and `lift-by-filer`.
  - E2E step 7 now lifts from an M3-shaped record, and a second negative run, `cached_flag`, must exit 2 at step 8.
- **"Window" is now DESIGN.** It means the §26.3 current-use window, and the audit cadence stays quarterly. Plan erratum: the consequence should read "current-use window". This replaces the HYPOTHESIS reading and P9's first bullet.
- **Edge.** Added BD-0203.5 → BD-0089 [contract], for the `AuditReceipt` shape.
- **Related beads.** Updated WP-40's and BD-0203's KILL-REG-1 lines.

**OR2-02 (scratch folder)**
- From the ruling on, scratch goes only in `<session scratchpad>/r2-M2-b/`.
- The earlier `m2b_*` files in the scratchpad root are my own. I created every one of them, and I overwrote no other agent's file. I could not move them without deleting, which the rules forbid, so they stay where they are for the operator to clear:
  - `m2b_show.py`, `m2b_patch.py`, `m2b_handoff.py`, `m2b_grep.py` and `m2b_missing_edges.py`;
  - the `m2b_BD-*.md` drafts;
  - the `m2b_patches_*.json` files.

## 3. Hand-off audit

I audited 123 blocking edges from in-scope issues, 57 of them to producers outside the scope. Each edge was checked by script for the producer's names in the consumer's text, then read where the script flagged a mismatch. `check_tracker` confirms that every edge respects milestone order and rule 34.

**Fixed on the consumer side**
- **GATE-GEN-SEAL citation.** BD-0291, BD-0321, BD-0321.3, BDX-0009, BDX-0013 and BDX-0025 now cite BD-0330's exact receipt, `docs/delivery/gates/GATE-GEN-SEAL/<date>-generated.md` with check key `generated`. They add `docs/delivery/uses/<bead>/GATE-GEN-SEAL.md` and code 860. BD-0291 had wrongly said "its own GATE-GEN-SEAL receipt".
- **G-REG-1 code.** BD-0203.1, BD-0203.4 and BD-0206.4 said G-REG-1 had no code. BDX-0010 registers **258** for it, so they now cite 258.
- **Mutant IDs.** BD-0214.6 gave BD-0334's mutants by paraphrase. It now uses the five exact `mut-epi8-*` IDs and notes the other four.
- **KILL-CAB-ADAPTER.** BD-0215 and BD-0215.3 wrote their own non-CV-10 event. They now file `m2-inputs`, and BD-0224 judges the kill (its own list already includes it) and writes `…-kill-cab-adapter-fired.md`. BD-0215.3 also gained failure meanings, a mutant, tests 7–8, `_repeats.log` and CV-7.
- **BD-0222.** Producer names fixed before the summary (see §1).

**Checked and clean**
- WP-39's links to BD-0096, BD-0327, BD-0289, BD-0338, BD-0341, BD-0087, BD-0136 and BD-0147.
- WP-40's links to BD-0091, BD-0146, BD-0079 and BD-0152.
- WP-42's links to BD-0052, BD-0164, BD-0167, BD-0272 and BDX-0010 (332).
- WP-07's links to BD-0028, BD-0029, BD-0032, BD-0290.3 and BD-0142.
- Intra-scope links between BDX-0008/9, BD-0200, BD-0201 and BD-0202.

**Missing edges:** none needed. Every unlinked name in a Dependencies section is a consumer, a sibling reached through its parent, or a deliberate run-time input. Examples of run-time inputs: BD-0199.5 reads BDX-0009's receipt (CX-x2-41), and BD-0203.5 reads the kill records.

## 4. Other checklist items

- Removed children.json pointers from BD-0203, 0204, 0205, 0206, 0208, 0215, 0361 and 0362.
- Removed slice-note pointers from BD-0201, BD-0202 and BD-0202.3, replacing each with a plan-erratum or plan-gap label.
- The final scan of the scope finds no `elab/`, children.json, slice-note, TODO, TBD, FIXME or lorem text.
- Kept every epistemic label. I invented no RC number: 168, 256, 162, 164, 165, 258 and 860 are BDX-0010's conversion-proposed codes, and every refusal without a code keeps the CV-6 phrase.

## 5. Proposals (outside this scope)

- **P1, BD-0330 (M1-c).**
  - Its e2e logs `reality` as "synthetic"; that should be `no-claim`.
  - Test 5 and e2e step 3 should name code 860.
- **P2, BD-0296 (M2-c, WP-38).**
  - The parent's step 1 `seal-check` still says "the GATE-GEN-SEAL receipt for `gen:two-district/v1`".
  - Its Dependencies line cites BD-0084, the Roadbed-derived seal. The family is generated, so the seal is BD-0330's.
  - Align both with BD-0296.1's polish-r2 text: BD-0330's `generated` receipt, `uses/BD-0321/GATE-GEN-SEAL.md` and BD-0321.3's commitment.
  - Also check BD-0230 (M3) for the same wording.
- **P3, BDX-0010 (W0-M0-b).**
  - Add BD-0291, BD-0321, BDX-0009 and BD-0330's launcher to code 860's emitters.
  - Add BD-0203.1, BD-0203.4, BD-0206.4 and BD-0203.5 to code 258's emitters.
  - List these refusals that have no code beside OR1-21:
    - the BD-0291.4 mismatched twin (exit 8);
    - the BD-0203.5 KILL-REG-1 suspension;
    - the duty limits stated on a card in BD-0321.1 and BDX-0013.
- **P4, OR1-C11 fail consequences.**
  - GATE-INF-RULES ("no Fieldbook input to Train Sheet record runs"): a child is needed in WP-22's record-run admission path.
  - GATE-INF-SYN ("baseline restricted to class I"): a child of BD-0221 is needed in WP-44 (M2-c).
- **P5, OR1-25.** Record BDX-0003's leaf as consumed only by tests. Any Cab-level run (BD-0366.2, M2-c) should use an authored synthetic structure from an existing world card: BD-0082's Shortline-1 `StructureRating` with `ScenarioEnvelope`.
- **P6, BD-0014 verb registry.** Register these HYPOTHESIS forms:
  - `frr study run --manifest`;
  - `frr net milepost`;
  - `frr regime show` with a jurisdiction-status argument;
  - `frr econ cost` rendering the MRE and interswitching outputs.
- **P7, BD-0224 (M2-c, WP-46).**
  - Add standing KILL-REG-1 to the M2 exit kill judgments, with inputs from BD-0208.2's `m2-inputs`.
  - Write the fired event at the CV-10 path with a `jurisdictions` list.
  - Read BD-0215.3's KILL-CAB-ADAPTER `m2-inputs`.
- **P8, BD-0233.1 (M3-b, WP-50).**
  - Its event `…-kill-reg-1-<jurisdiction>.md` should take the CV-10 name `…-kill-reg-1-fired.md` with a `jurisdictions` list.
  - It reads "window" as the audit window; see P9.
- **P9, plan errata.**
  - KILL-REG-1's "window shortens to 30 days" has two readings: G-REG-1's verification window, as BD-0203.5 reads it (HYPOTHESIS), or the audit window, as BD-0233.1 reads it. "An audit passes" has no per-jurisdiction definition.
  - §25.15's PO-CAP-3 verification text is garbled ("cannot qualify or deferred").
  - §22.15's economics fallback is missing from GATE-ECON-1's owner row.
  - `WorldUse` has no sealed design-study variant (BDX-0013).
- **P10, BD-0215.3 edges.** The edges to BD-0215.1 and BD-0215.2 carry the metadata "elab child" with no purpose. The description now says [qualification]. Polish cannot rewrite the edges, so the operator should.
- **P11, T-ECON-14.** The branch hindcast (M3, deferred) still has no owner. Propose a BDX bead in WP-39 at M3 (M3-b).
- **P12, BD-0328 (W0-M0-b), under OR2-01.**
  - Its title and text say "on `frr-net::schema` alone". The crate dependency should now read `frr-gen` → `frr-net-schema`.
  - Its `planted_adapter_import_fails` and `check-deps` steps should also reject a `frr-gen` → `frr-net` edge.

## Round size

**Medium–large.**
- 15 untouched issues were brought to standard.
- 39 descriptions were revised, and 1 child plus 8 edges were created.
- 4 acceptance fields were corrected.

The largest pieces were the BD-0222 family, the WP-15 world cards and the KILL-REG-1 executor.

Scratch files from before OR2-02 are prefixed `m2b_` and sit in the session scratchpad root. Files written after it are in `r2-M2-b/`.
