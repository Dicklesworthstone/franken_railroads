+++
gate = "GATE-HARN-1"
spec = "sha256:9a8dd5fa58bf15555fb3941348a3536bad475a8ade42b6931612cad535381ed7"
check = "week1-harness"
kind = "Integrity"
commit = "12958ff11020d1b09ecf1b7931c1432d3ab2732d"
inputs = [
  "sha256:a6cc2e837eec44af67bd8218bb2a4977dfc5b2df0ec8df2febf508374b6666c0",
  "sha256:6ac496984e2e968aff3ce1502c541d4d2c9175f81d31a4cbe798f9396cfa62a1",
  "sha256:be29e78c06d1fb59e76f3ee4a11079e17040765230c6ec6992ed04045171749e",
]
measured_by = "BD-0047 CI (workflow_dispatch run 46879453717; verified by FoggySpring)"
date = "2026-12-02"
verdict = "Pass"

filer = "BD-0293"
reviewer = "FoggySpring"
owner_row = "§39.12 GATE-HARN-1"
evidence_links = [
  "docs/delivery/receipts/BD-0047/2026-12-02-integrity_lane.json",
  "docs/delivery/receipts/BD-0047.1/2026-12-02-criteria_inventory.json",
  "docs/delivery/receipts/BD-0047.2/2026-12-02-obligations.json",
  "docs/delivery/receipts/BD-0047.3/2026-12-02-permanent_fixtures.json",
  "docs/delivery/receipts/BD-0047.4/2026-12-02-week1_checker.json",
  "crates/frr-harness/data/criteria.toml",
  "registries/obligations.toml",
  "fixtures/permanent/MANIFEST.toml",
  "sha256:5eb5027a0732452872f848d5d9196d8547f5f849fcc76203731e59b1970ca1d4",
]
supersedes = ""

[scope]
Profile = "core/reference"
Lane = "lane-x86_64-linux (ubuntu-24.04), lane-aarch64-macos (macos-15)"
Support = "M0 workspace (week-one acceptance inventory: §43.5, §43.6, standing GATE-EPI-7)"

[execution]
tool = "BD-0047 CI (.github/workflows/lanes.yml: lane-x86_64-linux, lane-aarch64-macos)"
config = ".github/workflows/lanes.yml"
fixture = "crates/frr-harness/data/criteria.toml"
result = "exit 0 on both reference ISA lanes (integrity_lane_green = true, defect_count = 0)"
run_id = "46879453717"
lanes = ["lane-x86_64-linux", "lane-aarch64-macos"]

[evidence]
path = "docs/delivery/receipts/BD-0047/2026-12-02-integrity_lane.json"
sha256 = "sha256:5eb5027a0732452872f848d5d9196d8547f5f849fcc76203731e59b1970ca1d4"
x86_64_linux_artifact = "ci-artifact:46879453717/lane-x86_64-linux-week1-report/week1_report.json"
x86_64_linux_sha256 = "sha256:d336b14921d16b1b949b10f18c0aaaaae7597c6e3fdc4716724026c6e5f66110"
aarch64_macos_artifact = "ci-artifact:46879453717/lane-aarch64-macos-week1-report/week1_report.json"
aarch64_macos_sha256 = "sha256:b65779f22805f28c8599eecc7f200f3e589ac41d4637f32a47d0352aef5443d2"

[denominator]
unit = "criteria"
count = 73
dependence_unit = "criterion"

[[measured]]
name = "GenuinePass"
value = "1"
interval = ""
threshold = ">= 1"
comparator = ">="

[[measured]]
name = "ExpectedRed"
value = "72"
interval = ""
threshold = "72"
comparator = "=="

[[measured]]
name = "Defect"
value = "0"
interval = ""
threshold = "0"
comparator = "=="
+++

# GATE-HARN-1 — week1-harness, 2026-12-02

Filed by `BD-0293` on `2026-12-02` (on or before the `2026-12-07` end-of-week-1 M0 cutoff) from BD-0047's two-lane CI run `46879453717` at harness commit `12958ff11020d1b09ecf1b7931c1432d3ab2732d`. Both reference ISA lanes (`lane-x86_64-linux` and `lane-aarch64-macos`) passed with identical case counts (`denominator = 73`, `GenuinePass = 1`, `ExpectedRed = 72`, `Defect = 0`, `integrity_lane_green = true`, `runner = null`) and 20/20 registered mutants killed. The verdict `Pass` is computed by `frr_harness::harn1::evaluate_harn1`.

## Owner-row condition evidence map (§39.12 GATE-HARN-1)

Prose is never evidence; each condition points to its entry in `evidence_links`:

1. **§39.9 criterion inventory complete** — `crates/frr-harness/data/criteria.toml` and `docs/delivery/receipts/BD-0047.1/2026-12-02-criteria_inventory.json`: all 73 criteria inventoried (11 M0 exit gates, 3 M0 demos, 55 M1 exit gates, 3 M1 demos, 1 standing `GATE-EPI-7` claim-lint case) with 72 registered expected-red markers and 0 unused markers.
2. **Present-subject assertions execute** — `docs/delivery/receipts/BD-0047.4/2026-12-02-week1_checker.json` and `docs/delivery/receipts/BD-0047/2026-12-02-integrity_lane.json`: present-subject case `M0.exit.GATE-HARN-1` (`harness_week1_integrity`) executed real assertions (`GenuinePass = 1`, `assertions_executed >= 1`).
3. **Absent subjects return their registered missing-capability failures** — `docs/delivery/receipts/BD-0047.4/2026-12-02-week1_checker.json` and `docs/delivery/receipts/BD-0047/2026-12-02-integrity_lane.json`: all 72 absent subjects matched their registered marker's exact `ExpectedFailure` (`ExpectedRed = 72`, `criterion_lane_red_for_expected_only = true`).
4. **PO registry passes integrity checks** — `registries/obligations.toml` and `docs/delivery/receipts/BD-0047.2/2026-12-02-obligations.json`: obligation registry loaded, validated against the plan, and confirmed all live POs remain `pending`.
5. **Permanent fixtures pass integrity checks** — `fixtures/permanent/MANIFEST.toml` and `docs/delivery/receipts/BD-0047.3/2026-12-02-permanent_fixtures.json`: permanent fixtures verified cleanly against their manifest digests.
6. **Implemented checker passes integrity checks** — `docs/delivery/receipts/BD-0047.4/2026-12-02-week1_checker.json` and `docs/delivery/receipts/BD-0047/2026-12-02-integrity_lane.json`: `tools/plan-check` and week-one checker integrity checks green on both `lane-x86_64-linux` (`sha256:d336b14921d16b1b949b10f18c0aaaaae7597c6e3fdc4716724026c6e5f66110`) and `lane-aarch64-macos` (`sha256:b65779f22805f28c8599eecc7f200f3e589ac41d4637f32a47d0352aef5443d2`).
7. **Claim-lint case registered under its BD-0021 marker** — `crates/frr-harness/data/criteria.toml` and `docs/delivery/receipts/BD-0047.1/2026-12-02-criteria_inventory.json`: `M0.standing.GATE-EPI-7` is registered under `MKR-BD-0021-CLAIM-LINT` (`retire_with = "BD-0021"`).
8. **Zero vacuous passes** — `docs/delivery/receipts/BD-0047/2026-12-02-integrity_lane.json` (`sha256:5eb5027a0732452872f848d5d9196d8547f5f849fcc76203731e59b1970ca1d4`): `Defect = 0` across both reference ISA lanes (zero vacuous passes, zero skipped assertions, zero wrong failures under markers, zero unexpected failures).
