//! Report paths cannot replace the custody inputs they describe.
use std::fs;
use std::process::Command;

#[test]
fn manifest_verify_report_cannot_replace_its_input() {
    eprintln!("checking the CLI rejects a report path equal to its manifest before verification or writing");
    let root = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("report-input-protection-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let manifest = root.join("manifest.jsonl");
    let original = b"invalid manifest bytes that must remain untouched\n";
    fs::write(&manifest, original).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_frr-archive"))
        .args(["manifest", "verify"])
        .arg(&manifest)
        .arg("--report").arg(&manifest)
        .output().unwrap();
    assert_eq!(output.status.code(), Some(3), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stderr).contains("unsafe report destination"));
    assert_eq!(fs::read(&manifest).unwrap(), original);
}
