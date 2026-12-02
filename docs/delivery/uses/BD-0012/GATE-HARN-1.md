+++
consumer = "BD-0012"
gate = "GATE-HARN-1"
spec_revision = "sha256:9a8dd5fa58bf15555fb3941348a3536bad475a8ade42b6931612cad535381ed7"
trigger = "Production feature work start at BD-0012 (WP-03); BD-0012 waits on GATE-HARN-1 Pass before proceeding against the checked week-one acceptance harness (§39.12)"
required_keys = ["week1-harness"]
rule = "all-of"
permitted_dispositions = ["Pass"]
fallback_witness = ""
filer = "BD-0293"

[scope_selector]
Profile = "core/reference"
Support = "M0 workspace"

[[decision]]
use_spec = "sha256:f0c16b0f576b7c38a5341f2075e8888dbdbe65ce3b871f2cee5ae7d7640ecd92"
request_subject = "BD-0012 production feature work start against GATE-HARN-1 at ledger position 56"
selected = ["docs/delivery/gates/GATE-HARN-1/2026-12-02-week1-harness.md"]
linkage = "selected receipt satisfies required key `week1-harness` under rule `all-of` with verdict `Pass` (permitted_dispositions = [\"Pass\"])"
verdict = "Pass"
+++

# Use of GATE-HARN-1 by BD-0012

`BD-0012` (the start of WP-03 production feature work) consults `GATE-HARN-1` before production code proceeds against the M0/M1 acceptance harness (§39.12). Only verdict `Pass` satisfies this use; on `Fail`, `BD-0012` stays blocked and the shortfall is prioritized as the top bead while Week-0 acquisition (WP-02), workspace setup (WP-01) and the dependency spike (WP-13) continue. The `[[decision]]` row above selects `docs/delivery/gates/GATE-HARN-1/2026-12-02-week1-harness.md`.
