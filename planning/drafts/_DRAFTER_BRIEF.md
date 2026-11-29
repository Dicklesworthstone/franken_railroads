# Drafter brief (common to every part of COMPREHENSIVE_PLAN_FOR_FRANKEN_RAILROADS.md)

You are drafting one part of a large, rigorous software plan for **franken_railroads**. It is a pure-Rust simulation system, gym and agent-management platform for the freight railroads of the US, Canada and Mexico, built on asupersync 0.7.0 and the franken suite. It extends frankensim, uses franken_accounting as the book of record, and follows franken_mining's plan as the worked example.

## Read first, in this order
1. `/Users/jemanuel/projects/franken_railroads/planning/PLAN_SPINE.md`. **Binding**: codenames, IDs, crate names, global commitments, section numbers and templates.
2. `/Users/jemanuel/projects/franken_railroads/planning/brenner/B8_adjudication_and_verdict_register.md`. **Binding**: final verdicts and amendments.
3. The main sources that the spine's §10 table lists for your part. Read the relevant B-file(s) in full; they are long and dense, and the detail is what makes your section good.
4. The corresponding sections of the mining plan, `/Users/jemanuel/projects/franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md`. Use them as the model for structure, density and rigor. Use `grep -n '^## '` to find sections, and read the ones that correspond to yours.
5. `/Users/jemanuel/projects/franken_railroads/MOR_CASE.md` for E### evidence IDs. **Apply its Errata section.**

## Rules
- **Write only your own output file.** Do not modify any other file. Never delete anything.
- Follow the spine's labels (FACT, DESIGN, HYPOTHESIS, TARGET, OPEN), anchors, ID scheme, crate names and codenames exactly.
- **Never invent facts.** Do not make up numbers, dataset IDs, URLs, statutes, APIs or crate functions. Every FACT has an anchor: an E### ID, a B-file line (`B4:278`), a B7 critique ID, a source URL already present in the inputs, or a model-project `file:line` you actually checked. If you cannot anchor something, label it HYPOTHESIS or OPEN.
- **Carry the B8 amendments into the design itself.** Do not just mention them. For example, if B8 says the kernel needs a committed frontier, your data model must include it and a PO must test it.
- **Keep B-file IDs traceable.** When you re-key a B-file ID to the plan scheme, write the old ID inline, for example "(was B4 GATE-B4-PARTNER)".
- **Rust sketches** for every core data model and trait. Keep them minimal and precise.
- **Explain why** for every non-obvious choice: alternatives rejected, plus evidence.
- **Ambitious scope, strict claims.** The owner wants AI agents to run whole railroads end to end, with very large efficiency gains. Design for that and gate the claims. Do not shrink scope to avoid risk.
- **Railroad domain accuracy matters.** Use real railroad practice: operating plans, blocking, trip plans, PSR, interchange, car hire, demurrage, MOW, FRA track classes, HOS, PTC, CTC and track warrants, URCS, R-1. Where you state an industry fact not in the sources, label it HYPOTHESIS, or verify it in the model projects and deep research and cite that.
- Plain, direct English. No marketing language and no emoji. Headings follow the spine's format: `# PART …`, `## N. Codename: title`, `### N.k …`.

## Output
- Write your part as complete Markdown to the output path in your assignment. Use the Write tool, then append with Edit if the file is long.
- Begin the file with an HTML comment naming the drafter, the date (2026-11-27) and the sources read.
- End the file with a short `<!-- DRAFTER NOTES -->` HTML comment. List:
  - any conflicts you found between sources;
  - any items you could not anchor;
  - any IDs you created that the integrator (D10) must register in the gate register or the crosswalk.
- When finished, reply with a 10–20 line summary covering:
  - the sections written and their line count;
  - the main IDs created (PO, GATE, KILL, OPEN, GB, A);
  - any conflicts the integrator must resolve.
