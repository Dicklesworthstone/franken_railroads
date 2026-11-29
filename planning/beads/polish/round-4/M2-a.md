# Polish round 4, scope M2-a (ms:M2 × WP-08, WP-16, WP-26, WP-28, WP-36, WP-41)

**Actor:** `polish-r4-M2-a` · **Date:** 2026-11-29

**Scope:** the 100 issues listed under M2-a in `_partition.json`: WP-36 and WP-41; BD-0185, BD-0186, BD-0187, BD-0188, BD-0189, BD-0190, BD-0209, BD-0210, BD-0211, BD-0212, BD-0264, BD-0265, BD-0278, BD-0288, BD-0289, BD-0298, BD-0311, BD-0316, BD-0324, BD-0325, BD-0363, BD-0365, BD-0368 and BD-0369, each with its children; BDX-0005, BDX-0014, BDX-0015 and BDX-0016.

**Checks:** after every batch I ran `RUST_LOG=error br dep cycles` and `python3 -I planning/beads/check_tracker.py . --from-db`. Every batch was clean: no cycles, 0 errors and 0 warnings (1075 issues at the start, 1077 at the close, as other scopes created children). At the end, `check_tracker.py --baseline snapshots/s1_conversion_complete.jsonl` no longer warns about any bead in this scope.

**Scratch:** `<scratchpad>/r4-M2-a/` only, every file written with the Write or Edit tool:
- the read-only query helper `q.py`;
- the edge checker `ed.py` (family, cycle, milestone and rule-34 checks; its only writer is `br dep add`);
- the patch applier `ap.py` (13-heading and placeholder checks, an epistemic-label count guard, a re-read of each issue immediately before its update; its only writer is `br update --description-file -`);
- the edge list `edges1.json` and the patch specs `spec_g1.json`, `spec_g2.json` and `spec_g3.json`.

Nothing was deleted.

**Rule slip (disclosed).** One read-only listing command contained a redirect to `/dev/null` (`… | awk … > /dev/null`). It wrote no file, but the brief forbids shell redirects outright, so I record it. Every other command only piped to `grep`, `cut`, `sed -n`, `head` or `tail`.

## Counts

| Item | Count |
|---|---|
| Descriptions revised | 49 existing issues (32 material, 17 editorial only) |
| Blocking edges added | 9, each with `--metadata {"plan":"polish round 4","purpose","why"}` (§3) |
| Child or BDX acceptance fields corrected (OR1-22) | 1: BDX-0014 ("Unit tests 1-14 and mutants (a)-(e)" became "1-15 and (a)-(f)", matching its own test list) |
| Children created | 0 |
| Plan-bead titles or acceptance fields changed | 0 |
| Comments added | 0 |

I ran no deletes, closes, status changes, `dep remove` calls or syncs. I added no BD-0048, BD-0049 or BD-0053 edges (CV-5), no foundation-type edges (OR4-09) and no new edges on epics or WP beads, except the one OR4-15 names (A-03, §1). I started no helper agents, did no web access, invented no RC number and dropped no epistemic label.

## 1. Assigned rows (digest "Round-4 assignments by scope")

- **A-01, 10 beads: done.** The operator had already added the 10 edges to BDX-0010. Each bead's text now names the edge and respells its codes (OR4-08):
  - BD-0185.2, BD-0186.2, BD-0187, BD-0187.1, BD-0187.2, BD-0187.3, BD-0190.1, BD-0298.3 and BD-0363.1 name "BDX-0010 — the conversion-proposed RC-630 row [contract; direct edge added by the operator, OR4-02]" in Dependencies, and write RC-630 throughout.
  - BD-0189 names BDX-0010 for RC-860 and RC-872, and its KILL-YC-5 sentence no longer says the row does not yet list it.
  - BD-0186.2's risk line said the bead "is not yet listed among [BDX-0010's] sources". The row now lists it, so the line says so.
- **A-03: done.** I added the edge BD-0363 → BD-0157 [qualification]. BD-0363 is a parent, but OR4-15 names this edge from BD-0363 itself, and BD-0363's own campaign test 1 computes the oracle posterior N(s/3, 1/3). The edge passed the family, cycle, milestone (M2 ← M1) and rule-34 checks.
  - BD-0363 now has a Design bullet, "Exact-oracle conventions (BD-0157)", and a Dependencies line.
  - BD-0363.1's and BD-0363.2's inherited-blocker lines list BD-0157.
- **C-74 / OR3-05 (BD-0365's fixtures): done.**
  - BD-0365's risk "Fixture builder and OR2-01 (HYPOTHESIS)" is replaced by "Fixture profiles and the crate closure (OR3-05, C-74; DESIGN)". The fixture profiles are committed canonical `RailProfile` encodings keyed by `ProfileDigest`. A generator outside `frr-micro`'s crate graph produces them once through BD-0305's producer (generator home HYPOTHESIS). `fixtures.rs` decodes them with `frr-net-schema` types alone, so `frr-micro` has no normal, build or dev dependency on `frr-net`. The closure checks (BD-0117 test 14, BD-0327, BD-0333.3) read normal and build dependencies only. There is no fallback, and no dev-dependency on a parser crate.
  - BD-0365.1's scope names the committed files, including the generator's recorded RC-106 refusal for the datum-mismatch join. Its fixture 2 and test 2 read that refusal record, and its risk line describes the committed-fixture design. Its acceptance is unchanged, because BD-0305's producer still builds the profiles.
  - BD-0365.2's e2e step 1 now verifies the committed profiles' `ProfileDigest`s and the recorded RC-106 refusal. It no longer builds the profiles.

## 2. OR4-02 A-02: all five confirmed

| Bead | Code | Emits or asserts | Edge |
|---|---|---|---|
| BD-0189.1 | RC-860 | asserts it (test 10, `holdout_before_syn01_refused`) | added |
| BD-0189.3 | RC-860 | emits it (its sealed-use guard) and asserts it (test 8) | added |
| BD-0189.4 | RC-860 | emits it (its Refusals bullet) | added |
| BD-0289.2 | RC-260 | asserts it (test 7, `metamodel_fallback`) | added |
| BD-0368.3 | RC-271, RC-272 | asserts them (tests 4–5, e2e steps 3–5) | added |

Each bead's Dependencies now names BDX-0010, and each respells its codes. BD-0289.2's test 7 also gained "HYPOTHESIS until BD-0014's registry review". BD-0368 (the epic, no edge under OR4-10 (c)) now says the codes are held by direct edges on BD-0368.2 and BD-0368.3.

These three BD-0189 children already inherit the operator's BD-0189 → BDX-0010 edge. I still added direct edges, because OR4-02 says a confirmed bead "adds the edge to BDX-0010". My round-3 BD-0189.10 → BDX-0010 edge sets the same precedent.

BD-0189.5 and BD-0189.6 also refuse with RC-860, according to BD-0189.1 ("BD-0189.3–.6 refuse to start otherwise"). Their own texts never name the code, so they took no edge.

## 3. Edges added (9)

| From | To | Purpose | Why (metadata, abridged) |
|---|---|---|---|
| BD-0363 (M2) | BD-0157 (M1) | qualification | OR4-15 A-03: the oracle reuses BD-0157's exact `Normal(θ, 1)` conventions |
| BD-0188.4 (M2) | BDX-0010 (M0) | contract | test 1 asserts RC-262, the code BD-0155 uses for the same case |
| BD-0189.1 (M2) | BDX-0010 | contract | A-02, RC-860 |
| BD-0189.3 (M2) | BDX-0010 | contract | A-02, RC-860 |
| BD-0189.4 (M2) | BDX-0010 | contract | A-02, RC-860 |
| BD-0289.2 (M2) | BDX-0010 | contract | A-02, RC-260 |
| BD-0368.3 (M2) | BDX-0010 | contract | A-02, RC-271 and RC-272 |
| BD-0209.3 (M2) | BD-0320 (M0) | contract | OR4-03: writes BD-0320's `GateReceipt` (`CheckKind::Performance`) with `HostAllocation` |
| BD-0278.4 (M2) | BD-0045 (M0) | build | its benchmark lives in BD-0045's `frr-bench` and records BD-0045's host-allocation and load fields (MF-4) |

All nine passed `ed.py`'s family, cycle, milestone and rule-34 checks (the closures of BD-0331, BD-0332, BD-0328, BD-0329, BD-0330 and BD-0082 still reach neither WP-07, BD-0036 nor BD-0305). None has a dated filer waiting on a record it reads at its cutoff (rules 13 and 23).

## 4. Label drops

- **BDX-0015, HYPOTHESIS 7 → 6: one label was lost, and I restored it.** At s1 the bead had two CV-6 placeholders: the `Unresolved` refusal in the Design section and e2e step 6.
  - Ruling CX-x3-86 later assigned the code (now RC-270). The Design line kept "HYPOTHESIS until BD-0014's registry review", so that line was **ruled**.
  - E2E step 6 had become a bare "Expected refusal 270", although the code is still HYPOTHESIS. That label was **lost**. Step 6 now reads "RC-270 (conversion-proposed in BDX-0010; HYPOTHESIS until BD-0014's registry review)".
  - The other s1 lines (the Yard Check verb, the `MeasurementStudyRef` reading and the `SeparatingCatalog`) are unchanged.
  - The baseline check no longer warns about BDX-0015.

## 5. Hand-off audit of the 59 round-3 edges

- Every one of the 59 edges carries `"plan": "polish round 3"` metadata and matches my round-3 log.
- Each `why` matches the description, and each producer's milestone is at or below the consumer's (W0, M0, M1 or M2 into M2).
- None breaks §44.4 rule 13, rule 23 or rule 34.
- Under rule 23, BD-0274 and BD-0275 still read BD-0288's and BD-0311's records at their cutoffs without edges.

Five name mismatches were found and fixed on the consumer side:
- **BD-0189.9 → BD-0161.3.2 (and BD-0161.3.3).** The consumer wrote `Unfitted { reason }` and `Unfitted { reason: NotAdmitted }`, but the producer's status is `Unfitted { awaiting }`. BD-0189.9 and BD-0189.6 now use `Unfitted { awaiting }`, naming the missing input. BD-0189.9 records the extra `awaiting` values as HYPOTHESIS (proposal P3).
- **BD-0188.4 → BD-0155.** Test 1 and the PO-YC-1 rule refused a parity-backed World render with RC-201. BD-0155 refuses the same case at M1 with RC-262 (CX-x3-32), and RC-201 is the plan's code for a confidence label without calibration (§21.4, line 10980). BD-0188.4 now uses RC-262 and took the BDX-0010 edge.
- **BD-0189.2 → BD-0187.1.** BD-0187.1's consumer list lacked BD-0189.2. Added.
- **BD-0186 → BD-0324.3.** BD-0186.1's inherited-blocker line still said BD-0324.3 was reached only through BD-0185. It now names the direct parent edge.
- **BDX-0014.** The line "these five edges" was ambiguous: six round-3 edges are listed, and BD-0005.1 carries its own note. The line now names the five.

**Edges on parents (no removal proposed).** 22 round-3 edges sit on 10 parent beads:
- BD-0186 (1), BD-0188 (3), BD-0189 (2), BD-0190 (5), BD-0212 (4), BD-0278 (1), BD-0288 (2), BD-0324 (1), BD-0325 (2) and BD-0365 (1).

OR4-10 (c) bars new epic edges but orders no removals. Each of these was checked in round 3 against the parent's own tests or every child's use, and CV-13 never removes a direct edge as redundant. If the operator applies OR4-10 (c) retroactively, these 22 are the candidates to move to children.

BD-0288 → BD-0019.2 is a foundation-family edge, and OR4-09 keeps existing ones.

## 6. Full read: what changed

Every one of the 100 issues was read in full this round. Material changes (32):
- **BD-0188.4:** RC-201 corrected to RC-262; edge (§5).
- **BD-0189.1, BD-0189.3, BD-0189.4, BD-0289.2, BD-0368.3:** A-02 edges and Dependencies (§2).
- **BD-0363:** A-03 (§1).
- **BD-0365, BD-0365.1, BD-0365.2:** C-74 / OR3-05 (§1).
- **BD-0189:**
  - It said "only CV-10's `m<n>-exit-kill-judgment` key is implicit", which OR4-06 made wrong. It now says no key is implicit, and that BD-0224 appends its own `[keys.m2-exit-kill-judgment]` table.
  - BDX-0010 is named in Dependencies, the round-4 child edges are listed, and the codes are respelled.
- **BD-0212.1:** it said "KILL-FA-1's CV-10 `m2-exit-kill-judgment` key is implicit and not listed". Now BD-0224 appends that table, with `filer = "BD-0224"` (OR4-06). Its e2e key-file predicate was already filer-scoped.
- **BD-0189.9, BD-0189.6:** `Unfitted { awaiting }` (§5).
- **BD-0209.3:** it now imports BD-0320's `GateReceipt` (`CheckKind::Performance`) and `HostAllocation` from `frr-harness::exit` (OR4-03), with the edge.
- **BD-0278.4:**
  - Edge to BD-0045.
  - Step 1 and test 4 record BD-0045's receipt fields (`load_milli`, `host-contended`).
- **BD-0278.3:**
  - `MicroVariant::T2bTable` does not exist. It is now §15.3's `MicroVariant::T2bLumpedMass`, which BD-0085.3 declares. `T2b-table` is the fidelity manifest's `running_time` value.
  - The undeclared `ControlPolicyDigest` is now declared here (OR4-04 lowest user; HYPOTHESIS).
- **BD-0278.1:** "mass and length from `VehicleBasis`" named a type whose declarer, BD-0352, this bead does not reach. The bodies now take mass, position and length from BD-0085.2's ordered consist model, which it does reach.
- **BD-0264.1:** declares the undeclared `StorageId` and `FuelRateCard` (OR4-04; HYPOTHESIS; the fuel card is synthetic and `Estimated`, OPEN-MICRO-4).
- **BD-0264.2:** declares the undeclared `AuthorityTimeline` and `AuthorityStep` (OR4-04; HYPOTHESIS).
- **BD-0185.1:** `FitManifestRef` had no declarer, and BD-0185.2 names it without reaching BD-0185.1. Its home is recorded as `frr-core::key` (BD-0012.1) under OR4-04, HYPOTHESIS (proposal P2).
- **BD-0288.2:** the T-YC-12 receipt had no path. It is now `docs/delivery/receipts/BD-0288.2/<YYYY-MM-DD>-t_yc_12.json` (CV-7), and the missing-evidence cause is `docs/delivery/events/<YYYY-MM-DD>-t-yc-12-missing-evidence.md` (CV-1); both names are HYPOTHESIS. BD-0274 reads whichever exists at its cutoff (rule 23). RC-270 is cited, not emitted, so there is no edge.
- **BD-0324.5:** its E2E line said "no user-visible verb", but BD-0324's e2e steps 6 and 7 run its StatCan and ATTRAPI goldens through `frr src interpret`. Corrected.
- **BD-0324, BD-0325, BD-0325.3:** "pending BD-0014's verb registry" corrected to BD-0052's owner-proposed HYPOTHESIS rows (OR2-35).
  - BD-0325.3's capability mutation now names `frr recipe run` (verb `recipe.run`, the BD-0052 row that lists this bead).
  - BD-0325 called RC-302 "conversion-proposed, collision-checked". RC-302 is the plan's code (§31.7), and its use here is a BDX-0010 Table 4 reuse ruling (CX-x3-80).
- **BD-0316.1:**
  - It said "verb name `label.naip` (the plan names none)". The text now says `label.naip` is BD-0052's owner-proposed row, which lists only BD-0306 (proposal P6).
  - Test 11 lacked its failure meaning; added.
  - Codes respelled.
- **BD-0311:** the FD-FA-RAIL-1 and FD-FA-RAIL-9 filings now name their CV-12 receipts: `docs/delivery/receipts/BD-0311/<YYYY-MM-DD>-fd-fa-rail-<n>-filing.json`, with `…-response-<k>.json` per response. The dated landed record stays the object BD-0275 and BD-0255 read.
- **BDX-0014:**
  - The 630 bullet said BDX-0010's row "does not yet list this bead", but RC-630's row lists it. Test 11 now expects RC-630.
  - The acceptance field and its description copy said tests 1-14 and mutants (a)-(e), against the bead's own 15 tests and 6 mutants (OR1-22 correction).
  - Codes respelled, and the round-3 edge note disambiguated.
- **BDX-0015:**
  - The label drop restored (§4).
  - It said `BeliefObject` "lands at M4 (BD-0378)". OR4-03 puts the declaration in BD-0126.1 at M1, with fitting and the robust preview staying in BD-0378 at M4. Corrected in the Design, Out of scope and Risks sections.
  - The close evidence now names its CV-7 receipt files; RC-270 respelled.
- **BD-0369, BD-0369.2:** the same `BeliefObject` declarer correction. Neither bead names the type in code, so neither takes an edge.

Editorial only (17):
- BD-0185.2, BD-0186.2, BD-0187, BD-0187.1 (also the consumer list), BD-0187.2, BD-0187.3, BD-0190.1, BD-0298.3 and BD-0363.1 (A-01 text);
- BD-0363.2 (inherited line);
- BD-0368 (code holders, respelling);
- BD-0185.3 and BD-0189.8 ("written without the RC- prefix" removed, RC-630 and RC-860);
- BD-0212 (notes BD-0224's OR4-06 table);
- BD-0288 (names BD-0288.2's receipt path);
- BD-0186.1 (inherited line);
- BD-0209 (consumer list names BD-0312).

Read in full and left unchanged (51):
- WP-36 and WP-41;
- BD-0185, BD-0186, BD-0188, BD-0188.1, BD-0188.2 and BD-0188.3;
- BD-0189.2, BD-0189.5, BD-0189.7 and BD-0189.10;
- BD-0190, BD-0190.2 and BD-0190.3;
- BD-0209.1 and BD-0209.2;
- BD-0210, BD-0210.1, BD-0210.2 and BD-0210.3;
- BD-0211, BD-0212.2;
- BD-0264, BD-0265, BD-0265.1 and BD-0265.2;
- BD-0278 and BD-0278.2 (but see P4);
- BD-0288.1;
- BD-0289, BD-0289.1 and BD-0289.3;
- BD-0298, BD-0298.1 and BD-0298.2;
- BD-0316 and BD-0316.2;
- BD-0324.1, BD-0324.2, BD-0324.3, BD-0324.4 and BD-0324.6;
- BD-0325.1 and BD-0325.2;
- BD-0368.1 and BD-0368.2;
- BD-0369.1 and BD-0369.3;
- BDX-0005 and BDX-0016.

BD-0316's parent test 1 asserts RC-263, but its child BD-0316.1 holds the edge, so the parent takes none (OR4-10 (c)). BDX-0005 already has its BDX-0010 edge.

## 7. Proposals (for the operator or the named scope)

- **P1 (W0-M0-b, BDX-0010 `contexts`):** add each edge holder its row does not yet list (read at this round's close).
  - Add BD-0188.4 to RC-262.
  - Add BD-0189 (its test 1 asserts the code; operator edge) and BD-0189.1 to RC-860. BD-0189.3, BD-0189.4 and BD-0189.10 are already listed.
  - Add BD-0289.2 to RC-260.
  - Add BD-0368.3 to RC-271 and RC-272.
  - Every one of these now has a direct edge. The RC-630 and RC-872 rows already list all their M2-a edge holders.
- **P2 (W0-M0-b):** declare `FitManifestRef` in `frr-core::key` (BD-0012.1), with its home labelled HYPOTHESIS (OR4-04). Its users include BD-0185.1, BD-0185.2, BD-0186.2, BD-0188.4, the BD-0189 family, BD-0190.1 and BDX-0014. BD-0185.2 does not reach BD-0185.1.
- **P3 (the BD-0161 family's scope):** declare the full error-model status enum, `Fitted` and `Unfitted { awaiting }`, with the `awaiting` values M2 needs: `SourceInterpreter`, a missing admission receipt, a missing R-1 700 year, too few Calibrate groups.
- **P4 (BD-0085's M1 scope, then this scope):** `PneumaticSupport` is declared by BD-0278.2 (M2), but M1's BD-0085.3 already names it in `ProducerManifest`. Under OR4-03 the declaration moves to BD-0085.3 (or BD-0085.1), and BD-0278.2's copy becomes a marked quote. I left BD-0278.2 unchanged, because marking it a quote now would leave no declarer.
- **P5 (ruling needed):** `VehicleBasis` is declared by BD-0352 (M1, `frr-plan::schema`). BD-0085.2 and BD-0110 name it without reaching BD-0352. Either move the declaration lower, to a bead all three reach, or add the edges.
- **P6 (W0-M0-a, BD-0052):** add BD-0316.1's submit, freeze and post-freeze edit operations to the owner-proposed `label.naip` row, and list BD-0316.1 as a requesting bead.
- **P7 (M1-d, BD-0157):** BD-0157 line 29 still says "the polish r3 log proposes a [qualification] edge BD-0363 → BD-0157". The edge now exists (polish round 4, OR4-15 A-03).
- **P8 (operator):** BDX-0016 has an ER-E2E edge to BD-0049, but its E2E section is "Not applicable", so it ships no script. Keep or remove the edge; I took no action.
- **P9 (operator):** the 22 round-3 parent edges in §5, if OR4-10 (c) is read retroactively.

## 8. Steady-state signal

- **(a) Material:** 32 beads.
- **(b) Editorial only:** 17 beads.
- **(c) Read in full and unchanged:** 51 beads.

**Fresh reading.** 22 of the 32 material changes came from fresh reading. The other 10 came from assigned work: A-03, C-74 (three beads), A-02 (five beads) and BDX-0015's label drop.

12 of the 22 fresh finds are text that rulings made stale: OR4-03, OR4-04, OR4-06 and the round-2 OR2-35, applied to beads the rulings did not list. BDX-0015 is counted as assigned work, although its `BeliefObject` correction was also a fresh find. The other 10 are independent defects: a wrong variant name, a wrong refusal code, a wrong status shape, a wrong type source, a missing receipt path, missing CV-12 receipts, a wrong E2E claim and a stale acceptance count.

**Judgment on a fifth round.** A fifth round in this scope would find at most a handful of material defects. Fresh text errors are now rare and shallow. What remains is cross-scope hand-off work, P2 to P6, which needs the declaring scopes or an operator ruling more than another full read here.
