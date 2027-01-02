//! The worker can supply a TMPDIR longer than sockaddr_un.sun_path.
//! Keep the complete socket name under 104 bytes (including its NUL)
//! on both test hosts. A fresh root also isolates reused worker PIDs.
use frr_daemon::socket::{DIR_MODE, SOCKET_NAME};
use std::{
    fs,
    io::ErrorKind,
    os::unix::fs::DirBuilderExt,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU32, Ordering},
};

pub fn scratch(name: &str) -> PathBuf {
    scratch_in(&std::env::temp_dir(), name)
}

pub(super) fn scratch_in(base: &Path, name: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    loop {
        let n = N.fetch_add(1, Ordering::Relaxed);
        let part = format!("frrd-{}-{n}-{name}", std::process::id());
        let mut dir = base.join(&part);
        // Reserve the longest runtime component used by either suite.
        if dir.join("run-x").join(SOCKET_NAME).as_os_str().len() >= 104 {
            dir = Path::new("/tmp").join(&part);
        }
        assert!(dir.join("run-x").join(SOCKET_NAME).as_os_str().len() < 104);
        match fs::DirBuilder::new().mode(DIR_MODE).create(&dir) {
            Ok(()) => return dir,
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => panic!("creating socket test root {}: {e}", dir.display()),
        }
    }
}
