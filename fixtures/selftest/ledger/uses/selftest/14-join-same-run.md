+++
consumer = "BD-0050-case-14"
gate = "GATE-ST-JOIN-SAME"
spec_revision = "sha256:1111111111111111111111111111111111111111111111111111111111111111"
trigger = "selftest case 14: same-run join control passes"
required_keys = ["arm-a", "arm-b"]
rule = "all-of"
relationship = "same-run"
permitted_dispositions = ["Pass"]
fallback_witness = ""
filer = "BD-0050"

[scope_selector]
Profile = "shortline-1/reference"
+++

# Case 14: Shortline-1 same-run control passes
