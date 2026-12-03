+++
consumer = "M0-fixture"
gate = "GATE-FIX-B"
spec_revision = "sha256:2222222222222222222222222222222222222222222222222222222222222222"
trigger = "M0-fixture exit check for gate B"
required_keys = ["check-b"]
rule = "all-of"
permitted_dispositions = ["Pass"]
fallback_witness = ""
filer = "BD-0320"

[scope_selector]
Profile = "core/reference"
+++

# Use of GATE-FIX-B by M0-fixture
