+++
consumer = "M0-exit"
gate = "GATE-HARN-1"
spec_revision = "sha256:4444444444444444444444444444444444444444444444444444444444444444"
trigger = "the M0 exit review reads the harness inventory"
required_keys = ["inventory"]
rule = "all-of"
permitted_dispositions = ["Pass"]
fallback_witness = ""
filer = "BDX-0019"

[scope_selector]
Profile = "core/reference"

[[decision]]
use_spec = "sha256:6666666666666666666666666666666666666666666666666666666666666666"
request_subject = "M0 exit, fixture ledger position 3"
selected = ["docs/delivery/gates/GATE-HARN-1/2026-12-07-inventory.md"]
linkage = "the only receipt under inventory"
verdict = "Fail"
+++

# Use of GATE-HARN-1 by M0-exit (fixture)
