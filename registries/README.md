# registries/

Machine-readable registries, one TOML file per registry.

## Contract

- One file per registry. Each file lands with the bead that owns it:
  - **W0:** `archive/week0_inventory.toml` (BD-0007.1) and `gate_keys/<GATE-ID>.toml` (BD-0005.1).
  - **M0, landed:** `topology.toml` (member edges admitted, supported build roots) and `closure_rules.toml` (the §35.2 layer table and bans as data), both read by `cargo xtask check-deps` (BD-0002).
  - **M0:** `lifts.toml`, `refusals.toml`, `verbs.toml`, `obligations.toml`, `entity_kinds.toml`, `clock_witnesses.toml`, `determinism.toml`, `regions.toml`, `loc_caps.toml`, and the rest that BD-0001 names.
- `cargo xtask registry-check registries` accepts a file only after its schema is registered in `_schemas.toml` (BD-0003.3); an unregistered file fails `registry/schema`. `lifts.toml` (no rows yet) is read by `cargo xtask check-lifts`.
