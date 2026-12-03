+++
gate = "GATE-EPI-6"
spec = "sha256:1111111111111111111111111111111111111111111111111111111111111111"
check = "cohort-score"
kind = "Prospective"
commit = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
inputs = ["sha256:2020202020202020202020202020202020202020202020202020202020202020"]
measured_by = "BD-0050-selftest"
date = "2026-12-03"
verdict = "Pass"
filer = "BD-0050"
reviewer = "FoggySpring"
owner_row = "§40.1 selftest GATE-EPI-6"
evidence_links = ["receipts/BD-0050/cohort-descriptive-scores.json"]
supersedes = ""

[scope]
Profile = "core/reference"

[execution]
tool = "frr-harness"
config = "selftest"
fixture = "fixtures/selftest/ledger"
result = "recorded"

[evidence]
path = "receipts/BD-0050/cohort-descriptive-scores.json"
sha256 = "sha256:17466d9406fa2bce44b998cda47a69b391efbd3574294b3d37736f7246c49340"

[denominator]
unit = "checks"
count = 1
dependence_unit = "check"

[[measured]]
name = "ok"
value = "1"

[n_rule]
pairs = 12
s_delta = "1/5"
half_width = "1/10"
met = false
achieved = "3/10"
+++

# Selftest receipt GATE-EPI-6/cohort-score
