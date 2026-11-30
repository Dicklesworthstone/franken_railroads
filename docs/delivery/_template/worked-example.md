+++
# Worked record (BD-0005): a format illustration, never evidence. The ledger
# check, BD-0320's exit evaluator and plan-check skip _template/. The key
# `inventory` is illustrative; BD-0293 declares GATE-HARN-1's real keys (CV-9).
example = true

gate = "GATE-HARN-1"
spec = "sha256:3f1c9a0e7b2d4c6e8a1f3b5d7c9e0a2b4d6f8a1c3e5b7d9f0a2c4e6b8d0f1a3c"
check = "inventory"
kind = "Integrity"
commit = "889398bd7a1f4c2e9b6d3a8f5c0e7b4d1a9f6c3e"
inputs = ["sha256:9a8b7c6d5e4f30211203f4e5d6c7b8a9f0e1d2c3b4a5968778695a4b3c2d1e0f"]
measured_by = "BD-0047 CI"
date = "2026-12-07"
verdict = "Pass"

filer = "BD-0293"
reviewer = "orchestrator FoggySpring"
owner_row = "§39.12 GATE-HARN-1"
evidence_links = [
  "docs/delivery/receipts/BD-0047/2026-12-07-harness_inventory.json",
  "docs/delivery/receipts/BD-0047/2026-12-07-lane_reports.json",
]

[scope]
Profile = "core/reference"
Lane = "aarch64-apple-darwin, x86_64-unknown-linux-gnu"

[execution]
tool = "cargo xtask harness-inventory (BD-0047 CI run)"
config = "ci/harness.toml"
fixture = "none"
result = "exit 0 on both lanes"
runner = "e2e/lib/runner.sh"
run_id = "20261207T120000Z-4242"

[evidence]
path = "docs/delivery/receipts/BD-0047/2026-12-07-harness_inventory.json"
sha256 = "sha256:5e4d3c2b1a0f9e8d7c6b5a4938271605f4e3d2c1b0a99887766554433221100f"

[denominator]
unit = "criteria"
count = 214
dependence_unit = "criterion"

[[measured]]
name = "present-subject criteria passing"
value = "214"
interval = ""
threshold = "214"
comparator = "=="

[[measured]]
name = "absent-subject criteria expected red"
value = "37"
interval = ""
threshold = "37"
comparator = "=="

[[measured]]
name = "vacuous passes"
value = "0"
interval = ""
threshold = "0"
comparator = "=="

[host]
host = "ci-mac-1"
scheduled_cores = 8
load_milli = 1250
+++

# GATE-HARN-1 — inventory, 2026-12-07 (worked example)

The CI run of BD-0047 inventoried every M0 and M1 harness criterion on both
lanes: all 214 present-subject criteria passed, the 37 absent-subject
criteria were red as expected, and no criterion passed vacuously. The host
allocation is recorded per MF-4. Evidence: the inventory report and the two
lane reports linked above. Verdict `Pass` against §39.12 GATE-HARN-1.
