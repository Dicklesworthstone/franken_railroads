//! Inspect the *kernel subtree* of each application. Cargo resolves features
//! on the application first. Asking for frr-kernel alone would miss a feature
//! activated by a sibling. Build scripts, proc macros and tests are host code.
use super::{Finding, KERNEL, digest};
use crate::deps::{CargoEnv, RootSpec};
use serde::Serialize;
use std::{collections::BTreeSet, path::Path};

#[derive(Debug, Serialize)]
pub struct Selection {
    pub root: RootSpec,
    pub target: String,
    pub packages: Vec<String>,
    pub edges: usize,
    pub closure_sha256: String,
}

pub(crate) fn forbidden(name: &str) -> Option<&'static str> {
    match name {
        "asupersync" | "frr-runtime" => Some("kernel/runtime"),
        "rand" | "getrandom" | "fastrand" => Some("kernel/random"),
        n if n.starts_with("rand_") => Some("kernel/random"),
        n if n.starts_with("fsci-") => Some("kernel/solver"),
        "frr-plan-solve" | "frankenscipy" | "milp" | "mip" | "lp-modeler" | "good_lp"
        | "minilp" | "microlp" | "highs" | "highs-sys" | "coin_cbc" | "coin_cbc_sys"
        | "russcip" | "scip-sys" | "glpk" | "glpk-sys" | "gurobi" | "cplex" => {
            Some("kernel/solver")
        }
        _ => None,
    }
}

/// One named selection, all target-specific normal edges. Each path is
/// expanded, including siblings already printed above the kernel. Never
/// treat the abbreviated "(*)" form or malformed output as proof.
pub fn selection(ws: &Path, root: &RootSpec) -> Result<(Selection, Vec<Finding>), String> {
    let ws = ws.canonicalize().map_err(|e| e.to_string())?;
    let mut cargo = CargoEnv {
        locked: true,
        ..CargoEnv::default()
    }
    .command(
        &ws,
        &[
            "tree",
            "-p",
            &root.package,
            "--edges",
            "normal,no-proc-macro",
            "--prefix",
            "depth",
            "--no-dedupe",
            "--format",
            "|{p}|{f}",
        ],
    );
    #[cfg(not(feature = "mut-kernel-native-only"))]
    let target = "all".to_owned();
    #[cfg(feature = "mut-kernel-native-only")]
    let target = {
        eprintln!(
            "MUTANT_ACTIVATED: mut-kernel-native-only omitting foreign targets for {}",
            root.id
        );
        crate::deps::host_triple()?.0
    };
    cargo.args(["--target", &target]);
    if !root.features.is_empty() {
        cargo.arg("--features").arg(root.features.join(","));
    }
    let out = cargo.output().map_err(|e| format!("cargo tree: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "cargo tree {}: {}",
            root.id,
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    let text = String::from_utf8(out.stdout).map_err(|e| e.to_string())?;
    parse(
        root,
        target,
        &text.replace(&format!("({}/", ws.display()), "(./"),
    )
}

fn parse(root: &RootSpec, target: String, tree: &str) -> Result<(Selection, Vec<Finding>), String> {
    let mut paths: Vec<(&str, &str)> = Vec::new();
    let mut nodes = BTreeSet::new();
    let mut edges = BTreeSet::new();
    let mut issues = BTreeSet::new();
    for line in tree.lines() {
        let bad = || format!("{}: incomplete Cargo tree at {line:?}", root.id);
        let (depth, item) = line.split_once('|').ok_or_else(bad)?;
        let depth: usize = depth.parse().map_err(|_| bad())?;
        let (package, _) = item.rsplit_once('|').ok_or_else(bad)?;
        let (name, version) = package.split_once(" v").ok_or_else(bad)?;
        if depth > paths.len()
            || item.ends_with("(*)")
            || name.is_empty()
            || version.is_empty()
            || (depth == 0 && (!paths.is_empty() || root.package != name))
        {
            return Err(bad());
        }
        paths.truncate(depth);
        paths.push((name, item));
        let Some(start) = paths.iter().position(|(p, _)| *p == KERNEL) else {
            continue;
        };
        nodes.insert(item);
        if depth > start {
            edges.insert((paths[depth - 1].1, item));
        }
        if let Some(rule) = forbidden(name) {
            let path = paths[start..]
                .iter()
                .map(|(n, _)| *n)
                .collect::<Vec<_>>()
                .join(" -> ");
            issues.insert(Finding::new(rule, &root.id, path));
        }
    }
    if paths.is_empty()
        || (nodes.is_empty() && matches!(root.package.as_str(), "frr-kernel" | "frr-bench"))
    {
        return Err(format!("{}: absent kernel or empty tree", root.id));
    }
    let closure_sha256 =
        digest(&serde_json::to_vec(&(root, &target, &nodes, &edges)).map_err(|e| e.to_string())?);
    Ok((
        Selection {
            root: root.clone(),
            target,
            packages: nodes.into_iter().map(str::to_owned).collect(),
            edges: edges.len(),
            closure_sha256,
        },
        issues.into_iter().collect(),
    ))
}
