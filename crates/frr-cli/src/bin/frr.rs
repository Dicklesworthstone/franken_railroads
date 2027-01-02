//! `frr`: gather the process context, run under the top-level handler, write stdout and stderr,
//! exit with the envelope's code. A failed reply transport takes precedence
//! over the undelivered result. Do not attempt a second stdout envelope.

use std::io::Write;

use frr_runtime::clock::MonotonicDeadlineClock;

#[cfg(not(feature = "mut-anyhow-main-exit-1"))]
fn main() -> std::process::ExitCode {
    invoke().into()
}

#[cfg(feature = "mut-anyhow-main-exit-1")]
fn main() -> Result<std::process::ExitCode, &'static str> {
    match invoke() {
        2 => {
            eprintln!("MUTANT_ACTIVATED: mut-anyhow-main-exit-1 (generic usage failure)");
            Err("usage error")
        }
        exit => Ok(exit.into()),
    }
}

fn invoke() -> u8 {
    let clock = MonotonicDeadlineClock::system();
    let started = clock.mark();
    std::panic::set_hook(Box::new(|info| {
        let _ = writeln!(std::io::stderr().lock(), "frr: panic: {info}");
    }));
    let argv: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let ctx = frr_cli::Context::from_process();
    let out = frr_cli::run_guarded(&argv, &ctx);
    let exit = out.deliver();
    let mut stderr = std::io::stderr().lock();
    let _ = writeln!(
        stderr,
        "frr: exit {} after {} ms",
        exit,
        clock.elapsed_since(started).as_millis()
    );
    exit
}
