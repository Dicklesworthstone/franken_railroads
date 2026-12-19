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
    let mut stdout = std::io::stdout().lock();
    let sent = stdout
        .write_all(out.stdout.as_bytes())
        .and_then(|_| stdout.flush());
    let mut stderr = std::io::stderr().lock();
    let _ = stderr.write_all(out.stderr.as_bytes());
    let exit = match sent {
        Ok(()) => out.exit,
        Err(error) => {
            let registered = frr_core::refusal::RefusalCode::from_registered(613)
                .and_then(frr_core::refusal::row)
                .and_then(frr_cli::refusal_exit);
            if let Some(exit) = registered {
                let _ = writeln!(
                    stderr,
                    "frr: RC-613: could not deliver reply on stdout: {error}"
                );
                exit
            } else {
                let _ = writeln!(
                    stderr,
                    "frr: RC-543: missing transport exit. Please file a bug report."
                );
                8
            }
        }
    };
    let _ = writeln!(
        stderr,
        "frr: exit {} after {} ms",
        exit,
        clock.elapsed_since(started).as_millis()
    );
    exit
}
