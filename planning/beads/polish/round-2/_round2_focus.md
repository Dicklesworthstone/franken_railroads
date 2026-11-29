# Polish round 2: focus (read after POLISH_BRIEF.md)

Round 1 polished by slice: each agent took a set of WPs at every milestone. Round 2 polishes by **milestone layer**: each scope is one milestone set crossed with a set of WPs drawn from several round-1 slices. You therefore see the hand-offs between slices within one milestone.

Your scope's exact issue keys are in `planning/beads/polish/round-2/_partition.json`, under your scope name: `issues`, plus the `untouched` subset whose description round 1 left unchanged.

## Order of work

1. **Untouched issues first.** Bring each one to the round-1 standard:
   - named tests with input, expectation and failure meaning, plus mutants;
   - the §45.2 e2e contract, with CV-4, CV-8 and CV-11;
   - CV-1, CV-7, CV-9 and CV-10 records;
   - every ruling folded into the description;
   - no pointers to `elab/`, slice notes or `children.json`.
2. **Round-1 rulings.** Apply every item of `planning/beads/polish/round-1/_operator_rulings.md` whose bead is in your scope, including the "Carried to round 2" table (OR1-C01…C12). Fold in operator-ruling comments (`[OR1-…]`, `[CX-x6-…]`) and conversion comments that are still only comments.
3. **Hand-off audit (the main new check).** For every blocking edge from an in-scope issue to its producer:
   - confirm that the consumer's text uses the producer's exact names: types, fields, enum variants, file paths, receipt shapes, check keys and refusal codes;
   - confirm that the producer's milestone can actually feed it.

   Fix the consumer side when the consumer is in scope. Otherwise, and for producer-side fixes, write a proposal. Also look for missing edges: a consumer that names a producer's artifact without any path to it in the graph. Add the edge if it is acyclic, milestone-consistent and rule-34-clean (`check_tracker.py --from-db` must stay clean).
4. **Everything else** in POLISH_BRIEF.md's checklist: sense and optimality, granularity, epistemic labels.

## Notes

- **Bead fields.** Plan-seed `BD-nnnn` titles and acceptance fields stay pinned. A child's or BDX bead's acceptance field may be corrected when it contradicts the description (OR1-22). Log each change.
- **Don't regress.** Do not undo a round-1 change unless it is wrong. If it is, say why in your log.
- **Writing files.** Use only the Write and Edit tools. No shell redirects, `tee`, `cp`, `sed -i` or heredocs that write files, scratch included. Round 1 had several such slips.
- **Log.** Write to `planning/beads/polish/round-2/<scope>.md`. Your actor is `polish-r2-<scope>`.
- **Don't start helper agents.** Fourteen scopes run at once, and the session has an agent cap.
