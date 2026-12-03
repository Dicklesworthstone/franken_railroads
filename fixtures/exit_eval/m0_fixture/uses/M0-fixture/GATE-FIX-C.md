+++
consumer = "M0-fixture"
gate = "GATE-FIX-C"
spec_revision = "sha256:3333333333333333333333333333333333333333333333333333333333333333"
trigger = "M0-fixture exit check for gate C"
required_keys = ["check-c"]
rule = "all-of"
permitted_dispositions = ["Pass", "FallbackExercised"]
fallback_witness = "fb-c"
filer = "BD-0320"

[scope_selector]
Profile = "core/reference"
+++

# Use of GATE-FIX-C by M0-fixture
