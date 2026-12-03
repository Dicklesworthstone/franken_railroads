+++
consumer = "BD-0050-case-09-delivery"
gate = "GATE-DEC-2"
spec_revision = "sha256:1111111111111111111111111111111111111111111111111111111111111111"
trigger = "selftest case 9a: delivery consumer accepting NotRun disposition with workpaper"
required_keys = ["panel-review"]
rule = "all-of"
permitted_dispositions = ["Pass", "NotRun"]
fallback_witness = ""
filer = "BD-0050"

[scope_selector]
Profile = "core/reference"
+++

# Case 9a: GATE-DEC-2 unavailable panel delivery consumer
