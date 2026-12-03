+++
gate = "GATE-ST-SCOPE"
spec = "sha256:1111111111111111111111111111111111111111111111111111111111111111"
check = "check-scope"
kind = "Integrity"
commit = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
inputs = ["sha256:2020202020202020202020202020202020202020202020202020202020202020"]
measured_by = "BD-0050-selftest"
date = "2026-12-03"
verdict = "Pass"
filer = "BD-0050"
reviewer = "FoggySpring"
owner_row = "§40.1 selftest GATE-ST-SCOPE"
evidence_links = ["receipts/BD-0050/evidence-pass.json"]
supersedes = ""

[scope]
Profile = "core/reference"
Jurisdiction = "CA"

[execution]
tool = "frr-harness"
config = "selftest"
fixture = "fixtures/selftest/ledger"
result = "recorded"

[evidence]
path = "receipts/BD-0050/evidence-pass.json"
sha256 = "sha256:8e3107285d82da4ac26ac8eac3b845677cc0425aa07536bcf7afaec20f6f13d0"

[denominator]
unit = "checks"
count = 1
dependence_unit = "check"

[[measured]]
name = "ok"
value = "1"
+++

# Selftest receipt GATE-ST-SCOPE/check-scope
