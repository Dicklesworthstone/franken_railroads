# PO-SUITE-1 potency fixture workspace (BD-0006; plan §35.2, §35.4)

Each subdirectory is a self-contained Cargo workspace (carrying its own
`[workspace]` table and local path crates only, offline, no network) plus
`topology.toml` and `closure_rules.toml`, or a `variant.toml` receipt-replay
configuration:

- `clean`: baseline control — every production root is eligible and passes.
- `transitive-runtime-in-pure` (case 1): `fx-claim` (pure) -> `fx-helper` -> `asupersync` (`asup/count`).
- `feature-resolved-runtime` (case 2): `fx-combined` co-selects `fx-claim` and `fx-rt-user` enabling `fx-helper/rt` (`asup/count` via `unit_evidence`).
- `host-only-not-counted` (case 3): `fx-claim` uses `fx-helper/rt` -> `asupersync` only in `[build-dependencies]` (passes).
- `foreign-source-same-version` (case 4): `fx-cli` links two local path copies of `asupersync` 0.7.0 (`source/identity` and `asup/count`).
- `open-to-sharealike` (case 5): Open-lane `fx-cli` -> `fx-net-sa` (`ban/open-sharealike`).
- `inbound-release` (case 6): `fx-cli` -> `fx-release` (`ban/release-inbound`).
- `test-root-receipt` (case 7): test-root receipt offered for case 1's production root (`units/test-root-for-production`).
- `incomplete-evidence` (case 8): production-root receipt with one compilation unit removed (`units/incomplete-evidence`).
