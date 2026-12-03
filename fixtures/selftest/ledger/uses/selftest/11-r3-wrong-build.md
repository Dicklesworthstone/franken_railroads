+++
consumer = "BD-0050-case-11"
gate = "GATE-ST-BUILD"
spec_revision = "sha256:1111111111111111111111111111111111111111111111111111111111111111"
trigger = "selftest case 11: build-bound check rejects wrong producer build"
required_keys = ["build-check"]
rule = "all-of"
required_build = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
permitted_dispositions = ["Pass"]
fallback_witness = ""
filer = "BD-0050"

[scope_selector]
Profile = "core/reference"
+++

# Case 11: wrong producer BuildDigest
