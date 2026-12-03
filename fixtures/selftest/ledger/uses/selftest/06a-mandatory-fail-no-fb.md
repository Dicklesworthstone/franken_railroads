+++
consumer = "BD-0050-case-06a"
gate = "GATE-ST-MFAIL"
spec_revision = "sha256:1111111111111111111111111111111111111111111111111111111111111111"
trigger = "selftest case 6a: mandatory Fail without fallback"
required_keys = ["mfail-check"]
rule = "all-of"
permitted_dispositions = ["Pass"]
fallback_witness = ""
filer = "BD-0050"

[scope_selector]
Profile = "core/reference"
+++

# Case 6a: mandatory Fail without fallback
