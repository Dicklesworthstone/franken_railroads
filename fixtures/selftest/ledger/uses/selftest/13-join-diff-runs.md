+++
consumer = "BD-0050-case-13"
gate = "GATE-ST-JOIN-DIFF"
spec_revision = "sha256:1111111111111111111111111111111111111111111111111111111111111111"
trigger = "selftest case 13: same-run join rejects different run roots"
required_keys = ["arm-a", "arm-b"]
rule = "all-of"
relationship = "same-run"
permitted_dispositions = ["Pass"]
fallback_witness = ""
filer = "BD-0050"

[scope_selector]
Profile = "shortline-1/reference"
+++

# Case 13: Shortline-1 different run roots fail
