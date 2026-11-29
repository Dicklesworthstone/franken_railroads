# Polish round 4 — scope M1-a

- **Scope:** 79 issues (the keys under "M1-a" in `_partition.json`): WP-16, WP-17, WP-24, WP-32 and WP-45 and their beads. No child was created.
- **Actor:** `polish-r4-M1-a`. Every mutation ran with `--lock-timeout 30000 --no-auto-flush --actor polish-r4-M1-a`, and every `br dep add` carried `--metadata '{"plan":"polish round 4","purpose":…,"why":…}'`.
- **Date:** 2026-11-29.
- **Files:** written only with Write and Edit: this log, and spec files and read-only helpers under the scratch folder `r4-M1-a/`. The slips are listed under Incidents.
- **Never run:** delete, close, dep remove, status change, sync or bare `bv`.
- **Unchanged fields:** no plan bead's title or acceptance field was changed. Three child acceptance fields were corrected under OR1-22 (listed below).
- **Headings and labels:** every edited description keeps its headings in order (13 for beads; the WPs keep theirs). No placeholder was introduced, and no FACT, DESIGN, HYPOTHESIS or OPEN label was dropped. A script compared the label counts in every old and new block. One lost label was restored (BD-0085).
- **Checks after every batch (six batches):** `br dep cycles` reported "No dependency cycles detected" each time. `python3 -I planning/beads/check_tracker.py . --from-db` reported 0 errors and 0 warnings each time; its issue count went from 1075 to 1077 because other scopes created children. The rule-34 closures were unchanged at the end: BD-0331 256, BD-0332 258, BD-0328 54, BD-0329 56, BD-0330 106 and BD-0082 56. None contains a WP-07 bead, BD-0036 or BD-0305.

## Mechanics

- **Description edits.** Each went through `patch.py`, which is read-only and prints only. It takes old/new block pairs, applies them to the bead's live text in the DB (opened `mode=ro`), and requires each old string to occur exactly once. It rejects placeholder words and reports the heading count. The new text was piped through stdin (`printf '%s' "$D" | br update <id> --description-file -`), after a length check. `br show <id>` was run just before each update.
- **Edges.** Each was checked before it was added: no cycle (`db.py reach` in reverse), milestone order, and the rule-34 closures. Every new edge points at a producer that the bead already reached, except BD-0177 → BD-0102.

## 1. Digest rows and rulings assigned to M1-a

| Row | Bead | Result |
|---|---|---|
| OR4-03 (declarer) | BD-0126.1 (frr-93e.1.1) | Declares `EvalCap`, `ForkPlan` (§27.8 shape with `k: u32`), `BeliefObject`, `FamilyMember`, `FamilyBasis`, `SupportPoint`, `BaselineRule` (the §28.3 hazard enum, every variant) and `EndpointVector`. They sit in a new verbatim block with the §28.14 types and `ComputeLedger`. A declarer paragraph lists the importers (BD-0127, BD-0164.4, BD-0135.6, BD-0171, BD-0378, BD-0378.1) and the OR4-05 renames (`AccountFamilyBasis` in BD-0147.3, `SourceBaselineRule` in BD-0025 and BD-0025.4). New test 10, `or4_03_single_home`, plants a second `EvalCap`, `ForkPlan` and `BaselineRule` in other `frr-gym` modules. The checklist and close evidence were updated, and Downstream gains BD-0169.1 and the importers. |
| OR4-03 (importer) | BD-0127 (frr-93e.2) | The `ForkPlan` quote gains `k: u32` and an OR4-03 sentence. The `EvalCap` comment now matches the declarer. New direct-edge bullet for BD-0126.1. Bare 631 and 332 respelled RC-631 and RC-332 (HYPOTHESIS kept). |
| OR4-03 (importer) | BD-0171 | Already marked and matching. No change. |
| OR4-03 (BD-0087.1 imports `Signature`) | BD-0087.1 | BD-0087.1 names no `Signature`, so the row does not apply (false positive). No change. |
| C-25 | BD-0089 (frr-rv4.3) | `AuditReceipt` shape sketch (names HYPOTHESIS): `Disposition`, `RowDisposition` keyed by `LawVersionId`, with jurisdiction, snapshot, `ValidWindow`, `DocketCursor` and `verified_at`, plus `JurisdictionScope`, `JurisdictionCounts` and `AuditReceipt` (`register_revision`, `today`, `rows`, `releasable`, `blocked`, `by_jurisdiction`). New "Blocked scope (HYPOTHESIS)" rule. New test 10, `blocked_scopes_per_jurisdiction`, and wider predicates for e2e steps 1 and 3. Refusal 258 respelled RC-258. New BD-0087.1 and BD-0087.2 [contract] bullets. |
| C-26, C-27, F-04, F-05, F-11, F-14 | BD-0126.1 | Settled by OR4-03 and applied above. |
| C-28 | BD-0126.2 (frr-93e.1.2) | New paragraph "Calling a default from outside `frr-gym`" (DESIGN; names HYPOTHESIS). `frr_gym::defaults` stays `pub(crate)`. The outside path is `frr_gym::task::resolve_default(&ArtifactDigest) -> Result<DefaultRule, UnknownDefault>` and `DefaultRule::answer(&self, dp, brief, plan) -> Answer`, citing OR2-27, BD-0194.3 and BD-0135.4. New test 13, `default_callable_through_task_only`. Downstream gains BD-0194.3, BD-0135.4, BD-0169.1 and BD-0174. |
| C-29 | BD-0169.1 (frr-49y.1.1) | The contract is now marked "Reproduced from BD-0126.1, which declares it; imported here, never redeclared (CV-14, OR3-01). BDX-0030 fills the values." Code 865 respelled RC-865. The BD-0273 edge is kept (CV-13). New BD-0126.1 and BD-0126.2 [contract] bullets. The Risks text no longer calls these edges redundant. |
| C-30 | BD-0180 (frr-481.4) | V1–V11 became V1–V12 (BD-0048 has V12). New BD-0177 [contract] bullet for `PackDeliverySubject` and `compiled_hash`. |
| C-31 | BD-0290.3 (frr-880.5.3) | Step 7 now uses BD-0052's verb `src.interpret` and `frr src interpret --rebuild --offline --scope r1-720-755`. BD-0052 already has the map row, so nothing was proposed. |
| C-32 | BD-0337 (frr-hxt.7) | The fixture spans are committed `RailProfile` files, with no dev-dependency on BD-0305's producer (OR3-05). BD-0305 builds values and defines no type (OR1-09). New BD-0327 `frr-net-schema` [contract] bullet (OR2-01). |
| C-116 (record fields) | BD-0170.5, BD-0332; BD-0169.5 and BD-0331 checked | BD-0170.5: step 5's `cab_step` keeps the full §45.2 field set, and the seven `artifact_step`s use BD-0048's shape, with `null` in the Cab-only fields. BD-0332: every step is an `artifact_step` with that shape. BD-0169.5 and BD-0331 already set the Cab-only fields to null, so they were not changed. |
| A-02 (OR4-02) | BD-0089 (258), BD-0169.1 (865) | **Declined for both.** BD-0089 only cites RC-258, which BD-0087.3 and BD-0090 emit. BD-0169.1 cites RC-865 as moved to BDX-0030. Neither emits or asserts the code, so neither gets an edge to BDX-0010. |
| D-10 | BDX-0010 `contexts` | Belongs to W0-M0-b (the BDX-0010 owner). Nothing to do here. |
| OR4-08 | beads touched | Bare codes respelled where a bead was touched: BD-0085, BD-0085.3 (540), BD-0089 (258), BD-0127 (631, 332), BD-0169.1 (865), WP-24 (156, 332, 631, 860). |
| OR4-09, OR4-10 | — | No foundation-type or epic edge was added. |

## 2. Label drops (`_label_drops.md`, M1-a)

- **BD-0085, HYPOTHESIS 2 → 1: lost, now restored.** The dropped sentence said the number is HYPOTHESIS until BD-0014's registry review. It was restored next to the respelled RC-540, so the count is 2 again.

## 3. Hand-off audit of the round-3 edges

All 99 of this scope's round-3 edges were re-audited against the current text with `audit.py`. Each `why` names a type, file, receipt or check key that the bead still uses. All are valid, and no removal is proposed.

## 4. Material changes found by fresh reading

- **Rail Mill §19.3 types moved home (CV-14, OR4-04).** BD-0178 declared all the `frr-assets::physics` types. But BD-0177 uses the §19.3 types (`MaterialRow`, `RowBasis`, `MaterialSubject`, `PackManifestRef`, `PackDeliverySubject`, `PackDelivery`) and the two §19.5 types they name (`CompiledPackFamily`, `BuildIdentity`), and BD-0177 does not reach BD-0178.
  - **BD-0177 (frr-481.1):** now creates `frr-assets::physics` (HYPOTHESIS home) and declares those eight types and their opaque refs. It gains a BD-0102 [build] edge (KILL-MAT-2 direction respected), test `physics_19_3_types_in_assets`, a checklist item, a Risks HYPOTHESIS line, and BD-0180 and BD-0181 in Downstream.
  - **BD-0178 (frr-481.2):** Scope item 6 now covers only its own §19.5 types (`ResponseSurface`, `SurfaceError`, `NumericalErrorSpec`, `InterpolationEvidence`, `EnclosureMethod`, `GeneratorReceipt`, `GeneratorRefusal`) and imports the rest. The test wording was narrowed to match.
  - **BD-0179 and WP-45:** attribution follow-through (editorial).
- **BD-0170.2, BD-0170.4, BD-0170.5: acceptance fields contradicted their descriptions** (test counts and the e2e count). Corrected under OR1-22:
  - BD-0170.2: "unit tests 1-7" → "1-6". It now credits BDX-0021's enumerator and cites its test 1, and names BD-0170.1's F-02 actions.
  - BD-0170.4: "1-5" → "1-8", plus "the planted mut-milp-sign is caught".
  - BD-0170.5: "6/6" → "unit tests 1-7 pass; … passes 8/8 …, and its three planted runs exit 2 at their named steps".
  - The old prefixes were kept word for word, checked against `issues.jsonl`.
- **BD-0170.2, BD-0170.4, BD-0170.5: CV-13 direct edges.**
  - BD-0170.2 → BD-0273.
  - BD-0170.4 → BDX-0021 (`leaf_of`, `LeafMatch`) and → BD-0096 (`frr-plan::check`, which BD-0097 does not own).
  - BD-0170.5 → BD-0170.2, → BDX-0021 and → BD-0273. Its Siblings line was split into direct bullets.
- **BD-0174 (frr-49y.6):** two OR3-01 markers were added, for the yard types (BD-0100.1) and for the duty and pay records: `DutyInterval` and `DutyLog` (BD-0092.1), `CrewDuty` (BD-0110) and `price_crew` (BD-0301). Every quote was checked against its producer. New direct edges to BD-0100.1, BD-0082.4, BD-0092.1, BD-0110, BD-0301 and BD-0126.2.
- **BDX-0003 (frr-481.8):** new BD-0003.3 [contract] edge (`registries/lifts.toml`, `xtask check-lifts`). The `GeneratorReceipt` attribution was sharpened.
- **BD-0085.3 (frr-hxt.1.3):** new BD-0327 [contract] edge for `ProfileDigest` (OR2-01). Code 540 respelled RC-540 throughout.
- **BD-0169.5 (frr-49y.1.5):** new BD-0126.1 [contract] edge for `ComputeLedger` (Metering paragraph, test 7).
- **BD-0172 (frr-49y.4):** new BDX-0021 [contract] edge. The mini-scope arm calls `leaf_of` directly.
- **BD-0331 (frr-49y.10):** new BD-0126.1 [contract] edge. Test 14 compares `TaskProgram` and `TaskSemantics` fields.
- **BD-0332 (frr-49y.11):** new BDX-0021 [contract] edge (condition (e) and test 11 read `MiniOracleReceipt`) and BD-0126.1 [contract] edge (`TaskSemantics.scorer`).
- **Self-correction.** Five Dependencies bullets I wrote in this round said a producer had been "reached before only through X". `via.py` showed other paths too. The bullets in BD-0170.2, BD-0170.4, BD-0170.5, BD-0169.5 and BDX-0003 were reworded to name every path, and BD-0085.3's was reworded the same way.

**Considered and declined** (CV-13 name sweep over the whole scope):
- BD-0169's `price_crew` and other routing lines describe BD-0277.2's `price_episode`, which is quoted and covered by the BD-0277 edge.
- BD-0175.4's `DutyInterval` and `price_crew` describe BD-0174's reconciler identities, and BD-0175.4 has a direct edge to BD-0174.
- BD-0170.5's and BD-0169.5's `EvalCap` mentions describe BD-0164's session.
- BD-0085, BD-0169 and BD-0170 are parents. Their children carry the direct edges, and BD-0170 says so.
- BD-0302's BD-0277 is downstream.
- BDX-0030's `MiniOracleReceipt` belongs to BDX-0021, which depends on BDX-0030, so an edge would create a cycle.
- BD-0128 and BD-0271 already have an edge to BD-0126, the parent of BD-0126.1.

## 5. Editorial changes

- **BD-0179:** the Schema types line names BD-0178 for `ResponseSurface`, `GeneratorReceipt` and `GeneratorRefusal`, and BD-0177 for `PackManifestRef` and `BuildIdentity` (OR4-04).
- **WP-45:** the header and the deliverable line credit both BD-0177 and BD-0178. Bead list items 1 and 3 were updated, and item 1 gains ← BD-0102.
- **WP-24:** codes 156, 332, 631 and 860 respelled RC-nnn. The sentence that mandated the bare spelling contradicted OR4-08 and was replaced with an OR4-08 note: each number stays HYPOTHESIS until BD-0014's review.

## 6. Edges added (27, all `blocks`)

| Dependent | → Producer | Purpose |
|---|---|---|
| BD-0127 | BD-0126.1 | contract |
| BD-0169.1 | BD-0126.1 | contract |
| BD-0169.1 | BD-0126.2 | contract |
| BD-0089 | BD-0087.1 | contract |
| BD-0089 | BD-0087.2 | contract |
| BD-0180 | BD-0177 | contract |
| BD-0337 | BD-0327 | contract |
| BD-0170.2 | BD-0273 | contract |
| BD-0170.4 | BDX-0021 | contract |
| BD-0170.4 | BD-0096 | contract |
| BD-0170.5 | BD-0170.2 | contract |
| BD-0170.5 | BDX-0021 | contract |
| BD-0170.5 | BD-0273 | contract |
| BD-0174 | BD-0100.1 | contract |
| BD-0174 | BD-0082.4 | contract |
| BD-0174 | BD-0092.1 | contract |
| BD-0174 | BD-0110 | contract |
| BD-0174 | BD-0301 | contract |
| BD-0174 | BD-0126.2 | contract |
| BD-0177 | BD-0102 | build (the only edge that was not already reached; M1 → M1; no rule-34 root reaches BD-0177) |
| BDX-0003 | BD-0003.3 | contract |
| BD-0085.3 | BD-0327 | contract |
| BD-0169.5 | BD-0126.1 | contract |
| BD-0172 | BDX-0021 | contract |
| BD-0331 | BD-0126.1 | contract |
| BD-0332 | BDX-0021 | contract |
| BD-0332 | BD-0126.1 | contract |

Every edge is acyclic and keeps milestone order (M1 → M1, or M1 → M0 for BD-0327). Every target except BD-0102 was already in the dependent's closure, so no rule-34 closure grew.

## 7. Proposals for the operator and other scopes

- **P-1 (operator, OR4-14):** BD-0170.2's title, "Unmerged exact enumerator (independent reference)…", is stale. The bead now consumes BDX-0021's enumerator rather than building one. Suggested title: "Oracle receipts on the committed mini roster from BDX-0021's unmerged enumerator".
- **P-2 (M2-c):** BD-0366.1 and BD-0366.3 say "BD-0178 [contract], reached through the WP-45 chain", but neither reaches BD-0178. Add BD-0366.1 → BD-0178 and BD-0366.3 → BD-0178 [contract] (CV-13, OR4-04).
- **P-3 (operator and the BD-0012.1 owner, W0-M0):** `MaterialRowId` is used by BD-0103 (`frr-mow`), BD-0381, BD-0381.1 and BD-0177's `MaterialRow`, but no bead declares it. CV-14 puts it in `frr-core::key` (BD-0012.1), with its home labelled HYPOTHESIS.
- **P-4 (M5-M6-MP-a, M1-c, operator):** the `why` text of BD-0390.1 → BD-0127 and BD-0164.4 → BD-0127 should name BD-0126.1 as the declarer of `EvalCap` (OR4-03). The edges themselves can stay.
- **P-5 (M3-b, M2-c):** apply V1–V11 → V1–V12 (BD-0048 has V12) in BD-0299, BD-0230.5, BD-0231.1, BD-0231.4 and BD-0239.1 (M3-b), and in BD-0366.2 (M2-c).
- **P-6 (OR4-04 hand-off, informational):** every importer of the Rail Mill §19.3 types (BD-0178, BD-0179, BD-0180, BD-0181, BDX-0003; all in this scope) now credits BD-0177. No other scope's bead names them.

## 8. Incidents and rule slips

1. **`tee` was used once.** It sat in a read-only counting pipeline (`… | tee /dev/null | wc -l`). No file was written, but the rule forbids `tee`.
2. **Two acceptance updates were not preceded by their own `br show`.** The BD-0170.4 and BD-0170.5 updates came about two minutes after both beads were re-read and their descriptions updated in batch 2. Afterwards, the prior values were checked against `issues.jsonl`, and their wording was kept as a prefix.
3. **The re-read before each description update showed only the `br show` header line.** The new text was computed from the live DB text at that moment, so a concurrent change would have made the exact-once match fail.
4. **Six reach claims were wrong when first written.** They were corrected by follow-up updates (§4, Self-correction).

## 9. Round size

- 24 beads changed, through 31 description updates and 3 acceptance updates.
- 27 edges added. No children were created, and no title was changed.
- 6 proposals.

## 10. Steady-state signal

- **(a) Material: 21.**
  - From assigned rows: BD-0126.1, BD-0127, BD-0126.2, BD-0169.1, BD-0089, BD-0180, BD-0337, BD-0290.3 and BD-0085 (label restore).
  - From fresh reading: BD-0085.3, BD-0169.5, BD-0170.2, BD-0170.4, BD-0170.5, BD-0172, BD-0174, BD-0177, BD-0178, BD-0331, BD-0332 and BDX-0003. The C-116 part of BD-0170.5 and BD-0332 was an assigned row; their edges and acceptance fixes were fresh.
- **(b) Editorial only: 3:** BD-0179, WP-45 and WP-24.
- **(c) Read in full and unchanged: 15:** BD-0087, BD-0087.1, BD-0088, BD-0169.2, BD-0169.4, BD-0170, BD-0171, BD-0290, BD-0290.1, BD-0290.2, BD-0336, BD-0360, WP-16, WP-17 and WP-32.
- **Not read in full this round: 40 beads.** They were checked only by scripted sweeps over the whole scope (CV-13 producer names, C-116 record fields, bare codes, stale declarer attributions, V1–V11, placeholders and headings) and by targeted reads of the hits. BD-0085.3, BD-0169.5, BD-0172 and BD-0331 were also changed from targeted reads, not full reads. The 40 are:
  - BD-0085.1, BD-0085.2, BD-0086, BD-0087.2, BD-0087.3, BD-0090, BD-0091;
  - BD-0126, BD-0126.3, BD-0126.4, BD-0128 to BD-0134;
  - BD-0169, BD-0169.3, BD-0170.1, BD-0170.3, BD-0173, BD-0175 and BD-0175.1 to BD-0175.5, BD-0181;
  - BD-0268, BD-0271, BD-0272, BD-0286, BD-0302, BD-0309, BD-0317, BD-0331.1, BD-0335;
  - BDX-0030 and BDX-0030.1.
- **Fifth round?** 12 of the 21 material beads came from fresh reading. Most of those are CV-13 direct edges to producers that were already reached, so no build order changed. The real defects were:
  - the Rail Mill home (OR4-04);
  - three acceptance fields that contradicted their test counts;
  - the C-116 record shapes.

  A full fifth round over the 39 beads already read would likely find no more than a handful, and those would be direct-edge bookkeeping. It is not worth running. A narrow fifth pass that reads the 40 beads above in full is worth it, and I expect a handful of material finds there, mostly CV-13 edges.
