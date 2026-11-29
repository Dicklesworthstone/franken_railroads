# Polish round 4: focus (read after POLISH_BRIEF.md)

Round 4 keeps round 3's 14 scopes. The 12 issues created in round 3 each go in their parent's scope; BDX-0031 (ms:M3) goes in M3-b. Your exact issue keys are under your scope name in `planning/beads/polish/round-4/_partition.json`.

Description-line churn by round: 32.3% (round 1), 11.0% (round 2), 7.8% (round 3). Most of round 3's material changes applied conventions that were new that round.

**The conventions are now frozen.** CONVENTIONS.md (CV-1…CV-15, with the OR3 amendments) is final for this round. Apply it; do not extend it. If a convention seems wrong, write a proposal and leave the text as it is.

This round has three aims:
- **Clear the proposals backlog.**
- **Read in full every bead that round 3 only swept by script.**
- **Audit the hand-offs created by round 3's ~1,060 new edges.**

## Order of work

1. **Rows assigned to your scope.** Find your scope under "Round-4 assignments by scope" in `planning/beads/polish/round-3/_proposals_digest.md`. Apply every row with status open or partly whose target is in your scope, unless br shows it is already done. Where a row is ruled, the ruling in `planning/beads/polish/round-4/_operator_rulings.md` (OR4-nn) or `round-3/_operator_rulings.md` (OR3-nn) decides it.
2. **OR3 follow-through.** See the scope-specific assignments below.
3. **Label drops.** Go through your scope's section of `planning/beads/polish/round-4/_label_drops.md`. For each line, record in your log whether it was ruled, moved or lost. Restore every lost label on the current text.
4. **Hand-off audit of round-3 edges.** For every blocking edge on a bead in your scope whose metadata says `polish round 3`, check four things:
   - the consumer uses the producer's exact names (type, file, receipt, check key, verb, code);
   - the producer's milestone can feed the consumer;
   - the edge's `why` matches what the description says;
   - the edge does not break §44.4 rule 13/23 (a dated filer reading a record at its cutoff) or rule 34 (OR3-03).

   Write any edge that should be removed as a proposal; the operator removes edges.
5. **Full read.** Read in full every bead in scope that your scope's round-3 log reported as covered only by scripted sweeps or targeted reads. Then re-read every other bead in scope against the verbatim polish prompt in POLISH_BRIEF.md. Fix only what is wrong, inconsistent or missing, and do not rewrite correct text.

## Scope-specific assignments (OR3 follow-through)

- **W0-M0-a:**
  - **OR3-05.** State in BD-0327 and BD-0333.3 that the rule-34 crate-closure checks read `cargo metadata` for normal and build dependencies only. Dev-dependencies are excluded, and tests that need parser output use committed fixtures.
  - **Precedes the registry.** The operator's batch could not give these BD-0014 edges, because BD-0014 depends on them: BD-0003.3, BD-0003.5, BD-0003.9 and BD-0003.11. Check that each only cites `RC-` codes, as fixtures or examples, and never reads a row of `registries/refusals.toml`. If one does read a row, put the code in the bead's own fixture.
- **W0-M0-b:**
  - **BDX-0010's `contexts` column.** Add the emitters that M4 and M1-a reported missing (see the digest). The operator's check warns when an emitter named there does not reach BDX-0010.
  - **Precedes the registry.** As in W0-M0-a's assignment, for BD-0012, BD-0012.3, BD-0012.4, BD-0013, BD-0013.1, BD-0013.2, BD-0047 and BD-0049.
- **M1-b:** BD-0108.1 still mentions the withdrawn `MowRef` alias in prose. Keep only the planted-alias test case and the sentence saying the alias is withdrawn.
- **M1-c:** `WindowId` has no declaration. BD-0103 calls it "this bead's `WindowId`" and uses it as `WorkWindow.id`. Declare it in BD-0103's Rust sketch as an opaque, versioned ID (§2046) and give it a CV-14 single-home test.
- **M2-a:** OR3-05 for BD-0365's fixtures. Its fixtures are committed files, and the crate-closure check ignores dev-dependencies, so no fallback is needed.
- **M3-a and M5-M6-MP-b:** BD-0236.2's exact key-set check fails now that BD-0262.2 appends its own table to GATE-AUTH-6's key file (OR3-02). M3-a changes BD-0236.2's check to "exactly BD-0236.2's own declared keys among the tables whose `filer` is BD-0236.2", and M5-M6-MP-b confirms that BD-0262.2 names its own table.
- **M5-M6-MP-a: OR3-06.** Create a gate child under BD-0402 that files the GATE-GEN-SEAL family record for `gen:mine-rail/v1` (OR2-31):
  - labels `kind:gate,wp:<BD-0402's WP>,ms:<BD-0402's ms>,seed:polish,ruling:OR3-06`;
  - external ref `frr:BD-0402.<next free number>`;
  - the full ELAB template;
  - an artifact-only e2e (CV-15) and its own key-file table (OR3-02).

  BD-0402.2 keeps its card's CV-7 receipt and its verb-running e2e, and stops filing the family record. Run `br list` first to make sure the child does not already exist.

## OR4 rulings, by scope

Read `planning/beads/polish/round-4/_operator_rulings.md` (OR4-01 to OR4-15) in full. The operator has already applied the edge and title rulings: 26 BDX-0010 edges, the removal of BD-0293 → BD-0049, and three titles. You fix the text so that it matches. Your share:

- **W0-M0-a:**
  - **OR4-03, BD-0005:** the Rust `GateReceipt` block becomes a marked quote of §40.2, "declared in code by BD-0320". BD-0005 keeps the front-matter field list.
  - **OR4-03, BD-0045:** import `HostAllocation` from BD-0320 and add the edge. Check the crate direction first: if `frr-harness` already depends on `frr-bench`, propose moving the type to BD-0019.1 instead.
  - **OR4-03, BD-0327:** imports `Signature` from BD-0012.5.
  - **OR4-06, BD-0005.1:** drop the exception.
  - **OR4-07:** BD-0052 does not register `src.kills.evaluate`.
  - Add any verb row that M2-b proposes for BD-0362.2.
- **W0-M0-b:**
  - **OR4-03, BD-0320:** declares `GateReceipt`, `CheckKind`, `Denominator`, `SampleRule`, `ScopeAxis` and `HostAllocation`.
  - **OR4-03, BD-0012.5:** declares `Signature`, `SigAlg` and `KeyId`.
  - **OR4-03 and OR4-04, BD-0012.1:** declares `InterchangeId`, `FirmId`, `CompartmentId`, `DialectId`, `QualificationProgramRef`, `FxReceiptRef` and `DelayVolumeFitRef`, each with its home labelled HYPOTHESIS.
  - **OR4-05:** BD-0025 and BD-0025.4 rename the type to `SourceBaselineRule`.
  - **OR4-06:** BDX-0019 files `m0-exit-kill-judgment` tables.
  - **OR4-02, BDX-0010's `contexts`:** add every edge holder.
- **M1-a:**
  - **OR4-03, BD-0126.1:** declares `EvalCap`, `ForkPlan` (in §27.8's shape), `BeliefObject`, `FamilyMember`, `FamilyBasis`, `SupportPoint`, `BaselineRule` and `EndpointVector`, in full, with every variant.
  - **OR4-03, importers:** BD-0127 and BD-0171 import these types and keep only marked quotes, and BD-0087.1 imports `Signature`.
- **M1-b:**
  - **OR4-03:** BD-0135.6 imports `BaselineRule` and `EndpointVector` from BD-0126.1. BD-0135.3 imports `Signature`, and its unmarked copy becomes a marked quote.
  - **OR4-03, BD-0069:** `FixtureGateUse` is a test-fixture mirror, with a conformance test against BD-0320's type.
  - **OR4-05:** BD-0147.3 renames its type to `AccountFamilyBasis`.
  - **OR4-15, BD-0149:** A-05.
- **M1-c:**
  - **OR4-03:** BD-0164.4 imports `EvalCap` from BD-0126.1, and BDX-0012 imports `Signature`.
  - **OR4-03, BD-0122:** carries the full `ExposureLedger` struct.
  - **OR4-07:** BDX-0007 files through `xtask gate-record`.
  - **OR4-02:** apply C-52.
- **M1-d:**
  - **OR4-03:** BD-0319 marks its copies as quotes, and BD-0342 imports `Signature`.
  - **OR4-04:** BD-0142 uses `DelayVolumeFitRef` from BD-0012.1, with an empty v0 `delay_volume`.
  - **OR4-06 and OR4-11:** BD-0176.
- **M2-a:** OR4-15 A-03 (BD-0363).
- **M2-b:** BD-0362.2's verb.
- **M2-c:**
  - **OR4-04:** create the BD-0191 child that produces the delay-volume fits.
  - **BD-0224:** declares and files `m2-exit-ledger`. It also takes OR4-06 and OR4-11.
  - **OR4-15:** A-04 (BD-0366).
- **M3-a:**
  - **OR4-03, `Connector`:** BD-0234.5 declares it, and BD-0234 marks its copy as a quote.
  - **OR4-03, `ExposureLedger`:** BD-0234.4 marks its copy as a quote and adds the `frr-release` extension trait.
  - **OR4-03, BD-0228:** imports `InterchangeId`.
- **M3-b:**
  - **BD-0242:** OR4-06, OR4-11, and A-06 (BD-0242 → BD-0371.2).
- **M4:**
  - **OR4-03:** BD-0378 and BD-0378.1 import the belief types from BD-0126.1.
  - **OR4-06 and OR4-11:** BD-0249.
  - **OR4-13:** BD-0372's conditional read.
- **M5-M6-MP-a:** OR3-06's gate child under BD-0402, then OR4-15 A-08 (BD-0263 → the new child).
- **M5-M6-MP-b:**
  - **OR4-03:** BD-0257.2 imports `Signature`, and BD-0257.4 imports `Connector`.
  - **OR4-04:** BD-0250.2 declares `PurposeId` and `AgreementRef`, and BD-0250.3 declares `AuthorizedExportRow`.
  - **OR4-06 and OR4-11:** BD-0256 and BD-0263.
  - **OR4-15:** A-09.
- **Every scope:**
  - **OR4-02, A-02:** confirm or decline each bead of yours on the A-02 list.
  - **OR4-08:** respell bare codes as `RC-nnn` where you touch them.
  - **OR4-09 and OR4-10:** add no foundation-type or epic edges.

Work in parallel scopes may touch both ends of a hand-off. The declarer side is in one scope and the importer side in another. Each of you writes your own side to match the ruling, so the two meet without coordination.

## Rules

Everything in POLISH_BRIEF.md still applies:
- **Files:** write only with the Write and Edit tools, never with a shell redirect, tee, cp, sed -i, heredoc or Python file write. Scratch goes only in `<session scratchpad>/r4-<scope>/`, and you never overwrite a file you did not create.
- **Tracker:**
  - Run every mutation with `--lock-timeout 30000 --no-auto-flush --actor polish-r4-<scope>`, and give every `br dep add` `--metadata '{"plan":"polish round 4","purpose":"<tag>","why":"<one line>"}'`.
  - Never run br delete, close, dep remove, status changes or sync.
  - Before each update, re-read the issue in br. After each batch, run `br dep cycles` and `check_tracker.py --from-db`.
  - Keep every epistemic label. Never invent an RC number.
- **Logging:** write your log to `planning/beads/polish/round-4/<scope>.md`.
- **Agents:** start no helper agents.

## Steady-state signal (end of your log and report)

Report three numbers:
- (a) beads with a **material** change: a defect fixed, a missing contract or test added, or a wrong name, path or code corrected;
- (b) beads with **editorial** changes only;
- (c) beads read in full and left unchanged.

Then say how many of (a) you found by fresh reading rather than from assigned rows. Give your honest judgment: would a fifth round in this scope find more than a handful of material defects?
