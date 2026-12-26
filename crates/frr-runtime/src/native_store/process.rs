#![cfg(test)]
//! SIGKILL only the writer launched for this seed. File creation is the
//! handshake. Stdin EOF also releases a child that outlives its parent.
use std::{
    env,
    fs::File,
    os::unix::process::ExitStatusExt,
    path::{Path, PathBuf},
    process::{self, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

pub(crate) fn child_context() -> Option<(PathBuf, u64)> {
    let root = env::var_os("FRR_STORE_WRITER_DIR")?;
    let seed = env::var("FRR_STORE_WRITER_SEED").unwrap().parse().unwrap();
    Some((PathBuf::from(root), seed))
}

fn ready(root: &Path, cut: &str, seed: u64, pid: u32) -> PathBuf {
    root.join(format!("barrier-{cut}-{seed}-{pid}"))
}

pub(crate) fn barrier(root: &Path, cut: &str, seed: u64) -> ! {
    File::create_new(ready(root, cut, seed, process::id())).unwrap();
    let mut line = String::new();
    let _ = std::io::stdin().read_line(&mut line);
    panic!("parent disappeared before SIGKILL at {cut}");
}

pub(crate) fn kill_writer(root: &Path, cut: &str, seed: u64, name: &str) -> (u32, i32) {
    // libtest prints a second run header even when the writer stops at
    // the barrier. Keep its transcript next to the seed and leave stderr
    // attached. Only the parent may report completed cases to the verifier.
    let transcript = root.join(format!("writer-{cut}-{seed}.stdout"));
    let mut child = Command::new(env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture", "--test-threads=1"])
        .env("FRR_STORE_WRITER_DIR", root)
        .env("FRR_STORE_WRITER_SEED", seed.to_string())
        .env_remove("FRR_RT2_OUTPUT")
        .stdin(Stdio::piped())
        .stdout(File::create_new(&transcript).expect("fresh writer transcript"))
        .spawn()
        .expect("launch writer child");
    let pid = child.id();
    let marker = ready(root, cut, seed, pid);
    let started = Instant::now();
    let reached = loop {
        if let Some(status) = child.try_wait().unwrap() {
            panic!("writer pid={pid} exited {status} before cut {cut:?}, seed={seed}");
        }
        if marker.is_file() {
            break true;
        }
        if started.elapsed() > Duration::from_secs(30) {
            break false;
        }
        thread::sleep(Duration::from_millis(2));
    };
    child.kill().expect("kill owned writer");
    let status = child.wait().expect("reap owned writer");
    assert!(reached, "writer pid={pid} timed out before {cut:?}");
    let signal = status.signal().expect("writer exited without a signal");
    assert_eq!(signal, 9, "expected SIGKILL of pid={pid}");
    let log = std::fs::read_to_string(&transcript).expect("writer test stream");
    assert!(
        log.lines().any(|line| line == "running 1 test"),
        "pid={pid} {name} did not isolate the child run in {transcript:?}"
    );
    (pid, signal)
}
