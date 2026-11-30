//! Gate-ledger mode of `registry-check` (`cargo xtask registry-check docs/delivery`).
//!
//! BD-0001 only routes this mode. BD-0005.1 implements the ledger check here at
//! W0 (so BD-0011 and BD-0293 can check their records); until then the mode
//! refuses with the canonical not-yet-implemented exit.

use std::process::ExitCode;

/// Check the gate ledger rooted at `root`.
pub fn check(root: &str, _rest: &[String]) -> ExitCode {
    crate::not_implemented(&format!("registry-check {root} (ledger mode)"), "BD-0005.1")
}
