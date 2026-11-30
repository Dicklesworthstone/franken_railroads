+++
# Milestone-exit kill-judgment template (BD-0005; CV-10; operator ruling
# OR4-06). Copy to docs/delivery/gates/<KILL-ID>/<YYYY-MM-DD>-m<n>-exit-kill-judgment.md
# at exit M<n> (n = 0…6) for a kill with no register filer. Before or with
# the first judgment, the exit review appends [keys.m<n>-exit-kill-judgment]
# with its own bead key as filer to registries/gate_keys/<KILL-ID>.toml.

gate = "KILL-XXXX-1"
spec = "sha256:0000000000000000000000000000000000000000000000000000000000000000"
check = "m0-exit-kill-judgment" # always m<n>-exit-kill-judgment
kind = "Integrity"              # always Integrity
commit = "0000000000000000000000000000000000000000"
inputs = []
measured_by = "actor-id"
date = "YYYY-MM-DD"
verdict = "Pass"                # "Pass" (not fired) | { KillFired = { fallback = "…" } } | { NotApplicable = { trigger_basis = "…" } }

filer = "BDX-0019"              # the exit review: BDX-0019 (M0), BD-0176, BD-0224, BD-0242, BD-0249, BD-0256, BD-0263
reviewer = "name"
owner_row = "§nn.nn KILL-XXXX-1"
evidence_links = ["docs/delivery/receipts/BD-xxxx/YYYY-MM-DD-name.json"]

[scope]
Profile = "core/reference"

[execution]
tool = "milestone exit review"
config = ""
fixture = ""
result = "judged"

[evidence]
path = "docs/delivery/receipts/BD-xxxx/YYYY-MM-DD-name.json"
sha256 = "sha256:0000000000000000000000000000000000000000000000000000000000000000"

[denominator]
unit = "kill conditions"
count = 1
dependence_unit = "kill"

[[measured]]
name = "kill condition"
value = "not met"
interval = ""
threshold = ""
comparator = ""
+++

# <KILL-ID> — exit M<n> kill judgment, <YYYY-MM-DD>

The kill condition, the evidence read, and why it did or did not fire. A
fired kill also writes events/<YYYY-MM-DD>-<kill-id>-fired.md, and the exit
registers its reliance at docs/delivery/uses/M<n>-exit/<KILL-ID>.md.
