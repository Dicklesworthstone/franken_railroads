# lifts/

Upstream candidate consumption inventory and external tool-run receipts owned by WP-13 (`BD-0060`, plan §19.7).

## Contract

- `lifts/manifest.toml` is the full upstream candidate inventory across the closed consumption posture set `{Lift, Pattern, Oracle, Tool, Bridge, Defer}` (§19.7).
- `registries/lifts.toml` (`BD-0003.3`) is the active lifted-file ledger for code that has actually been copied into `crates/` with `// frr-lift:` headers and on-disk SHA-256 checks.
- Every `Lift` candidate in `lifts/manifest.toml` with `status = "landed"` must name its `registry_lift_id` in `registries/lifts.toml`, and `cargo xtask check-lifts` verifies that both files agree on revision, source path, upstream digest, and licence.
- `lifts/matdb_tool_run.json` records the verified external `matdb-pack` / `matdb-catalog` run at the pinned upstream revision; its canonical steps-2–5 digest is pinned in `docs/adr/ADR-TBA-frankensim-dependency-verdict.md`.
