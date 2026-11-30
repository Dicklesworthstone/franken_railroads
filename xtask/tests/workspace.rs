//! BD-0001 cases 4, 6, 7 and 8: workspace-level properties of the skeleton.
//!
//! Scratch workspaces live under `CARGO_TARGET_TMPDIR` (inside `target/`), so
//! the tests never write into the source tree and never delete anything.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

fn cargo() -> String {
    std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string())
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("bd0001-{name}-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("create scratch dir");
    dir
}

fn run(cmd: &mut Command) -> Output {
    let out = cmd.output().expect("spawn cargo");
    eprintln!(
        "[{:?}] status={:?}\nstderr:\n{}",
        cmd,
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    out
}

fn copy(rel: &str, dst_root: &Path) {
    let dst = dst_root.join(rel);
    fs::create_dir_all(dst.parent().unwrap()).unwrap();
    fs::copy(root().join(rel), &dst).unwrap_or_else(|e| panic!("copy {rel}: {e}"));
}

/// The `members` list of the root manifest, as written.
fn manifest_members() -> Vec<String> {
    let text = fs::read_to_string(root().join("Cargo.toml")).unwrap();
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with("members"))
        .expect("members line in Cargo.toml");
    line.split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect()
}

fn copy_tree(rel: &str, dst_root: &Path) {
    for entry in fs::read_dir(root().join(rel)).unwrap() {
        let entry = entry.unwrap();
        let child = format!("{rel}/{}", entry.file_name().to_string_lossy());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&child, dst_root);
        } else {
            copy(&child, dst_root);
        }
    }
}

/// The manifest files `cargo metadata` needs to resolve the workspace: the
/// root manifest and lock, and every member's manifest and `src/` tree.
fn copy_workspace(dst: &Path) {
    for rel in ["Cargo.toml", "Cargo.lock", "LICENSE"] {
        copy(rel, dst);
    }
    for m in manifest_members() {
        copy(&format!("{m}/Cargo.toml"), dst);
        copy_tree(&format!("{m}/src"), dst);
    }
}

fn metadata_locked(dir: &Path) -> Output {
    run(Command::new(cargo())
        .args(["metadata", "--format-version", "1", "--locked", "--offline"])
        .current_dir(dir))
}

/// Case 4: `cargo metadata --locked` succeeds and reports exactly the members
/// the root manifest lists (BD-0001 shipped only `xtask`; later beads add
/// crates); a lockfile edited to an unknown version fails.
#[test]
fn workspace_metadata_locked() {
    let out = metadata_locked(&root());
    assert!(
        out.status.success(),
        "metadata --locked failed on the real workspace"
    );
    let json = String::from_utf8(out.stdout).unwrap();
    let members_field = json
        .split("\"workspace_members\":[")
        .nth(1)
        .and_then(|s| s.split(']').next())
        .expect("workspace_members in metadata");
    let members: Vec<&str> = members_field.split(',').filter(|s| !s.is_empty()).collect();
    let listed = manifest_members();
    assert_eq!(
        members.len(),
        listed.len(),
        "metadata members {members:?} vs manifest {listed:?}"
    );
    for m in &listed {
        let name = m.rsplit('/').next().unwrap();
        assert!(
            members.iter().any(|id| id.contains(&format!("/{m}#"))
                || id.contains(&format!("{name}@"))
                || id.contains(&format!("#{name}@"))),
            "{m} missing from metadata members {members:?}"
        );
    }
    assert!(listed.iter().any(|m| m == "xtask"), "xtask stays a member");

    // Positive control: an unedited copy resolves.
    let good = scratch("lock-good");
    copy_workspace(&good);
    assert!(metadata_locked(&good).status.success());

    // Planted negative: the same copy with the lock edited must fail.
    let bad = scratch("lock-bad");
    copy_workspace(&bad);
    let lock_path = bad.join("Cargo.lock");
    let lock = fs::read_to_string(&lock_path).unwrap();
    let edited = lock.replace(
        "name = \"xtask\"\nversion = \"0.1.0\"",
        "name = \"xtask\"\nversion = \"9.9.9\"",
    );
    assert_ne!(lock, edited, "the lock edit did not apply");
    fs::write(&lock_path, edited).unwrap();
    assert!(
        !metadata_locked(&bad).status.success(),
        "an edited lockfile must fail --locked"
    );
}

fn toolchain_channel(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| {
            let l = l.trim();
            let rest = l.strip_prefix("channel")?.trim_start().strip_prefix('=')?;
            Some(rest.trim().trim_matches('"').to_string())
        })
        .collect()
}

/// Case 6: exactly one channel plus rustfmt and clippy; the ADR cites it.
#[test]
fn toolchain_pinned() {
    let text = fs::read_to_string(root().join("rust-toolchain.toml")).unwrap();
    let channels = toolchain_channel(&text);
    assert_eq!(channels.len(), 1, "exactly one channel: {channels:?}");
    let channel = &channels[0];
    assert!(!channel.is_empty());
    let components = text
        .lines()
        .find(|l| l.trim_start().starts_with("components"))
        .expect("components line");
    assert!(components.contains("\"rustfmt\""), "rustfmt not pinned");
    assert!(components.contains("\"clippy\""), "clippy not pinned");
    let targets = text
        .lines()
        .find(|l| l.trim_start().starts_with("targets"))
        .expect("targets line");
    assert!(targets.contains("\"x86_64-unknown-linux-gnu\""));
    assert!(targets.contains("\"aarch64-apple-darwin\""));

    let adr = fs::read_to_string(root().join("docs/adr/ADR-TBA-toolchain-and-build-discipline.md"))
        .expect("toolchain ADR");
    assert!(
        adr.contains(&format!("`{channel}`")),
        "the ADR must cite the pinned channel {channel}"
    );
}

#[test]
fn toolchain_parser_rejects_two_channels() {
    let two = "[toolchain]\nchannel = \"1.0.0\"\nchannel = \"nightly\"\n";
    assert_eq!(toolchain_channel(two).len(), 2);
    assert_eq!(toolchain_channel("[toolchain]\n").len(), 0);
}

/// Case 7: every tooling root exists with a README stating its contract.
#[test]
fn layout_present() {
    for dir in [
        "registries",
        "docs/delivery",
        "docs/adr",
        "fixtures/permanent",
        "tools",
        "e2e",
    ] {
        let readme = root().join(dir).join("README.md");
        let text =
            fs::read_to_string(&readme).unwrap_or_else(|e| panic!("{}: {e}", readme.display()));
        assert!(
            text.contains("## Contract"),
            "{dir}/README.md must state its contract under a `## Contract` heading"
        );
    }
}

fn workspace_lints_table() -> String {
    let manifest = fs::read_to_string(root().join("Cargo.toml")).unwrap();
    let start = manifest
        .find("[workspace.lints.rust]")
        .expect("[workspace.lints.rust] table");
    let rest = &manifest[start..];
    let end = rest[1..].find("\n[").map(|i| i + 1).unwrap_or(rest.len());
    rest[..end].to_string()
}

fn check_member(name: &str, lib_rs: &str) -> Output {
    let dir = scratch(name);
    fs::write(
        dir.join("Cargo.toml"),
        format!(
            "[workspace]\nresolver = \"2\"\nmembers = [\"m\"]\n\n{}\n",
            workspace_lints_table()
        ),
    )
    .unwrap();
    fs::create_dir_all(dir.join("m/src")).unwrap();
    fs::write(
        dir.join("m/Cargo.toml"),
        "[package]\nname = \"m\"\nversion = \"0.0.0\"\nedition = \"2024\"\npublish = false\n\n[lints]\nworkspace = true\n",
    )
    .unwrap();
    fs::write(dir.join("m/src/lib.rs"), lib_rs).unwrap();
    run(Command::new(cargo())
        .args(["check", "--offline", "--quiet"])
        .env("CARGO_TARGET_DIR", dir.join("target"))
        .current_dir(&dir))
}

/// Case 8: a member inheriting the workspace lints cannot use `unsafe`;
/// the same member without `unsafe` builds (paired positive).
#[test]
fn forbid_unsafe_default() {
    let safe = check_member("safe", "pub fn f(x: u8) -> u8 { x.wrapping_add(1) }\n");
    assert!(safe.status.success(), "the safe control member must build");

    let unsafe_member = check_member(
        "unsafe",
        "pub fn f(x: &u8) -> u8 { unsafe { *(x as *const u8) } }\n",
    );
    assert!(!unsafe_member.status.success(), "unsafe must be refused");
    let stderr = String::from_utf8(unsafe_member.stderr).unwrap();
    assert!(
        stderr.contains("unsafe-code") || stderr.contains("unsafe_code"),
        "refused for the wrong reason: {stderr}"
    );
}
