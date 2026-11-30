//! Safe report publication within one explicitly selected output root.
//!
//! Historical reports are immutable exclusive creations. The latest report is
//! replaced by renaming a fully synchronized new file, so a pre-existing hard
//! link is never followed or truncated. Existing symbolic links in owned output
//! paths are refused. Temporary files left by a failed publication are retained.

use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT_REPORT: AtomicU64 = AtomicU64::new(0);
const NAME_ATTEMPTS: usize = 1000;

#[derive(Debug)]
pub enum OutputError {
    UnsafePath { path: PathBuf, reason: String },
    Io { path: PathBuf, source: io::Error },
    Environment(String),
}

impl OutputError {
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::UnsafePath { .. } => 3,
            Self::Io { source, .. } if source.kind() == io::ErrorKind::StorageFull => 4,
            Self::Environment(_) => 4,
            Self::Io { .. } => 5,
        }
    }
}

impl fmt::Display for OutputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsafePath { path, reason } => {
                write!(f, "unsafe report path {}: {reason}", path.display())
            }
            Self::Io { path, source } => write!(f, "report {}: {source}", path.display()),
            Self::Environment(reason) => write!(f, "report environment: {reason}"),
        }
    }
}

impl std::error::Error for OutputError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

fn io_error(path: &Path, source: io::Error) -> OutputError {
    OutputError::Io {
        path: path.to_path_buf(),
        source,
    }
}

fn unsafe_path(path: &Path, reason: &str) -> OutputError {
    OutputError::UnsafePath {
        path: path.to_path_buf(),
        reason: reason.into(),
    }
}

fn check_directory(path: &Path) -> Result<(), OutputError> {
    let meta = fs::symlink_metadata(path).map_err(|e| io_error(path, e))?;
    if !meta.is_dir() || meta.file_type().is_symlink() {
        return Err(unsafe_path(
            path,
            "expected an ordinary directory, not a symlink or file",
        ));
    }
    let canonical = fs::canonicalize(path).map_err(|e| io_error(path, e))?;
    if canonical != path {
        return Err(unsafe_path(
            path,
            "an output directory or its ancestor changed into an alias",
        ));
    }
    Ok(())
}

fn ensure_directory(path: &Path) -> Result<(), OutputError> {
    match fs::symlink_metadata(path) {
        Ok(_) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => match fs::create_dir(path) {
            Ok(()) => {
                if let Some(parent) = path.parent() {
                    sync_directory(parent)?;
                }
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(io_error(path, e)),
        },
        Err(e) => return Err(io_error(path, e)),
    }
    check_directory(path)
}

fn check_latest(path: &Path) -> Result<(), OutputError> {
    match fs::symlink_metadata(path) {
        Ok(meta) if !meta.is_file() || meta.file_type().is_symlink() => Err(unsafe_path(
            path,
            "latest report must be a regular file, not a symlink or directory",
        )),
        Ok(_) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(io_error(path, e)),
    }
}

fn sync_directory(path: &Path) -> Result<(), OutputError> {
    #[cfg(unix)]
    File::open(path)
        .and_then(|dir| dir.sync_all())
        .map_err(|e| io_error(path, e))?;
    #[cfg(not(unix))]
    let _ = path;
    Ok(())
}

/// Resolve the user-selected root once, then create only plain owned
/// directories beneath it. An explicitly selected root may itself be an alias;
/// the returned path is its absolute canonical location.
pub fn prepare_output(root: &Path) -> Result<PathBuf, OutputError> {
    match fs::metadata(root) {
        Ok(meta) if !meta.is_dir() => {
            return Err(unsafe_path(root, "output root is not a directory"));
        }
        Ok(_) => {}
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            fs::create_dir_all(root).map_err(|e| io_error(root, e))?;
        }
        Err(e) => return Err(io_error(root, e)),
    }
    let canonical = fs::canonicalize(root).map_err(|e| io_error(root, e))?;
    check_directory(&canonical)?;
    let archive = canonical.join("archive");
    ensure_directory(&archive)?;
    ensure_directory(&archive.join("reports"))?;
    Ok(canonical)
}

fn check_output_tree(root: &Path) -> Result<(), OutputError> {
    check_directory(root)?;
    check_directory(&root.join("archive"))?;
    check_directory(&root.join("archive/reports"))
}

fn timestamp() -> Result<u128, OutputError> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .map_err(|e| OutputError::Environment(format!("clock precedes the Unix epoch: {e}")))
}

fn create_unique(
    directory: &Path,
    prefix: &str,
    extension: &str,
    stamp: u128,
) -> Result<(PathBuf, File), OutputError> {
    for _ in 0..NAME_ATTEMPTS {
        let nonce = NEXT_REPORT.fetch_add(1, Ordering::Relaxed);
        let path = directory.join(format!(
            "{prefix}{stamp}-{}-{nonce}.{extension}",
            std::process::id()
        ));
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => return Ok((path, file)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(io_error(&path, e)),
        }
    }
    Err(io_error(
        directory,
        io::Error::new(
            io::ErrorKind::AlreadyExists,
            "unique report names are contended",
        ),
    ))
}

fn write_synced(file: &mut File, path: &Path, bytes: &[u8]) -> Result<(), OutputError> {
    file.write_all(bytes)
        .and_then(|()| file.flush())
        .and_then(|()| file.sync_all())
        .map_err(|e| io_error(path, e))
}

/// Publish identical bytes as a new historical report and an atomic latest
/// report. No existing inode is opened for writing, including a hard-linked
/// report. Failures preserve historical reports and any staging file already
/// created; callers receive the publication error rather than a false success.
pub fn write_report(root: &Path, bytes: &[u8]) -> Result<(), OutputError> {
    let root = prepare_output(root)?;
    let latest = root.join("report.json");
    check_latest(&latest)?;
    let stamp = timestamp()?;
    let reports = root.join("archive/reports");

    let (history_path, mut history) = create_unique(&reports, "", "json", stamp)?;
    check_output_tree(&root)?;
    write_synced(&mut history, &history_path, bytes)?;
    drop(history);
    sync_directory(&reports)?;

    let (temporary_path, mut temporary) = create_unique(&root, "report-", "tmp", stamp)?;
    check_output_tree(&root)?;
    write_synced(&mut temporary, &temporary_path, bytes)?;
    drop(temporary);
    sync_directory(&root)?;

    // Re-check immediately before publication. Rename replaces the directory
    // entry rather than modifying the inode of the previous latest report.
    check_output_tree(&root)?;
    check_latest(&latest)?;
    fs::rename(&temporary_path, &latest).map_err(|e| io_error(&latest, e))?;
    sync_directory(&root)?;
    Ok(())
}
