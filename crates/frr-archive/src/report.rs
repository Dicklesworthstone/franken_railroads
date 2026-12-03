//! Report output must never replace custody records or input bytes.
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

fn refused(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

// Resolve existing ancestors before comparing paths. Missing descendants may
// be created later, but unresolved parent traversal is refused.
fn resolved(path: &Path) -> io::Result<PathBuf> {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };
    let mut ancestor = absolute.as_path();
    let mut suffix = Vec::new();
    loop {
        match fs::symlink_metadata(ancestor) {
            Ok(_) => break,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                suffix.push(
                    ancestor
                        .file_name()
                        .ok_or_else(|| refused("unresolved parent traversal in report path"))?
                        .to_os_string(),
                );
                ancestor = ancestor
                    .parent()
                    .ok_or_else(|| refused("report path has no existing ancestor"))?;
            }
            Err(error) => return Err(error),
        }
    }
    let mut result = ancestor.canonicalize()?;
    for part in suffix.into_iter().rev() {
        result.push(part);
    }
    Ok(result)
}

/// Check before acquisition/adoption starts. Files name individual protected
/// inputs or manifests; directories protect all descendants, including new
/// content-addressed paths that do not exist yet.
pub fn validate_destination(
    path: &Path,
    files: &[PathBuf],
    directories: &[PathBuf],
) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => {
            if !metadata.file_type().is_file() {
                return Err(refused(
                    "report destination is a symlink, directory or special file",
                ));
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if metadata.nlink() > 1 {
                    return Err(refused("report destination is hard-linked to other bytes"));
                }
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    let destination = resolved(path)?;
    for input in files {
        if destination == resolved(input)? {
            return Err(refused(format!(
                "report would overwrite protected input or manifest {}",
                input.display()
            )));
        }
    }
    for directory in directories {
        if destination.starts_with(resolved(directory)?) {
            return Err(refused(format!(
                "report would overwrite protected data beneath {}",
                directory.display()
            )));
        }
    }
    Ok(())
}

/// Write to a unique new sibling and publish its name atomically. A raced-in
/// hardlink or symlink is never opened for truncation. Preserve failed staging
/// files instead of deleting evidence of an interrupted write.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    for _ in 0..1024 {
        let stage = parent.join(format!(
            ".frr-report-{}-{}.partial",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let mut file = match OpenOptions::new().write(true).create_new(true).open(&stage) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        };
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&stage, path)?;
        #[cfg(unix)]
        File::open(parent)?.sync_all()?;
        return Ok(());
    }
    Err(io::Error::other(
        "cannot allocate a private report staging file",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh, empty scratch directory. The pid is not unique across runs on a
    /// long-lived build host and earlier runs' directories are left in place, so
    /// a taken name is skipped rather than reused (a reused one would not be
    /// empty).
    fn directory(label: &str) -> PathBuf {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let path = std::env::temp_dir().join(format!(
                "frr-report-{label}-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return path,
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("create scratch directory {}: {e}", path.display()),
            }
        }
    }

    #[test]
    fn refuses_input_manifest_and_future_raw_paths() {
        eprintln!(
            "checking report preflight protects existing inputs and not-yet-created raw objects"
        );
        let root = directory("protected");
        let input = root.join("inventory.toml");
        fs::write(&input, b"original inventory").unwrap();
        let raw = root.join("out/store");
        let files = vec![input.clone(), root.join("custom-manifest.jsonl")];
        let directories = vec![raw.clone(), root.join("manual-inbox")];
        for path in [
            &input,
            &root.join("custom-manifest.jsonl"),
            &raw.join("open/raw/hash"),
            &root.join("manual-inbox/source/drop"),
        ] {
            assert_eq!(
                validate_destination(path, &files, &directories)
                    .unwrap_err()
                    .kind(),
                io::ErrorKind::InvalidInput
            );
        }
        assert!(
            validate_destination(&root.join("reports/result.json"), &files, &directories).is_ok()
        );
        assert_eq!(fs::read(&input).unwrap(), b"original inventory");
    }

    #[cfg(unix)]
    #[test]
    fn aliases_are_refused_and_atomic_publication_never_truncates_shared_bytes() {
        use std::os::unix::fs::symlink;
        eprintln!(
            "checking symlink/hardlink refusal and publication after a destination alias race"
        );
        let root = directory("aliases");
        let input = root.join("input");
        fs::write(&input, b"custody bytes").unwrap();
        let alias = root.join("report");
        fs::hard_link(&input, &alias).unwrap();
        assert!(validate_destination(&alias, &[], &[]).is_err());
        write_atomic(&alias, b"new report").unwrap();
        assert_eq!(fs::read(&input).unwrap(), b"custody bytes");
        assert_eq!(fs::read(&alias).unwrap(), b"new report");
        let link = root.join("linked-report");
        symlink(&input, &link).unwrap();
        assert!(validate_destination(&link, &[], &[]).is_err());
        let missing = root.join("dangling-report");
        symlink(root.join("absent"), &missing).unwrap();
        assert!(validate_destination(&missing, &[], &[]).is_err());
    }
}
