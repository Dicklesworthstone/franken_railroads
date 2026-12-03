+++
consumer = "BD-0050-case-10-descriptive"
gate = "GATE-EPI-6"
spec_revision = "sha256:1111111111111111111111111111111111111111111111111111111111111111"
trigger = "selftest case 10a: enrolled forecasts and descriptive scores only"
required_keys = ["cohort-score"]
rule = "all-of"
require_n_rule_met = false
permitted_dispositions = ["Pass"]
fallback_witness = ""
filer = "BD-0050"

[scope_selector]
Profile = "core/reference"
+++

# Case 10a: GATE-EPI-6 underpowered cohort descriptive use
