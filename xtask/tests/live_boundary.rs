//! H-006. Exercise the same production-source rule as check-deps, then
//! deliberately violate both the Rust import and loop boundaries.

use std::{
    fs,
    path::{Path, PathBuf},
};
use xtask::deps::{PackageId, PackageInfo, Workspace, check_live_boundary};

fn kernel(root: &Path) -> Workspace {
    let id = PackageId("frr-kernel".into());
    Workspace {
        root: root.into(),
        members: [("frr-kernel".into(), id.clone())].into(),
        packages: [(
            id,
            PackageInfo {
                name: "frr-kernel".into(),
                version: "0.1.0".into(),
                source: "path:crates/frr-kernel".into(),
            },
        )]
        .into(),
        ..Workspace::default()
    }
}

fn grep(dir: &Path) -> usize {
    let mut count = 0;
    for file in fs::read_dir(dir).unwrap() {
        let path = file.unwrap().path();
        if path.is_dir() {
            count += grep(&path);
        } else if path.extension().is_some_and(|s| s == "rs") {
            count += 1;
            let text = xtask::loc::mask(&fs::read_to_string(&path).unwrap());
            let code = text.split_whitespace().collect::<String>();
            for needle in [
                "live::step(",
                "fixed_trial(",
                ".step_by(",
                "tick+=dt",
                "time+=dt",
                "constFIXED_DT",
            ] {
                assert!(!code.contains(needle), "{}: {needle}", path.display());
            }
        }
    }
    count
}

#[test]
fn kernel_has_no_fixed_step_loop() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let live = check_live_boundary(&kernel(repo));
    assert!(live.is_empty(), "{live:?}");
    let dir = repo.join("crates/frr-kernel/src");
    let count = grep(&dir);
    let adapter = fs::read_to_string(dir.join("live.rs")).unwrap();
    assert!(adapter.contains("T::advance(train, train.at(), key.t, authority)"));
    let source = fs::read_to_string(repo.join("crates/frr-kernel/Cargo.toml")).unwrap();
    let manifest: toml::Table = toml::from_str(&source).expect("parse the kernel Cargo manifest");
    assert!(manifest["dependencies"].get("frr-micro").is_none());
    assert!(manifest["dev-dependencies"].get("frr-micro").is_some());
    assert!(count > 1);
    eprintln!("check-deps plus grep of {count} kernel sources, actual event adapter connected");
}

#[test]
fn kernel_event_driven_only() {
    let root =
        PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("h006-{}", std::process::id()));
    let dir = root.join("crates/frr-kernel/src");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("lib.rs"),
        r#"
        use frr_core::live::{Advance, LiveMotion};
        // while t < limit { t += dt; frr_micro::live::step(); }
        fn handle<T: LiveMotion>() { let _ = "live::step()"; T::advance(train, from, to, orders); }
        fn replay() { for handoff in work { carrier.advance(state, roster, handoff, arrivals, cuts); } }
    "#,
    )
    .unwrap();
    let w = kernel(&root);
    assert!(check_live_boundary(&w).is_empty());
    let plants = [
        "#[cfg(any())] use frr_micro::live::{step as advance_train};",
        "use frr_micro::live as leaf;",
        "use frr_micro::live::*;",
        "fn f() { ::frr_micro::live::fixed_trial(); }",
        "fn f() { while t < end { t += dt; } }",
        "fn f() { loop { now = now.checked_add(DurationMs::new(5))?; } }",
        "fn f() { for t in (0..end).step_by(5) {} }",
        "fn f() { for i in 0..100 { advance(train, i, i+1, orders); } }",
        "use frr_micro::live::{advance, AuthorityTimeline};",
        "#[cfg(any())] use frr_micro::live::LiveTrain as Train;",
        "fn f() { for i in 0..100 { T::advance(train, i, i+1, orders); } }",
        "fn f() { for i in 0..100 { train.advance(i, i+1, orders); } }",
    ];
    for (i, program) in plants.iter().enumerate() {
        fs::write(dir.join(format!("plant{i}.rs")), program).unwrap();
    }
    let hits = check_live_boundary(&w);
    for i in 0..plants.len() {
        assert!(
            hits.iter().any(|h| h.rule.0 == "kernel/event-driven-only"
                && h.detail.contains(&format!("plant{i}.rs"))),
            "undetected #{i}: {hits:?}"
        );
    }
    eprintln!(
        "H-006 rejected {} hidden imports and clock loops",
        plants.len()
    );
}
