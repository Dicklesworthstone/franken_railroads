+++
consumer = "BD-0050-case-16d"
gate = "GATE-ST-RECON-OK"
spec_revision = "sha256:1111111111111111111111111111111111111111111111111111111111111111"
trigger = "selftest case 16d: correctly bound partner reconciliation control"
required_keys = ["recon-check"]
rule = "all-of"
required_kind = "Reconciliation"
permitted_dispositions = ["Pass"]
fallback_witness = ""
filer = "BD-0050"

[scope_selector]
Profile = "core/reference"

[scope_selector.partner_operating]
partner = 101
compartment = 1
admission = "blake3:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
+++

# Case 16d: bound partner reconciliation control passes
