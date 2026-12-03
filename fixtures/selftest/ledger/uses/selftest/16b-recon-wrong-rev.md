+++
consumer = "BD-0050-case-16b"
gate = "GATE-ST-RECON-REV"
spec_revision = "sha256:1111111111111111111111111111111111111111111111111111111111111111"
trigger = "selftest case 16b: wrong agreement revision leaves reconciliation unopened"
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

# Case 16b: reconciliation wrong agreement revision rejected
