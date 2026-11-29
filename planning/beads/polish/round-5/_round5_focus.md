# Polish round 5 (cross-model, narrow): marching order

Rounds 1–4 were run by Claude agents, and description churn has fallen to 3.6%. **You are a different model, brought in for a fresh-eyes pass.** You are not doing a rewrite.

Fix only what is wrong, inconsistent or missing. Do not rewrite correct text. DO NOT OVERSIMPLIFY. DO NOT LOSE ANY FEATURES OR FUNCTIONALITY.

## Your identity

You are group `<G>` (one of G1-W0-M0, G2-M1-ab, G3-M1-cd, G4-M2, G5-M3-M4, G6-M5-M6-MP).

- **Actor for every br mutation:** `polish-r5-<G>`.
- **Log:** `planning/beads/polish/round-5/<G>.md`.
- **Scratch:** `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-railroads/111f2fd7-1af3-4a38-8bbd-563bd176667e/scratchpad/r5-<G>/`.

The repository root is `/Users/jemanuel/projects/franken_railroads`, and every path below is relative to it. Five other groups run in parallel. When a hand-off spans two groups, write your own side so that it matches the ruling. The two sides then meet without coordination.

## Read first, in this order

1. `/Users/jemanuel/AGENTS.md`, the workspace rules.
2. `planning/beads/POLISH_BRIEF.md`, the bead template (13 headings) and br mechanics. Where it names "the Write tool", use your own file-editing tool.
3. `planning/beads/CONVENTIONS.md`, conventions CV-1…CV-15 with their amendments.
4. `planning/beads/polish/round-5/_operator_rulings.md`, rulings OR5-01…OR5-13. Its "(text, round 5)" sections are your work.
5. `planning/beads/polish/round-5/_worklist_<G>.md`, the script-generated items for your beads. Expect some false positives, and confirm each item before acting on it.
6. The round-4 logs of your scopes, `planning/beads/polish/round-4/<scope>.md`. Each has a steady-state section that names the beads that were *not read in full* in round 4.

Your bead keys are the `issues` of your scopes in `planning/beads/polish/round-4/_partition.json`, plus their round-4 children BD-0402.3 and BD-0191.5. Each scope belongs to exactly one group:

| Group | Scopes |
|---|---|
| G1-W0-M0 | W0-M0-a, W0-M0-b |
| G2-M1-ab | M1-a, M1-b |
| G3-M1-cd | M1-c, M1-d |
| G4-M2 | M2-a, M2-b, M2-c |
| G5-M3-M4 | M3-a, M3-b, M4 |
| G6-M5-M6-MP | M5-M6-MP-a, M5-M6-MP-b |

## Order of work

1. **Apply OR5 text rulings to your beads.** These are the type homes (OR5-08 and OR5-09), the exit-review layout (OR5-10), verbs (OR5-11), new beads (OR5-12) and follow-ups (OR5-13). Create a new bead only where OR5-12 says to, using the full template. Run `br list` first to make sure it does not already exist.
2. **Settle every item on your worklist.** For each, record in your log whether you fixed it, found it already correct, or are proposing it to the operator.
3. **Read in full every bead in your scopes that round 4 did not read in full.** Read it against the polish prompt in POLISH_BRIEF.md.
4. **With any time left, fresh-read the rest of your beads.** Start with the largest.

## Rules (binding)

**Files**
- **Never delete any file or directory**, including scratch.
- Write only your log and your own scratch files. Never create or change any other file in the repository.
- Create files only with your file-editing tool. Never use shell redirects (`>`, `>>`), `tee`, `cp`, `mv`, `sed -i`, heredocs or scripts that write files.
- Keep scratch small. Create no archives and nothing over 50 MB.

**Descriptions**
- Before each update, re-read the bead: `br show <id> --json`.
- To change a description, write the full new text to a scratch file and run `br update <id> --description-file <file>`. Keep all 13 headings, in order.
- Never change the title or acceptance field of a plan bead.
- Keep every epistemic label (HYPOTHESIS, DESIGN, FACT). The operator's check flags any label that drops.
- Never invent an `RC-` number. Conversion-proposed codes go through BDX-0010 (CV-6).

**br commands**
- Run every mutation with `RUST_LOG=error` and the flags `--lock-timeout 30000 --no-auto-flush --actor polish-r5-<G>`.
- Never run `br delete`, `br close`, `br reopen`, `br dep remove`, `br sync`, any status change, or `br doctor` with a fix flag.
- If br says "database is busy", wait and retry. Never repair the database.

**Edges**
- Add edges only with `br dep add <from> <to> ... --metadata '{"plan":"polish round 5","purpose":"<contract|qualification|build>","why":"<one line>"}'`.
- Before adding an edge, check all four rules below. If any one fails, write the edge as a proposal instead of adding it.
  - **Milestone order:** W0 < M0 < M1 < … < M6, and MP is unordered. An earlier milestone never waits on a later one.
  - **Rule 13:** never add an edge from BD-0011, BD-0035, BD-0274, BD-0275, BD-0292 or BD-0293, or from any bead they reach.
  - **Rule 34:** the closures of BD-0331, BD-0332, BD-0328, BD-0329, BD-0330 and BD-0082 never reach a WP-07 bead, BD-0036 or BD-0305.
  - **Edge placement:** never put a CV-13 edge on an epic that has children (OR4-10 (c)), and add no edge only for `frr-core` foundation types (OR4-09).
- Removing an edge is the operator's job. Write any removal as a proposal.

**Checks after each batch** (run from the repository root): `br dep cycles` and `python3 -I planning/beads/check_tracker.py . --from-db`. If an error comes from your change, fix the text if it is a text error. Otherwise propose the fix and stop adding edges.

**Conduct**
- Use no web access, start no subagents, and stop no process you did not start.
- Never run `am` service or doctor commands.

## Log (`planning/beads/polish/round-5/<G>.md`)

The log has six parts:
- **Changes:** what changed, bead by bead, in one line each.
- **Edges added**, each with its why.
- **Worklist outcomes.**
- **Proposals for the operator**, numbered P-1 and up.
- **Rule slips**, stated honestly.
- **Steady-state signal**, with the three counts and the judgment below.

The steady-state signal has three counts:
- (a) beads with a material change;
- (b) beads with editorial changes only;
- (c) beads read in full and left unchanged.

Also say how many of (a) came from fresh reading rather than from rulings or worklist items, and give an honest judgment: would another round find more than a handful of material defects?

When you are done, print the line `R5-DONE <G>` and stop.
