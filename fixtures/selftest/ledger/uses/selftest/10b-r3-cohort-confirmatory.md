+++
consumer = "BD-0050-case-10-confirmatory"
gate = "GATE-EPI-6"
spec_revision = "sha256:1111111111111111111111111111111111111111111111111111111111111111"
trigger = "selftest case 10b: confirmatory use requiring power precondition"
required_keys = ["cohort-score"]
rule = "all-of"
require_n_rule_met = true
permitted_dispositions = ["Pass"]
fallback_witness = ""
filer = "BD-0050"

[scope_selector]
Profile = "core/reference"
+++

# Case 10b: GATE-EPI-6 underpowered cohort confirmatory use
