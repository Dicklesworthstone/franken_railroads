//! BD-0034. Real cargo resolution on the workspace and on isolated,
//! entirely local package graphs. No registry downloads or HTTP calls.
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use xtask::{
    deps::{self, CargoEnv},
    fetch_split::{self, ROOTS},
};

fn workspace(label: &str, ingest: &str, adapter: &str, source: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("split-{label}-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::write(
        dir.join("Cargo.toml"),
        "[workspace]\nresolver = \"3\"\nmembers=[\"packages/*\"]\n",
    )
    .unwrap();
    let packages = [
        ("frr-ingest", ingest, ""),
        (
            "frr-net",
            "[dependencies]\nfrr-ingest={path='../frr-ingest'}",
            "",
        ),
        ("frr-src", "[features]\nfetch=[]", ""),
        // A legitimate sibling enables fetch even in every clean case.
        (
            "fetcher",
            "[dependencies]\nfrr-src={path='../frr-src',features=['fetch']}",
            "",
        ),
        ("adapter", adapter, source),
        ("reqwest", "", ""),
        ("socket2", "", ""),
        ("rustls", "", ""),
        ("asupersync", "", ""),
    ];
    for (name, decl, code) in packages {
        let path = dir.join("packages").join(name);
        fs::create_dir_all(path.join("src")).unwrap();
        fs::write(
            path.join("Cargo.toml"),
            format!("[package]\nname='{name}'\nversion='0.1.0'\nedition='2024'\n{decl}\n"),
        )
        .unwrap();
        fs::write(path.join("src/lib.rs"), code).unwrap();
    }
    deps::metadata(&dir, &CargoEnv::default()).expect("resolve local test packages offline");
    dir
}

#[test]
fn audit_passes_clean() {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let report = fetch_split::run(workspace).unwrap();
    assert_eq!(report.violations, 0, "{:#?}", report.findings);
    assert_eq!(report.crates.len(), ROOTS.len());
    for root in ROOTS {
        let row = &report.crates[root];
        println!(
            "{root} {} {} units {:?}",
            row.status,
            row.packages.len(),
            row.cause
        );
        if workspace
            .join("crates")
            .join(root)
            .join("Cargo.toml")
            .is_file()
        {
            assert_eq!(row.status, "Audited", "{root}");
            assert!(!row.packages.is_empty());
            assert!(row.cause.is_none());
        }
    }
    assert!(
        report.crates["frr-net"]
            .packages
            .iter()
            .any(|p| p.starts_with("frr-ingest@"))
    );
    assert!(
        report.crates["frr-ingest"]
            .features
            .iter()
            .any(|p| p == "fixture-adapter")
    );
    assert!(xtask::find("audit-fetch-split").unwrap().run.is_some());
}

#[test]
fn audit_catches_fetch_feature() {
    let dir = workspace(
        "fetch",
        "[dependencies]\nregistry={package='frr-src',path='../frr-src',features=['fetch']}",
        "",
        "",
    );
    let result = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .current_dir(&dir)
        .args(["audit-fetch-split", "--report", "report.json"])
        .output()
        .unwrap();
    assert_eq!(
        result.status.code(),
        Some(3),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(result.stdout, fs::read(dir.join("report.json")).unwrap());
    let out: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(out["violations"], 1);
    let finding = &out["findings"][0];
    assert_eq!(finding["location"], "frr-src/fetch");
    assert_eq!(
        finding["paths"]["frr-ingest"],
        serde_json::json!(["frr-ingest@0.1.0", "frr-src@0.1.0"])
    );
    assert_eq!(finding["paths"]["frr-net"].as_array().unwrap().len(), 3);
    println!("One fetch edge reported with both consumers {finding}");
}

const ADAPTER: &str = "[dependencies]\nadapter={path='../adapter'}";

#[test]
fn audit_catches_transitive_http() {
    let dir = workspace(
        "http",
        ADAPTER,
        "[dependencies]\nclient={package='reqwest',path='../reqwest'}",
        "",
    );
    let r = fetch_split::run(&dir).unwrap();
    assert_eq!(r.violations, 1);
    assert_eq!(r.findings[0].rule, "source/network");
    assert_eq!(
        r.findings[0].paths["frr-ingest"],
        ["frr-ingest@0.1.0", "adapter@0.1.0", "reqwest@0.1.0"]
    );
    println!("Renamed indirect HTTP client {:?}", r.findings);
}

#[test]
fn audit_notrun_missing_crate() {
    let dir = workspace(
        "absent",
        "[dependencies]\nfrr-src={path='../frr-src'}",
        "",
        "",
    );
    let r = fetch_split::run(&dir).unwrap();
    assert_eq!(
        r.violations, 0,
        "sibling fetch must not contaminate frr-ingest"
    );
    for root in ["frr-infer", "frr-recon", "frr-gen"] {
        assert_eq!(r.crates[root].status, "NotRun");
        assert_eq!(r.crates[root].cause, Some("not a workspace member"));
    }
    println!("Three missing packages and a clean sibling-separated source edge");
}

#[test]
fn audit_all_features() {
    let dir = workspace(
        "optional",
        r#"
[features]
hidden=["dep:asupersync"]
[dependencies]
asupersync={path="../asupersync",optional=true}
[target.'cfg(target_os = "windows")'.dependencies]
socket2={path="../socket2"}
[build-dependencies]
rustls={path="../rustls"}
"#,
        "",
        "",
    );
    let r = fetch_split::run(&dir).unwrap();
    assert_eq!(r.violations, 3, "{:?}", r.findings);
    for name in ["asupersync", "rustls", "socket2"] {
        assert!(
            r.findings
                .iter()
                .any(|v| v.location == name && v.paths.contains_key("frr-ingest"))
        );
    }
    assert!(
        !r.findings
            .iter()
            .find(|v| v.location == "asupersync")
            .unwrap()
            .paths
            .contains_key("frr-net")
    );
    println!(
        "Non-default, build-only and Windows-only edges all inspected {:?}",
        r.findings
    );
}

#[test]
fn audit_std_net_public_api() {
    for (i,source) in [
        "pub fn stream(s: std::net::TcpStream) -> std::net::TcpStream { s }",
        "use std::net::{self as sockets, TcpStream as Stream}; pub struct Link(pub Option<Stream>);",
        "use std::net as addr; type Local=addr::UdpSocket; pub trait Read { fn open()->Local; }",
        "pub use ::std::{net::{TcpStream as Stream}};",
        "use std::net::*; pub enum Output { Address(SocketAddr) }",
        "extern crate std as system; pub type Endpoint = system::net::SocketAddr;",
    ].iter().enumerate(){
        let dir=workspace(&format!("public-{i}"),ADAPTER,"",source);
        let r=fetch_split::run(&dir).unwrap();
        assert_eq!(r.violations,1,"{source} {:?}",r.findings);
        assert_eq!(r.findings[0].rule,"source/std-net");
        assert_eq!(r.findings[0].location,"src/lib.rs");
        assert_eq!(r.findings[0].paths["frr-net"].len(),3);
        println!("Caught socket in {source}");
    }
    let dir = workspace(
        "private",
        ADAPTER,
        "",
        r#"
        // pub fn link(stream: std::net::TcpStream) {}
        const EXAMPLE: &str = "pub use std::net;";
        #[cfg(test)] mod tests { pub use std::net; }
        #[cfg(feature="unselected")] pub type Stream = std::net::TcpStream;
        pub struct Local { socket: Option<std::net::SocketAddr> }
        pub fn count() -> usize { EXAMPLE.len() }
    "#,
    );
    assert_eq!(fetch_split::run(&dir).unwrap().violations, 0);
    println!("Comments, docs, private fields and disabled signatures excluded");
}

#[test]
fn audit_resolves_other_modules_and_only_live_library_files() {
    let dir = workspace(
        "modules",
        ADAPTER,
        "",
        r#"
        mod sockets;
        pub mod safe { type Connection = u32; pub fn count(x: Connection)->u32{x} }
        #[cfg(test)] mod tests;
        #[path="binding.rs"] pub mod public;
    "#,
    );
    let src = dir.join("packages/adapter/src");
    fs::write(
        src.join("sockets.rs"),
        "use ::std::net::{self as ip}; pub(crate) type Connection = ip::TcpStream;",
    )
    .unwrap();
    fs::write(
        src.join("tests.rs"),
        "pub type Listener = std::net::TcpListener;",
    )
    .unwrap();
    fs::write(src.join("orphan.rs"), "pub use std::net;").unwrap();
    fs::write(src.join("binding.rs"),
        "use super::sockets::Connection as Private; type Handle = Private; pub fn expose(x:Handle)->Handle{x}").unwrap();
    let report = fetch_split::run(&dir).unwrap();
    assert_eq!(report.violations, 1, "{:?}", report.findings);
    assert_eq!(report.findings[0].location, "src/binding.rs");
    assert_eq!(report.findings[0].paths["frr-ingest"].len(), 2);
    println!(
        "Followed a renamed module and two aliases, skipping disabled, orphan and unrelated sibling types"
    );
}

#[test]
fn audit_glob_cycles_terminate_and_preserve_short_name_shadowing() {
    let imports = r#"
        extern crate std as standard;
        mod first {
            pub(crate) use crate::second::*;
            pub(crate) use crate::third::*;
        }
        mod second {
            pub(crate) use crate::first::*;
            pub(crate) use crate::third::*;
        }
        mod third {
            pub(crate) use crate::first::*;
            pub(crate) use crate::second::*;
        }
        mod local {
            use super::*;
            use crate::first::*;
            pub struct TcpStream;
            pub fn copy(v: TcpStream) -> TcpStream { v }
        }
        mod sockets;
    "#;
    for (label, code, exposed) in [
        ("glob-shadow", "", false),
        (
            "glob-qualified",
            "pub fn expose(x:crate::second::TcpStream) { drop(x) }",
            true,
        ),
        (
            "glob-alias",
            "use crate::third as via; type Alias = via::UdpSocket; pub type Exposed = Option<Alias>;",
            true,
        ),
    ] {
        // Only one of the peer modules introduces the names. Reaching
        // them from the others requires a fixed point, not source order.
        let source = imports.replacen(
            "mod first {",
            "mod first { pub(crate) use crate::standard::net::*;",
            1,
        );
        let dir = workspace(label, ADAPTER, "", &source);
        fs::write(dir.join("packages/adapter/src/sockets.rs"), code).unwrap();
        let report = fetch_split::run(&dir).unwrap();
        assert_eq!(
            report.violations,
            usize::from(exposed),
            "{label} {:?}",
            report.findings
        );
        if exposed {
            assert_eq!(report.findings[0].location, "src/sockets.rs");
            assert_eq!(report.findings[0].rule, "source/std-net");
        }
    }
    println!("Mutual exports terminate, local homonyms stay local, both network signatures caught");
}

#[test]
fn audit_feature_plant_uses_real_manifests_and_library_targets() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let driver = repo.join("e2e/lib/fetch_split.py");
    let scratch = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "split-plant-{}-{}",
        std::process::id(),
        std::time::UNIX_EPOCH.elapsed().unwrap().as_nanos()
    ));
    fs::create_dir(&scratch).unwrap();
    let status = Command::new("python3")
        .arg("-IB")
        .arg(&driver)
        .arg("audit")
        .arg(env!("CARGO_BIN_EXE_xtask"))
        .env("E2E_PLANT", "fetch_dep")
        .current_dir(&scratch)
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(3));
    let report: serde_json::Value =
        serde_json::from_slice(&fs::read(scratch.join("audit.json")).unwrap()).unwrap();
    assert_eq!(report["violations"], 1);
    assert_eq!(report["findings"][0]["location"], "frr-src/fetch");
    for name in ["frr-ingest", "frr-net"] {
        assert!(report["findings"][0]["paths"][name].is_array());
    }
    assert_eq!(
        report["lock_sha256"],
        deps::sha256_file(&repo.join("Cargo.lock")).unwrap()
    );
    println!(
        "A real frr-ingest manifest change produces one finding, keeping the original lock and sources"
    );
}
