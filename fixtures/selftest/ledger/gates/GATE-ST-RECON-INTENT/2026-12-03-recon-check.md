+++
gate = "GATE-ST-RECON-INTENT"
spec = "sha256:1111111111111111111111111111111111111111111111111111111111111111"
check = "recon-check"
kind = "DecisionEvidence"
commit = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
inputs = ["sha256:2020202020202020202020202020202020202020202020202020202020202020"]
measured_by = "BD-0050-selftest"
date = "2026-12-03"
verdict = "Pass"
filer = "BD-0050"
reviewer = "FoggySpring"
owner_row = "§40.1 selftest GATE-ST-RECON-INTENT"
evidence_links = ["receipts/BD-0050/partner-101-month9-intent.json"]
supersedes = ""

[scope]
Profile = "core/reference"
[scope.partner_operating]
partner = 101
compartment = 1
admission = "blake3:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"

[execution]
tool = "frr-harness"
config = "selftest"
fixture = "fixtures/selftest/ledger"
result = "recorded"

[evidence]
path = "receipts/BD-0050/partner-101-month9-intent.json"
sha256 = "sha256:f65724bbc332e58746f5608e0900878e11c0c9c3ac78d9e940a71280b87e5a21"

[denominator]
unit = "checks"
count = 1
dependence_unit = "check"

[[measured]]
name = "ok"
value = "1"
+++

# Selftest receipt GATE-ST-RECON-INTENT/recon-check
