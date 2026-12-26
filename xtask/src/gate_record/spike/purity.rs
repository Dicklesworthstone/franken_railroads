//! Reuse the kernel check's root type and deny list. A clean aggregate
//! cannot stand in for a missing feature selection or a native-only tree.
use super::{hash, require};
use crate::{
    deps::{RootSpec, Topology},
    gate_record::{digest, evidence::Receipt},
    kernel_closure,
};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Deserialize)]
struct Closure {
    host: String,
    topology_sha256: String,
    lock_sha256: String,
    clippy_sha256: String,
    sources: u64,
    selections: Vec<Selection>,
    violations: u64,
    details: Vec<Value>,
}

#[derive(Deserialize)]
struct Selection {
    root: RootSpec,
    target: String,
    packages: Vec<String>,
    closure_sha256: String,
}

fn pin(value: &str) -> bool {
    value.strip_prefix("sha256:").is_some_and(hash)
}

pub(super) fn validate(receipt: &Receipt) -> Result<usize, String> {
    let input = receipt.producer("check", "check-kernel-closure")?;
    let r: Closure = serde_json::from_value(input).map_err(|e| format!("BD-0058 report: {e}"))?;
    require(
        r.violations == 0 && r.details.is_empty(),
        "PO-KERN-2 violations",
    )?;
    require(
        r.sources > 0 && !r.host.trim().is_empty() && pin(&r.lock_sha256) && pin(&r.clippy_sha256),
        "incomplete purity evidence",
    )?;
    // For a historical replay the topology at measurement time can
    // accompany the closure report as a digest-checked CV-7 artifact.
    let current = include_bytes!("../../../../registries/topology.toml").as_slice();
    let topology = std::iter::once(current)
        .chain(receipt.artifacts.values().map(Vec::as_slice))
        .find(|data| digest(data) == r.topology_sha256)
        .ok_or("unresolved purity topology")?;
    let t: Topology = toml::from_str(std::str::from_utf8(topology).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let mut required = BTreeMap::new();
    for root in t.root.into_iter().filter(|root| !root.test) {
        require(
            required.insert(root.id.clone(), root).is_none(),
            "duplicate topology selection",
        )?;
    }
    for name in ["frr-kernel", "frr-bench"] {
        require(
            required
                .values()
                .any(|r| r.package == name && r.features.is_empty()),
            "missing kernel or bench selection",
        )?;
    }
    let count = required.len();
    for s in r.selections {
        require(
            required.remove(&s.root.id).as_ref() == Some(&s.root)
                && s.target == "all"
                && pin(&s.closure_sha256),
            "unregistered, duplicate or partial selection",
        )?;
        let mut kernel = false;
        for pkg in &s.packages {
            let (name, _) = pkg.split_once(" v").ok_or("malformed closure package")?;
            kernel |= name == "frr-kernel";
            if let Some(rule) = kernel_closure::forbidden(name) {
                return Err(format!("PO-KERN-2 {}: {name} violates {rule}", s.root.id));
            }
        }
        require(
            kernel
                || (s.packages.is_empty()
                    && !matches!(s.root.package.as_str(), "frr-kernel" | "frr-bench")),
            "absent kernel in selection",
        )?;
    }
    require(required.is_empty(), "missing production feature selection")?;
    Ok(count)
}
