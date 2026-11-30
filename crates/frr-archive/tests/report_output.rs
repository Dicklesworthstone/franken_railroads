//! Report paths cannot replace the custody inputs they describe.
use std::fs;
use std::process::Command;

#[test]
fn manifest_verify_report_cannot_replace_its_input() {
    eprintln!(
        "checking the CLI rejects a report path equal to its manifest before verification or writing"
    );
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("report-input-protection-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let manifest = root.join("manifest.jsonl");
    let original = b"invalid manifest bytes that must remain untouched\n";
    fs::write(&manifest, original).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_frr-archive"))
        .args(["manifest", "verify"])
        .arg(&manifest)
        .arg("--report")
        .arg(&manifest)
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(3),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains("unsafe report destination"));
    assert_eq!(fs::read(&manifest).unwrap(), original);
}

#[test]
fn replicate_report_cannot_replace_destination_custody() {
    eprintln!(
        "checking replication report paths cannot replace destination raw bytes or its manifest"
    );
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "replicate-report-protection-{}",
        std::process::id()
    ));
    fs::create_dir_all(&root).unwrap();
    let primary = root.join("primary");
    let source_manifest = root.join("source.jsonl");
    let source_bytes = b"invalid source manifest; preflight must run before reading it\n";
    fs::write(&source_manifest, source_bytes).unwrap();

    let destination = root.join("destination");
    let raw_bytes = b"retained destination raw bytes";
    let raw_blob = destination
        .join("store/open/raw")
        .join(frr_archive::sha256_hex(raw_bytes));
    fs::create_dir_all(raw_blob.parent().unwrap()).unwrap();
    fs::write(&raw_blob, raw_bytes).unwrap();
    let destination_manifest = destination.join("week0_manifest.jsonl");
    let manifest_bytes = b"retained destination manifest bytes\n";
    fs::write(&destination_manifest, manifest_bytes).unwrap();
    assert!(!primary.exists());

    for report in [&raw_blob, &destination_manifest] {
        let output = Command::new(env!("CARGO_BIN_EXE_frr-archive"))
            .args(["manifest", "replicate"])
            .arg(&source_manifest)
            .arg("--store")
            .arg(&primary)
            .arg("--to")
            .arg(&destination)
            .arg("--report")
            .arg(report)
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(3),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("unsafe report destination"),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            !primary.exists(),
            "preflight must not create the primary archive"
        );
        assert_eq!(fs::read(&raw_blob).unwrap(), raw_bytes);
        assert_eq!(fs::read(&destination_manifest).unwrap(), manifest_bytes);
        assert_eq!(fs::read(&source_manifest).unwrap(), source_bytes);
    }
}
