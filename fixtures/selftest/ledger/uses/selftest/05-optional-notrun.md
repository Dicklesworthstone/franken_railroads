+++
consumer = "BD-0050-case-05"
gate = "GATE-ST-OPT"
spec_revision = "sha256:1111111111111111111111111111111111111111111111111111111111111111"
trigger = "selftest case 5: optional use NotRun"
required_keys = ["opt-check"]
rule = "all-of"
optional = true
permitted_dispositions = ["Pass"]
fallback_witness = ""
filer = "BD-0050"

[scope_selector]
Profile = "core/reference"
+++

# Case 5: optional NotRun
