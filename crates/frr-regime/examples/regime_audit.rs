//! Write synthetic ID-41 inputs only. The Cab under test produces the receipts.
#[path = "../tests/support/audit.rs"]
pub mod support;

use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
use support::Fixture;

fn write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    fs::File::create_new(path)?.write_all(bytes)
}

fn main() -> io::Result<()> {
    let mut args = env::args_os().skip(1);
    let dir = PathBuf::from(args.next().expect("regime_audit <new-dir>"));
    assert!(args.next().is_none(), "regime_audit <new-dir>");
    fs::create_dir(&dir)?;
    for (name, fixture) in [
        ("planted", Fixture::planted()),
        ("clean", Fixture::clean()),
        ("stay", Fixture::stay()),
    ] {
        let root = dir.join(name);
        let blobs = root.join("blobs");
        fs::create_dir(&root)?;
        fs::create_dir(&blobs)?;
        for (digest, bytes) in fixture.bytes {
            write(&blobs.join(digest.to_string()), &bytes)?;
        }
        write(
            &root.join("audit.json"),
            &serde_json::to_vec_pretty(&fixture.input)?,
        )?;
    }
    Ok(())
}
