# Polish round 3: focus (read after POLISH_BRIEF.md)

Round 3 uses the same 14 milestone-layer scopes as round 2, so the round-2 proposals digest lines up with your scope. Each child created in round 2 was added to its parent's scope. Your exact issue keys are under your scope name in `planning/beads/polish/round-3/_partition.json`.

Round 2 changed 11% of description lines; round 1 changed 32%. In round 3, find what is still wrong, inconsistent or missing. Do not rewrite text that is already correct. Every change must make the bead more correct or more complete. Report a steady-state signal at the end (see the last section).

## Order of work

1. **Fixes others proposed for your scope.** Open `planning/beads/polish/round-2/_proposals_digest.md`:
   - **Group C:** apply every row whose target bead is in your scope, unless br shows it is already done. Rows are grouped by target scope.
   - **Groups A, B, D, F:** apply any row your scope owns, as ruled in `planning/beads/polish/round-2/_operator_rulings.md` (OR2-01…OR2-36).

   The operator has already applied every OR2 edge, reversal and metadata fix. You fix the text so it matches. For example, BD-0182.3 and BD-0182.4 must describe `MaxPlusRefusal::NotPeriodic` and the reversed edge.
2. **New conventions.** Read `planning/beads/CONVENTIONS.md` again. CV-5, CV-9 and CV-11 have amendments, and CV-13 to CV-15 are new. For every bead in scope, apply:
   - **CV-9 (OR2-09):** every gate bead commits and names `registries/gate_keys/<GATE-ID>.toml`, listing exactly its declared check keys.
   - **CV-11 (OR2-11):** a bead that reruns another bead's script names itself and adds `reruns:`.
   - **CV-13:** every producer a bead names by type, file, receipt or check key has a direct blocking edge from that bead. Add any edge that is missing, if it is acyclic, milestone-consistent and passes rule 34. Use `--metadata '{"plan":"polish round 3","purpose":"<tag>","why":"<one line>"}'`. Never add an edge without metadata.
   - **CV-14:** each type has exactly one declarer. Search your scope for types declared in more than one bead, and settle each by layer: the lower bead declares the type and the other imports it under the producer's exact name, with no aliases. If the declarer is outside your scope, write a proposal.
   - **CV-15:** a gate bead's e2e is artifact-only, never "Not applicable", and gate evaluation is never a `cab_step`.
3. **OR2-01, consumer side.** Any bead that names `frr_net::schema` types, or puts them in the `frr-net` crate, must depend on the `frr-net-schema` crate. A parser-free bead must never depend on `frr-net`. The ledger's behaviour (BD-0036) is a trait in `frr-net`, because Rust only lets a crate add methods to its own types.
4. **Round-2 leftovers.** Some tests still lack failure meanings (M1-b and M1-d named BD-0334, BD-0343, BD-0138.1, BD-0138.3 and others). Some e2e steps still run several verbs. Some summary `bead` fields still name a parent. Fix every one in your scope.
5. **Full polish pass.** Re-read every bead in scope against the verbatim polish prompt in POLISH_BRIEF.md. Repeat the hand-off audit for every edge added in round 2 or by the operator: the consumer uses the producer's exact names, and the producer's milestone can feed it.

## Scope-specific operator assignments

- **W0-M0-a:** implement OR2-35 for verbs. Add the requested verbs to BD-0052 as owner-proposed HYPOTHESIS rows, within the seven-verb cap per cluster. Where `net` or `src` would exceed the cap, consolidate with flags or subcommands and record the mapping. Under OR2-08, BD-0052's step 7 becomes an `artifact_step` over `registries/verbs.toml`, and BD-0053's e2e owns the `frr verbs` listing check.
- **W0-M0-b:** implement OR2-35 for refusals. Add the requested emitters to BDX-0010's code rows, and list refusals that have no code in the OR1-21 pending list. Never assign an RC number. Under OR2-08, BD-0049 precedes the Cab, so its e2e must log no `cab_step`: test the runner's Cab-step path against a fixture binary, logged as an artifact step.
- **M2-b:** implement OR2-15 (GATE-REG-1's blocked-scope cause in BD-0203.5's guard and read interface).
- **M3-b:** create **BDX-0031** under OR2-25:
  - placement and labels: under the WP-39 epic, with `kind:test,wp:WP-39,ms:M3,seed:polish,ruling:OR2-25`, external ref `frr:BDX-0031`, and the full ELAB template;
  - content: T-ECON-14 (was B5 T-014), the branch hindcast, deferred; the plan has it at lines 13892 and 14451.

  Then update BD-0233.4 for OR2-15's second cause.
- **M1 and M2 agents:** OR2-15 covers GATE-INF-RULES. If the bead that admits Train Sheet record runs is in your scope, create the enforcing child, modelled on BD-0221.1. Otherwise say in your log which bead you believe it is.

## Rules

Everything in POLISH_BRIEF.md still applies:
- **Files:** write only with the Write and Edit tools, never with a shell redirect, tee, cp, sed -i or heredoc. Scratch goes only in `<session scratchpad>/r3-<scope>/`, and you never overwrite a file you did not create.
- **Tracker:** run every mutation with `--lock-timeout 30000 --no-auto-flush --actor polish-r3-<scope>`. Never run br delete, close, dep remove, status changes or sync. Before each update, re-read the issue in br. After each batch, run `br dep cycles` and `check_tracker.py --from-db`.
- **Logging:** write your log to `planning/beads/polish/round-3/<scope>.md`.
- **Agents:** start no helper agents.

## Steady-state signal (end of your log and report)

Report three numbers:
- (a) beads with a **material** change: a defect fixed, a missing contract or test added, or a wrong name, path or code corrected;
- (b) beads with **editorial** changes only;
- (c) beads read and left unchanged.

Also give your honest judgment: would a fourth round in this scope find more than a handful of material defects?
