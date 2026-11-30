+++
# Gate event template (BD-0005; §40.1 rules 2, 7, 8, 9). Copy to
# docs/delivery/events/<YYYY-MM-DD>-<slug>.md (a fired kill:
# events/<YYYY-MM-DD>-<kill-id>-fired.md). Fill the common fields and the
# block of the one event kind; remove the others.

event = "MissedDate"            # MissedDate | KillFired | ReScope | Revival | Disposition
gate = "GATE-XXXX-1"            # or the KILL-ID
date = "YYYY-MM-DD"
filer = "BD-xxxx"
reviewer = "name"
evidence_links = ["docs/delivery/receipts/BD-xxxx/YYYY-MM-DD-name.json"]

# MissedDate (rule 9; §43.14): never silently rescheduled.
due = "YYYY-MM-DD"
reason = "why the date was missed"

# KillFired (rule 8): the pre-stated consequence is executed.
# fallback = "FB-…"
# consequence = "what was executed"

# ReScope (rule 7): a changed threshold, denominator or support after results.
# adr = "docs/adr/ADR-nn-slug.md"          # or ADR-TBA-slug.md until numbered
# new_gate = "GATE-XXXX-1 v2"
# old_result = "docs/delivery/gates/GATE-XXXX-1/YYYY-MM-DD-check-key.md"  # reported beside the new

# Revival (App. C): a cut idea revived.
# idea = "…"
# condition = "the App. C condition that was met"

# Disposition (rule 2): a required check that did not run, or a trigger outside the milestone.
# disposition = { NotRun = { cause = "…" } }               # or { NotApplicable = { trigger_basis = "…" } }
+++

# <event> — <gate>, <YYYY-MM-DD>

What happened and what follows from it, in prose.
