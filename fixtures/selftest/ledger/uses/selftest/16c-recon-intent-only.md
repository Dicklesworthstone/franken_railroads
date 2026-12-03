+++
consumer = "BD-0050-case-16c"
gate = "GATE-ST-RECON-INTENT"
spec_revision = "sha256:1111111111111111111111111111111111111111111111111111111111111111"
trigger = "selftest case 16c: intent-only record leaves reconciliation unopened"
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

# Case 16c: month-9 intent-only record rejected
