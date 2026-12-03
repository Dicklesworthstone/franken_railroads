+++
gate = "GATE-DEC-2"
spec = "sha256:1111111111111111111111111111111111111111111111111111111111111111"
check = "panel-review"
kind = "DecisionEvidence"
commit = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
inputs = ["sha256:2020202020202020202020202020202020202020202020202020202020202020"]
measured_by = "BD-0050-selftest"
date = "2026-12-03"
verdict = { NotRun = { cause = "panel unavailable" } }
filer = "BD-0050"
reviewer = "FoggySpring"
owner_row = "§40.1 selftest GATE-DEC-2"
evidence_links = ["receipts/BD-0050/decision-workpaper-gate-dec-2.json"]
supersedes = ""

[scope]
Profile = "core/reference"

[execution]
tool = "frr-harness"
config = "selftest"
fixture = "fixtures/selftest/ledger"
result = "recorded"

[evidence]
path = "receipts/BD-0050/decision-workpaper-gate-dec-2.json"
sha256 = "sha256:cb1080dd321dad0aa9cf90fd86de5eeeed59714fe84275695677991c8b063017"

[denominator]
unit = "checks"
count = 1
dependence_unit = "check"

[[measured]]
name = "ok"
value = "1"
+++

# Selftest receipt GATE-DEC-2/panel-review
