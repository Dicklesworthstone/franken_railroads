+++
gate = "GATE-ST-RECON-REV"
spec = "sha256:1111111111111111111111111111111111111111111111111111111111111111"
check = "recon-check"
kind = "Reconciliation"
commit = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
inputs = ["sha256:2020202020202020202020202020202020202020202020202020202020202020"]
measured_by = "BD-0050-selftest"
date = "2026-12-03"
verdict = "Pass"
filer = "BD-0050"
reviewer = "FoggySpring"
owner_row = "§40.1 selftest GATE-ST-RECON-REV"
evidence_links = ["receipts/BD-0050/partner-101-admission-v1.json"]
supersedes = ""

[scope]
Profile = "core/reference"
[scope.partner_operating]
partner = 101
compartment = 1
admission = "blake3:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"

[execution]
tool = "frr-harness"
config = "selftest"
fixture = "fixtures/selftest/ledger"
result = "recorded"

[evidence]
path = "receipts/BD-0050/partner-101-admission-v1.json"
sha256 = "sha256:62118d00bd89f5d21361e7f13bcdc348df7203a1a43ac24c059d6d72599d7add"

[denominator]
unit = "checks"
count = 1
dependence_unit = "check"

[[measured]]
name = "ok"
value = "1"
+++

# Selftest receipt GATE-ST-RECON-REV/recon-check
