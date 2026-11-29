# Beads conversion, phase 2 — elaboration brief

You own one **slice** of the FrankenRailroads seed graph. Your job is to turn each seed bead in your slice into a **self-contained, self-documenting** issue description, so that an implementing agent never needs to open the plan. Where the plan says to, you also split coarse beads into granular child beads.

You write files. You do not run any `br` mutation. The operator applies your files to the tracker with `br`, one at a time, after your checker passes. You may run read-only `br show <id> --json` and `br list --json`.

## 1. Inputs

| Path | What it is |
|---|---|
| `/Users/jemanuel/projects/franken_railroads/COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md` | **The plan**, round 7 (24,337 lines). This is the only source of truth. |
| `planning/beads/seed_r7.json` | Parsed seed graph. `wps[WP-nn]` holds the scope, crates, milestone, WP dependencies and gates. `beads[BD-nnnn]` holds the title, wp, kind, priority, depends_on, acceptance, table, plan_line (the line in the plan) and outline. |
| `planning/beads/slices.json` | Your slice's WPs, beads and outline beads. |
| `planning/beads/id_map_r7.json` | Map from `frr:BD-nnnn` / `frr:WP-nn` to tracker IDs (`frr-…`). You don't need it to write files. |
| `planning/beads/skeleton/BD-nnnn.md` | The current placeholder description (acceptance plus dependencies). |
| `planning/drafts/_ID_INDEX.md` | Every plan ID, with where it is defined and used. Use it to find a PO, GATE, KILL, RC, OPEN, A-, GB-, FD-, T- or FX- definition fast. |
| The plan's §45.1 and §45.2 | The bead rules and the **e2e logging contract**. Read both first. |

Every path above is relative to `/Users/jemanuel/projects/franken_railroads/`.

**How to find a bead's material.** Start at its row (`plan_line`). Then follow the plan IDs it names (PO-, GATE-, KILL-, RC-, T-, FX-, OPEN-, A-, GB-, FD-, SRC-, NS-, OD-, ID-, MF-) and the sections it cites (§x.y, D-numbers such as "D5 §16.6"). Map a D-number to the plan's section number; the sections carry the same numbers. The owning section usually holds the Rust type signatures, invariants, worked numbers, refusal codes, PO tables (with fixtures and mutants), gate owner rows and kill criteria. Use the grep tool, and read sections fully rather than skimming.

## 2. Outputs (all under `planning/beads/elab/<SLICE>/`)

1. **`BD-nnnn.md`**, one for every bead in your slice. It replaces the skeleton description. Use the template in §3.
2. **`WP-nn.md`**, one for every WP in your slice. This is the WP epic's description: purpose, scope, crates owned and extended, milestone, why this WP exists and what it unblocks, the WPs it depends on (each with what is consumed), the gates it closes with their criteria, and a short map of its beads in build order. Aim for 40–120 lines.
3. **`BD-nnnn.children.json`** (plus one `BD-nnnn.<k>.md` per child), only where §4 requires or allows a split.
4. **`_slice_notes.md`**, which records:
   - defects you found in the plan (a missing producer, a contradiction, an undefined type);
   - beads you think are missing, as a proposal only;
   - every place where you had to label something HYPOTHESIS because the plan is silent.

   Do not create beads for these. The operator decides.

## 3. Description template (required headings, in this order)

```markdown
# BD-nnnn — <title>

**Plan anchor:** §<section> (plan line <n>) · WP-nn <WP title> · milestone <W0|M0…M6|MP> · kind <task|test|gate|doc|spike> · priority P<n>

## Why this bead exists
Background and purpose. Say which goal, North-Star scenario (NS-n), gate or downstream capability this serves, and why it matters for operating a railroad company end to end. Give the design rationale, including the alternatives the plan rejected and why, and the binding decisions that constrain it (ID-n, MF-n, B8), each stated in a sentence.

## Scope: what to build
Concrete deliverables: crates, modules and files; types with their fields (copy the plan's Rust signatures verbatim where given); functions and their contracts; CLI or MCP surfaces; registry entries; docs or ADRs.

## Design detail
The rules, invariants, formulas, units, state machines and worked numbers needed to implement it correctly. Copy each refusal code with its meaning (RC-nnn: meaning, repair). Keep each statement's epistemic label: **FACT** (with its source and read date), **DESIGN**, **TARGET** or **HYPOTHESIS**. Never upgrade a label.

## Out of scope
What this bead deliberately does not do, and which bead does it instead.

## Dependencies
For each producer (BD-nnnn — short title): the artifact consumed and why it must exist first. Add the purpose tag where the plan gives one ([build], [contract], [calibration], [qualification], [publication], [release]). Then list the downstream beads that consume this bead's output, and what they consume.

## Tests
### Unit tests
Enumerated cases: known-answer fixtures with expected values, the planted mutants or counterexamples that must fail (with their names), edge and refusal cases, and determinism and replay checks where relevant. Name the PO each test proves.
### E2E script
Either `e2e/<name>.sh` following the §45.2 logging contract (what it runs, the per-step log lines with their fields, the summary line, the exit codes and the failure cases it must catch), or "Not applicable: <reason>" when the bead has no user-visible effect (for example a pure type or a doc).

## Acceptance criteria
First the plan's acceptance, verbatim. Then the same acceptance made precise as a checklist (`- [ ]`) that an implementer can tick, one item per verifiable condition.

## Proof obligations, gates and kills
Each PO this bead proves, in whole or in part (say which part), with its statement. Each GATE it files, with the owner row's pass and fail criteria. Each KILL it evaluates, with its trigger and consequence. Write "None" if there are none.

## Close evidence
What closes the bead under §45.1: test names, the gate record path under `docs/delivery/`, or an ADR. A close reason shared across beads is not evidence.

## Risks and open items
The relevant OPEN-* items, A-* assumptions and HYPOTHESIS points, each with what would resolve it.

## Plan references
Provenance only: the plan sections and lines you drew from. The rest of the description must be complete without them.
```

**Quality bar.**
- **Self-contained.** Copy any definition that carries weight. Never write "see §x" as a substitute for content. A reader must be able to implement and test the bead from this file alone, plus the descriptions of its producer beads.
- **Length.** Typically 60–250 lines. A gate bead must reproduce every gate's owner-row criteria. A test bead must enumerate every fixture and mutant. Don't pad, and don't abbreviate load-bearing detail.
- **No loss.** Every PO, GATE, KILL, RC, T-, FX-, GB-, FD-, OPEN- and A- ID the plan attaches to this bead's work must appear with its meaning. Do not oversimplify, and do not drop features or functionality.
- **Write it as a description of the work, not of the plan.** Use plain declarative prose with no review-process history. "Was" notes and round numbers belong only in Plan references, and only when they explain a non-obvious choice.

## 4. Splitting rule (§45.1)

- **Outline beads** (`outline: true`, M2 onward) are epics. Split each into ≥ 2 granular children unless it is atomic. A gate bead that only files records is often atomic. If it is atomic, write "**Split:** not needed — <reason>" at the end of its "Scope" section and write no children file.
- **Full-detail beads** split only when they bundle ≥ 3 separable deliverables or span more than one crate. BD-0092 is an example.
- **The original bead stays the acceptance issue.** Its children supply the implementation, tests and artifacts that close it. Successors keep their edges to the original. Children inherit the parent's blockers automatically (a blocked parent blocks its children in `br`), so do not repeat the parent's producer edges unless a child needs a specific earlier sibling or another bead.
- **Children JSON schema** (`BD-nnnn.children.json`):

```json
[
  {"key": "BD-0182.1", "title": "≤ 200 chars", "type": "task|test|gate|doc|spike", "priority": 1,
   "description_file": "BD-0182.1.md", "acceptance": "one paragraph",
   "depends_on": ["BD-0182.2", "BD-0085"]}
]
```

- **Keys:** `BD-nnnn.<k>`, where `<k>` runs 1, 2, 3 and so on.
- **`depends_on`:** sibling keys, or existing `BD-nnnn` beads. Never name a bead from a later milestone than the parent. The siblings must form an acyclic graph.
- **Tests:** every implementation child has a test child, or carries its own unit tests in its description.
- **Child descriptions** use the same template, scaled to the child.

## 5. Tests and logging (non-negotiable)

- Every implementation bead ships unit tests.
- Every bead with a user-visible effect ships an e2e script under `e2e/` that follows §45.2's logging contract, as the plan requires.
- Describe the tests concretely: inputs, expected outputs, the mutants that must fail, and the log lines with their fields.

## 6. Self-check (run until clean)

```bash
python3 -I /Users/jemanuel/projects/franken_railroads/planning/beads/check_elab.py <SLICE>
```

The checker verifies:
- every file is present;
- every required heading is there;
- every BD reference resolves;
- every plan ID referenced exists in `_ID_INDEX.md`, so a typo or an invented ID is caught;
- the children schema and child acyclicity;
- minimum lengths.

Fix every ERROR. Each WARN must either be fixed or be explained in `_slice_notes.md`.

## 7. Rules (binding; pass them on to any agent you start)

- **Never delete any file or directory,** including scratch files and partial outputs, even if the disk fills. If something should be removed, stop and say so in your report.
- **Edit files only with the Write and Edit tools.** Do not use shell redirection to write project files.
- **Make no `br` mutations.** Only read-only `br show`/`br list` are allowed.
- **No downloads are needed, and no web access is needed.** If you do fetch anything:
  - send a plain tool User-Agent, never one beginning with "Mozilla/";
  - never work around a 403 or a block;
  - record any refusal and label the affected fact HYPOTHESIS;
  - fetch no archives and nothing over 50 MB.
- **Keep scratch work small,** inside the session scratchpad: `/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-railroads/111f2fd7-1af3-4a38-8bbd-563bd176667e/scratchpad/`.
- **Signal only processes you started.** Never use `pkill`, `killall` or pgrep-fed kills.
- **Your files must stay inside `planning/beads/elab/<SLICE>/`.** Do not edit the plan, the drafts, the seed files or any other slice's files.

## 8. Report (≤ 12 lines)

- Files written: the count of beads, WP epics, children files and child descriptions.
- Outline beads: how many were split and how many were judged atomic.
- Full-detail beads split, and why.
- Checker result: errors and warnings.
- The three most important plan defects or gaps you found (all are also in `_slice_notes.md`).
- Anything you could not make self-contained, and why.
