//! Custody regressions: independent volumes, immutable publication, retained
//! partials, and read-only verification. All fixture data is retained.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Barrier};
use std::time::{SystemTime, UNIX_EPOCH};

use frr_archive::{sha256_hex, store};
use store::Put;

static NEXT: AtomicU64 = AtomicU64::new(0);

fn unique(base: &Path, name: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    base.join(format!(
        "archive-custody-{name}-{stamp}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed),
    ))
}

fn scratch(name: &str) -> PathBuf {
    let path = unique(Path::new(env!("CARGO_TARGET_TMPDIR")), name);
    fs::create_dir_all(&path).unwrap();
    path
}

#[cfg(unix)]
fn independent_second_root(primary: &Path, name: &str) -> PathBuf {
    use std::os::unix::fs::MetadataExt;
    let device = fs::metadata(primary).unwrap().dev();
    let candidates = match std::env::var_os("FRR_TEST_SECOND_COPY_ROOT") {
        Some(path) => vec![PathBuf::from(path)],
        None => vec![PathBuf::from("/dev/shm"), std::env::temp_dir()],
    };
    for parent in candidates {
        if let Ok(metadata) = fs::metadata(&parent)
            && metadata.is_dir()
            && metadata.dev() != device
        {
            let path = unique(&parent, name);
            fs::create_dir_all(&path).unwrap();
            return path;
        }
    }
    panic!("set FRR_TEST_SECOND_COPY_ROOT to a filesystem independent of CARGO_TARGET_TMPDIR");
}

#[test]
fn writing_deduplicates_without_touching_prior_bytes_or_partial_evidence() {
    let root = scratch("dedup");
    let partial = root.join("store/open/partial");
    fs::create_dir_all(&partial).unwrap();
    let interrupted = partial.join("prior-interrupted-capture");
    fs::write(&interrupted, b"retained interrupted bytes").unwrap();
    let body = b"original response bytes";
    let (digest, result) = store::put(&root, body).unwrap();
    assert_eq!(result, Put::Written);
    let before = fs::read_dir(&partial).unwrap().count();
    assert_eq!(
        store::put(&root, body).unwrap(),
        (digest.clone(), Put::Deduplicated)
    );
    assert_eq!(fs::read_dir(&partial).unwrap().count(), before);
    assert_eq!(
        fs::read(&interrupted).unwrap(),
        b"retained interrupted bytes"
    );
    assert_eq!(fs::read(store::blob_path(&root, &digest)).unwrap(), body);
    assert!(store::rehash_sized(&root, &digest, body.len() as u64).unwrap());
    assert!(!store::rehash_sized(&root, &digest, body.len() as u64 + 1).unwrap());
    eprintln!("verified deduplication, original bytes, declared byte count, and retained partials");
}

#[test]
fn corrupt_existing_blob_is_an_integrity_error_and_is_never_overwritten() {
    let root = scratch("corrupt");
    let original = b"expected upstream content";
    let digest = sha256_hex(original);
    let path = store::blob_path(&root, &digest);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, b"corrupted evidence").unwrap();
    let error = store::put(&root, original).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(fs::read(&path).unwrap(), b"corrupted evidence");
    assert!(!store::rehash(&root, &digest).unwrap());
    eprintln!("verified corrupt canonical bytes are preserved and classified as integrity failure");
}

#[test]
fn parallel_writers_publish_once_and_rehash_the_same_bytes() {
    let root = scratch("parallel");
    let body = Arc::new(vec![0xa7; 256 * 1024]);
    let start = Arc::new(Barrier::new(8));
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let (root, body, start) = (root.clone(), body.clone(), start.clone());
            std::thread::spawn(move || {
                start.wait();
                store::put(&root, &body).unwrap()
            })
        })
        .collect();
    let results: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert_eq!(
        results
            .iter()
            .filter(|(_, result)| *result == Put::Written)
            .count(),
        1
    );
    assert_eq!(
        results
            .iter()
            .filter(|(_, result)| *result == Put::Deduplicated)
            .count(),
        7
    );
    let digest = sha256_hex(&body);
    assert!(results.iter().all(|(hash, _)| hash == &digest));
    assert!(store::rehash_sized(&root, &digest, body.len() as u64).unwrap());
    assert_eq!(fs::read(store::blob_path(&root, &digest)).unwrap(), *body);
    eprintln!("verified eight concurrent writers publish exactly one immutable blob");
}

#[test]
fn verification_does_not_create_missing_archives_or_backups() {
    let parent = scratch("readonly");
    let missing = parent.join("missing");
    let digest = sha256_hex(b"data");
    assert_eq!(
        store::rehash(&missing, &digest).unwrap_err().kind(),
        io::ErrorKind::NotFound
    );
    assert!(!missing.exists());
    store::put(&parent.join("primary"), b"data").unwrap();
    assert_eq!(
        store::verify_distinct_roots(&parent.join("primary"), &missing)
            .unwrap_err()
            .kind(),
        io::ErrorKind::NotFound
    );
    assert!(!missing.exists());
    let legacy = parent.join("legacy");
    let blob = store::blob_path(&legacy, &digest);
    fs::create_dir_all(blob.parent().unwrap()).unwrap();
    fs::write(&blob, b"data").unwrap();
    assert!(store::rehash(&legacy, &digest).unwrap());
    assert!(!legacy.join("store/open/writer.lock").exists());
    eprintln!("verified read-only checks preserve missing paths and do not create legacy locks");
}

#[test]
fn invalid_digest_cannot_escape_the_raw_store() {
    let root = scratch("digest");
    for digest in ["../outside", "/absolute", "", "sha256:abc"] {
        assert_eq!(
            store::rehash(&root, digest).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
    }
    let upper = "A".repeat(64);
    assert_eq!(
        store::rehash(&root, &upper).unwrap_err().kind(),
        io::ErrorKind::InvalidInput
    );
    assert!(!root.join("store").exists());
    eprintln!("verified malformed and traversing digests are refused before filesystem access");
}

#[test]
fn nonregular_blob_is_refused_without_mutation() {
    let root = scratch("directory-blob");
    let body = b"response";
    let digest = sha256_hex(body);
    let path = store::blob_path(&root, &digest);
    fs::create_dir_all(&path).unwrap();
    let evidence = path.join("evidence");
    fs::write(&evidence, b"keep").unwrap();
    assert_eq!(
        store::put(&root, body).unwrap_err().kind(),
        io::ErrorKind::InvalidData
    );
    assert_eq!(
        store::rehash(&root, &digest).unwrap_err().kind(),
        io::ErrorKind::InvalidData
    );
    assert_eq!(fs::read(evidence).unwrap(), b"keep");
}

#[cfg(unix)]
#[test]
fn same_volume_siblings_and_root_aliases_are_not_independent() {
    use std::os::unix::fs::{MetadataExt, symlink};
    let parent = scratch("same-device");
    let (primary, secondary) = (parent.join("primary"), parent.join("secondary"));
    assert!(!store::distinct_roots(&primary, &secondary).unwrap());
    assert_eq!(
        fs::metadata(&primary).unwrap().dev(),
        fs::metadata(&secondary).unwrap().dev()
    );
    assert!(!store::distinct_roots(&primary, &primary.join("nested")).unwrap());
    let alias = parent.join("alias");
    symlink(&primary, &alias).unwrap();
    assert!(!store::distinct_roots(&primary, &alias).unwrap());
    eprintln!(
        "verified sibling paths, nested roots, and canonical aliases cannot claim independence"
    );
}

#[cfg(unix)]
#[test]
fn second_copy_on_another_device_is_verified_with_its_own_bytes() {
    use std::os::unix::fs::MetadataExt;
    let primary = scratch("real-primary");
    let secondary = independent_second_root(&primary, "real-secondary");
    assert_ne!(
        fs::metadata(&primary).unwrap().dev(),
        fs::metadata(&secondary).unwrap().dev()
    );
    assert!(store::distinct_roots(&primary, &secondary).unwrap());
    let body = b"two independently stored copies";
    let (digest, _) = store::put(&primary, body).unwrap();
    store::put(&secondary, body).unwrap();
    assert!(store::verify_distinct_roots(&primary, &secondary).unwrap());
    assert!(store::rehash_sized(&primary, &digest, body.len() as u64).unwrap());
    assert!(store::rehash_sized(&secondary, &digest, body.len() as u64).unwrap());
    fs::write(store::blob_path(&secondary, &digest), b"damaged backup").unwrap();
    assert!(!store::rehash(&secondary, &digest).unwrap());
    assert!(store::rehash(&primary, &digest).unwrap());
    eprintln!("verified distinct device IDs and independently detectable backup corruption");
}

#[cfg(unix)]
#[test]
fn raw_directory_symlink_cannot_redirect_storage_or_fake_a_backup() {
    use std::os::unix::fs::symlink;
    let primary = scratch("raw-alias-primary");
    let secondary = independent_second_root(&primary, "raw-alias-second");
    store::put(&primary, b"prior").unwrap();
    let primary_raw = primary.join("store/open/raw");
    fs::create_dir_all(secondary.join("store/open")).unwrap();
    symlink(&primary_raw, secondary.join("store/open/raw")).unwrap();
    let before = fs::read_dir(&primary_raw).unwrap().count();
    assert_eq!(
        store::distinct_roots(&primary, &secondary)
            .unwrap_err()
            .kind(),
        io::ErrorKind::InvalidInput
    );
    assert_eq!(
        store::put(&secondary, b"new").unwrap_err().kind(),
        io::ErrorKind::InvalidInput
    );
    assert_eq!(fs::read_dir(&primary_raw).unwrap().count(), before);
    assert!(!primary_raw.join(sha256_hex(b"new")).exists());
    eprintln!(
        "verified a raw-directory redirect on another device cannot fake independent custody"
    );
}

#[cfg(unix)]
#[test]
fn symlinked_blob_never_counts_as_immutable_custody() {
    use std::os::unix::fs::symlink;
    let parent = scratch("blob-symlink");
    let root = parent.join("archive");
    let body = b"outside bytes";
    let outside = parent.join("outside");
    fs::write(&outside, body).unwrap();
    let digest = sha256_hex(body);
    let blob = store::blob_path(&root, &digest);
    fs::create_dir_all(blob.parent().unwrap()).unwrap();
    symlink(&outside, &blob).unwrap();
    assert_eq!(
        store::put(&root, body).unwrap_err().kind(),
        io::ErrorKind::InvalidData
    );
    assert_eq!(
        store::rehash(&root, &digest).unwrap_err().kind(),
        io::ErrorKind::InvalidData
    );
    assert_eq!(fs::read(&outside).unwrap(), body);
    assert!(
        fs::symlink_metadata(&blob)
            .unwrap()
            .file_type()
            .is_symlink()
    );
}

#[cfg(unix)]
#[test]
fn symlinked_store_lock_and_staging_paths_do_not_modify_outside_files() {
    use std::os::unix::fs::symlink;
    let parent = scratch("redirects");
    let outside = parent.join("outside");
    fs::create_dir_all(&outside).unwrap();
    let sentinel = outside.join("sentinel");
    fs::write(&sentinel, b"keep outside bytes").unwrap();

    let store_root = parent.join("store-redirect");
    fs::create_dir_all(&store_root).unwrap();
    symlink(&outside, store_root.join("store")).unwrap();
    assert_eq!(
        store::put(&store_root, b"store").unwrap_err().kind(),
        io::ErrorKind::InvalidInput
    );

    let lock_root = parent.join("lock-redirect");
    fs::create_dir_all(lock_root.join("store/open/raw")).unwrap();
    symlink(&sentinel, lock_root.join("store/open/writer.lock")).unwrap();
    assert_eq!(
        store::put(&lock_root, b"lock").unwrap_err().kind(),
        io::ErrorKind::InvalidInput
    );

    let staging_root = parent.join("staging-redirect");
    fs::create_dir_all(staging_root.join("store/open/raw")).unwrap();
    symlink(&outside, staging_root.join("store/open/partial")).unwrap();
    assert_eq!(
        store::put(&staging_root, b"partial").unwrap_err().kind(),
        io::ErrorKind::InvalidInput
    );
    assert_eq!(fs::read(&sentinel).unwrap(), b"keep outside bytes");
    assert_eq!(fs::read_dir(&outside).unwrap().count(), 1);
    eprintln!("verified store, lock, and staging redirects preserve all outside bytes");
}

#[test]
fn streamed_attempts_get_unique_names_and_keep_retained_sources() {
    let root = scratch("stream-paths");
    let first = store::staging_path(&root, "../../same-target").unwrap();
    let retry = store::staging_path(&root, "../../same-target").unwrap();
    assert_ne!(
        first, retry,
        "a retry cannot collide with retained evidence"
    );
    assert!(
        !first.exists() && !retry.exists(),
        "the transport owns create_new"
    );
    assert_eq!(
        first.parent().unwrap(),
        fs::canonicalize(root.join("store/open/raw")).unwrap()
    );
    let body = b"streamed body";
    let digest = sha256_hex(body);
    fs::write(&first, body).unwrap();
    assert_eq!(
        store::file_staged(&root, &first, &digest).unwrap(),
        Put::Written
    );
    assert_eq!(
        fs::read(&first).unwrap(),
        body,
        "publication preserves the staged source"
    );
    let path = store::blob_path(&root, &digest);
    #[cfg(unix)]
    let inode = {
        use std::os::unix::fs::MetadataExt;
        fs::metadata(&path).unwrap().ino()
    };
    fs::write(&retry, body).unwrap();
    assert_eq!(
        store::file_staged(&root, &retry, &digest).unwrap(),
        Put::Deduplicated
    );
    assert_eq!(
        fs::read(&retry).unwrap(),
        body,
        "deduplication preserves the new staged source"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        assert_eq!(
            fs::metadata(&path).unwrap().ino(),
            inode,
            "deduplication must not replace a canonical inode"
        );
    }
    assert!(store::rehash_sized(&root, &digest, body.len() as u64).unwrap());
}

#[test]
fn staged_digest_mismatch_and_existing_corruption_preserve_all_bytes() {
    let root = scratch("staged-corruption");
    let body = b"expected streamed content";
    let digest = sha256_hex(body);
    let mismatch = store::staging_path(&root, "mismatch").unwrap();
    fs::write(&mismatch, b"interrupted prefix").unwrap();
    assert_eq!(
        store::file_staged(&root, &mismatch, &digest)
            .unwrap_err()
            .kind(),
        io::ErrorKind::InvalidData
    );
    assert_eq!(fs::read(&mismatch).unwrap(), b"interrupted prefix");
    let canonical = store::blob_path(&root, &digest);
    assert!(!canonical.exists());

    fs::write(&canonical, b"existing corrupt evidence").unwrap();
    let staged = store::staging_path(&root, "complete").unwrap();
    fs::write(&staged, body).unwrap();
    assert_eq!(
        store::file_staged(&root, &staged, &digest)
            .unwrap_err()
            .kind(),
        io::ErrorKind::InvalidData
    );
    assert_eq!(fs::read(&canonical).unwrap(), b"existing corrupt evidence");
    assert_eq!(fs::read(&staged).unwrap(), body);
}

#[test]
fn streamed_copy_checks_existing_destination_and_preserves_corruption() {
    let parent = scratch("copy-corruption");
    let primary = parent.join("primary");
    let second = parent.join("second");
    let body = b"original canonical bytes";
    let (digest, _) = store::put(&primary, body).unwrap();
    let destination = store::blob_path(&second, &digest);
    fs::create_dir_all(destination.parent().unwrap()).unwrap();
    fs::write(&destination, b"damaged destination").unwrap();
    assert_eq!(
        store::copy_blob(&primary, &second, &digest)
            .unwrap_err()
            .kind(),
        io::ErrorKind::InvalidData
    );
    assert_eq!(fs::read(&destination).unwrap(), b"damaged destination");
    assert!(store::rehash(&primary, &digest).unwrap());

    let corrupt_source = parent.join("corrupt-source");
    let source = store::blob_path(&corrupt_source, &digest);
    fs::create_dir_all(source.parent().unwrap()).unwrap();
    fs::write(&source, b"damaged source").unwrap();
    let clean_destination = parent.join("new-destination");
    assert_eq!(
        store::copy_blob(&corrupt_source, &clean_destination, &digest)
            .unwrap_err()
            .kind(),
        io::ErrorKind::InvalidData
    );
    assert!(
        !store::blob_path(&clean_destination, &digest).exists(),
        "a failed checksum cannot publish a canonical blob"
    );
    assert_eq!(fs::read(&source).unwrap(), b"damaged source");
    let retained: Vec<_> = fs::read_dir(clean_destination.join("store/open/partial"))
        .unwrap()
        .map(|entry| fs::read(entry.unwrap().path()).unwrap())
        .collect();
    assert!(
        retained.iter().any(|bytes| bytes == b"damaged source"),
        "copied evidence survives failure"
    );
}

#[cfg(unix)]
#[test]
fn multi_chunk_streamed_blob_is_copied_to_a_real_independent_device() {
    use std::io::Write;
    use std::os::unix::fs::MetadataExt;
    let primary = scratch("stream-primary");
    let second = independent_second_root(&primary, "stream-second");
    assert!(store::distinct_roots(&primary, &second).unwrap());
    let staged = store::staging_path(&primary, "large-fixture").unwrap();
    let mut file = fs::File::create_new(&staged).unwrap();
    let chunk = [0x5au8; 32 * 1024];
    for _ in 0..97 {
        file.write_all(&chunk).unwrap();
    }
    file.sync_all().unwrap();
    let (digest, bytes) = store::sha256_file(&staged).unwrap();
    assert_eq!(bytes, 97 * chunk.len() as u64);
    assert_eq!(
        store::file_staged(&primary, &staged, &digest).unwrap(),
        Put::Written
    );
    store::copy_blob(&primary, &second, &digest).unwrap();
    let destination = store::blob_path(&second, &digest);
    let inode = fs::metadata(&destination).unwrap().ino();
    store::copy_blob(&primary, &second, &digest).unwrap();
    assert_eq!(fs::metadata(&destination).unwrap().ino(), inode);
    assert!(staged.exists());
    assert_eq!(
        store::sha256_file(&staged).unwrap(),
        (digest.clone(), bytes)
    );
    assert!(store::rehash_sized(&primary, &digest, bytes).unwrap());
    assert!(store::rehash_sized(&second, &digest, bytes).unwrap());
    eprintln!(
        "verified {bytes} streamed bytes, retained source, and independent backup without replacement"
    );
}
