//! `frr`: gather the process context, run under the top-level handler, write stdout and stderr,
//! exit with the envelope's code. Nothing here can exit 1: argv is read lossily (no UTF-8 panic
//! before the guard) and write errors (a closed pipe) are ignored.

use std::io::Write;

use frr_runtime::clock::MonotonicDeadlineClock;

fn main() {
    let clock = MonotonicDeadlineClock::system();
    let started = clock.mark();
    std::panic::set_hook(Box::new(|info| eprintln!("frr: panic: {info}")));
    let argv: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let ctx = frr_cli::Context::from_process();
    let out = frr_cli::run_guarded(&argv, &ctx);
    let mut stdout = std::io::stdout().lock();
    let _ = stdout.write_all(out.stdout.as_bytes());
    let _ = stdout.flush();
    let mut stderr = std::io::stderr().lock();
    let _ = stderr.write_all(out.stderr.as_bytes());
    let _ = writeln!(
        stderr,
        "frr: exit {} after {} ms",
        out.exit,
        clock.elapsed_since(started).as_millis()
    );
    std::process::exit(i32::from(out.exit));
}
