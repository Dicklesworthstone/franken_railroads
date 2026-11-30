+++
gate = "GATE-HARN-1"
spec = "sha256:4444444444444444444444444444444444444444444444444444444444444444"
check = "inventory"
kind = "Integrity"
commit = "4c29e51d7a1f4c2e9b6d3a8f5c0e7b4d1a9f6c3e"
inputs = []
measured = []
measured_by = "BD-0047 CI"
date = "2026-12-07"
verdict = { NotRun = { cause = "the M0 harness inventory had not been built (fixture)" } }
filer = "BD-0293"
reviewer = "fixture reviewer"
owner_row = "§39.12 GATE-HARN-1"
evidence_links = ["docs/delivery/receipts/BD-0005/2026-11-30-unit_tests.json"]

[scope]
Profile = "core/reference"

[execution]
tool = "cargo xtask harness-inventory"
config = ""
fixture = ""
result = "not run"

[evidence]
path = "docs/delivery/receipts/BD-0005/2026-11-30-unit_tests.json"
sha256 = "sha256:5555555555555555555555555555555555555555555555555555555555555555"

[denominator]
unit = "criteria"
count = 0
dependence_unit = "criterion"
+++

# GATE-HARN-1 — inventory, 2026-12-07 (fixture)

A `NotRun` record with its cause.
