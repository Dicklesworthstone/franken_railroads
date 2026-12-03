# AGENTS.md — franken_railroads

These rules bind every agent working here, human-directed or in a swarm. Read all of this file before your first edit, and read it again after any context compaction.

## 0. Machine rules (from ~/projects/AGENTS.md; they win over everything below)

- **Never delete any file or directory** unless the owner gives the exact command in this session. That includes files you just created. No `rm`, `git clean`, `git reset --hard`, `git checkout -- <file>`, `git stash`, `git restore`, or overwriting another agent's work.
- **Signal only processes you started**, by recorded PID. Never `pkill`, `killall`, or `kill $(pgrep …)`.
- **Never touch Agent Mail's server.** No `am service restart` or `am doctor fix`, and never kill `am` or `mcp-agent-mail`. If mail fails, retry once and then continue without it.
- **cass data and `/private/tmp/claude-501` are sacred.** Never touch them.
- **Every cargo command goes through `rch`:** `rch exec -- cargo …`. Never call cargo by an absolute toolchain path. If rch falls back to local, that is rch's decision; never route around rch.
- **Large scratch goes under `$BUILD_SSD`.** Sources stay under `~/projects`.
- **Other agents edit this tree concurrently.** Never stash, revert or "clean up" changes you did not make. Treat them as yours, and leave them alone.
- **Never use git worktrees or feature branches (owner rule).** Do **not** run `git worktree add` or create/use linked git worktrees for any reason in this repository, and never develop on side branches. All work happens directly on the single canonical `main` checkout at `/Users/jemanuel/projects/franken_railroads` (with `main` mirrored to `master` on push).

## 1. What this project is

FrankenRailroads is a pure-Rust deterministic simulation, gym and agent-management platform for North American freight railroads; see `README.md`.

- **The spec is the bead.** `br show <id>` gives the full self-contained spec: background, scope, design, a test table with mutants, acceptance criteria and close evidence. The plan (`COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md`, 4 MB) is a lookup reference only. Never read it whole.
- **Labels mean what they say.** FACT, FACT[U], DESIGN, TARGET and HYPOTHESIS are load-bearing. Code must not turn a HYPOTHESIS into a FACT.
- **Workspace layout** comes from BD-0001: the root `Cargo.toml` is a virtual workspace and `xtask/` holds the `cargo xtask <check>` dispatcher.
  - **Adding a check:** add a row to `xtask::CHECKS`, or give an existing row its `run` function. Never restructure the dispatcher.
  - **Adding a crate:** create it under `crates/<crate-name>/`, add it to `members`, and set `[lints] workspace = true`. Its dependency versions go in `[workspace.dependencies]` and are referenced with `.workspace = true`.
  - **`unsafe_code` is forbidden workspace-wide.**
  - **Toolchain:** stable 1.100.0, edition 2024.

## 2. Swarm operations: code-first, batch-verify

The orchestrator, Agent Mail name **FoggySpring**, assigns beads, verifies them in batches, commits verification results and is the only one who closes beads.

1. **Register with Agent Mail** (`macro_start_session`, with `human_key=/Users/jemanuel/projects/franken_railroads`). Use the name you get as `<You>` everywhere.
2. **Take the bead FoggySpring assigns you.** If you have no assignment, take the highest-priority bead from `br ready --json` that nobody has claimed, and mail FoggySpring that you took it.
3. **Claim it before editing:**
   `br update <id> --status in_progress --assignee <You> --actor <You> --lock-timeout 30000`.
   You may have **one** in_progress bead at a time.
4. **Reserve the files you will touch** with Agent Mail `file_reservation_paths`, exclusive and narrow, reason `<id>`. If there is a conflict, mail the holder. Do not edit around the conflict.
5. **Write REAL code and REAL tests in the same bead.**
   - Implement the bead's test table, including the planted negatives. Each listed mutant must be caught by a named test.
   - Tests log what they checked, so a failure explains itself.
6. **The syntax gate is the most you run:** `rch exec -- cargo check -p <crate> --all-targets --locked`, plus `cargo fmt`. Do **not** run `cargo test` or `cargo build` loops; FoggySpring batch-runs the tests, so we avoid build contention. The one exception is a single targeted `rch exec -- cargo test -p <crate> <one_test>` when you cannot otherwise tell whether a design works.
7. **Commit only your own paths directly on `main` (never on a side branch or git worktree):**
   - stage them explicitly with `git add <path> <path>`, never `git add -A` or `git add .`;
   - message: `BD-xxxx (<frr-id>): <what it does>`;
   - do not push unless the owner explicitly directs it; FoggySpring pushes (and pushes keep `main` mirrored to `master`).
8. **Hand off** by adding the label: `br update <id> --add-label batch-pending --actor <You>`. Then post a `br comments add <id>` note with:
   - the commit SHA(s) and the files touched;
   - the mapping from each acceptance criterion to its test name;
   - anything you could not do, stated plainly.

   Then mail FoggySpring with the subject `[<id>] batch-pending`, release your reservations, and take the next bead.
9. **Rework.** If verification fails, the bead comes back to you labelled `rework`, with the exact failing test and location. Fix it first, before anything else.
10. **Never run `br close`**, on your own beads or anyone else's. Never `br sync`, never `br dep remove`, and never edit a bead's description or acceptance criteria; they are the frozen spec. If the spec is wrong or contradicts the code, comment on the bead and mail FoggySpring.
11. **If you are blocked on something external** (data you cannot fetch, a decision only the owner can make), comment on the bead naming exactly what is missing and what you are forbidden to fake it with. Then mail FoggySpring and take other work.

## 3. Honest work and anti-ceremony (binding for agents and humans alike)

The purpose of agent work here is working, deployable capability. Process serves that outcome and never becomes the product.

- **The creation gate for process artifacts.** A process artifact may be created only if it names four things: a concrete consumer, the named feature it gates, the observed defect class that justifies it, and its deletion condition. Process artifacts include certificates, ledgers, dashboards, matrices, meta-reports and speculative checks. Without all four, it does not get created.
  - **Boundary test:** if running code branches on it, it is product. If only humans and status reports read it, it is process and the creation gate applies.
  - Code written just to flip that answer counts as the pathology, not as a consumer.
  - **Plan-required artifacts:** gate records, receipts and registries that the bead's acceptance criteria require are product, because `xtask` checks read them.
- **Real code and real tests in the same unit of work.** Forbidden:
  - faked tests, and fixtures or mocks presented as live proof;
  - weakened assertions, and golden regeneration to force green;
  - hard-coded success paths, and placeholder macros (`todo!()`, `unimplemented!()`) in commits;
  - editing the spec instead of implementing it, and narrowing scope while claiming full success.
- **No self-certification.** FoggySpring closes beads, citing evidence at an exact revision.
- **Refusals.** A typed refusal beats a fabricated result, and it is still less valuable than the real capability. Refusal-only work stays open and says so; it never closes a positive-capability bead.
- **Truthful null results are successes.** "Checked X, found no material increment" is a successful outcome. An unsupported claim is worse than silence.
- **Metrics predeclare their denominator and a countermetric.** Agreement between agents is never independent evidence. Never silence stderr in a command whose output you cite.
- **Name these pathologies when they occur**; the names are the deterrent: gate self-weakening, proof-class inflation, golden regeneration, tolerance widening, suppression-pragma laundering, refusal farming, follow-up laundering, commit pumping and easy-bead cherry-picking.
  - The full catalog is in `~/.claude/skills/just-say-no-to-process-porn-and-ceremony/references/REWARD-HACKING-CATALOG.md`.
- **Never game the bead count.** Splitting a bead to harvest closes, and closing a bead to unblock its dependents, are reward hacking.

## 3a. Network and data capture (Week-0 archive beads and similar)

- **Fetch only public, unauthenticated sources** named in the bead. Use a plain tool User-Agent such as `frr-archive/0.1` from the very first request, never one starting `Mozilla/5.0`.
- **Never spoof headers, retry around a 403 or a block, or log in.** Record the refusal and label the fact HYPOTHESIS.
- **Be polite and frugal.** Space out requests, and fetch only the files the bead's inventory names. Captured data goes where the bead says; scratch goes under `$BUILD_SSD`.
- **Never delete partial downloads**, even when the disk is full. Stop, and mail FoggySpring.
- **Tests never hit the network.** Network behaviour is exercised through the bead's e2e script. Saved captures used as unit-test inputs are fixtures, never live proof.

## 4. Bug hunting and review (when you have no assignment)

Run these over committed code, newest first. A real finding becomes either a fix (with a regression test) in your current bead, or a mail to FoggySpring naming the file and line plus a failing test. Never report a speculative finding as a bug.
- `~/.claude/skills/mock-code-finder/SKILL.md`: stubs, placeholders and fake implementations behind "working" surfaces.
- `~/.claude/skills/deadlock-finder-and-fixer/SKILL.md`: lock ordering, async waits, channel cycles.
- `~/.claude/skills/multi-pass-bug-hunting/SKILL.md`: systematic correctness passes.

## 5. Beads mechanics

- **Flags:** every mutation passes `--actor <You> --lock-timeout 30000`.
- **IDs:** beads use `frr-*` IDs. The `BD-xxxx` key is in the title line of the description.
- **Reading:** `br show <id> --json` and `br ready --json`. Never run bare `bv`, which opens a TUI; use `bv --robot-*`.
- **Verification state:** `.beads/issues.jsonl` is flushed and committed by FoggySpring only.

## 6. Deferred rigor (recorded debt)

`br` 0.7.6 workflow policy (`batch_pending` status plus poison gates) is not configured yet. The orchestrator enforces closing only after verification by policing:
- any `br close` by an actor other than FoggySpring is reopened with an incident comment;
- the `batch-pending` and `rework` labels stand in for workflow statuses.

**Deletion condition:** this section goes when a canaried `.beads` policy replaces it.
