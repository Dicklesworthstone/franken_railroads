# Polish-round brief (beads-workflow, standard polish prompt)

The tracker at `/Users/jemanuel/projects/franken_railroads/.beads/` holds the converted plan:
- 67 WP epics;
- 404 plan beads, `frr:BD-nnnn`;
- their children, `frr:BD-nnnn.k`;
- the conversion-added beads, `frr:BDX-nnnn`.

From the first polish round onward, **the tracker is the source of truth**. The files under `planning/beads/elab/` are a frozen conversion-time snapshot. Do not edit them.

## The prompt (verbatim, from the beads-workflow skill)

> Reread AGENTS dot md so it's still fresh in your mind. Check over each bead super carefully-- are you sure it makes sense? Is it optimal? Could we change anything to make the system work better for users? If so, revise the beads. It's a lot easier and faster to operate in "plan space" before we start implementing these things!
>
> DO NOT OVERSIMPLIFY THINGS! DO NOT LOSE ANY FEATURES OR FUNCTIONALITY!
>
> Also, make sure that as part of these beads, we include comprehensive unit tests and e2e test scripts with great, detailed logging so we can be sure that everything is working perfectly after implementation. Remember to ONLY use the `br` tool to create and modify the beads and to add the dependencies to beads. Use ultrathink.

AGENTS.md means `/Users/jemanuel/AGENTS.md` and `/Users/jemanuel/projects/AGENTS.md`. The project has no AGENTS.md of its own.

## Your scope

Your assignment names a set of issues: a slice of WPs, or a milestone layer. List them read-only:
- `br list --json --all --limit 100000`, filtered by your `wp:` or `ms:` labels;
- `br show <id> --json`.

Review every issue in your scope:
- the description, which follows the 13-heading template;
- the acceptance;
- the dependencies, with their metadata purpose;
- the children.

Also read the beads your scope consumes from or feeds, so the hand-offs match.

You may open `COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md` to confirm that nothing was lost or distorted. The beads must be complete without it, so whatever is missing goes into a bead.

The operator also gives you `bv` findings for your scope. Do not run bare `bv`; use `bv --robot-*` only.

Read `planning/beads/CONVENTIONS.md` (CV-1…CV-12) first; every convention in it is binding.

## What to check and improve

1. **Sense and optimality.** Confirm the decomposition is right: scope boundaries, granularity, ownership of each type and module, and the order of work. Fix contradictions, duplicated ownership, missing hand-offs and wrong crate homes.
2. **Self-containment.** A bead must never say "see the plan" or point to a section for content. Copy in what is needed: definitions, signatures, invariants, numbers, refusal codes, PO statements, gate rows and kill rules.
3. **Tests.** Every bead needs:
   - named unit tests, each with its input, expectation and failure meaning;
   - wherever there is a user-visible effect, an `e2e/*.sh` script under the §45.2 logging contract. That means the `e2e/lib/runner.sh` runner (BD-0049) and the schema validator (BD-0048), structured JSONL step logs with the fields BD-0049 lists, and exit codes per CV-4.

   Add any missing negative, potency or mutation cases.
4. **Dependencies.** Add a missing producer edge with `br dep add`, giving its metadata purpose. Run `br dep cycles` after each batch of edge changes. Never let an earlier milestone wait on a later one.
5. **Granularity.** Split a bead with three or more separable deliverables into children. The parent keeps its acceptance; its children inherit its blockers. Never merge, close or delete beads. Propose merges in your log instead.
6. **Epistemic labels.** Keep every FACT, DESIGN, HYPOTHESIS and TARGET label. Never upgrade one.
7. **Plan rule 34 (parser-free synthetic loop).** No edge may put a WP-07 parser bead, BD-0036 (claim ledger) or BD-0305 (rail-alignment producer) into the closure of BD-0331, BD-0332, BD-0328, BD-0329, BD-0330 or BD-0082. The closure follows br semantics: a child inherits its ancestors' blockers, and depending on an issue means depending on its whole subtree. If a consumer in that closure needs only a type, the type belongs in a parser-free crate (`frr-net::schema` BD-0327, or `frr-core`), not in its producer (ruling OR1-09).
8. **Previous rulings.** Read `planning/beads/polish/round-<N-1>/_operator_rulings.md` and apply every description-level ruling in your scope. Fold rulings that so far exist only as comments into the descriptions they change.
9. **No pointers.** Replace any remaining pointer to `elab/` files, `_slice_notes.md`, "children.json" or "see the plan" with the content itself.

## How to change things (br only, with these flags on every mutation)

Every mutation takes `--lock-timeout 30000 --no-auto-flush --actor polish-r<N>-<scope>`.

After each batch, run both of these; both must be clean before you go on:
- `br dep cycles`;
- `python3 -I /Users/jemanuel/projects/franken_railroads/planning/beads/check_tracker.py /Users/jemanuel/projects/franken_railroads --from-db`. This reads the live database read-only. It checks the 13 headings, placeholders, edge metadata, rule 34 and milestone order.

- **Description.** Write the full new text to a file in the session scratchpad using the Write tool, then run `br update <id> --description-file <file>`. Keep all 13 headings in order. Never leave placeholder text.
- **Seed bead fields.** Never change a plan bead's (`frr:BD-nnnn`) title or `acceptance_criteria` field. The verifier pins both to the plan. Put added criteria in the description's "## Acceptance criteria" checklist, and report defects in the pinned field as plan errata. A child's (`BD-nnnn.k`) or a BDX bead's `acceptance_criteria` may be corrected with `br update <id> --acceptance-criteria …` when it contradicts the description (ruling OR1-22). Log each such change.
- **New child.**

  ```
  br create --title … -t task|test|gate|doc|spike -p 0-3 --parent <parent id> \
    --external-ref frr:<parent key>.<next k> \
    -l kind:<type>,seed:polish,childof:<parent key>,wp:<WP>,ms:<ms> \
    --acceptance-criteria … --description-file …
  ```

  Children of children are allowed. Use the key form `BD-nnnn.k.j`.
- **Edge.** `br dep add <dependent> <dependency> --metadata '{"plan":"polish round <N>","purpose":"build|contract|qualification","why":"…"}'`.
- **Note.** `br comments add <id> -m "[polish r<N>] …"`.
- **Forbidden:**
  - `br delete`, `br close` and `br dep remove`;
  - changing status;
  - `br sync` of any kind, which the operator runs;
  - editing `.beads/` files directly.

  Propose any edge removal or merge in your log.

## Log (required)

Write `planning/beads/polish/round-<N>/<scope>.md` with the Write tool. Include:
- every change: issue key, tracker ID, what changed and why;
- the edges you added, with their purposes;
- the children you created;
- proposals for the operator (edge removals, merges, plan errata, cross-scope fixes you did not make);
- a self-assessed size for the round: large, medium, small or none.

## Rules (binding; pass them to any agent you start)

- Never delete any file or directory, scratch included.
- Write files ONLY with the Write and Edit tools, and only your log and your scratch files. Never create or change a file with a shell redirect (`>`, `>>`), `tee`, `cp`, `mv`, `sed -i`, a heredoc or a script that writes files. This holds for scratch too. Pipe br input through stdin (`--description-file -`) or write it with Write first. Round 1 had several slips of exactly this kind.
- No web access is needed. If you ever fetch anything:
  - use a plain tool User-Agent, never one starting with "Mozilla/";
  - never work around a 403;
  - fetch no archives and nothing over 50 MB.
- Never invent RC numbers. The BDX-0010 registry bead lists the conversion-proposed codes.
- Keep scratch small, in your own folder `<session scratchpad>/r<N>-<scope>/`, never the shared scratchpad root (ruling OR2-02). Never overwrite a file you did not create.
- Signal only processes you started.
- Stay inside your scope. Changes to beads outside it go into your log as proposals.

## Report

Twelve lines or fewer: the counts of descriptions revised, children created, edges added and comments; the most important improvements; the proposals; and the round size.
