//! Content-addressed raw store `<root>/store/open/raw/<sha256>` (all Week-0
//! targets are public domain, so Open lane) and its independent second copy.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Path of a blob under an archive root.
pub fn blob_path(root: &Path, sha256_hex: &str) -> PathBuf {
    root.join("store/open/raw").join(sha256_hex)
}

/// Outcome of writing one blob.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Put {
    Written,
    /// The blob already existed and re-hashed to its name.
    Deduplicated,
}

/// Write `bytes` under `root` by their sha256. An existing blob is re-hashed
/// and kept (never overwritten); one that does not re-hash is an error.
pub fn put(root: &Path, bytes: &[u8]) -> std::io::Result<(String, Put)> {
    let hex = crate::sha256_hex(bytes);
    let path = blob_path(root, &hex);
    if path.exists() {
        let existing = fs::read(&path)?;
        if crate::sha256_hex(&existing) != hex {
            return Err(std::io::Error::other(format!(
                "blob {} exists but does not re-hash to its name",
                path.display()
            )));
        }
        return Ok((hex, Put::Deduplicated));
    }
    fs::create_dir_all(path.parent().expect("blob paths have a parent"))?;
    let tmp = path.with_extension(format!("partial-{}", std::process::id()));
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    fs::rename(&tmp, &path)?;
    Ok((hex, Put::Written))
}

/// Re-hash a stored blob; `Ok(true)` when it matches its name.
pub fn rehash(root: &Path, sha256_hex: &str) -> std::io::Result<bool> {
    Ok(crate::sha256_hex(&fs::read(blob_path(root, sha256_hex))?) == sha256_hex)
}

/// Two archive roots are independent when neither contains the other.
pub fn distinct_roots(a: &Path, b: &Path) -> std::io::Result<bool> {
    fs::create_dir_all(a)?;
    fs::create_dir_all(b)?;
    let (a, b) = (fs::canonicalize(a)?, fs::canonicalize(b)?);
    Ok(!a.starts_with(&b) && !b.starts_with(&a))
}
