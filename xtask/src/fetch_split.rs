//! PO-SRC-5. Resolve every consumer separately. Cargo metadata alone
//! unifies the fetcher's features with those of unrelated readers.
//! Only the selected root gets all features. Its dependencies contribute
//! the features actually enabled by that selection, on all target platforms.
mod api;

use crate::{
    deps::{self, CargoEnv},
    det,
};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::File,
    io::Write,
    path::Path,
    process::ExitCode,
};

pub const ROOTS: [&str; 5] = ["frr-ingest", "frr-net", "frr-infer", "frr-recon", "frr-gen"];

/// Package names in the resolved graph, including renamed dependencies.
/// Pure encoders such as serde and compression libraries remain usable.
pub const NETWORK: &[&str] = &[
    "asupersync",
    "async-net",
    "async-tls",
    "async-native-tls",
    "async-std",
    "awc",
    "actix-http",
    "actix-web",
    "curl",
    "curl-sys",
    "h2",
    "h3",
    "http",
    "http-body",
    "http-client",
    "httparse",
    "http-types",
    "hyper",
    "hyper-util",
    "hyper-rustls",
    "hyper-tls",
    "isahc",
    "mio",
    "native-tls",
    "net2",
    "openssl",
    "openssl-sys",
    "quinn",
    "quinn-proto",
    "reqwest",
    "rustls",
    "rustls-webpki",
    "socket2",
    "surf",
    "tcp-stream",
    "tokio",
    "tokio-native-tls",
    "tokio-rustls",
    "tokio-tungstenite",
    "tungstenite",
    "ureq",
    "ureq-proto",
    "websocket",
    "ws",
];

#[derive(Debug, Serialize)]
pub struct Consumer {
    pub status: &'static str,
    pub cause: Option<&'static str>,
    pub features: Vec<String>,
    pub packages: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct Violation {
    pub rule: &'static str,
    pub package: String,
    pub location: String,
    /// One shortest path per affected consumer. Count a shared forbidden
    /// package once while naming all the roots that bring it in.
    pub paths: BTreeMap<String, Vec<String>>,
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub check: &'static str,
    pub lock_sha256: String,
    pub targets: &'static str,
    pub crates: BTreeMap<String, Consumer>,
    pub violations: usize,
    pub findings: Vec<Violation>,
}

type Unit<'a> = (&'a str, &'a str, &'a str);
type Paths<'a> = BTreeMap<Unit<'a>, Vec<String>>;

fn tree(
    root: &str,
    ws: &Path,
    env: &CargoEnv,
    features: &BTreeSet<String>,
) -> Result<String, String> {
    let mut cmd = env.command(
        ws,
        &[
            "tree",
            "-p",
            root,
            "--target",
            "all",
            "--prefix",
            "depth",
            "--edges",
            "normal,build,dev",
            "--no-dedupe",
            "--format",
            "|{p}|{f}",
        ],
    );
    if !features.is_empty() {
        cmd.arg("--features")
            .arg(features.iter().cloned().collect::<Vec<_>>().join(","));
    }
    let output = cmd.output().map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(format!(
            "cargo tree {root} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    String::from_utf8(output.stdout).map_err(|e| e.to_string())
}

fn parse<'a>(root: &str, features: &BTreeSet<String>, raw: &'a str) -> Result<Paths<'a>, String> {
    let mut stack = Vec::new();
    let mut paths = Paths::new();
    for line in raw.lines() {
        let bad = || format!("{root}: incomplete cargo tree at {line:?}");
        let (depth, rest) = line.split_once('|').ok_or_else(bad)?;
        let depth = depth.parse::<usize>().map_err(|_| bad())?;
        let (label, flags) = rest.rsplit_once('|').ok_or_else(bad)?;
        let (package, release) = label.split_once(" v").ok_or_else(bad)?;
        let name = package.trim_end_matches(" (proc-macro)");
        let version = release.split_whitespace().next().ok_or_else(bad)?;
        if name.is_empty()
            || line.ends_with("(*)")
            || depth > stack.len()
            || (depth == 0
                && (!stack.is_empty()
                    || name != root
                    || features.iter().any(|f| !flags.split(',').any(|s| s == f))))
        {
            return Err(bad());
        }
        stack.truncate(depth);
        stack.push(format!("{name}@{version}"));
        let key = (name, version, flags);
        if paths
            .get(&key)
            .is_none_or(|prev| (prev.len(), prev) > (stack.len(), &stack))
        {
            paths.insert(key, stack.clone());
        }
    }
    if paths.is_empty() {
        return Err(format!("cargo tree {root} returned no packages"));
    }
    Ok(paths)
}

pub fn run(dir: &Path) -> Result<Report, String> {
    let repo = dir.canonicalize().map_err(|e| e.to_string())?;
    let env = CargoEnv {
        locked: true,
        ..Default::default()
    };
    let workspace = deps::metadata(&repo, &env)?;
    if workspace.root != repo {
        return Err("expected the workspace root".into());
    }
    let mut trees = BTreeMap::new();
    let mut root_features = Vec::new();
    let mut crates = BTreeMap::new();
    for root in ROOTS {
        if let Some(id) = workspace.members.get(root) {
            let features = workspace
                .declared_features
                .get(id)
                .ok_or_else(|| format!("missing features for {root}"))?;
            root_features.extend(features.iter().map(|f| format!("{root}/{f}")));
            trees.insert(root, (features, tree(root, &repo, &env, features)?));
        } else {
            crates.insert(
                root.into(),
                Consumer {
                    status: "NotRun",
                    cause: Some("not a workspace member"),
                    features: Vec::new(),
                    packages: Vec::new(),
                },
            );
        }
    }
    let mut consumers = BTreeMap::<Unit<'_>, BTreeMap<String, Vec<String>>>::new();
    for (&root, (features, raw)) in &trees {
        let paths = parse(root, features, raw)?;
        let packages = paths
            .keys()
            .map(|(n, v, f)| format!("{n}@{v}|{f}"))
            .collect();
        crates.insert(
            root.into(),
            Consumer {
                status: "Audited",
                cause: None,
                features: features.iter().cloned().collect(),
                packages,
            },
        );
        for (key, path) in paths {
            consumers.entry(key).or_default().insert(root.into(), path);
        }
    }
    let units = consumers.keys().copied().collect();
    let mut findings = BTreeMap::new();
    det::visit_libraries(&repo, &root_features, &units, |key, source, pkg, flags| {
        let (name, version, _) = key;
        let package = format!("{name}@{version}");
        let mut fail = |rule: &'static str, location: String| {
            let record = findings
                .entry((rule, package.clone(), location.clone()))
                .or_insert_with(|| Violation {
                    rule,
                    package: package.clone(),
                    location,
                    paths: BTreeMap::new(),
                });
            for (root, path) in &consumers[&key] {
                let prev = record
                    .paths
                    .entry(root.clone())
                    .or_insert_with(|| path.clone());
                if (path.len(), path) < (prev.len(), &*prev) {
                    prev.clone_from(path);
                }
            }
        };
        if name == "frr-src" && flags.contains("fetch") {
            fail("source/fetch", "frr-src/fetch".into());
        }
        if NETWORK.contains(&name) {
            fail("source/network", name.into());
        }
        for location in api::exposed(source, &pkg.dir, pkg.member, flags)? {
            fail("source/std-net", location);
        }
        Ok(())
    })?;
    Ok(Report {
        check: "audit-fetch-split",
        targets: "all",
        lock_sha256: deps::sha256_file(&repo.join("Cargo.lock"))?,
        crates,
        violations: findings.len(),
        findings: findings.into_values().collect(),
    })
}

pub fn check(args: &[String]) -> ExitCode {
    let out = match args {
        [] => None,
        [flag, path] if flag == "--report" && !path.is_empty() => Some(path),
        _ => {
            eprintln!("usage: cargo xtask audit-fetch-split [--report NEW_FILE]");
            return ExitCode::from(deps::EXIT_USAGE);
        }
    };
    let write = || -> Result<usize, String> {
        let report = run(Path::new("."))?;
        let mut bytes = serde_json::to_vec(&report).map_err(|e| e.to_string())?;
        bytes.push(b'\n');
        if let Some(path) = out {
            File::create_new(path)
                .and_then(|mut f| f.write_all(&bytes))
                .map_err(|e| format!("{path}: {e}"))?;
        }
        std::io::stdout()
            .lock()
            .write_all(&bytes)
            .map_err(|e| e.to_string())?;
        Ok(report.violations)
    };
    match write() {
        Ok(0) => ExitCode::SUCCESS,
        Ok(_) => ExitCode::from(deps::EXIT_VIOLATIONS),
        Err(e) => {
            eprintln!("audit-fetch-split: {e}");
            ExitCode::from(deps::EXIT_IO)
        }
    }
}
