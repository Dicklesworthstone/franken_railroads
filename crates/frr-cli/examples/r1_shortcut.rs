//! BD-0290.3. Only the planted run links this host for the displayed-total comparison.
use std::process::ExitCode;

fn main() -> ExitCode {
    let argv = std::env::args().skip(1).collect::<Vec<_>>();
    let ctx = frr_cli::Context::from_process();
    let reply = frr_cli::r1::run_shortcut(&argv, &ctx, &ctx.cwd);
    ExitCode::from(reply.deliver())
}
