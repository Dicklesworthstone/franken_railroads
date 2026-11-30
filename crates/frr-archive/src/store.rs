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

/// Re-hash a stored blob, streaming; `Ok(true)` when it matches its name.
pub fn rehash(root: &Path, sha256_hex: &str) -> std::io::Result<bool> {
    Ok(sha256_file(&blob_path(root, sha256_hex))?.0 == sha256_hex)
}

/// sha256 (hex) and length of a file, read in 1 MiB chunks.
pub fn sha256_file(path: &Path) -> std::io::Result<(String, u64)> {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let mut f = fs::File::open(path)?;
    let (mut h, mut n, mut buf) = (Sha256::new(), 0u64, vec![0u8; 1 << 20]);
    loop {
        let k = f.read(&mut buf)?;
        if k == 0 {
            break;
        }
        h.update(&buf[..k]);
        n += k as u64;
    }
    Ok((h.finalize().iter().map(|b| format!("{b:02x}")).collect(), n))
}

/// Where a streamed body is written before it is known by its hash: the
/// raw directory itself, so the final step is a same-directory rename.
pub fn staging_path(root: &Path, tag: &str) -> std::io::Result<PathBuf> {
    let dir = root.join("store/open/raw");
    fs::create_dir_all(&dir)?;
    Ok(dir.join(format!(".incoming-{}-{tag}", std::process::id())))
}

/// File a staged blob under its sha256 after re-hashing it on disk. An
/// existing blob with that name must re-hash too; the staged file (the
/// same bytes) then replaces it by rename, so no copy is left behind and
/// no differing bytes are ever overwritten.
pub fn file_staged(root: &Path, staged: &Path, sha256_hex: &str) -> std::io::Result<Put> {
    if sha256_file(staged)?.0 != sha256_hex {
        return Err(std::io::Error::other(format!(
            "staged {} does not re-hash to {sha256_hex}",
            staged.display()
        )));
    }
    let path = blob_path(root, sha256_hex);
    let put = if path.exists() {
        if !rehash(root, sha256_hex)? {
            return Err(std::io::Error::other(format!(
                "blob {} exists but does not re-hash to its name",
                path.display()
            )));
        }
        Put::Deduplicated
    } else {
        Put::Written
    };
    fs::rename(staged, &path)?;
    Ok(put)
}

/// Copy a stored blob into another root by streaming, keeping an existing
/// copy that re-hashes; the copy is re-hashed by the caller.
pub fn copy_blob(from_root: &Path, to_root: &Path, sha256_hex: &str) -> std::io::Result<()> {
    let to = blob_path(to_root, sha256_hex);
    if to.exists() {
        return Ok(());
    }
    fs::create_dir_all(to.parent().expect("blob paths have a parent"))?;
    let tmp = to.with_extension(format!("partial-{}", std::process::id()));
    fs::copy(blob_path(from_root, sha256_hex), &tmp)?;
    fs::File::open(&tmp)?.sync_all()?;
    fs::rename(&tmp, &to)
}

/// Two archive roots are independent when neither contains the other.
pub fn distinct_roots(a: &Path, b: &Path) -> std::io::Result<bool> {
    fs::create_dir_all(a)?;
    fs::create_dir_all(b)?;
    let (a, b) = (fs::canonicalize(a)?, fs::canonicalize(b)?);
    Ok(!a.starts_with(&b) && !b.starts_with(&a))
}

#[cfg(test)]
mod staged_tests {
    use super::*;

    /// A staged body is filed under its hash after a re-hash on disk; a
    /// staged file whose bytes do not match the hash is refused and left in
    /// place; a second identical staging dedups and leaves no copy behind.
    #[test]
    fn staged_blob_filed_by_hash() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!(
            "../../target/unit-scratch/staged-{}",
            std::process::id()
        ));
        let body = b"streamed body";
        let hex = crate::sha256_hex(body);
        let s1 = staging_path(&root, "a").unwrap();
        fs::write(&s1, body).unwrap();
        assert_eq!(file_staged(&root, &s1, &hex).unwrap(), Put::Written);
        assert!(!s1.exists() && rehash(&root, &hex).unwrap());

        let s2 = staging_path(&root, "b").unwrap();
        fs::write(&s2, b"other bytes").unwrap();
        assert!(file_staged(&root, &s2, &hex).is_err());
        assert!(s2.exists(), "a mismatching staged file is not filed");
        assert!(rehash(&root, &hex).unwrap(), "the stored blob is untouched");

        let s3 = staging_path(&root, "c").unwrap();
        fs::write(&s3, body).unwrap();
        assert_eq!(file_staged(&root, &s3, &hex).unwrap(), Put::Deduplicated);
        assert!(!s3.exists());

        let second = root.join("second");
        copy_blob(&root, &second, &hex).unwrap();
        assert!(rehash(&second, &hex).unwrap());
        assert_eq!(
            sha256_file(&blob_path(&second, &hex)).unwrap(),
            (hex, body.len() as u64)
        );
    }
}
