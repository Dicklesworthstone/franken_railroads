+++
consumer = "BD-0050-case-07"
gate = "GATE-ST-MFB"
spec_revision = "sha256:1111111111111111111111111111111111111111111111111111111111111111"
trigger = "selftest case 7: mandatory Fail with exercised pre-registered fallback"
required_keys = ["mfb-check"]
rule = "all-of"
permitted_dispositions = ["Pass", "FallbackExercised"]
fallback_witness = "fb-st-07"
filer = "BD-0050"

[scope_selector]
Profile = "core/reference"
+++

# Case 7: mandatory Fail with exercised fallback
