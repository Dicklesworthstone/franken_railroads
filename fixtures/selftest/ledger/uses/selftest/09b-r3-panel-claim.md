+++
consumer = "BD-0050-case-09-claim"
gate = "GATE-DEC-2"
spec_revision = "sha256:1111111111111111111111111111111111111111111111111111111111111111"
trigger = "selftest case 9b: claim-promotion consumer refusing NotRun"
required_keys = ["panel-review"]
rule = "all-of"
permitted_dispositions = ["Pass"]
fallback_witness = ""
filer = "BD-0050"

[scope_selector]
Profile = "core/reference"
+++

# Case 9b: GATE-DEC-2 unavailable panel claim consumer
