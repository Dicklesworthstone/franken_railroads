+++
consumer = "BD-0050-case-17"
gate = "GATE-ST-RECON-SYN"
spec_revision = "sha256:1111111111111111111111111111111111111111111111111111111111111111"
trigger = "selftest case 17: synthetic copy keeps Parity kind and never opens reconciliation"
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

# Case 17: synthetic partner-shaped copy keeps non-reconciliation kind
