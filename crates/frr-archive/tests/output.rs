//! Safe output publication tests. All fixtures are synthetic and retained.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use frr_archive::output::{prepare_output, write_report};

static NEXT: AtomicU64 = AtomicU64::new(0);

fn scratch(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "frr-output-{name}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir_all(&path).unwrap();
    path
}

fn historical_reports(root: &Path) -> Vec<PathBuf> {
    let mut paths: Vec<_> = fs::read_dir(root.join("archive/reports"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    paths.sort();
    paths
}

#[test]
fn historical_reports_remain_immutable_and_latest_is_replaced() {
    let base = scratch("history");
    let root = base.join("new-output");
    let canonical = prepare_output(&root).unwrap();
    assert!(canonical.is_absolute());
    assert_eq!(canonical, root.canonicalize().unwrap());
    let first = b"{\"run\":1}\n";
    let second = b"{\"run\":2}\n";
    write_report(&root, first).unwrap();
    let original = historical_reports(&root);
    assert_eq!(original.len(), 1);
    assert_eq!(fs::read(&original[0]).unwrap(), first);
    write_report(&root, second).unwrap();
    let all = historical_reports(&root);
    assert_eq!(all.len(), 2);
    assert_eq!(fs::read(&original[0]).unwrap(), first);
    assert_eq!(fs::read(root.join("report.json")).unwrap(), second);
    assert!(all.iter().any(|path| fs::read(path).unwrap() == second));
    eprintln!("second publication retains the first report and replaces only the latest entry");
}

#[cfg(unix)]
#[test]
fn symlink_archive_directory_never_receives_report_writes() {
    let root = scratch("archive-link");
    let outside = scratch("outside-archive");
    let canary = outside.join("keep.txt");
    fs::write(&canary, b"unchanged").unwrap();
    std::os::unix::fs::symlink(&outside, root.join("archive")).unwrap();
    let error = write_report(&root, b"{\"run\":1}").unwrap_err();
    assert_eq!(error.exit_code(), 3);
    assert_eq!(fs::read(&canary).unwrap(), b"unchanged");
    assert_eq!(fs::read_dir(&outside).unwrap().count(), 1);
    assert_eq!(fs::read_link(root.join("archive")).unwrap(), outside);
    eprintln!("archive symlink refused without creating or changing outside files: {error}");
}

#[cfg(unix)]
#[test]
fn symlink_reports_directory_never_receives_report_writes() {
    let root = scratch("reports-link");
    let outside = scratch("outside-reports");
    fs::create_dir(root.join("archive")).unwrap();
    fs::write(outside.join("keep.txt"), b"unchanged").unwrap();
    std::os::unix::fs::symlink(&outside, root.join("archive/reports")).unwrap();
    assert_eq!(write_report(&root, b"{}").unwrap_err().exit_code(), 3);
    assert_eq!(fs::read(outside.join("keep.txt")).unwrap(), b"unchanged");
    assert_eq!(fs::read_dir(&outside).unwrap().count(), 1);
    eprintln!("archive/reports alias refused before any report file is created");
}

#[cfg(unix)]
#[test]
fn symlink_latest_report_preserves_external_target() {
    let root = scratch("latest-link");
    let outside = scratch("outside-latest").join("important.json");
    fs::write(&outside, b"{\"preserve\":true}\n").unwrap();
    std::os::unix::fs::symlink(&outside, root.join("report.json")).unwrap();
    assert_eq!(
        write_report(&root, b"{\"replace\":true}\n")
            .unwrap_err()
            .exit_code(),
        3
    );
    assert_eq!(fs::read(&outside).unwrap(), b"{\"preserve\":true}\n");
    assert_eq!(fs::read_link(root.join("report.json")).unwrap(), outside);
    assert!(historical_reports(&root).is_empty());
    eprintln!("latest-report symlink and its external target are both preserved");
}

#[cfg(unix)]
#[test]
fn hardlinked_latest_report_never_truncates_external_inode() {
    use std::os::unix::fs::MetadataExt;
    let root = scratch("hardlink");
    let outside = scratch("outside-hardlink").join("important.json");
    let original = b"{\"preserve\":true}\n";
    let new = b"{\"run\":2}\n";
    fs::write(&outside, original).unwrap();
    fs::hard_link(&outside, root.join("report.json")).unwrap();
    let before = fs::metadata(&outside).unwrap().ino();
    write_report(&root, new).unwrap();
    assert_eq!(fs::read(&outside).unwrap(), original);
    assert_eq!(fs::metadata(&outside).unwrap().ino(), before);
    assert_eq!(fs::read(root.join("report.json")).unwrap(), new);
    assert_ne!(
        fs::metadata(root.join("report.json")).unwrap().ino(),
        before
    );
    eprintln!(
        "atomic publication replaces the latest directory entry without touching its old hardlinked inode"
    );
}

#[test]
fn report_directory_and_non_directory_archive_are_refused() {
    let root = scratch("latest-directory");
    fs::create_dir(root.join("report.json")).unwrap();
    fs::write(root.join("report.json/keep.txt"), b"unchanged").unwrap();
    assert_eq!(write_report(&root, b"{}").unwrap_err().exit_code(), 3);
    assert_eq!(
        fs::read(root.join("report.json/keep.txt")).unwrap(),
        b"unchanged"
    );

    let other = scratch("archive-file");
    fs::write(other.join("archive"), b"not a directory").unwrap();
    assert_eq!(prepare_output(&other).unwrap_err().exit_code(), 3);
    assert_eq!(fs::read(other.join("archive")).unwrap(), b"not a directory");
    eprintln!("nonregular latest-report and archive paths are refused without replacing them");
}

#[test]
fn failed_publication_preserves_latest_and_retained_history() {
    let root = scratch("failed");
    let first = b"{\"run\":1}\n";
    write_report(&root, first).unwrap();
    let previous = historical_reports(&root)[0].file_name().unwrap().to_owned();
    fs::rename(
        root.join("archive/reports"),
        root.join("archive/retained-reports"),
    )
    .unwrap();
    fs::write(root.join("archive/reports"), b"planted non-directory").unwrap();
    assert_eq!(
        write_report(&root, b"{\"run\":2}\n")
            .unwrap_err()
            .exit_code(),
        3
    );
    assert_eq!(fs::read(root.join("report.json")).unwrap(), first);
    assert_eq!(
        fs::read(root.join("archive/retained-reports").join(previous)).unwrap(),
        first
    );
    eprintln!(
        "publication failure leaves the prior latest and every preserved historical byte unchanged"
    );
}

#[test]
fn simultaneous_publications_expose_only_complete_latest_reports() {
    use std::sync::atomic::AtomicUsize;
    use std::sync::{Arc, Barrier};
    use std::time::{Duration, Instant};
    let root = scratch("concurrent");
    let initial = b"{\"initial\":true}".to_vec();
    let left = format!("{{\"left\":\"{}\"}}", "a".repeat(65536)).into_bytes();
    let right = format!("{{\"right\":\"{}\"}}", "b".repeat(65536)).into_bytes();
    write_report(&root, &initial).unwrap();
    let barrier = Arc::new(Barrier::new(3));
    let completed = Arc::new(AtomicUsize::new(0));
    let handles: Vec<_> = [left.clone(), right.clone()]
        .into_iter()
        .map(|bytes| {
            let root = root.clone();
            let barrier = barrier.clone();
            let completed = completed.clone();
            std::thread::spawn(move || {
                barrier.wait();
                let result = write_report(&root, &bytes);
                completed.fetch_add(1, Ordering::Release);
                result
            })
        })
        .collect();
    barrier.wait();
    let deadline = Instant::now() + Duration::from_secs(10);
    while completed.load(Ordering::Acquire) != 2 && Instant::now() < deadline {
        let observed = fs::read(root.join("report.json")).unwrap();
        assert!(
            observed == initial || observed == left || observed == right,
            "reader observed partial or interleaved JSON"
        );
        std::thread::yield_now();
    }
    assert_eq!(
        completed.load(Ordering::Acquire),
        2,
        "report writers did not complete before the test deadline"
    );
    for handle in handles {
        handle.join().unwrap().unwrap();
    }
    let observed = fs::read(root.join("report.json")).unwrap();
    assert!(observed == left || observed == right);
    assert_eq!(historical_reports(&root).len(), 3);
    eprintln!("concurrent writers retain both histories and every reader sees a complete report");
}
