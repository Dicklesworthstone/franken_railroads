//! Content-addressed raw store `<root>/store/open/raw/<sha256>` (all Week-0
//! targets are public domain, so Open lane) and its independent second copy.
//!
//! Blobs are published without replacement after their bytes have been synced.
//! Staged files are retained, including interrupted writes. A persistent OS lock
//! serializes writers; no stale-lock deletion or cleanup is required.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

static STAGING_ID: AtomicU64 = AtomicU64::new(0);

/// Path of a blob under an archive root. I/O entry points validate the digest.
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

/// Write `bytes` under `root` by their sha256. Existing bytes are never
/// replaced. Corrupt or nonregular blob objects return `InvalidData`.
pub fn put(root: &Path, bytes: &[u8]) -> io::Result<(String, Put)> {
    let hex = crate::sha256_hex(bytes);
    let (_, raw) = archive_dirs(root, true)?;
    let open = raw.parent().expect("raw directory has a parent");
    let _lock = writer_lock(open)?;
    let path = raw.join(&hex);
    match fs::symlink_metadata(&path) {
        Ok(_) => {
            require_matching_blob(&path, &hex, bytes.len() as u64)?;
            File::open(&path)?.sync_all()?;
            sync_directory(&raw)?;
            return Ok((hex, Put::Deduplicated));
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }

    let staged_dir = open.join("partial");
    directory(&staged_dir, true)?;
    let (staged_path, mut staged) = new_staged_file(&staged_dir, &hex)?;
    staged.write_all(bytes)?;
    staged.flush()?;
    staged.sync_all()?;
    sync_directory(&staged_dir)?;

    // hard_link is an atomic no-replace publication. rename would overwrite a
    // blob that appeared after the initial check. The staged name is retained.
    let outcome = match fs::hard_link(&staged_path, &path) {
        Ok(()) => Put::Written,
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Put::Deduplicated,
        Err(e) => return Err(e),
    };
    require_matching_blob(&path, &hex, bytes.len() as u64)?;
    sync_directory(&raw)?;
    Ok((hex, outcome))
}

/// Re-hash a stored blob; `Ok(true)` when it matches its name. This never
/// creates missing archive directories, locks, or blob files.
pub fn rehash(root: &Path, sha256_hex: &str) -> io::Result<bool> {
    rehash_inner(root, sha256_hex, None)
}

/// Verify both the digest and the manifest's declared byte count.
pub fn rehash_sized(root: &Path, sha256_hex: &str, expected_bytes: u64) -> io::Result<bool> {
    rehash_inner(root, sha256_hex, Some(expected_bytes))
}

/// SHA-256 and length of a regular file, with bounded memory. Symlinks and
/// nonregular files are not accepted as immutable archive evidence.
pub fn sha256_file(path: &Path) -> io::Result<(String, u64)> {
    hash_regular_file(path)
}

/// Allocate a unique, not-yet-created name for a streamed response. The
/// transport must open it with create_new. A retry never reuses a retained
/// partial path, and arbitrary tags cannot introduce path components.
pub fn staging_path(root: &Path, tag: &str) -> io::Result<PathBuf> {
    let (_, raw) = archive_dirs(root, true)?;
    let tag = crate::sha256_hex(tag.as_bytes());
    loop {
        let path = next_staging_path(&raw, &format!(".incoming-{}", &tag[..16]));
        match fs::symlink_metadata(&path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(path),
            Ok(_) => {}
            Err(e) => return Err(e),
        }
    }
}

/// Verify and publish a streamed body without replacing any canonical blob.
/// The source must be in this root's raw directory, as returned by
/// staging_path; it remains present after publication or any failure.
pub fn file_staged(root: &Path, staged: &Path, sha256_hex: &str) -> io::Result<Put> {
    validate_digest(sha256_hex)?;
    let (_, raw) = archive_dirs(root, true)?;
    let parent = staged
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    if fs::canonicalize(parent)? != raw {
        return Err(invalid_path(
            staged,
            "a staged body must belong to this archive's raw directory",
        ));
    }
    let _lock = writer_lock(raw.parent().expect("raw directory has a parent"))?;
    let (observed, bytes) = sha256_file(staged)?;
    if observed != sha256_hex {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "staged {} does not re-hash to {sha256_hex}",
                staged.display()
            ),
        ));
    }
    let mut source = File::open(staged)?;
    source.sync_all()?;
    sync_directory(&raw)?;

    // The caller may still own a writable handle to the source. Publish an
    // independently copied inode so later source writes cannot alter custody.
    let partial = raw
        .parent()
        .expect("raw directory has a parent")
        .join("partial");
    directory(&partial, true)?;
    let (private_path, mut private) = new_staged_file(&partial, sha256_hex)?;
    io::copy(&mut source, &mut private)?;
    private.flush()?;
    private.sync_all()?;
    sync_directory(&partial)?;
    // Re-hash the copied bytes before publication: the source may have changed
    // between its first verification and this copy.
    require_matching_blob(&private_path, sha256_hex, bytes)?;
    publish_staged(&raw, &private_path, sha256_hex, bytes)
}

/// Copy a canonical blob to another archive using bounded memory. Both a
/// preexisting destination and the bytes read from the source must re-hash.
/// Source and interrupted destination files are retained unchanged.
pub fn copy_blob(from_root: &Path, to_root: &Path, sha256_hex: &str) -> io::Result<()> {
    validate_digest(sha256_hex)?;
    let (_, from_raw) = archive_dirs(from_root, false)?;
    let source = from_raw.join(sha256_hex);
    regular_metadata(&source, io::ErrorKind::InvalidData)?;
    let mut source_file = File::open(&source)?;
    let (_, raw) = archive_dirs(to_root, true)?;
    let open = raw.parent().expect("raw directory has a parent");
    // Hold only the destination lock: simultaneous A->B and B->A copies must
    // not deadlock by holding a source read lock while waiting on a writer.
    let _lock = writer_lock(open)?;
    let destination = raw.join(sha256_hex);
    match fs::symlink_metadata(&destination) {
        Ok(_) => {
            let (source_hash, bytes) = sha256_file(&source)?;
            if source_hash != sha256_hex {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "source blob does not re-hash to its name",
                ));
            }
            require_matching_blob(&destination, sha256_hex, bytes)?;
            File::open(&destination)?.sync_all()?;
            sync_directory(&raw)?;
            return Ok(());
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    let partial = open.join("partial");
    directory(&partial, true)?;
    let (staged_path, mut staged) = new_staged_file(&partial, sha256_hex)?;
    let mut hasher = Sha256::new();
    let mut bytes = 0u64;
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let count = source_file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        staged.write_all(&buffer[..count])?;
        hasher.update(&buffer[..count]);
        bytes = bytes.checked_add(count as u64).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "blob byte count overflow")
        })?;
    }
    staged.flush()?;
    staged.sync_all()?;
    sync_directory(&partial)?;
    if format!("{:x}", hasher.finalize()) != sha256_hex {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "source blob {} does not re-hash to its name; copied bytes retained at {}",
                source.display(),
                staged_path.display()
            ),
        ));
    }
    publish_staged(&raw, &staged_path, sha256_hex, bytes)?;
    Ok(())
}

fn publish_staged(raw: &Path, staged: &Path, hex: &str, bytes: u64) -> io::Result<Put> {
    let path = raw.join(hex);
    let result = match fs::hard_link(staged, &path) {
        Ok(()) => Put::Written,
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Put::Deduplicated,
        Err(e) => return Err(e),
    };
    require_matching_blob(&path, hex, bytes)?;
    File::open(&path)?.sync_all()?;
    sync_directory(raw)?;
    Ok(result)
}

fn rehash_inner(root: &Path, hex: &str, expected_bytes: Option<u64>) -> io::Result<bool> {
    validate_digest(hex)?;
    let (_, raw) = archive_dirs(root, false)?;
    let _lock = reader_lock(raw.parent().expect("raw directory has a parent"))?;
    let (actual, bytes) = hash_regular_file(&raw.join(hex))?;
    Ok(actual == hex && expected_bytes.is_none_or(|expected| bytes == expected))
}

/// Prepare archive roots and require genuinely independent backing devices.
/// Merely using different directories on the same volume is not a second copy.
pub fn distinct_roots(a: &Path, b: &Path) -> io::Result<bool> {
    let a = archive_dirs(a, true)?;
    let b = archive_dirs(b, true)?;
    distinct_prepared_roots(&a, &b)
}

/// Read-only counterpart to `distinct_roots`, for archive verification.
/// A missing second copy is an error, never a newly created empty directory.
pub fn verify_distinct_roots(a: &Path, b: &Path) -> io::Result<bool> {
    let a = archive_dirs(a, false)?;
    let b = archive_dirs(b, false)?;
    distinct_prepared_roots(&a, &b)
}

fn distinct_prepared_roots(a: &(PathBuf, PathBuf), b: &(PathBuf, PathBuf)) -> io::Result<bool> {
    if a.0.starts_with(&b.0)
        || b.0.starts_with(&a.0)
        || a.1.starts_with(&b.1)
        || b.1.starts_with(&a.1)
    {
        return Ok(false);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Ok(fs::metadata(&a.1)?.dev() != fs::metadata(&b.1)?.dev())
    }
    #[cfg(not(unix))]
    {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "independent archive devices cannot be verified on this platform",
        ))
    }
}

/// Resolve the caller's root once, then reject redirects in store components.
fn archive_dirs(root: &Path, create: bool) -> io::Result<(PathBuf, PathBuf)> {
    if create && !root.exists() {
        fs::create_dir_all(root)?;
        if let Some(parent) = root.parent().filter(|p| !p.as_os_str().is_empty()) {
            sync_directory(parent)?;
        }
    }
    let root = fs::canonicalize(root)?;
    directory(&root, false)?;
    let mut raw = root.clone();
    for name in ["store", "open", "raw"] {
        raw.push(name);
        directory(&raw, create)?;
    }
    if fs::canonicalize(&raw)? != raw {
        return Err(invalid_path(
            &raw,
            "store directory resolves outside its root",
        ));
    }
    Ok((root, raw))
}

fn directory(path: &Path, create: bool) -> io::Result<()> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(e) if create && e.kind() == io::ErrorKind::NotFound => {
            match fs::create_dir(path) {
                Ok(()) => {
                    if let Some(parent) = path.parent() {
                        sync_directory(parent)?;
                    }
                }
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
                Err(e) => return Err(e),
            }
            fs::symlink_metadata(path)?
        }
        Err(e) => return Err(e),
    };
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return Err(invalid_path(
            path,
            "archive component is not a plain directory",
        ));
    }
    Ok(())
}

fn validate_digest(hex: &str) -> io::Result<()> {
    if hex.len() != 64
        || !hex
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "blob digest must be exactly 64 lowercase hexadecimal characters",
        ));
    }
    Ok(())
}

fn writer_lock(open: &Path) -> io::Result<File> {
    let path = open.join("writer.lock");
    let file = match OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&path)
    {
        Ok(file) => {
            file.sync_all()?;
            sync_directory(open)?;
            file
        }
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            regular_metadata(&path, io::ErrorKind::InvalidInput)?;
            OpenOptions::new().read(true).write(true).open(&path)?
        }
        Err(e) => return Err(e),
    };
    regular_metadata(&path, io::ErrorKind::InvalidInput)?;
    file.lock()?;
    Ok(file)
}

fn reader_lock(open: &Path) -> io::Result<Option<File>> {
    let path = open.join("writer.lock");
    match regular_metadata(&path, io::ErrorKind::InvalidInput) {
        Ok(()) => {
            let file = File::open(path)?;
            file.lock_shared()?;
            Ok(Some(file))
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

fn regular_metadata(path: &Path, kind: io::ErrorKind) -> io::Result<()> {
    let meta = fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() || !meta.is_file() {
        return Err(io::Error::new(
            kind,
            format!("{} is not a regular, non-symlink file", path.display()),
        ));
    }
    Ok(())
}

fn require_matching_blob(path: &Path, expected: &str, expected_bytes: u64) -> io::Result<()> {
    let (actual, bytes) = hash_regular_file(path)?;
    if actual != expected || bytes != expected_bytes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "blob {} does not match its digest and byte count",
                path.display()
            ),
        ));
    }
    Ok(())
}

fn hash_regular_file(path: &Path) -> io::Result<(String, u64)> {
    regular_metadata(path, io::ErrorKind::InvalidData)?;
    let mut file = File::open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("blob {} is not a regular file", path.display()),
        ));
    }
    let mut sha = Sha256::new();
    let mut bytes = 0u64;
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        sha.update(&buffer[..n]);
        bytes = bytes.checked_add(n as u64).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "blob byte count overflow")
        })?;
    }
    Ok((format!("{:x}", sha.finalize()), bytes))
}

fn new_staged_file(directory: &Path, hex: &str) -> io::Result<(PathBuf, File)> {
    loop {
        let path = next_staging_path(directory, hex);
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => return Ok((path, file)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
}

fn next_staging_path(directory: &Path, prefix: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let sequence = STAGING_ID.fetch_add(1, Ordering::Relaxed);
    directory.join(format!(
        "{prefix}-{stamp}-{}-{sequence}",
        std::process::id()
    ))
}

fn sync_directory(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        File::open(path)?.sync_all()
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        Ok(())
    }
}

fn invalid_path(path: &Path, reason: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        format!("{}: {reason}", path.display()),
    )
}
