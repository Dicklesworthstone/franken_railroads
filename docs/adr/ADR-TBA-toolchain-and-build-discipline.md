# ADR-TBA: Toolchain and build discipline

- **Status:** accepted (BD-0001, 2026-11-29). It takes a number when it is filed (CV-2).

## Decision

1. **One stable toolchain.** `rust-toolchain.toml` pins one stable channel, `1.100.0`, with the `rustfmt` and `clippy` components and both reference targets: `x86_64-unknown-linux-gnu` and `aarch64-apple-darwin`.
2. **Edition 2024**, with `rust-version = "1.100"`, set in `[workspace.package]`.
3. **`unsafe_code = "forbid"`** is the default in `[workspace.lints.rust]`. A crate that needs an exception declares it in its own manifest, and the exception is reviewed.
4. **`Cargo.lock` is committed and is a build input** (§35.3). Checks run with `--locked`.
5. **Cargo runs through `rch`.** That includes Cargo invoked from scripts and nested shells; the shim at `~/.rch/shims/cargo` admits every invocation. Large scratch goes under `$BUILD_SSD`, and source worktrees stay under `~/projects`. Nothing is deleted without the owner's exact authorization.

## Why stable

The plan names no `frr` toolchain. This choice is a HYPOTHESIS, resolved by the first admitted lock (OPEN-SUITE-1 and OPEN-SUITE-2).

The substrate pins examined:
- **franken_accounting** pins `nightly-2026-08-31`. It runs as a subprocess and never enters the `frr` Cargo graph (§23.5), so its pin does not bind us.
- **frankensim's** upstream pin is `nightly-2026-07-06`. There is no Cargo edge to frankensim before GATE-FSIM-RECONV (KILL-KERN-FSDEP).
- **asupersync 0.7.0** pins `nightly-2026-08-31` but uses no `#![feature]` gates (source inspection, 2026-11-29). Stable can therefore build it.

**Revisit trigger.** If an admitted dependency needs a nightly feature, this ADR is superseded by a new one. It is never edited in place.
