# BD-0061 frankensim firewall fixtures

Planted inputs for `xtask/tests/fsim_firewall.rs` and `e2e/m0_fsim_firewall.sh`:

- `stubs/`: path crates standing in for frankensim crates (`fs-ports`, `fs-system`, `fs-material`), a crate
  committed into a scratch git repository named `frankensim` under a non-`fs-` name (`rail-mats`), and an allowed
  crate that pulls `fs-material` through an optional feature (`allowed-lib`). They are copied beside a scratch copy
  of `xtask/fixtures/check-deps/clean` (outside its workspace), never built here.
- `gates/`: planted GATE-FSIM-RECONV records (`fail`, `pass`, and a `pass` superseded by a later `Fail`) for the
  lift rule of `fsim-dep-ban`.
- `plants/`: a lifted-file import of a frankensim crate (`lifts/lift-no-fsim-use`) and a build script that runs
  `matdb-pack` (`lifts/no-runtime-validator`).

None of these is a real frankensim crate or a real gate filing.
