# Brief: authoring conversion-added beads (BDX-nnnn)

The 12 slice elaborations surfaced work that the plan requires but that no seed bead owns. The operator has ruled that each item below becomes a new bead. You author your assigned beads to the same standard as the seed beads, so that an implementer never needs the plan.

## Inputs

- `/Users/jemanuel/projects/franken_railroads/COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md` (the plan; grep it, do not read it whole).
- `planning/beads/ELAB_BRIEF.md`: the description template (§3), the quality bar, the tests and logging requirements (§45.2) and the rules. Follow it exactly. The heading list is the same.
- `planning/beads/CONVENTIONS.md`: CV-1…CV-7, which are binding.
- `planning/beads/elab/<SLICE>/`: the elaborated seed beads and each slice's `_slice_notes.md`. Read the notes item named in each assignment, and the beads your new bead feeds or consumes, so the hand-offs match exactly (type names, file paths, receipts).
- `planning/beads/seed_r7.json` and `planning/beads/id_map_r7.json`: the existing bead and child keys.
- `planning/beads/rulings_r7c.json`: the operator's edge and comment rulings already made. Do not repeat them.

## Outputs, all under `planning/beads/elab/_conversion/`

1. One `BDX-nnnn.md` per assigned bead. The first line is `# BDX-nnnn — <title>`, the second is `**Plan anchor:** §… (conversion-added; <slice> notes item …)`. Then come the ELAB_BRIEF headings in order. Length is 60–250 lines.
2. One manifest `<your-author-tag>.json`:

```json
{"new_beads": [{"id": "BDX-0001", "title": "≤200 chars", "type": "task|test|gate|doc|spike", "priority": 0,
   "wp": "WP-03", "ms": "M0", "parent": null, "description_file": "elab/_conversion/BDX-0001.md",
   "acceptance": "one paragraph, checkable",
   "depends_on": [{"bead": "BD-0012", "purpose": "build|contract|qualification", "why": "…"}],
   "dependents": [{"bead": "BD-0346", "purpose": "build", "why": "…"}]}],
 "edges": [{"id": "EX-<tag>-01", "from": "BD-…", "to": "BD-…", "purpose": "qualification", "why": "…"}],
 "comments": [{"id": "CX-<tag>-01", "bead": "BD-…", "text": "…"}]}
```

- `depends_on` lists the producers this bead needs, and `dependents` lists the existing beads or children that must now wait on it. Use the bead keys `BD-nnnn`, `BD-nnnn.k` or `BDX-nnnn`.
- A milestone (`ms`) may never depend on a later one. W0 < M0 < M1 < … < M6, and `MP` is not ordered. Pick the earliest milestone that every dependent can wait on, and the latest that every producer can feed. If no milestone fits, say so in the notes instead of forcing one.
- Use `comments` to amend existing beads whose text now has a producer. For example, a bead that called a producer "missing (HYPOTHESIS)" gets a comment naming the new BDX bead and the exact hand-off. Comment IDs are `CX-<tag>-nn`.
- Use `edges` only for new links between existing beads that your work shows are needed.
3. `_notes_<tag>.md`: any plan defects found, every HYPOTHESIS label you add, and anything you could not settle.

## Self-check

Run `python3 -I /Users/jemanuel/projects/franken_railroads/planning/beads/check_elab.py --conversion` until it reports 0 errors. It validates every manifest in the directory, and other authors' files are there too, so fix only your own.

## Rules (binding; pass them to any agent you start)

- Never delete any file or directory, scratch included. Write files only with the Write and Edit tools.
- Make no `br` mutations. Read-only `br show` and `br list` are allowed.
- Write only your own `BDX-*.md` files, your manifest and your notes. Never edit the plan, the drafts, a slice directory or another author's files.
- No web access is needed. If you fetch anything, use a plain tool User-Agent, never one starting with "Mozilla/". Never work around a 403. Fetch no archives and nothing over 50 MB.
- Never invent an RC number (CV-6). Label every value the plan does not give as HYPOTHESIS.
- Keep scratch small and in the session scratchpad. Signal only processes you started.

## Report

At most 12 lines: the beads written, the milestones chosen and why, the edges and comments proposed, the checker result, and the top defects.
