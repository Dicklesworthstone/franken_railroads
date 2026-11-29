# Polish round 1 — J-commercial2 (WP-39, WP-40, WP-41, WP-50, WP-57, WP-61)

Actor: `polish-r1-J-commercial2`. All mutations used `--lock-timeout 30000 --no-auto-flush`. No deletes, closes, dep removals, status changes or syncs were made. No title or `acceptance_criteria` field was changed.

**Coverage this round (stated plainly).** The scope has 96 issues.
- **WP-50 Rule Book v1:** all 14 issues were reviewed. Eleven descriptions were revised and two children created.
- **WP-39 capital core:** fork F1 revised BD-0199 and BD-0199.1–.3 before it stopped on an API weekly limit.
- **The other forks:** F2 (WP-39 cards), F3 (WP-40) and F4 (WP-41/WP-61) could not start, because the session's concurrent-agent limit was reached. The parent then also stopped once on a rate limit.
- **Not reviewed this round:** the issues listed in "Not reviewed" below. They are carried to round 2 unchanged.

## 1. Changes

| Key | Tracker ID | What changed | Why |
|---|---|---|---|
| WP-50 | frr-0bv | Purpose, scope and bead map now list the whole §26.9 CA/MX row set, BD-0284.4 and BD-0233.3. Added the WP-17 (BD-0360) and WP-22 (BD-0115) hand-offs, CV-1/CV-7 record paths, and the risks OPEN-MOW-3, OPEN-CREW-2 and OPEN-SRC-6 (SRC-CA-022, SRC-MX-010). | The epic did not show the new children, the Mexican-profile producer or the ER-009 edge. |
| BD-0233 | frr-0bv.1 | KILL-REG-1, T-ECON-11 and GATE-CREW-4 owner rows copied verbatim. RC-406 and RC-415 meanings added. Base-clause list reconciled (s.5 counted). BD-0115 (ER-009) and BD-0360 listed as producers. Close evidence moved to CV-1 paths. Four parent validator tests now state input, expectation and failure meaning. The e2e is now owned by the new BD-0233.3, and the split note says 3 children. | The bead said "slice convention" paths and omitted ER-009's edge. The Mexican refusals had no codes. The e2e was "not applicable" although GATE-CREW-4 changes what users see. |
| BD-0233.1 | frr-0bv.1.1 | The audit runs through the `regime.audit` verb. Records:<br>• audit record at `docs/delivery/gates/KILL-REG-1/<date>-m3-quarterly-audit.md`, a fired kill under `docs/delivery/events/`, receipt under CV-7;<br>• per-jurisdiction exact stale fractions; the B5 diagnostic kept as HYPOTHESIS;<br>• FACT-only admission over every CA/MX row family (BD-0284.2–.4, the SRC-CA-022 rows, BD-0360);<br>• prior-audit pairing, with the no-prior-audit case stated;<br>• the GATE-REG-1 relation.<br>Tests grew from 4 to 10, adding the strict-boundary, no-prior-audit, rational-rate, planted-control and clean-register cases. | Self-containment and potency. "Exactly 1 in 10" and a missing prior audit were undefined. |
| BD-0233.2 | frr-0bv.1.2 | Copied in the GATE-CREW-4 owner row verbatim and the six denominator groups with their content and mutants:<br>• the crossing-crew fixture (US-A2 on the whole tour; the border-node record split; the certification refusal before the call);<br>• the PO-DET-2 moved cases and their four mutations;<br>• the T-KERN-14 Canadian cases.<br>Added the Mexican scope (RC-406, RC-415 with `LegalPremiseMissing`), the unresolved-branch rule, the CV-1/CV-7 paths and 9 named tests. | "The crossing-crew split and certification cases" was a pointer with no content. The Mexican scope had no codes. |
| BD-0284 | frr-0bv.2 | Now 4 children. States that BD-0230.4 encodes the CA/MX obligations "on BD-0284's rows", so the whole §26.9 row set is authored here. Added the BD-0360 producer, a parent integration test, CV-7 receipts and OPEN-MOW-3. | A hand-off gap; see BD-0284.4. |
| BD-0284.1 | frr-0bv.2.1 | 12 named tests (input, expectation, failure meaning), including the 84 h/36 h boundaries, (e)(3) immediate protection, the non-calendar owner period, the (d)(1) second miss, and the FX-MOW-6 variants with its four planted defects. The (g) record field list was copied in from §18.5, with the grouping into the nine (g) fields marked HYPOTHESIS. | The tests were one-line summaries, and the FX-MOW-6 specification was missing. |
| BD-0284.2 | frr-0bv.2.2 | Added the §5.2 matrix rows (MGT bands, the 500/300/250/200/175-day intervals, calendar counts, Class 1 outside), the route table, the qualifying-coverage anchor, the §9.3 `Protection`, and the §5.6 witness reuse. Tests grew from 5 to 10: Category 2 lead at 99/100 lb, Class 1, band boundaries, the §5.8 responses, and FACT-only. | The predicate routes to "the §5.2 matrix", but no bead authored it. PO-MOW-1's Category 2 lead and class-only-lookup mutants were absent. |
| BD-0284.3 | frr-0bv.2.3 | Copied in the CA winter-count FACT (Nov 15–Mar 31; one or two inspections by row) and the NOM-003 §4.2 FACT, with 10 named fixtures and tests. **Corrected RC-415 scope:** RC-415/G-REG-8 belong to the Mexican crew-duty profile (BD-0360), not to track rows. The acceptance's RC-415 case is kept as a G-REG-8 regression check on the M3 revision. Kept the clause-numbering HYPOTHESIS and added the MTB HYPOTHESIS. | The row content was missing ("HYPOTHESIS: taken from D6 §18.5 at authoring"). RC-415 was misapplied to track inspection. |
| BD-0304.1 | frr-0bv.4.1 | Clause shapes copied verbatim from §20.4 `HosRule`, including fields the bead had dropped: `remote_home_accommodation`, `starts_at: RestStart`, `within_days`, `AnchoredDays`/`DayAnchor`. Added the s.2.1, s.3.1, s.5 and s.9.3 (a)/(b) FACT texts, application-document Q8.4, the effective dates, the reducer DESIGN, and 12 named tests (the clear-on-reset and tie-up mutants, s.7.4, effective-date gate). | Fields were missing, so a faithful implementation was not possible from the bead. The tests were summaries. |
| BD-0304.2 | frr-0bv.4.2 | Defined the "existing anchored-day, accommodation and cross-border cases" from T-KERN-14's Canadian cases: time-zone change with an off-midnight anchor and a reset break, the delayed room vs home vs remote-worksite cases, and the six mutants. Tests grew from 7 to 10. | The bead said "the existing anchored-day cases pass" without saying what they are. |
| BD-0199 | frr-rka.1 | (fork F1) Revised: parent integration tests (`it_gb_cap_1_budget_20m`, `it_gb_cap_2_pipeline`, `it_replay_determinism`, `it_binary_count_target`, `it_type_home_lint`), T-ECON-5 and GB-CAP-3 hand-offs to BDX-0009 and BDX-0008, CV-7 receipt path. Grew from 15.9k to 22.5k characters. | Self-containment and tests. |
| BD-0199.1 | frr-rka.1.1 | (F1) 13 newly named model tests (canonical round trip, deterministic AFE id, checkpoint order, compile-fail cases, catalogue-substitution refusal) and PO-CAP-3. Receipt under CV-7. | As above. |
| BD-0199.2 | frr-rka.1.2 | (F1) Implements BD-0327's `Overlay::apply` and the §16.6 path-oracle entry point over BD-0096's route families. 11 named tests (overlay never writes the ledger, AND/OR minimal sets, Construct refusal, PO-KERN-14). | It names BD-0199 as the plan's implementer of both. |
| BD-0199.3 | frr-rka.1.3 | (F1) 14 named tests (cluster never cuts a bundle, exact-six enumerates 64, financing invariance, T0 is not T1, maintenance through `WindowValuation`). Conversion-proposed codes 162, 163 and 165 cited from BDX-0010. Benchmark receipt with core-seconds (MF-4). | As above. |

| BD-0287.1 | frr-0bv.3.1 | Clause shapes copied verbatim from §20.4 (`trigger_excess`, `rest_of`, `mitigation`, the `RestAdjust` struct and its "never moves the rest start" rule). Added the full `CaNonEmergencyCause` list, RC-132 (1xx) and PO-CREW-3 provenance. Tests grew from 4 to 6, each with input, expectation and failure meaning. | The tests were terse and several fields were elided ("…"). |

**Reviewed with no change:** BD-0287, BD-0287.2 and BD-0304. Their content is complete and matches §20.4.

## 2. Edges added (all with metadata `{"plan":"polish round 1", "purpose":…, "why":…}`; `br dep cycles` clean after each batch)

| Dependent | Dependency | Purpose | Why |
|---|---|---|---|
| BD-0233.2 (frr-0bv.1.2) | BD-0233.1 (frr-0bv.1.1) | qualification | GATE-CREW-4's "every applicable clause is FACT" reads the audit's FACT-only admission of the SRC-CA-022 rows |
| BD-0233.2 (frr-0bv.1.2) | BD-0360 (frr-rv4.9, M1) | contract | The Mexican scope re-checks the composed profile, `MxApplicabilityReceipt` and the G-REG-8/RC-415 guard |
| BD-0233.3 (frr-0bv.1.3) | BD-0233.1 | qualification | The e2e reads the filed audit record and receipt |
| BD-0233.3 (frr-0bv.1.3) | BD-0233.2 | qualification | The e2e reads the filed GATE-CREW-4 record and receipt |
| BD-0284.3 (frr-0bv.2.3) | BD-0360 (frr-rv4.9, M1) | contract | The G-REG-8 regression case on the M3 revision |
| BD-0284.3 (frr-0bv.2.3) | BD-0284.2 (frr-0bv.2.2) | build | The winter-count row cites the §5.2 matrix rows |
| BD-0199.2 (frr-rka.1.2) | BD-0096 (frr-1f0.2, M1) | (F1; see metadata) | The path oracle evaluates `frr-plan::check`'s route-level families |
| BD-0199.2 (frr-rka.1.2) | BD-0327 (frr-ur0.15, M0) | (F1; see metadata) | `Overlay` types and trait are declared in `frr-net::schema`; BD-0199.2 implements `apply` |
| BD-0199.3 (frr-rka.1.3) | BD-0289 (frr-om2.9, M2) | (F1; see metadata) | Maintenance valuation goes through `WindowValuation`'s joint paired replay |

All edges point to the same or an earlier milestone. No CV-5 runner or validator edges were added; the operator batches those, and BD-0233.3 needs them.

## 3. Children created

| Key | Tracker ID | Title | Why |
|---|---|---|---|
| BD-0233.3 | frr-0bv.1.3 | test: e2e/m3_rulebook_v1.sh, the user-visible effect of the M3 register audit and GATE-CREW-4 | WP-50 had no e2e script, although the audit, KILL-REG-1's suspension, CA admission and the Mexican refusals are user-visible. It has 12 runner steps under §45.2 (`regime.audit`, `regime.show`, `regime.branch`, crew call, RC-406, RC-415), BD-0048 fields, CV-4 exits, and 4 self-check mutants. |
| BD-0284.4 | frr-0bv.2.4 | Mexican NOM-003-ARTF-2023 inspection rows: Table 9 count and spacing, pre-use, §4 traversal, §4.1.1 automated branch and §4.3.6 turnout tasks, FACT only, with fixtures | **Hand-off gap.** §26.9 lists these as Rule Book rows. BD-0230.4 encodes them "on BD-0284's rows" and BD-0231.3 tests them, but no child of BD-0284 authored them. It has 12 named tests (10 MTB exact vs +1, short-ton sensitivity, spacing, pre-use, §1.2 scope, "y" traversal, 160-day spacing, interrupted re-inspection, 180 m tangent, turnout component, FACT-only, chapter-5 leak). |

## 4. Comments added
One `[polish r1]` comment on each of the 16 issues whose close evidence still uses pre-CV-1 `docs/delivery/<milestone>/…` paths (list in P1). Each comment names the CV-1/CV-7 target paths. The full description rewrite is deferred to round 2.

## 5. Proposals for the operator

- **P1 (round 2, in scope). CV-1 path alignment.** These issues still name `docs/delivery/<milestone>/GATE-*.md` or `docs/delivery/<milestone>/` as close evidence: BD-0201, BD-0202, BD-0202.1, BD-0202.2, BD-0202.3, BD-0208, BD-0208.1, BD-0208.2, BD-0212, BD-0212.1, BD-0212.2, BD-0248, BD-0248.1, BD-0248.2, BD-0255 and WP-57. Rewrite their Close evidence to `docs/delivery/gates/<GATE-ID>/<YYYY-MM-DD>-<check-key>.md`, plus `uses/` and `events/` per CV-1, and receipts per CV-7. BD-0311's `docs/delivery/upstream/FD-FA-RAIL.md` has no covering CV and stays HYPOTHESIS. The operator may want a CV for upstream-ask records.
- **P2 (round 2, in scope). Not reviewed this round:**
  - F1 remainder: BD-0199.4, BD-0199.5, BDX-0008, BDX-0009, BD-0283 and .1–.2, WP-57, BD-0247 and .1–.3, BD-0248 and .1–.2;
  - WP-39 epic, BD-0200 and .1–.5, BD-0201 and .1–.6, BD-0202 and .1–.3, BDX-0029;
  - all of WP-40 (BD-0203–BD-0208 and children);
  - WP-41 and WP-61 (BD-0209–BD-0212, BD-0311, BD-0255, BD-0312, BD-0313 and children).

  Assign these first in round 2.
- **P3 (carried from slice notes; unverified this round).**
  - The T-ECON-9 M1 spike has no bead (BD-0209.3 carries only the M2 measurement).
  - No bead files the FD-FA-RAIL-3…16 asks upstream (BD-0311 files only -1 and -9).

  Both remain open. Proposal: widen BD-0311 with a child, or add an operator ruling.
- **P4 (cross-scope, WP-49).** BD-0231.3 should cite BD-0284.4's fixture digests for the Table 9, §4.1.1 and §4.3.6 cases, and BD-0284.3's for the winter count and §4.2. BD-0230.4's text already expects "BD-0284's rows". No edge change is needed, because BD-0230 → BD-0284 already exists.
- **P5 (cross-scope, WP-20/WP-03).** BD-0233.3 step 8 needs the registered refusal code for a crew that lacks a jurisdiction's certification at `check::call` (§20.3, SOR/87-150 s.5(1)). Confirm that BD-0092.4 or the BD-0014 registry has it. Otherwise register it under CV-6. No RC number was invented.
- **P6 (plan erratum, minor).** The GATE-CREW-4 r5 base-clause list omits s.5 and ss.7.2–7.3, which BD-0304's acceptance encodes (slice-notes defect 6). BD-0233.2 counts them anyway. The plan row should list them.
- **P7 (bv hints rejected).** BD-0233 → BD-0225…0231 and BD-0284 → BD-0228…0260 are keyword matches in the wrong direction. BD-0230 already depends on BD-0284, and BD-0231/0232 depend on BD-0230, so these edges would create cycles or invert producer and consumer. BD-0233.1 → BD-0371.2 (the GATE-HARN-8 record) is unrelated. BD-0233.2 → BD-0233.1 was adopted, for the reason in §2.

## 6. Size
**Medium.** Eleven WP-50 descriptions were substantially revised, two children added (one closing a real hand-off gap, one adding the missing e2e), six edges added, and one misapplied refusal code corrected. F1 made four deep revisions of BD-0199 and three edges. Most of the slice (about 76 issues) was not reached and is carried to round 2 (P2), so this slice is **not** at steady state.
