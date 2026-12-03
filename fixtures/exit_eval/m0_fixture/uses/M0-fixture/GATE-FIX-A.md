+++
consumer = "M0-fixture"
gate = "GATE-FIX-A"
spec_revision = "sha256:1111111111111111111111111111111111111111111111111111111111111111"
trigger = "M0-fixture exit check for gate A"
required_keys = ["check-a"]
rule = "all-of"
permitted_dispositions = ["Pass"]
fallback_witness = ""
filer = "BD-0320"

[scope_selector]
Profile = "core/reference"
+++

# Use of GATE-FIX-A by M0-fixture
