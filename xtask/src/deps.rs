//! `cargo xtask check-deps` (BD-0002; plan §35.2).
//!
//! Package-level claims come from `cargo metadata` (declared edges and full
//! package identities); linkage and feature claims come from the observed
//! compilation units of each emitted binary. For every supported root (a
//! package, its bin or lib target, a feature selection and a profile,
//! declared in the topology registry) the check runs one
//! `cargo build -v --message-format=json` and reconstructs the unit graph from
//! Cargo's artifact records (stdout) and the captured rustc invocations'
//! `--extern` inputs (stderr). The roots of a run share one target directory
//! that starts empty, so a unit Cargo finds fresh was compiled by an
//! invocation captured for an earlier root ([`BuildDir`]). That graph, keyed
//! by package ID, target kind, features and test flag and tied to the emitted
//! binary's sha256, is the root's build-unit receipt. The stable toolchain
//! exposes no unit graph; incomplete evidence (a unit without its rustc
//! invocation, an `--extern` that names no recorded unit, a missing root
//! unit) makes the closure ineligible, never a pass.
//!
//! The target closure follows `--extern` edges from the root unit and does
//! not enter proc-macro units; build scripts and proc macros form the host
//! closure, checked under its own rules. Rules are data: layers and the
//! forbid-path / forbid-inbound / forbid-lane rows of
//! `registries/closure_rules.toml` become [`ClosureRule`]s without any change
//! to the resolver; `asup/count`, `source/identity`, `layer/<from>/<to>`,
//! `topology/undeclared-edge` and `units/*` are built in.
//!
//! Output: one JSON line per violation on stdout (`check`, `rule`, `root`,
//! `target`, `profile`, `edge`, `package`, `fixture`, `detail`), sorted, and
//! `<out>/report.json` (canonical, deterministic); receipts go to
//! `<out>/receipts/<root-id>.json`, indexed with their digests in
//! `<out>/receipts.json`. Exits: 0 every closure eligible and clean, 2 usage
//! or registry error, 3 a violation or an ineligible closure, 5 I/O.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use serde::{Deserialize, Serialize};
use serde_json::{Value as Json, json};
use sha2::{Digest, Sha256};

mod draw_key;
mod live;
mod movement;
mod mow;
mod pure;
pub use draw_key::check_draw_key;
pub use live::check_live_boundary;
pub use movement::check_movement_conduit;
pub use mow::check_mow_ids;

pub const EXIT_OK: u8 = 0;
pub const EXIT_USAGE: u8 = 2;
pub const EXIT_VIOLATIONS: u8 = 3;
pub const EXIT_IO: u8 = 5;

// ------------------------------------------------------------ types (§35.2)

/// Cargo's full package ID (source and version included).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PackageId(pub String);

/// e.g. "aarch64-apple-darwin".
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct TargetTriple(pub String);

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ProfileId(pub String);

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct LaneId(pub String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DependencyKind {
    Normal,
    Build,
    Dev,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct DependencyEdge {
    pub from: PackageId,
    pub to: PackageId,
    pub kind: DependencyKind,
}

/// The root compilation unit of the emitted binary, by its receipt unit ID.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildUnitRef {
    pub unit: String,
    pub package: PackageId,
}

/// The captured unit graph and artifact records for one binary digest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildReceiptRef {
    pub path: String,
    pub sha256: String,
    pub binary_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct PackageInfo {
    pub name: String,
    pub version: String,
    /// `path:<dir relative to the workspace>`, `crates-io`, or the source URL.
    pub source: String,
}

#[derive(Debug, Clone)]
pub struct BuildClosure {
    pub root_id: String,
    pub root: PackageId,
    pub target: TargetTriple,
    pub profile: ProfileId,
    pub licence_lane: LaneId,
    pub features: Vec<String>,
    /// Packages linked into the emitted binary (target closure, root included).
    pub resolved_packages: Vec<PackageId>,
    pub resolved_edges: Vec<DependencyEdge>,
    /// Build scripts, build dependencies and proc macros.
    pub host_packages: Vec<PackageId>,
    pub host_edges: Vec<DependencyEdge>,
    pub root_unit: BuildUnitRef,
    pub unit_evidence: BuildReceiptRef,
    pub eligible: bool,
    /// The root's declared asupersync expectation: "none" or one version.
    pub asupersync: String,
    pub packages: BTreeMap<PackageId, PackageInfo>,
    /// Observed rustc `--cfg feature=...` selections per linked target package.
    pub package_features: BTreeMap<PackageId, Vec<String>>,
}

impl BuildClosure {
    /// Does this consumer itself link the named target dependency, even
    /// when another branch of the same binary also links it?
    pub(crate) fn links_from(&self, consumer: &PackageId, package: &str) -> bool {
        let target = Matcher::new(&[package.to_owned()], &[], &Layers::default());
        path_to(self, &adjacency(&self.resolved_edges), consumer, &target).is_some()
    }

    /// The same root seen through its host path: build scripts, build
    /// dependencies and proc macros, for `scope = "host"` rules.
    pub fn host_view(&self) -> BuildClosure {
        BuildClosure {
            resolved_packages: self.host_packages.clone(),
            resolved_edges: self.host_edges.clone(),
            host_packages: Vec::new(),
            host_edges: Vec::new(),
            package_features: BTreeMap::new(),
            ..self.clone()
        }
    }

    pub fn name<'a>(&'a self, id: &'a PackageId) -> &'a str {
        pkg_name(&self.packages, id)
    }
}

fn pkg_name<'a>(packages: &'a BTreeMap<PackageId, PackageInfo>, id: &'a PackageId) -> &'a str {
    packages.get(id).map_or(id.0.as_str(), |p| p.name.as_str())
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct RuleRef(pub String);

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ClosureViolation {
    pub rule: RuleRef,
    pub edge: Option<DependencyEdge>,
    pub package: Option<PackageId>,
    pub detail: String,
}

/// A declared Cargo edge between two workspace members.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct DeclaredEdge {
    pub from: PackageId,
    pub to: PackageId,
    pub kind: DependencyKind,
    /// The feature that enables an optional dependency ("" otherwise).
    pub feature: String,
}

// The §35.2 sketch fixes `check`'s signature; a violation is a few strings.
#[allow(clippy::result_large_err)]
pub trait ClosureRule {
    fn name(&self) -> &str;
    fn check(&self, closure: &BuildClosure) -> Result<(), ClosureViolation>;
    /// Workspace-level check over declared member edges (default: none).
    fn check_declared(
        &self,
        _edges: &[DeclaredEdge],
        _packages: &BTreeMap<PackageId, PackageInfo>,
    ) -> Vec<ClosureViolation> {
        Vec::new()
    }
    /// Read workspace-relative inputs (gate records) before any check (default: none).
    fn bind(&mut self, _workspace: &Path) -> Result<(), String> {
        Ok(())
    }
    /// Workspace-level check over the full `cargo metadata` resolve: every member's
    /// normal, build and dev edges on every platform (default: none).
    fn check_workspace(&self, _w: &Workspace) -> Vec<ClosureViolation> {
        Vec::new()
    }
}

// ------------------------------------------------------------ registries

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Topology {
    #[serde(default)]
    pub edge: Vec<EdgeRow>,
    #[serde(default)]
    pub root: Vec<RootSpec>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EdgeRow {
    pub from: String,
    pub to: String,
    #[serde(default = "normal")]
    pub kind: String,
    #[serde(default)]
    pub feature: String,
}

fn normal() -> String {
    "normal".into()
}
fn dev() -> String {
    "dev".into()
}
fn none() -> String {
    "none".into()
}

/// One supported root selection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RootSpec {
    pub id: String,
    pub package: String,
    /// "lib" or "bin:<name>".
    pub target: String,
    #[serde(default)]
    pub features: Vec<String>,
    #[serde(default = "dev")]
    pub profile: String,
    pub lane: String,
    /// "none" (a pure model closure) or the one asupersync version allowed.
    #[serde(default = "none")]
    pub asupersync: String,
    /// A test root (`cargo test --no-run`); never qualifies a production root.
    #[serde(default)]
    pub test: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleFile {
    #[serde(default)]
    pub layer: Vec<LayerRow>,
    #[serde(default)]
    pub rule: Vec<RuleRow>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LayerRow {
    pub name: String,
    pub crates: Vec<String>,
    /// Shared module homes, qualified by the owning package.
    #[serde(default)]
    pub modules: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleRow {
    pub name: String,
    pub kind: String,
    #[serde(default)]
    pub from: Vec<String>,
    #[serde(default)]
    pub from_layers: Vec<String>,
    #[serde(default)]
    pub to: Vec<String>,
    #[serde(default)]
    pub to_layers: Vec<String>,
    #[serde(default)]
    pub lane: String,
    /// "target" (default): the linked closure of the emitted binary; "host":
    /// its build scripts, build dependencies and proc macros.
    #[serde(default = "target_scope")]
    pub scope: String,
    /// `fsim-ban`: package-source substrings that identify the banned repository.
    #[serde(default)]
    pub sources: Vec<String>,
    /// Features reserved for solvers in the selected target closure.
    #[serde(default)]
    pub solver_features: Vec<String>,
    /// `fsim-ban`: the kill the failure names.
    #[serde(default)]
    pub kill: String,
    /// `fsim-ban`: workspace-relative directory of the gate records that may lift the ban.
    #[serde(default)]
    pub lift_gate: String,
    #[serde(default)]
    pub note: String,
}

fn target_scope() -> String {
    "target".into()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    Target,
    Host,
}

/// A rule and the closure it applies to.
pub struct Registered {
    pub scope: Scope,
    pub rule: Box<dyn ClosureRule>,
}

/// Crate name -> (layer index, layer name).
type Layers = BTreeMap<String, (usize, String)>;

fn layers(file: &RuleFile) -> Result<Layers, String> {
    let mut out = Layers::new();
    let mut homes = BTreeSet::new();
    for (i, l) in file.layer.iter().enumerate() {
        for home in &l.modules {
            let Some((owner, path)) = home.split_once("::") else {
                return Err(format!("module {home} has no owning crate"));
            };
            if !l.crates.iter().any(|name| name == owner)
                || path
                    .split("::")
                    .any(|part| syn::parse_str::<syn::Ident>(part).is_err())
            {
                return Err(format!("invalid module {home} in layer {}", l.name));
            }
            if !homes.insert(home) {
                return Err(format!("duplicate module home {home}"));
            }
        }
        for c in &l.crates {
            if out.insert(c.clone(), (i, l.name.clone())).is_some() {
                return Err(format!("crate {c} is in two layers"));
            }
        }
    }
    Ok(out)
}

/// Names and/or layers a rule end matches; `*` suffix is a prefix match.
#[derive(Debug, Clone)]
struct Matcher {
    names: Vec<String>,
    layers: BTreeSet<String>,
    layer_of: Layers,
}

impl Matcher {
    fn new(names: &[String], layer_names: &[String], layer_of: &Layers) -> Self {
        Matcher {
            names: names.to_vec(),
            layers: layer_names.iter().cloned().collect(),
            layer_of: layer_of.clone(),
        }
    }
    fn is_empty(&self) -> bool {
        self.names.is_empty() && self.layers.is_empty()
    }
    fn hit(&self, name: &str) -> bool {
        self.names.iter().any(|p| match p.strip_suffix('*') {
            Some(prefix) => name.starts_with(prefix),
            None => p == name,
        }) || self
            .layer_of
            .get(name)
            .is_some_and(|(_, l)| self.layers.contains(l))
    }
}

fn adjacency(edges: &[DependencyEdge]) -> BTreeMap<&PackageId, Vec<&PackageId>> {
    let mut adj: BTreeMap<&PackageId, Vec<&PackageId>> = BTreeMap::new();
    for e in edges {
        if e.from != e.to {
            adj.entry(&e.from).or_default().push(&e.to);
        }
    }
    for v in adj.values_mut() {
        v.sort();
        v.dedup();
    }
    adj
}

/// Shortest path from `start` to a package matching `to` (excluding start).
fn path_to<'a>(
    c: &BuildClosure,
    adj: &BTreeMap<&'a PackageId, Vec<&'a PackageId>>,
    start: &'a PackageId,
    to: &Matcher,
) -> Option<Vec<&'a PackageId>> {
    path_matching(adj, start, |m| to.hit(c.name(m)))
}

fn path_matching<'a>(
    adj: &BTreeMap<&'a PackageId, Vec<&'a PackageId>>,
    start: &'a PackageId,
    hit: impl Fn(&PackageId) -> bool,
) -> Option<Vec<&'a PackageId>> {
    let mut parent: BTreeMap<&PackageId, &PackageId> = BTreeMap::new();
    let mut seen = BTreeSet::from([start]);
    let mut q = VecDeque::from([start]);
    while let Some(n) = q.pop_front() {
        for &m in adj.get(n).map(Vec::as_slice).unwrap_or(&[]) {
            if !seen.insert(m) {
                continue;
            }
            parent.insert(m, n);
            if hit(m) {
                let mut path = vec![m];
                let mut cur = m;
                while let Some(&p) = parent.get(cur) {
                    path.push(p);
                    cur = p;
                }
                path.reverse();
                return Some(path);
            }
            q.push_back(m);
        }
    }
    None
}

fn path_text(c: &BuildClosure, path: &[&PackageId]) -> String {
    path.iter()
        .map(|p| c.name(p))
        .collect::<Vec<_>>()
        .join(" -> ")
}

fn last_edge(path: &[&PackageId]) -> DependencyEdge {
    DependencyEdge {
        from: path[path.len() - 2].clone(),
        to: path[path.len() - 1].clone(),
        kind: DependencyKind::Normal,
    }
}

/// `forbid-path`: no path in the target closure from `from` to `to`.
struct ForbidPath {
    name: String,
    from: Matcher,
    to: Matcher,
}

impl ClosureRule for ForbidPath {
    fn name(&self) -> &str {
        &self.name
    }
    fn check(&self, c: &BuildClosure) -> Result<(), ClosureViolation> {
        let adj = adjacency(&c.resolved_edges);
        for p in &c.resolved_packages {
            if !self.from.hit(c.name(p)) {
                continue;
            }
            if let Some(path) = path_to(c, &adj, p, &self.to) {
                return Err(ClosureViolation {
                    rule: RuleRef(self.name.clone()),
                    edge: Some(last_edge(&path)),
                    package: Some(path[path.len() - 1].clone()),
                    detail: format!("forbidden path {}", path_text(c, &path)),
                });
            }
        }
        Ok(())
    }
}

/// `forbid-inbound`: no edge into `to` from outside it, declared or linked.
struct ForbidInbound {
    name: String,
    to: Matcher,
}

impl ClosureRule for ForbidInbound {
    fn name(&self) -> &str {
        &self.name
    }
    fn check(&self, c: &BuildClosure) -> Result<(), ClosureViolation> {
        let mut edges = c.resolved_edges.clone();
        edges.sort();
        for e in &edges {
            if self.to.hit(c.name(&e.to)) && !self.to.hit(c.name(&e.from)) {
                return Err(ClosureViolation {
                    rule: RuleRef(self.name.clone()),
                    edge: Some(e.clone()),
                    package: Some(e.to.clone()),
                    detail: format!("inbound edge {} -> {}", c.name(&e.from), c.name(&e.to)),
                });
            }
        }
        Ok(())
    }
    fn check_declared(
        &self,
        edges: &[DeclaredEdge],
        packages: &BTreeMap<PackageId, PackageInfo>,
    ) -> Vec<ClosureViolation> {
        let name = |id: &PackageId| packages.get(id).map_or(id.0.clone(), |p| p.name.clone());
        edges
            .iter()
            .filter(|e| self.to.hit(&name(&e.to)) && !self.to.hit(&name(&e.from)))
            .map(|e| ClosureViolation {
                rule: RuleRef(self.name.clone()),
                edge: Some(DependencyEdge {
                    from: e.from.clone(),
                    to: e.to.clone(),
                    kind: e.kind,
                }),
                package: Some(e.to.clone()),
                detail: format!("declared inbound edge {} -> {}", name(&e.from), name(&e.to)),
            })
            .collect()
    }
}

/// `forbid-link`: the closure (of a root in `lane`, when one is named) links
/// nothing matching `to`.
struct ForbidLink {
    name: String,
    lane: Option<String>,
    to: Matcher,
}

impl ClosureRule for ForbidLink {
    fn name(&self) -> &str {
        &self.name
    }
    fn check(&self, c: &BuildClosure) -> Result<(), ClosureViolation> {
        if self.lane.as_ref().is_some_and(|l| l != &c.licence_lane.0) {
            return Ok(());
        }
        let Some(hit) = c.resolved_packages.iter().find(|p| self.to.hit(c.name(p))) else {
            return Ok(());
        };
        let adj = adjacency(&c.resolved_edges);
        let path = path_to(c, &adj, &c.root, &self.to);
        let mut into: Vec<&DependencyEdge> =
            c.resolved_edges.iter().filter(|e| &e.to == hit).collect();
        into.sort();
        let what = self.lane.as_ref().map_or("the".to_string(), String::clone);
        Err(ClosureViolation {
            rule: RuleRef(self.name.clone()),
            edge: path
                .as_ref()
                .map(|p| last_edge(p))
                .or_else(|| into.first().map(|e| (*e).clone())),
            package: Some(hit.clone()),
            detail: match path {
                Some(p) => format!("{what} closure links {}", path_text(c, &p)),
                None => format!("{what} closure links {}", c.name(hit)),
            },
        })
    }
}

/// `forbid-edge`: no direct edge from `from` to `to`, linked or declared.
struct ForbidEdge {
    name: String,
    from: Matcher,
    to: Matcher,
    rust_paths: bool,
}

impl ForbidEdge {
    // The linked graph cannot see an import behind an inactive cfg. Use the
    // same literal/comment masker and Rust tokens as the determinism checks.
    fn source_paths(&self, w: &Workspace, id: &PackageId) -> Result<Vec<String>, String> {
        let dir = w
            .packages
            .get(id)
            .and_then(|p| p.source.strip_prefix("path:"))
            .ok_or_else(|| format!("missing member source for {}", id.0))?;
        Ok(Self::scan_imports(&w.root, &w.root.join(dir), &self.to)?
            .into_iter()
            .map(|(_, detail)| detail)
            .collect())
    }

    fn scan_imports(
        root: &Path,
        dir: &Path,
        to: &Matcher,
    ) -> Result<Vec<(String, String)>, String> {
        use crate::{det, loc};
        let mut files = Vec::new();
        loc::walk(&dir.join("src"), &BTreeSet::new(), &mut files)?;
        let mut hits = Vec::new();
        for file in files
            .into_iter()
            .filter(|p| p.extension().is_some_and(|x| x == "rs"))
        {
            let src = fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
            let tokens = det::tokens(&loc::mask(&src));
            let mut imports = BTreeSet::new();
            let mut record = |line: usize, name: &str| {
                if to.hit(&name.replace('_', "-")) {
                    imports.insert((line, name.to_owned()));
                }
            };
            // A bare import can be nested in a use tree or renamed.
            for path in det::paths(&tokens) {
                if path.in_use
                    && let [name] = path.segs.as_slice()
                {
                    record(path.line, name);
                }
            }
            // Include absolute paths in signatures, nested generic arguments
            // and extern crate aliases, even when there is no use item.
            for (i, token) in tokens.iter().enumerate() {
                let Some(name) = token.ident() else { continue };
                let external = matches!(&tokens[..i], [.., a, b]
                    if a.ident() == Some("extern") && b.ident() == Some("crate"));
                if external
                    || tokens
                        .get(i + 1)
                        .is_some_and(|t| t.tok == det::Tok::PathSep)
                {
                    record(token.line, name);
                }
            }
            for (line, name) in imports {
                hits.push((
                    name.replace('_', "-"),
                    format!(
                        "{}:{line}: forbidden Rust path {name}",
                        loc::rel(root, &file)
                    ),
                ));
            }
        }
        Ok(hits)
    }
}

impl ClosureRule for ForbidEdge {
    fn name(&self) -> &str {
        &self.name
    }
    fn check_workspace(&self, w: &Workspace) -> Vec<ClosureViolation> {
        if !self.rust_paths {
            return Vec::new();
        }
        let mut violations = Vec::new();
        for (name, id) in &w.members {
            if self.from.hit(name) {
                let details = self
                    .source_paths(w, id)
                    .unwrap_or_else(|e| vec![format!("cannot check Rust paths in {name}: {e}")]);
                violations.extend(details.into_iter().map(|detail| ClosureViolation {
                    rule: RuleRef(self.name.clone()),
                    edge: None,
                    package: Some(id.clone()),
                    detail,
                }));
            }
        }
        violations
    }
    fn check(&self, c: &BuildClosure) -> Result<(), ClosureViolation> {
        let mut edges = c.resolved_edges.clone();
        edges.sort();
        match edges
            .iter()
            .find(|e| self.from.hit(c.name(&e.from)) && self.to.hit(c.name(&e.to)))
        {
            Some(e) => Err(ClosureViolation {
                rule: RuleRef(self.name.clone()),
                edge: Some(e.clone()),
                package: Some(e.to.clone()),
                detail: format!("linked edge {} -> {}", c.name(&e.from), c.name(&e.to)),
            }),
            None => Ok(()),
        }
    }
    fn check_declared(
        &self,
        edges: &[DeclaredEdge],
        packages: &BTreeMap<PackageId, PackageInfo>,
    ) -> Vec<ClosureViolation> {
        edges
            .iter()
            .filter(|e| {
                self.from.hit(pkg_name(packages, &e.from)) && self.to.hit(pkg_name(packages, &e.to))
            })
            .map(|e| ClosureViolation {
                rule: RuleRef(self.name.clone()),
                edge: Some(DependencyEdge {
                    from: e.from.clone(),
                    to: e.to.clone(),
                    kind: e.kind,
                }),
                package: Some(e.to.clone()),
                detail: format!(
                    "declared edge {} -> {}",
                    pkg_name(packages, &e.from),
                    pkg_name(packages, &e.to)
                ),
            })
            .collect()
    }
}

/// `fa-confinement` (BDX-0001, §34.2): confines FrankenAccounting crates in every
/// supported closure:
/// - (a) no FA package other than `fa-money-core` may appear;
/// - (b) `fa-money-core` is reached only via `frr-core`'s `fa-money-core` feature;
/// - (c) `fa-money-core/alloc` is enabled only when `frr-core/fa-money-alloc` is selected.
struct FaConfinement {
    name: String,
    gateway: Matcher,
    to: Matcher,
}

impl FaConfinement {
    fn is_fa_pkg(&self, info: Option<&PackageInfo>, fallback_name: &str) -> bool {
        let name = info.map_or(fallback_name, |p| p.name.as_str());
        self.to.hit(name) || info.is_some_and(|p| p.source.contains("franken_accounting"))
    }
}

impl ClosureRule for FaConfinement {
    fn name(&self) -> &str {
        &self.name
    }

    fn check(&self, c: &BuildClosure) -> Result<(), ClosureViolation> {
        let mut sorted_pkgs = c.resolved_packages.clone();
        sorted_pkgs.sort();

        // (a) No FA package other than `fa-money-core` may enter the closure.
        let mut money_core_id: Option<&PackageId> = None;
        for pkg in &sorted_pkgs {
            let info = c.packages.get(pkg);
            let pkg_name_str = c.name(pkg);
            if !self.is_fa_pkg(info, pkg_name_str) {
                continue;
            }
            if pkg_name_str != "fa-money-core" {
                let edge = c.resolved_edges.iter().find(|e| &e.to == pkg).cloned();
                return Err(ClosureViolation {
                    rule: RuleRef(self.name.clone()),
                    edge,
                    package: Some(pkg.clone()),
                    detail: format!(
                        "FA crate `{pkg_name_str}` is forbidden; only `fa-money-core` is confined under {}",
                        self.name
                    ),
                });
            }
            money_core_id = Some(pkg);
        }

        let Some(mc_id) = money_core_id else {
            return Ok(());
        };

        // (b) `fa-money-core` is reached ONLY from the gateway (`frr-core`) with
        //     observed feature `fa-money-core`.
        let mut edges = c.resolved_edges.clone();
        edges.sort();
        let mut gateway_ids: Vec<&PackageId> = Vec::new();
        for e in &edges {
            if &e.to != mc_id {
                continue;
            }
            let from_name = c.name(&e.from);
            if !self.gateway.hit(from_name) {
                return Err(ClosureViolation {
                    rule: RuleRef(self.name.clone()),
                    edge: Some(e.clone()),
                    package: Some(mc_id.clone()),
                    detail: format!(
                        "direct edge `{from_name} -> fa-money-core` bypasses `frr-core`'s `fa-money-core` feature"
                    ),
                });
            }
            let gw_feats = c
                .package_features
                .get(&e.from)
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            if !gw_feats.iter().any(|f| f == "fa-money-core") {
                return Err(ClosureViolation {
                    rule: RuleRef(self.name.clone()),
                    edge: Some(e.clone()),
                    package: Some(mc_id.clone()),
                    detail: format!(
                        "`{from_name}` links `fa-money-core` without its `fa-money-core` feature enabled (observed features: {gw_feats:?})"
                    ),
                });
            }
            gateway_ids.push(&e.from);
        }
        if gateway_ids.is_empty() {
            return Err(ClosureViolation {
                rule: RuleRef(self.name.clone()),
                edge: None,
                package: Some(mc_id.clone()),
                detail: "`fa-money-core` is present in the closure without an authorized `frr-core` edge".into(),
            });
        }

        // (c) `fa-money-core/alloc` is enabled ONLY where `frr-core/fa-money-alloc` is selected.
        let mc_feats = c
            .package_features
            .get(mc_id)
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        if mc_feats.iter().any(|f| f == "alloc") {
            let alloc_authorized = gateway_ids.iter().any(|gw| {
                c.package_features
                    .get(*gw)
                    .is_some_and(|fs| fs.iter().any(|f| f == "fa-money-alloc"))
            });
            if !alloc_authorized {
                return Err(ClosureViolation {
                    rule: RuleRef(self.name.clone()),
                    edge: edges.into_iter().find(|e| &e.to == mc_id),
                    package: Some(mc_id.clone()),
                    detail: "`fa-money-core/alloc` is enabled without `frr-core/fa-money-alloc` selected".into(),
                });
            }
        }

        Ok(())
    }

    fn check_declared(
        &self,
        edges: &[DeclaredEdge],
        packages: &BTreeMap<PackageId, PackageInfo>,
    ) -> Vec<ClosureViolation> {
        let mut out = Vec::new();
        for e in edges {
            if e.kind == DependencyKind::Dev {
                continue;
            }
            let to_info = packages.get(&e.to);
            let to_name = pkg_name(packages, &e.to);
            if !self.is_fa_pkg(to_info, to_name) {
                continue;
            }
            let from_name = pkg_name(packages, &e.from);
            if to_name != "fa-money-core" {
                out.push(ClosureViolation {
                    rule: RuleRef(self.name.clone()),
                    edge: Some(DependencyEdge {
                        from: e.from.clone(),
                        to: e.to.clone(),
                        kind: e.kind,
                    }),
                    package: Some(e.to.clone()),
                    detail: format!(
                        "declared edge `{from_name} -> {to_name}` references forbidden FA crate"
                    ),
                });
            } else if !self.gateway.hit(from_name) {
                out.push(ClosureViolation {
                    rule: RuleRef(self.name.clone()),
                    edge: Some(DependencyEdge {
                        from: e.from.clone(),
                        to: e.to.clone(),
                        kind: e.kind,
                    }),
                    package: Some(e.to.clone()),
                    detail: format!(
                        "declared edge `{from_name} -> fa-money-core` bypasses `frr-core`"
                    ),
                });
            }
        }
        out
    }
}

/// `fsim-ban` (BD-0061; KILL-KERN-FSDEP, §15, E012): no frankensim crate in any
/// closure: every root's linked and host packages, and the workspace's full resolve
/// (normal, build and dev edges of every member, every platform). A crate is identified
/// by repository source first (`sources`) and by name second (`to`), so a renamed or
/// re-published frankensim crate is still caught. A filed gate record under
/// `lift_gate` with `verdict = "Pass"` lifts the ban for the packages it names in
/// `packages` only; a `Fail`, `NotRun` or superseded record lifts nothing.
struct FsimBan {
    name: String,
    names: Matcher,
    sources: Vec<String>,
    kill: String,
    lift_gate: String,
    /// Lifted package name -> the record that lifted it.
    lifted: BTreeMap<String, String>,
}

impl FsimBan {
    /// Why a package is banned (by source, then by name), or `None`. A package `cargo metadata`'s
    /// default-feature resolve does not list (one a root's features pull in) is identified from its
    /// Cargo package ID (`<source>#<name>@<version>`, or `<source>#<version>` named by its last path
    /// segment).
    fn banned(&self, info: Option<&PackageInfo>, name: &str) -> Option<String> {
        let from_id;
        let (info, name) = match info {
            Some(i) => (Some(i), name),
            None => {
                from_id = package_from_id(name);
                (Some(&from_id), from_id.name.as_str())
            }
        };
        if self.lifted.contains_key(name) {
            return None;
        }
        let by_source = if cfg!(feature = "mut-fw-name-match-only") {
            eprintln!(
                "MUTANT_ACTIVATED: mut-fw-name-match-only (frankensim crates matched by name only)"
            );
            None
        } else {
            info.and_then(|p| {
                let src = p.source.to_ascii_lowercase();
                self.sources
                    .iter()
                    .find(|x| src.contains(x.as_str()))
                    .map(|x| format!("source matches `{x}`"))
            })
        };
        by_source.or_else(|| self.names.hit(name).then(|| "name is banned".to_string()))
    }

    fn violation(
        &self,
        edge: Option<DependencyEdge>,
        pkg: &PackageId,
        detail: String,
    ) -> ClosureViolation {
        ClosureViolation {
            rule: RuleRef(self.name.clone()),
            edge,
            package: Some(pkg.clone()),
            detail: format!("{}: {detail}", self.kill),
        }
    }

    fn normal_only() -> bool {
        let on = cfg!(feature = "mut-fw-normal-deps-only");
        if on {
            eprintln!("MUTANT_ACTIVATED: mut-fw-normal-deps-only (dev and build edges ignored)");
        }
        on
    }
}

/// Name and source from a Cargo package ID spec (`path+file:///x/fs-material#0.1.0`,
/// `git+file:///x/frankensim#rail-mats@0.1.0`).
pub(crate) fn package_from_id(id: &str) -> PackageInfo {
    let (source, frag) = id.split_once('#').unwrap_or((id, ""));
    let (name, version) = match frag.split_once('@') {
        Some((n, v)) => (n.to_string(), v.to_string()),
        None => {
            let url = source.split('?').next().unwrap_or(source);
            (
                url.trim_end_matches('/')
                    .rsplit('/')
                    .next()
                    .unwrap_or(url)
                    .to_string(),
                frag.to_string(),
            )
        }
    };
    PackageInfo {
        name,
        version,
        source: source.to_string(),
    }
}

fn record_front_matter(text: &str) -> Option<toml::Table> {
    let rest = text.strip_prefix("+++\n")?;
    let end = rest.find("\n+++")?;
    rest[..end].parse::<toml::Table>().ok()
}

impl ClosureRule for FsimBan {
    fn name(&self) -> &str {
        &self.name
    }

    fn bind(&mut self, workspace: &Path) -> Result<(), String> {
        if self.lift_gate.is_empty() {
            return Ok(());
        }
        let dir = workspace.join(&self.lift_gate);
        let Ok(rd) = fs::read_dir(&dir) else {
            return Ok(());
        };
        let mut records = Vec::new();
        for e in rd.flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "md") {
                let text = fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
                let file = p
                    .file_name()
                    .map(|f| f.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let fm = record_front_matter(&text)
                    .ok_or_else(|| format!("{}: no +++ front matter", p.display()))?;
                records.push((file, fm));
            }
        }
        let superseded: BTreeSet<String> = records
            .iter()
            .filter_map(|(_, fm)| fm.get("supersedes").and_then(|v| v.as_str()))
            .filter(|x| !x.is_empty())
            .map(|x| x.rsplit('/').next().unwrap_or(x).to_string())
            .collect();
        for (file, fm) in &records {
            if fm.get("verdict").and_then(|v| v.as_str()) != Some("Pass")
                || superseded.contains(file)
            {
                continue;
            }
            for pkg in fm
                .get("packages")
                .and_then(|v| v.as_array())
                .into_iter()
                .flatten()
            {
                if let Some(n) = pkg.as_str() {
                    self.lifted
                        .insert(n.to_string(), format!("{}/{file}", self.lift_gate));
                }
            }
        }
        Ok(())
    }

    fn check(&self, c: &BuildClosure) -> Result<(), ClosureViolation> {
        let mut views: Vec<(&str, &[PackageId], &[DependencyEdge])> =
            vec![("linked", &c.resolved_packages, &c.resolved_edges)];
        if !Self::normal_only() {
            views.push(("host", &c.host_packages, &c.host_edges));
        }
        for (view, pkgs, edges) in views {
            let mut sorted: Vec<&PackageId> = pkgs.iter().collect();
            sorted.sort();
            for pkg in sorted {
                let name = c.name(pkg);
                let Some(why) = self.banned(c.packages.get(pkg), name) else {
                    continue;
                };
                let adj = adjacency(edges);
                let target = Matcher::new(&[name.to_string()], &[], &Layers::new());
                let path = path_to(c, &adj, &c.root, &target);
                let shown = |id: &PackageId| {
                    c.packages
                        .get(id)
                        .map_or_else(|| package_from_id(&id.0).name, |p| p.name.clone())
                };
                let name = shown(pkg);
                let text = path.as_deref().map_or_else(
                    || name.clone(),
                    |p| p.iter().map(|x| shown(x)).collect::<Vec<_>>().join(" -> "),
                );
                return Err(self.violation(
                    path.as_deref().filter(|p| p.len() > 1).map(last_edge),
                    pkg,
                    format!(
                        "frankensim crate `{name}` ({why}) in the {view} closure of root `{}`: {text}",
                        c.root_id
                    ),
                ));
            }
        }
        Ok(())
    }

    fn check_workspace(&self, w: &Workspace) -> Vec<ClosureViolation> {
        let normal_only = Self::normal_only();
        let mut adj: BTreeMap<&PackageId, Vec<&DependencyEdge>> = BTreeMap::new();
        for e in w
            .resolve
            .iter()
            .filter(|e| !normal_only || e.kind == DependencyKind::Normal)
        {
            adj.entry(&e.from).or_default().push(e);
        }
        let mut parent: BTreeMap<&PackageId, &DependencyEdge> = BTreeMap::new();
        let mut seen: BTreeSet<&PackageId> = w.members.values().collect();
        let mut q: VecDeque<&PackageId> = w.members.values().collect();
        let mut out = Vec::new();
        while let Some(n) = q.pop_front() {
            for e in adj.get(n).map(Vec::as_slice).unwrap_or(&[]) {
                if !seen.insert(&e.to) {
                    continue;
                }
                parent.insert(&e.to, e);
                q.push_back(&e.to);
                let name = pkg_name(&w.packages, &e.to);
                let Some(why) = self.banned(w.packages.get(&e.to), name) else {
                    continue;
                };
                let mut hops = vec![*e];
                while let Some(p) = parent.get(&hops[hops.len() - 1].from) {
                    hops.push(p);
                }
                hops.reverse();
                let mut text = pkg_name(&w.packages, &hops[0].from).to_string();
                for h in &hops {
                    text.push_str(&format!(
                        " -[{}]-> {}",
                        kind_name(h.kind),
                        pkg_name(&w.packages, &h.to)
                    ));
                }
                out.push(self.violation(
                    Some((*e).clone()),
                    &e.to,
                    format!("frankensim crate `{name}` ({why}) in the workspace resolve: {text}"),
                ));
            }
        }
        out
    }
}

/// `asup/count` (§34.4): a pure model closure links no asupersync; any other
/// links exactly one package identity, at its declared version.
struct AsupCount;

impl ClosureRule for AsupCount {
    fn name(&self) -> &str {
        "asup/count"
    }
    fn check(&self, c: &BuildClosure) -> Result<(), ClosureViolation> {
        let found: Vec<&PackageId> = c
            .resolved_packages
            .iter()
            .filter(|p| c.name(p) == "asupersync")
            .collect();
        let fail = |detail: String, package: Option<PackageId>| ClosureViolation {
            rule: RuleRef("asup/count".into()),
            edge: None,
            package,
            detail,
        };
        let ids = |v: &[&PackageId]| {
            v.iter()
                .map(|p| display(c.packages.get(p), p))
                .collect::<Vec<_>>()
                .join(", ")
        };
        if c.asupersync == "none" {
            return match found.first() {
                Some(p) => Err(fail(
                    format!(
                        "a pure closure links {} asupersync identit{}: {}",
                        found.len(),
                        if found.len() == 1 { "y" } else { "ies" },
                        ids(&found)
                    ),
                    Some((*p).clone()),
                )),
                None => Ok(()),
            };
        }
        #[cfg(feature = "mut-po-suite-1-deps-asup-version-only")]
        {
            let distinct_versions: BTreeSet<&str> = found
                .iter()
                .filter_map(|p| c.packages.get(p).map(|i| i.version.as_str()))
                .collect();
            if found.len() > distinct_versions.len() {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-po-suite-1-deps-asup-version-only (AsupCount deduplicating {} asupersync package IDs into {} version(s) for root {})",
                    found.len(),
                    distinct_versions.len(),
                    c.root_id
                );
            }
            if distinct_versions.len() == 1 && distinct_versions.contains(c.asupersync.as_str()) {
                return Ok(());
            }
        }
        let at_version = found
            .iter()
            .filter(|p| c.packages.get(p).is_some_and(|i| i.version == c.asupersync))
            .count();
        if found.len() == 1 && at_version == 1 {
            Ok(())
        } else {
            Err(fail(
                format!(
                    "expected one asupersync identity at {}, found {}: [{}]",
                    c.asupersync,
                    found.len(),
                    ids(&found)
                ),
                found.first().map(|p| (*p).clone()),
            ))
        }
    }
}

/// `source/identity`: the same name and version from two sources are two
/// package identities, and one closure may not link both.
struct SourceIdentity;

impl ClosureRule for SourceIdentity {
    fn name(&self) -> &str {
        "source/identity"
    }
    fn check(&self, c: &BuildClosure) -> Result<(), ClosureViolation> {
        let mut by: BTreeMap<(String, String), Vec<&PackageId>> = BTreeMap::new();
        for p in &c.resolved_packages {
            if let Some(i) = c.packages.get(p) {
                by.entry((i.name.clone(), i.version.clone()))
                    .or_default()
                    .push(p);
            }
        }
        for ((name, version), ids) in by {
            if ids.len() > 1 {
                #[cfg(feature = "mut-po-suite-1-deps-asup-version-only")]
                if name == "asupersync" {
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-po-suite-1-deps-asup-version-only (SourceIdentity ignoring {} sources for asupersync@{} in root {})",
                        ids.len(),
                        version,
                        c.root_id
                    );
                    continue;
                }
                return Err(ClosureViolation {
                    rule: RuleRef("source/identity".into()),
                    edge: None,
                    package: Some(ids[1].clone()),
                    detail: format!(
                        "{name}@{version} linked from {} sources: {}",
                        ids.len(),
                        ids.iter()
                            .map(|p| display(c.packages.get(p), p))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                });
            }
        }
        Ok(())
    }
}

/// `layer/<from>/<to>`: no linked edge points to a higher layer.
struct LayerOrder {
    layer_of: Layers,
}

impl ClosureRule for LayerOrder {
    fn name(&self) -> &str {
        "layer/*"
    }
    fn check(&self, c: &BuildClosure) -> Result<(), ClosureViolation> {
        let mut edges = c.resolved_edges.clone();
        edges.sort();
        for e in &edges {
            let (Some((fi, fl)), Some((ti, tl))) = (
                self.layer_of.get(c.name(&e.from)),
                self.layer_of.get(c.name(&e.to)),
            ) else {
                continue;
            };
            if ti > fi {
                return Err(ClosureViolation {
                    rule: RuleRef(format!("layer/{fl}/{tl}")),
                    edge: Some(e.clone()),
                    package: Some(e.to.clone()),
                    detail: format!(
                        "{} ({fl}) may not depend on {} ({tl})",
                        c.name(&e.from),
                        c.name(&e.to)
                    ),
                });
            }
        }
        Ok(())
    }
}

/// The rule set: data rows plus the built-in rules.
pub fn rules(file: &RuleFile) -> Result<Vec<Registered>, String> {
    let layer_of = layers(file)?;
    let mut out: Vec<Registered> = Vec::new();
    let mut names = BTreeSet::new();
    for r in &file.rule {
        if !names.insert(r.name.clone()) {
            return Err(format!("rule {} is registered twice", r.name));
        }
        let from = Matcher::new(&r.from, &r.from_layers, &layer_of);
        let to = Matcher::new(&r.to, &r.to_layers, &layer_of);
        for l in r.from_layers.iter().chain(&r.to_layers) {
            if !file.layer.iter().any(|x| &x.name == l) {
                return Err(format!("rule {}: unknown layer {l}", r.name));
            }
        }
        if to.is_empty() {
            return Err(format!("rule {}: no `to`", r.name));
        }
        let scope = match r.scope.as_str() {
            "target" => Scope::Target,
            "host" => Scope::Host,
            x => {
                return Err(format!(
                    "rule {}: scope {x:?} is not target or host",
                    r.name
                ));
            }
        };
        if r.kind != "kernel-closure" && !r.solver_features.is_empty() {
            return Err(format!(
                "rule {}: solver_features requires kernel-closure",
                r.name
            ));
        }
        let rule: Box<dyn ClosureRule> = match r.kind.as_str() {
            "kernel-closure" if scope == Scope::Target => Box::new(pure::Rule::new(r, from, to)?),
            "forbid-path" if !from.is_empty() => Box::new(ForbidPath {
                name: r.name.clone(),
                from,
                to,
            }),
            "forbid-edge" | "forbid-rust-edge"
                if !from.is_empty() && (r.kind == "forbid-edge" || scope == Scope::Target) =>
            {
                Box::new(ForbidEdge {
                    name: r.name.clone(),
                    from,
                    to,
                    rust_paths: r.kind == "forbid-rust-edge",
                })
            }
            "forbid-inbound" if from.is_empty() => Box::new(ForbidInbound {
                name: r.name.clone(),
                to,
            }),
            "forbid-link" if from.is_empty() => Box::new(ForbidLink {
                name: r.name.clone(),
                lane: (!r.lane.is_empty()).then(|| r.lane.clone()),
                to,
            }),
            "fa-confinement" if !from.is_empty() => Box::new(FaConfinement {
                name: r.name.clone(),
                gateway: from,
                to,
            }),
            "fsim-ban" if from.is_empty() && !r.sources.is_empty() && !r.kill.is_empty() => {
                Box::new(FsimBan {
                    name: r.name.clone(),
                    names: to,
                    sources: r.sources.iter().map(|x| x.to_ascii_lowercase()).collect(),
                    kill: r.kill.clone(),
                    lift_gate: r.lift_gate.clone(),
                    lifted: BTreeMap::new(),
                })
            }
            k => {
                return Err(format!(
                    "rule {}: kind {k:?} with these fields is not one of forbid-path / forbid-edge / forbid-rust-edge (target only) / fa-confinement / kernel-closure (from, to), forbid-inbound / forbid-link (to; forbid-link takes an optional lane), fsim-ban (to, sources, kill; optional lift_gate)",
                    r.name
                ));
            }
        };
        out.push(Registered { scope, rule });
    }
    for rule in [
        Box::new(AsupCount) as Box<dyn ClosureRule>,
        Box::new(SourceIdentity),
        Box::new(LayerOrder { layer_of }),
    ] {
        out.push(Registered {
            scope: Scope::Target,
            rule,
        });
    }
    Ok(out)
}

// ------------------------------------------------------------ metadata

#[derive(Debug, Clone, Default)]
pub struct Workspace {
    pub root: PathBuf,
    pub packages: BTreeMap<PackageId, PackageInfo>,
    /// Member name -> package ID.
    pub members: BTreeMap<String, PackageId>,
    pub declared: Vec<DeclaredEdge>,
    /// Feature names defined by each member, including inactive ones.
    pub declared_features: BTreeMap<PackageId, BTreeSet<String>>,
    /// Non-test targets, including explicit paths outside a member's src/.
    pub source_roots: BTreeMap<PackageId, BTreeSet<PathBuf>>,
    /// Every resolved edge (`cargo metadata` resolve nodes), all kinds and platforms.
    pub resolve: Vec<DependencyEdge>,
}

fn source_of(raw: &Json, manifest: &str, ws: &Path) -> String {
    match raw.as_str() {
        None => {
            let dir = Path::new(manifest).parent().unwrap_or(Path::new(""));
            let rel = dir
                .strip_prefix(ws)
                .map_or(dir.to_path_buf(), Path::to_path_buf);
            format!("path:{}", rel.to_string_lossy().replace('\\', "/"))
        }
        Some("registry+https://github.com/rust-lang/crates.io-index") => "crates-io".into(),
        Some(s) => s.to_string(),
    }
}

fn display(info: Option<&PackageInfo>, id: &PackageId) -> String {
    match info {
        Some(i) => format!("{}@{} ({})", i.name, i.version, i.source),
        None => id.0.clone(),
    }
}

/// How the check invokes Cargo.
#[derive(Debug, Clone, Default)]
pub struct CargoEnv {
    pub locked: bool,
    /// `--offline` (the default; a git source in a fixture needs it off).
    pub online: bool,
    /// An isolated CARGO_HOME (fixtures with a git source use one).
    pub cargo_home: Option<PathBuf>,
}

impl CargoEnv {
    pub(crate) fn command(&self, dir: &Path, args: &[&str]) -> Command {
        // Both metadata and the compiled units must come from the worker's
        // Cargo. Don't let a runtime CARGO override substitute a graph producer.
        let mut cmd = Command::new("cargo");
        cmd.current_dir(dir)
            .args(args)
            .env("CARGO_TERM_COLOR", "never");
        if !self.online {
            cmd.arg("--offline");
        }
        if self.locked {
            cmd.arg("--locked");
        }
        if let Some(h) = &self.cargo_home {
            cmd.env("CARGO_HOME", h);
        }
        cmd
    }
}

pub fn metadata(ws: &Path, env: &CargoEnv) -> Result<Workspace, String> {
    metadata_for(ws, env, None)
}

fn metadata_for(
    ws: &Path,
    env: &CargoEnv,
    selection: Option<&RootSpec>,
) -> Result<Workspace, String> {
    let mut cmd = env.command(ws, &["metadata", "--format-version", "1"]);
    if let Some(root) = selection {
        for feature in &root.features {
            // Run from the virtual workspace root, not the member directory.
            let flag = if feature.contains('/') {
                feature.clone()
            } else {
                format!("{}/{feature}", root.package)
            };
            cmd.arg("--features").arg(flag);
        }
    }
    let out = cmd.output().map_err(|e| format!("cargo metadata: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "cargo metadata: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let m: Json =
        serde_json::from_slice(&out.stdout).map_err(|e| format!("cargo metadata: {e}"))?;
    let root = PathBuf::from(m["workspace_root"].as_str().unwrap_or_default());
    let mut w = Workspace {
        root: root.clone(),
        ..Workspace::default()
    };
    let member_ids: BTreeSet<&str> = m["workspace_members"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Json::as_str)
        .collect();
    let pkgs = m["packages"].as_array().cloned().unwrap_or_default();
    let mut member_dirs: BTreeMap<PathBuf, PackageId> = BTreeMap::new();
    for p in &pkgs {
        let id = PackageId(p["id"].as_str().unwrap_or_default().into());
        let manifest = p["manifest_path"].as_str().unwrap_or_default();
        w.packages.insert(
            id.clone(),
            PackageInfo {
                name: p["name"].as_str().unwrap_or_default().into(),
                version: p["version"].as_str().unwrap_or_default().into(),
                source: source_of(&p["source"], manifest, &root),
            },
        );
        if member_ids.contains(id.0.as_str()) {
            w.members
                .insert(p["name"].as_str().unwrap_or_default().into(), id.clone());
            let roots = p["targets"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|target| {
                    !target["kind"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .any(|kind| kind == "test" || kind == "bench")
                })
                .filter_map(|target| target["src_path"].as_str().map(PathBuf::from))
                .collect();
            w.source_roots.insert(id.clone(), roots);
            if let Some(dir) = Path::new(manifest).parent() {
                member_dirs.insert(dir.to_path_buf(), id);
            }
        }
    }
    for p in &pkgs {
        let from = PackageId(p["id"].as_str().unwrap_or_default().into());
        if !member_ids.contains(from.0.as_str()) {
            continue;
        }
        let features = p["features"].as_object().cloned().unwrap_or_default();
        w.declared_features
            .insert(from.clone(), features.keys().cloned().collect());
        for d in p["dependencies"].as_array().into_iter().flatten() {
            let Some(to) = d["path"]
                .as_str()
                .and_then(|dir| member_dirs.get(Path::new(dir)))
            else {
                continue;
            };
            let kind = match d["kind"].as_str() {
                Some("build") => DependencyKind::Build,
                Some("dev") => DependencyKind::Dev,
                _ => DependencyKind::Normal,
            };
            let key = d["rename"]
                .as_str()
                .or(d["name"].as_str())
                .unwrap_or_default();
            let feature = if d["optional"].as_bool() == Some(true) {
                let mut f: Vec<&String> = features
                    .iter()
                    .filter(|(_, v)| {
                        v.as_array()
                            .into_iter()
                            .flatten()
                            .filter_map(Json::as_str)
                            .any(|x| x == format!("dep:{key}") || x == key)
                    })
                    .map(|(k, _)| k)
                    .collect();
                f.sort();
                f.first().map_or(key.to_string(), |s| (*s).clone())
            } else {
                String::new()
            };
            w.declared.push(DeclaredEdge {
                from: from.clone(),
                to: to.clone(),
                kind,
                feature,
            });
        }
    }
    w.declared.sort();
    w.declared.dedup();
    for node in m["resolve"]["nodes"].as_array().into_iter().flatten() {
        let from = PackageId(node["id"].as_str().unwrap_or_default().into());
        for d in node["deps"].as_array().into_iter().flatten() {
            let to = PackageId(d["pkg"].as_str().unwrap_or_default().into());
            for k in d["dep_kinds"].as_array().into_iter().flatten() {
                let kind = match k["kind"].as_str() {
                    Some("build") => DependencyKind::Build,
                    Some("dev") => DependencyKind::Dev,
                    _ => DependencyKind::Normal,
                };
                w.resolve.push(DependencyEdge {
                    from: from.clone(),
                    to: to.clone(),
                    kind,
                });
            }
        }
    }
    w.resolve.sort();
    w.resolve.dedup();
    Ok(w)
}

fn kind_name(k: DependencyKind) -> &'static str {
    match k {
        DependencyKind::Normal => "normal",
        DependencyKind::Build => "build",
        DependencyKind::Dev => "dev",
    }
}

/// `topology/undeclared-edge`: every declared member edge has a topology row.
pub fn undeclared_edges(w: &Workspace, t: &Topology) -> Vec<ClosureViolation> {
    let rows: BTreeSet<(&str, &str, &str, &str)> = t
        .edge
        .iter()
        .map(|r| {
            (
                r.from.as_str(),
                r.to.as_str(),
                r.kind.as_str(),
                r.feature.as_str(),
            )
        })
        .collect();
    let name = |id| pkg_name(&w.packages, id);
    w.declared
        .iter()
        .filter(|e| {
            !rows.contains(&(
                name(&e.from),
                name(&e.to),
                kind_name(e.kind),
                e.feature.as_str(),
            ))
        })
        .map(|e| ClosureViolation {
            rule: RuleRef("topology/undeclared-edge".into()),
            edge: Some(DependencyEdge {
                from: e.from.clone(),
                to: e.to.clone(),
                kind: e.kind,
            }),
            package: Some(e.to.clone()),
            detail: format!(
                "no topology row {{ from = \"{}\", to = \"{}\", kind = \"{}\", feature = \"{}\" }}",
                name(&e.from),
                name(&e.to),
                kind_name(e.kind),
                e.feature
            ),
        })
        .collect()
}

// ------------------------------------------------------------ unit capture

/// One compilation unit of a build-unit receipt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unit {
    /// `<crate_name>-<-C metadata>`, unique per unit.
    pub id: String,
    pub package: PackageId,
    /// Cargo target kind: lib, bin, custom-build, proc-macro, test, …
    pub kind: String,
    pub crate_name: String,
    pub test: bool,
    pub features: Vec<String>,
    /// Artifact file names (no directories).
    pub outputs: Vec<String>,
    /// `--extern` inputs: (extern name, unit ID).
    pub deps: Vec<(String, String)>,
    /// A rustc invocation was observed for this unit.
    pub invoked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildReceipt {
    pub root: RootSpec,
    pub target: TargetTriple,
    pub cargo_args: Vec<String>,
    /// Emitted binary (or rlib), relative to the capture's target directory.
    pub binary: String,
    pub binary_sha256: String,
    pub root_unit: String,
    pub units: Vec<Unit>,
    /// `--extern` paths that matched no artifact record.
    pub unresolved_externs: Vec<String>,
}

/// POSIX-shell word splitting of one Cargo `Running` line.
pub fn shell_words(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut any = false;
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '\'' => {
                any = true;
                for d in it.by_ref() {
                    if d == '\'' {
                        break;
                    }
                    cur.push(d);
                }
            }
            '"' => {
                any = true;
                while let Some(d) = it.next() {
                    match d {
                        '"' => break,
                        '\\' => {
                            if let Some(e) = it.next() {
                                cur.push(e);
                            }
                        }
                        _ => cur.push(d),
                    }
                }
            }
            '\\' => {
                any = true;
                if let Some(e) = it.next() {
                    cur.push(e);
                }
            }
            c if c.is_whitespace() => {
                if any {
                    out.push(std::mem::take(&mut cur));
                    any = false;
                }
            }
            c => {
                any = true;
                cur.push(c);
            }
        }
    }
    if any {
        out.push(cur);
    }
    out
}

#[derive(Debug, Clone, Default, PartialEq)]
struct Invocation {
    crate_name: String,
    crate_types: Vec<String>,
    src: PathBuf,
    out_dir: PathBuf,
    metadata: String,
    /// `-C extra-filename`: the hash in the name of this unit's files, or of
    /// their directory for a build script.
    suffix: String,
    test: bool,
    features: Vec<String>,
    externs: Vec<(String, String)>,
}

impl Invocation {
    fn holds(&self, file: &str) -> bool {
        Path::new(file).parent() == Some(self.out_dir.as_path())
    }

    /// False if `files` lie where this unit's would but carry another hash.
    /// Cargo reports a final binary only by its copy outside that directory.
    fn fits(&self, files: &[String]) -> bool {
        let mut here = files.iter().filter(|f| self.holds(f)).peekable();
        here.peek().is_none()
            || here.any(|f| {
                [Path::new(f).file_stem(), self.out_dir.file_name()]
                    .iter()
                    .flatten()
                    .any(|n| n.to_string_lossy().ends_with(&self.suffix))
            })
    }
}

fn parse_invocation(words: &[String], cwd: &Path) -> Option<Invocation> {
    let start = words.iter().position(|w| {
        Path::new(w)
            .file_name()
            .is_some_and(|n| n == "rustc" || n == "rustc.exe")
    })?;
    let mut inv = Invocation::default();
    let mut i = start + 1;
    while i < words.len() {
        let w = &words[i];
        let next = words.get(i + 1);
        match w.as_str() {
            "--crate-name" => {
                inv.crate_name = next?.clone();
                i += 1;
            }
            "--crate-type" => {
                inv.crate_types.push(next?.clone());
                i += 1;
            }
            "--out-dir" => {
                inv.out_dir = PathBuf::from(next?);
                i += 1;
            }
            "--test" => inv.test = true,
            "--cfg" => {
                let v = next?;
                if let Some(f) = v.strip_prefix("feature=") {
                    inv.features.push(f.trim_matches('"').to_string());
                }
                i += 1;
            }
            "--extern" => {
                let v = next?;
                if let Some((left, path)) = v.split_once('=') {
                    let name = left.rsplit(':').next().unwrap_or(left);
                    inv.externs.push((name.to_string(), path.to_string()));
                }
                i += 1;
            }
            "-C" => {
                let v = next?;
                if let Some(m) = v.strip_prefix("metadata=") {
                    inv.metadata = m.to_string();
                } else if let Some(s) = v.strip_prefix("extra-filename=") {
                    inv.suffix = s.to_string();
                }
                i += 1;
            }
            _ if !w.starts_with('-') && w.ends_with(".rs") && inv.src.as_os_str().is_empty() => {
                inv.src = cwd.join(w);
            }
            _ => {}
        }
        i += 1;
    }
    inv.features.sort();
    inv.crate_types.sort();
    Some(inv)
}

#[derive(Debug, Clone)]
struct Artifact {
    package: PackageId,
    kind: String,
    crate_name: String,
    crate_types: Vec<String>,
    src: PathBuf,
    test: bool,
    features: Vec<String>,
    filenames: Vec<String>,
    executable: Option<String>,
}

fn parse_artifact(v: &Json) -> Option<Artifact> {
    if v["reason"].as_str() != Some("compiler-artifact") {
        return None;
    }
    let strs = |x: &Json| -> Vec<String> {
        x.as_array()
            .into_iter()
            .flatten()
            .filter_map(Json::as_str)
            .map(str::to_string)
            .collect()
    };
    let mut features = strs(&v["features"]);
    features.sort();
    let mut crate_types = strs(&v["target"]["crate_types"]);
    crate_types.sort();
    Some(Artifact {
        package: PackageId(v["package_id"].as_str()?.to_string()),
        kind: strs(&v["target"]["kind"])
            .first()
            .cloned()
            .unwrap_or_default(),
        crate_name: v["target"]["name"].as_str()?.replace('-', "_"),
        crate_types,
        src: PathBuf::from(v["target"]["src_path"].as_str()?),
        test: v["profile"]["test"].as_bool().unwrap_or(false),
        features,
        filenames: strs(&v["filenames"]),
        executable: v["executable"].as_str().map(str::to_string),
    })
}

fn same_path(a: &Path, b: &Path) -> bool {
    a == b || matches!((fs::canonicalize(a), fs::canonicalize(b)), (Ok(x), Ok(y)) if x == y)
}

pub fn host_triple() -> Result<TargetTriple, String> {
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    let out = Command::new(rustc)
        .arg("-vV")
        .output()
        .map_err(|e| format!("rustc -vV: {e}"))?;
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .find_map(|l| l.strip_prefix("host: "))
        .map(|h| TargetTriple(h.trim().to_string()))
        .ok_or_else(|| "rustc -vV printed no host".into())
}

pub fn sha256_file(p: &Path) -> Result<String, String> {
    let bytes = fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(format!("sha256:{:x}", Sha256::digest(&bytes)))
}

/// A target directory and every rustc invocation that has written to it.
#[derive(Debug)]
pub struct BuildDir {
    path: PathBuf,
    seen: Vec<Invocation>,
}

impl BuildDir {
    /// `path` must not exist: nobody watched what is in an older directory
    /// being compiled.
    pub fn new(path: PathBuf) -> Result<Self, String> {
        if path.exists() {
            return Err(format!(
                "{} exists: a capture needs a fresh target directory",
                path.display()
            ));
        }
        Ok(Self {
            path,
            seen: Vec::new(),
        })
    }
}

/// Build one root into `dir` and capture its receipt.
pub fn capture(
    w: &Workspace,
    root: &RootSpec,
    dir: &mut BuildDir,
    triple: &TargetTriple,
    env: &CargoEnv,
) -> Result<BuildReceipt, String> {
    let mut args: Vec<String> = if root.test {
        vec!["test".into(), "--no-run".into()]
    } else {
        vec!["build".into()]
    };
    args.extend(["-v", "--message-format=json", "-p"].map(String::from));
    args.push(root.package.clone());
    match root.target.split_once(':') {
        Some(("bin", name)) => args.extend(["--bin".into(), name.to_string()]),
        None if root.target == "lib" => args.push("--lib".into()),
        _ => {
            return Err(format!(
                "root {}: target {:?} is not lib or bin:<name>",
                root.id, root.target
            ));
        }
    }
    if !root.features.is_empty() {
        args.extend(["--features".into(), root.features.join(",")]);
    }
    match root.profile.as_str() {
        "dev" => {}
        "release" => args.push("--release".into()),
        p => {
            return Err(format!(
                "root {}: profile {p:?} is not dev or release",
                root.id
            ));
        }
    }
    let out = env
        .command(
            &w.root,
            &args.iter().map(String::as_str).collect::<Vec<_>>(),
        )
        .arg("--target-dir")
        .arg(&dir.path)
        .output()
        .map_err(|e| format!("cargo {}: {e}", args.join(" ")))?;
    let stderr = String::from_utf8_lossy(&out.stderr);
    // A build that fails has still compiled units that a later root may use.
    for l in stderr.lines() {
        if let Some(l) = l.trim_start().strip_prefix("Running `")
            && let Some(i) =
                parse_invocation(&shell_words(l.strip_suffix('`').unwrap_or(l)), &w.root)
            && !dir.seen.contains(&i)
        {
            dir.seen.push(i);
        }
    }
    if !out.status.success() {
        let tail: Vec<&str> = stderr
            .lines()
            .filter(|l| !l.trim_start().starts_with("Running"))
            .collect();
        return Err(format!(
            "cargo {} failed: {}",
            args.join(" "),
            tail[tail.len().saturating_sub(6)..].join(" | ")
        ));
    }
    let artifacts: Vec<Artifact> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| serde_json::from_str::<Json>(l).ok())
        .filter_map(|v| parse_artifact(&v))
        .collect();
    let root_pkg = w.members.get(&root.package).ok_or_else(|| {
        format!(
            "root {}: {} is not a workspace member",
            root.id, root.package
        )
    })?;
    let mut units: Vec<Unit> = Vec::new();
    let mut by_file: BTreeMap<&str, usize> = BTreeMap::new();
    let mut matched: Vec<Option<&Invocation>> = Vec::new();
    for a in &artifacts {
        let mut cands: Vec<&Invocation> = dir
            .seen
            .iter()
            .filter(|i| {
                i.crate_name == a.crate_name
                    && i.test == a.test
                    && i.features == a.features
                    // A `--test` unit's rustc line carries no --crate-type.
                    && (i.test || i.crate_types == a.crate_types)
                    && same_path(&i.src, &a.src)
                    && i.fits(&a.filenames)
            })
            .collect();
        if cands.len() > 1 {
            cands.retain(|i| a.filenames.iter().any(|f| i.holds(f)));
        }
        let inv = (cands.len() == 1).then(|| cands[0]);
        let id = match inv {
            Some(i) if !i.metadata.is_empty() => format!("{}-{}", i.crate_name, i.metadata),
            _ => format!("{}-unobserved-{}", a.crate_name, units.len()),
        };
        for f in &a.filenames {
            by_file.insert(f.as_str(), units.len());
        }
        units.push(Unit {
            id,
            package: a.package.clone(),
            kind: a.kind.clone(),
            crate_name: a.crate_name.clone(),
            test: a.test,
            features: a.features.clone(),
            outputs: a
                .filenames
                .iter()
                .filter_map(|f| {
                    Path::new(f)
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                })
                .collect(),
            deps: Vec::new(),
            invoked: inv.is_some(),
        });
        matched.push(inv);
    }
    let mut unresolved = Vec::new();
    for (ui, inv) in matched.iter().enumerate() {
        let Some(inv) = inv else { continue };
        let mut deps = Vec::new();
        for (name, path) in &inv.externs {
            match by_file.get(path.as_str()) {
                Some(&di) => deps.push((name.clone(), units[di].id.clone())),
                None => unresolved.push(format!(
                    "{} --extern {name}={}",
                    units[ui].id,
                    Path::new(path)
                        .file_name()
                        .map_or(String::new(), |n| n.to_string_lossy().into_owned())
                )),
            }
        }
        deps.sort();
        units[ui].deps = deps;
    }
    let want_kind = if root.target == "lib" { "lib" } else { "bin" };
    let bin_name = root
        .target
        .strip_prefix("bin:")
        .map(|n| n.replace('-', "_"));
    let roots: Vec<usize> = artifacts
        .iter()
        .enumerate()
        .filter(|(_, a)| {
            &a.package == root_pkg
                && a.test == root.test
                && (a.kind == want_kind
                    || a.crate_types
                        .iter()
                        .any(|t| t == want_kind || (want_kind == "lib" && t == "rlib")))
                && bin_name.as_ref().is_none_or(|n| &a.crate_name == n)
        })
        .map(|(i, _)| i)
        .collect();
    let (root_unit, binary, binary_sha256) = match roots.as_slice() {
        [i] => {
            let a = &artifacts[*i];
            let file = a
                .executable
                .clone()
                .or_else(|| a.filenames.iter().find(|f| f.ends_with(".rlib")).cloned())
                .ok_or_else(|| format!("root {}: the root unit emitted no binary", root.id))?;
            let rel = Path::new(&file)
                .strip_prefix(&dir.path)
                .map_or(file.clone(), |p| p.to_string_lossy().into_owned());
            (units[*i].id.clone(), rel, sha256_file(Path::new(&file))?)
        }
        _ => (String::new(), String::new(), String::new()),
    };
    units.sort_by(|a, b| a.id.cmp(&b.id));
    unresolved.sort();
    Ok(BuildReceipt {
        root: root.clone(),
        target: triple.clone(),
        cargo_args: args,
        binary,
        binary_sha256,
        root_unit,
        units,
        unresolved_externs: unresolved,
    })
}

fn unit_violation(rule: &str, root: &RootSpec, w: &Workspace, detail: String) -> ClosureViolation {
    ClosureViolation {
        rule: RuleRef(rule.into()),
        edge: None,
        package: w.members.get(&root.package).cloned(),
        detail: format!("{}: {detail}", root.id),
    }
}

/// The closure a receipt proves for `root`, and its `units/*` violations.
pub fn closure(
    root: &RootSpec,
    receipt: &BuildReceipt,
    evidence: BuildReceiptRef,
    w: &Workspace,
) -> (BuildClosure, Vec<ClosureViolation>) {
    let mut v = Vec::new();
    let units: BTreeMap<&str, &Unit> = receipt.units.iter().map(|u| (u.id.as_str(), u)).collect();
    let root_pkg = w
        .members
        .get(&root.package)
        .cloned()
        .unwrap_or(PackageId(root.package.clone()));
    let ru = units.get(receipt.root_unit.as_str()).copied();
    if units.len() != receipt.units.len() {
        v.push(unit_violation(
            "units/incomplete-evidence",
            root,
            w,
            "ambiguous duplicate unit ID".into(),
        ));
    }
    // IDs and lanes may label the same build differently. A different
    // target, profile or feature set can change every edge below it.
    let selected = &receipt.root;
    if selected.package != root.package
        || selected.target != root.target
        || selected.profile != root.profile
        || selected.features.iter().collect::<BTreeSet<_>>()
            != root.features.iter().collect::<BTreeSet<_>>()
        || (root.test && (!selected.test || ru.is_some_and(|u| !u.test)))
    {
        v.push(unit_violation(
            "units/incomplete-evidence",
            root,
            w,
            format!("receipt selection differs from requested build: {selected:?}"),
        ));
    }
    if let Some(unit) = ru {
        let matches_target = match root.target.strip_prefix("bin:") {
            Some(bin) => unit.kind == "bin" && unit.crate_name == bin.replace('-', "_"),
            None => root.target == "lib" && matches!(unit.kind.as_str(), "lib" | "rlib"),
        };
        let missing = root
            .features
            .iter()
            .find(|f| !f.contains('/') && !unit.features.contains(f));
        if !matches_target || missing.is_some() {
            v.push(unit_violation(
                "units/incomplete-evidence",
                root,
                w,
                format!(
                    "unit {} does not prove selected target {} and features {:?}",
                    unit.id, root.target, root.features
                ),
            ));
        }
    }
    match ru {
        None => v.push(unit_violation(
            "units/incomplete-evidence",
            root,
            w,
            "the receipt has no root unit".into(),
        )),
        Some(u) if u.test && !root.test => {
            #[cfg(feature = "mut-po-suite-1-deps-accept-any-receipt")]
            {
                eprintln!(
                    "MUTANT_ACTIVATED: mut-po-suite-1-deps-accept-any-receipt (accepting test root unit {} for production root {})",
                    u.id, root.id
                );
            }
            #[cfg(not(feature = "mut-po-suite-1-deps-accept-any-receipt"))]
            v.push(unit_violation(
                "units/test-root-for-production",
                root,
                w,
                format!(
                    "receipt root unit {} is a test build; it cannot qualify the production root",
                    u.id
                ),
            ));
        }
        Some(u) if u.package != root_pkg => v.push(unit_violation(
            "units/incomplete-evidence",
            root,
            w,
            format!("receipt root unit {} belongs to another package", u.id),
        )),
        Some(_) => {}
    }
    if receipt.root.test
        && !root.test
        && !v
            .iter()
            .any(|x| x.rule.0 == "units/test-root-for-production")
    {
        #[cfg(feature = "mut-po-suite-1-deps-accept-any-receipt")]
        {
            eprintln!(
                "MUTANT_ACTIVATED: mut-po-suite-1-deps-accept-any-receipt (accepting test-root receipt {} for production root {})",
                receipt.root.id, root.id
            );
        }
        #[cfg(not(feature = "mut-po-suite-1-deps-accept-any-receipt"))]
        v.push(unit_violation(
            "units/test-root-for-production",
            root,
            w,
            "the receipt was captured for a test root".into(),
        ));
    }
    if receipt.binary_sha256.is_empty() {
        v.push(unit_violation(
            "units/incomplete-evidence",
            root,
            w,
            "no emitted binary digest".into(),
        ));
    }
    for u in &receipt.units {
        if !w.packages.contains_key(&u.package) {
            v.push(unit_violation(
                "units/incomplete-evidence",
                root,
                w,
                format!("unit {} has unknown package identity {}", u.id, u.package.0),
            ));
        }
        if !u.invoked {
            v.push(unit_violation(
                "units/incomplete-evidence",
                root,
                w,
                format!("unit {} has no observed rustc invocation", u.id),
            ));
        }
        for (name, d) in &u.deps {
            if !units.contains_key(d.as_str()) {
                v.push(unit_violation(
                    "units/incomplete-evidence",
                    root,
                    w,
                    format!(
                        "unit {} --extern {name} names unit {d}, absent from the receipt",
                        u.id
                    ),
                ));
            }
        }
    }
    for x in &receipt.unresolved_externs {
        v.push(unit_violation(
            "units/incomplete-evidence",
            root,
            w,
            format!("unresolved {x}"),
        ));
    }
    // Target closure: --extern edges from the root unit, not into proc macros.
    #[cfg(feature = "mut-po-suite-1-deps-manifest-only")]
    let optional_declared_edges: BTreeSet<(&PackageId, &PackageId)> = w
        .declared
        .iter()
        .filter(|e| e.kind == DependencyKind::Normal && !e.feature.is_empty())
        .map(|e| (&e.from, &e.to))
        .collect();
    let mut target_units = BTreeSet::new();
    let mut host_roots: Vec<&Unit> = receipt
        .units
        .iter()
        .filter(|u| u.kind == "custom-build")
        .collect();
    let mut edges = BTreeSet::new();
    let dep_kind = if root.test {
        DependencyKind::Dev
    } else {
        DependencyKind::Normal
    };
    if let Some(u) = ru {
        let mut q = VecDeque::from([u]);
        target_units.insert(u.id.as_str());
        while let Some(u) = q.pop_front() {
            for (_, d) in &u.deps {
                let Some(&du) = units.get(d.as_str()) else {
                    continue;
                };
                if du.kind == "proc-macro" {
                    host_roots.push(du);
                    continue;
                }
                #[cfg(feature = "mut-po-suite-1-deps-manifest-only")]
                if optional_declared_edges.contains(&(&u.package, &du.package)) {
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-po-suite-1-deps-manifest-only (skipping feature-resolved edge {} -> {} in root {})",
                        pkg_name(&w.packages, &u.package),
                        pkg_name(&w.packages, &du.package),
                        root.id
                    );
                    continue;
                }
                let kind = if std::ptr::eq(u, ru.unwrap_or(u)) {
                    dep_kind
                } else {
                    DependencyKind::Normal
                };
                edges.insert(DependencyEdge {
                    from: u.package.clone(),
                    to: du.package.clone(),
                    kind,
                });
                if target_units.insert(du.id.as_str()) {
                    q.push_back(du);
                }
            }
        }
    }
    let mut host_units = BTreeSet::new();
    let mut host_edges = BTreeSet::new();
    let mut q: VecDeque<&Unit> = host_roots.into_iter().collect();
    while let Some(u) = q.pop_front() {
        if !host_units.insert(u.id.as_str()) {
            continue;
        }
        for (_, d) in &u.deps {
            if let Some(&du) = units.get(d.as_str()) {
                host_edges.insert(DependencyEdge {
                    from: u.package.clone(),
                    to: du.package.clone(),
                    kind: DependencyKind::Build,
                });
                q.push_back(du);
            }
        }
    }
    let pkgs = |ids: &BTreeSet<&str>| -> Vec<PackageId> {
        ids.iter()
            .filter_map(|i| units.get(i).map(|u| u.package.clone()))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    };
    let mut package_features: BTreeMap<PackageId, BTreeSet<String>> = BTreeMap::new();
    for uid in &target_units {
        if let Some(u) = units.get(uid) {
            let entry = package_features.entry(u.package.clone()).or_default();
            for feat in &u.features {
                entry.insert(feat.clone());
            }
        }
    }
    let package_features: BTreeMap<PackageId, Vec<String>> = package_features
        .into_iter()
        .map(|(k, vs)| (k, vs.into_iter().collect()))
        .collect();
    // `cargo metadata` lists the default-feature resolve, so a package only this root's features
    // pull in is absent from it. Name those from their IDs, or every rule that matches a name
    // (the bans, asup/count, source/identity) would silently skip them.
    let resolved_packages = pkgs(&target_units);
    let host_packages = pkgs(&host_units);
    let mut packages = w.packages.clone();
    for id in resolved_packages.iter().chain(&host_packages) {
        packages
            .entry(id.clone())
            .or_insert_with(|| package_from_id(&id.0));
    }
    v.sort();
    v.dedup();
    let c = BuildClosure {
        root_id: root.id.clone(),
        root: root_pkg.clone(),
        target: receipt.target.clone(),
        profile: ProfileId(if root.test {
            "test".into()
        } else {
            root.profile.clone()
        }),
        licence_lane: LaneId(root.lane.clone()),
        features: root.features.clone(),
        resolved_packages,
        resolved_edges: edges.into_iter().filter(|e| e.from != e.to).collect(),
        host_packages,
        host_edges: host_edges.into_iter().filter(|e| e.from != e.to).collect(),
        root_unit: BuildUnitRef {
            unit: receipt.root_unit.clone(),
            package: root_pkg,
        },
        unit_evidence: evidence,
        eligible: v.is_empty(),
        asupersync: root.asupersync.clone(),
        packages,
        package_features,
    };
    (c, v)
}

// ------------------------------------------------------------ the check

#[derive(Debug, Clone)]
pub struct Options {
    pub workspace: PathBuf,
    pub topology: PathBuf,
    pub rules: PathBuf,
    pub out: PathBuf,
    /// Only these root IDs (all when empty).
    pub roots: Vec<String>,
    pub fixture: Option<String>,
    pub cargo: CargoEnv,
    /// Root ID -> a previously captured receipt to evaluate instead of
    /// building (receipt replay; its binary digest is taken as recorded).
    pub receipts_in: BTreeMap<String, PathBuf>,
}

/// One reported violation, rendered for output.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    pub rule: String,
    pub root: Option<String>,
    pub package: Option<String>,
    pub edge: Option<(String, String, String)>,
    pub detail: String,
}

#[derive(Debug, Clone, Default)]
pub struct Report {
    pub target: String,
    pub fixture: Option<String>,
    pub closures: Vec<Json>,
    pub findings: Vec<Finding>,
    pub rule_names: Vec<String>,
    pub ineligible: usize,
    /// (root id, receipt) for every captured root.
    pub receipts: Vec<(String, BuildReceipt)>,
    pub closures_raw: Vec<BuildClosure>,
}

impl Report {
    pub fn rules_hit(&self) -> BTreeSet<&str> {
        self.findings.iter().map(|f| f.rule.as_str()).collect()
    }
    pub fn line(&self, f: &Finding) -> Json {
        let profile = self
            .closures_raw
            .iter()
            .find(|c| Some(&c.root_id) == f.root.as_ref())
            .map(|c| c.profile.0.clone());
        json!({
            "check": "check-deps",
            "rule": f.rule,
            "root": f.root,
            "target": f.root.as_ref().map(|_| self.target.clone()),
            "profile": profile,
            "edge": f.edge.as_ref().map(|(a, b, k)| json!({"from": a, "to": b, "kind": k})),
            "package": f.package,
            "fixture": self.fixture,
            "detail": f.detail,
        })
    }
    pub fn to_json(&self) -> Json {
        let mut findings = self.findings.clone();
        findings.sort();
        json!({
            "check": "check-deps",
            "target": self.target,
            "fixture": self.fixture,
            "rules": self.rule_names,
            "closures": self.closures,
            "ineligible": self.ineligible,
            "violations": findings.len(),
            "details": findings.iter().map(|f| self.line(f)).collect::<Vec<_>>(),
        })
    }
    pub fn exit(&self) -> u8 {
        if self.findings.is_empty() && self.ineligible == 0 {
            EXIT_OK
        } else {
            EXIT_VIOLATIONS
        }
    }
}

fn finding(
    v: &ClosureViolation,
    root: Option<&str>,
    packages: &BTreeMap<PackageId, PackageInfo>,
) -> Finding {
    let show = |id: &PackageId| display(packages.get(id), id);
    Finding {
        rule: v.rule.0.clone(),
        root: root.map(str::to_string),
        package: v.package.as_ref().map(show),
        edge: v
            .edge
            .as_ref()
            .map(|e| (show(&e.from), show(&e.to), kind_name(e.kind).to_string())),
        detail: v.detail.clone(),
    }
}

pub fn load_topology(p: &Path) -> Result<Topology, String> {
    let t: Topology =
        toml::from_str(&fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?)
            .map_err(|e| format!("{}: {e}", p.display()))?;
    let mut ids = BTreeSet::new();
    for r in &t.root {
        if !ids.insert(&r.id) {
            return Err(format!("{}: root {} is declared twice", p.display(), r.id));
        }
    }
    Ok(t)
}

pub fn load_rules(p: &Path) -> Result<RuleFile, String> {
    toml::from_str(&fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?)
        .map_err(|e| format!("{}: {e}", p.display()))
}

/// A target directory that does not exist yet (never reused or removed).
fn fresh_dir(base: &Path, name: &str) -> PathBuf {
    let mut n = 0;
    loop {
        let p = base.join(format!("{name}-{n}"));
        if !p.exists() {
            return p;
        }
        n += 1;
    }
}

/// Usage or registry errors are `Err((EXIT_USAGE, …))`; I/O `Err((EXIT_IO, …))`.
pub fn run(opt: &Options) -> Result<Report, (u8, String)> {
    let topology = load_topology(&opt.topology).map_err(|e| (EXIT_USAGE, e))?;
    let rule_file = load_rules(&opt.rules).map_err(|e| (EXIT_USAGE, e))?;
    let mut rules = rules(&rule_file).map_err(|e| (EXIT_USAGE, e))?;
    for r in &mut rules {
        r.rule.bind(&opt.workspace).map_err(|e| (EXIT_USAGE, e))?;
    }
    for id in &opt.roots {
        if !topology.root.iter().any(|r| &r.id == id) {
            return Err((
                EXIT_USAGE,
                format!("--root {id} is not declared in {}", opt.topology.display()),
            ));
        }
    }
    let mut w = metadata(&opt.workspace, &opt.cargo).map_err(|e| (EXIT_USAGE, e))?;
    let triple = host_triple().map_err(|e| (EXIT_IO, e))?;
    let receipts_dir = opt.out.join("receipts");
    let build_dir = opt.out.join("build");
    fs::create_dir_all(&receipts_dir)
        .map_err(|e| (EXIT_IO, format!("{}: {e}", receipts_dir.display())))?;
    let mut report = Report {
        target: triple.0.clone(),
        fixture: opt.fixture.clone(),
        rule_names: rules.iter().map(|r| r.rule.name().to_string()).collect(),
        ..Report::default()
    };
    report.rule_names.extend(
        [
            "topology/undeclared-edge",
            draw_key::RULE,
            mow::RULE,
            live::RULE,
            movement::RULE,
            "units/incomplete-evidence",
            "units/test-root-for-production",
        ]
        .map(String::from),
    );
    report.rule_names.sort();
    for v in undeclared_edges(&w, &topology) {
        report.findings.push(finding(&v, None, &w.packages));
    }
    for v in check_draw_key(&w)
        .into_iter()
        .chain(check_mow_ids(&w))
        .chain(check_live_boundary(&w))
        .chain(check_movement_conduit(&w))
    {
        report.findings.push(finding(&v, None, &w.packages));
    }
    for r in rules.iter().filter(|r| r.scope == Scope::Target) {
        for v in r.rule.check_declared(&w.declared, &w.packages) {
            report.findings.push(finding(&v, None, &w.packages));
        }
        for v in r.rule.check_workspace(&w) {
            report.findings.push(finding(&v, None, &w.packages));
        }
    }
    let mut index = Vec::new();
    let mut dir = BuildDir::new(fresh_dir(&build_dir, "roots")).map_err(|e| (EXIT_IO, e))?;
    for root in topology
        .root
        .iter()
        .filter(|r| opt.roots.is_empty() || opt.roots.contains(&r.id))
    {
        if !w.members.contains_key(&root.package) {
            return Err((
                EXIT_USAGE,
                format!(
                    "root {}: {} is not a workspace member",
                    root.id, root.package
                ),
            ));
        }
        let presented = opt.receipts_in.get(&root.id);
        let got = match presented {
            Some(p) => fs::read_to_string(p)
                .map_err(|e| format!("{}: {e}", p.display()))
                .and_then(|t| {
                    serde_json::from_str::<BuildReceipt>(&t)
                        .map_err(|e| format!("{}: {e}", p.display()))
                }),
            None => capture(&w, root, &mut dir, &triple, &opt.cargo),
        };
        let receipt = match got {
            Ok(r) => r,
            Err(e) => {
                report.ineligible += 1;
                report.findings.push(finding(
                    &unit_violation(
                        "units/incomplete-evidence",
                        root,
                        &w,
                        format!("no unit evidence: {e}"),
                    ),
                    Some(&root.id),
                    &w.packages,
                ));
                report
                    .closures
                    .push(json!({"root": root.id, "eligible": false}));
                continue;
            }
        };
        // Default metadata omits non-members activated only by a selected
        // feature. Resolve those identities before matching names. Never use
        // the union of metadata edges as the linked target graph.
        if !root.features.is_empty()
            && receipt
                .units
                .iter()
                .any(|u| !w.packages.contains_key(&u.package))
        {
            match metadata_for(&opt.workspace, &opt.cargo, Some(root)) {
                Ok(selected) => w.packages.extend(selected.packages),
                Err(e) => eprintln!("check-deps: metadata for {}: {e}", root.id),
            }
        }
        let text =
            serde_json::to_string_pretty(&receipt).map_err(|e| (EXIT_IO, e.to_string()))? + "\n";
        let path = receipts_dir.join(format!("{}.json", root.id));
        fs::write(&path, &text).map_err(|e| (EXIT_IO, format!("{}: {e}", path.display())))?;
        let evidence = BuildReceiptRef {
            path: format!("receipts/{}.json", root.id),
            sha256: format!("sha256:{:x}", Sha256::digest(text.as_bytes())),
            binary_sha256: receipt.binary_sha256.clone(),
        };
        index.push(json!({"root": root.id, "receipt": evidence.path, "sha256": evidence.sha256, "binary": receipt.binary, "binary_sha256": evidence.binary_sha256}));
        let (mut c, mut unit_v) = closure(root, &receipt, evidence, &w);
        if receipt.target != triple {
            c.eligible = false;
            unit_v.push(unit_violation(
                "units/incomplete-evidence",
                root,
                &w,
                format!(
                    "receipt target {} is not the selected target {}",
                    receipt.target.0, triple.0
                ),
            ));
        }
        for v in &unit_v {
            report
                .findings
                .push(finding(v, Some(&root.id), &w.packages));
        }
        if c.eligible {
            let host = c.host_view();
            for r in &rules {
                let view = if r.scope == Scope::Host { &host } else { &c };
                if let Err(v) = r.rule.check(view) {
                    report
                        .findings
                        .push(finding(&v, Some(&root.id), &w.packages));
                }
            }
        } else {
            report.ineligible += 1;
        }
        let show = |ids: &[PackageId]| {
            ids.iter()
                .map(|p| display(w.packages.get(p), p))
                .collect::<Vec<_>>()
        };
        report.closures.push(json!({
            "root": root.id,
            "package": root.package,
            "target_spec": root.target,
            "features": root.features,
            "profile": c.profile.0,
            "lane": root.lane,
            "asupersync": root.asupersync,
            "eligible": c.eligible,
            "packages": show(&c.resolved_packages),
            "host_packages": show(&c.host_packages),
            "edges": c.resolved_edges.len(),
            "receipt": c.unit_evidence.path,
            "evidence": if presented.is_some() { "presented" } else { "captured" },
        }));
        report.receipts.push((root.id.clone(), receipt));
        report.closures_raw.push(c);
    }
    report.findings.sort();
    report.findings.dedup();
    let idx = opt.out.join("receipts.json");
    fs::write(&idx, format!("{:#}\n", Json::Array(index)))
        .map_err(|e| (EXIT_IO, format!("{}: {e}", idx.display())))?;
    Ok(report)
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct VariantSpec {
    mode: String,
    source_variant: String,
    root: String,
    #[serde(default)]
    drop_unit_crate: Option<String>,
}

fn is_safe_segment(s: &str) -> bool {
    !s.is_empty()
        && s != "."
        && s != ".."
        && !s.contains('/')
        && !s.contains('\\')
        && !s.contains('\0')
}

/// Parameters for [`run_fixture_variant`].
#[derive(Debug, Clone, Copy)]
pub struct FixtureRun<'a> {
    pub base_dir: &'a Path,
    pub fixture: &'a str,
    pub variant: &'a str,
    pub out_dir: &'a Path,
    pub roots: &'a [String],
    pub cargo: &'a CargoEnv,
    pub receipts_in: &'a BTreeMap<String, PathBuf>,
}

/// Resolve `xtask/fixtures/<fixture>/<variant>` (or `fixtures/<fixture>/<variant>`
/// when invoked from `xtask/`) and run `check-deps` on that variant.
pub fn run_fixture_variant(req: &FixtureRun<'_>) -> Result<Report, (u8, String)> {
    let FixtureRun {
        base_dir,
        fixture,
        variant,
        out_dir,
        roots: roots_override,
        cargo,
        receipts_in,
    } = *req;
    if !is_safe_segment(fixture) {
        return Err((EXIT_USAGE, format!("invalid --fixture name {fixture:?}")));
    }
    if !is_safe_segment(variant) {
        return Err((EXIT_USAGE, format!("invalid --variant name {variant:?}")));
    }
    if fixture == "id57" {
        return pure::fixtures::run(req);
    }
    let candidate_a = base_dir.join("xtask/fixtures").join(fixture);
    let candidate_b = base_dir.join("fixtures").join(fixture);
    let fixtures_root = if candidate_a.is_dir() {
        candidate_a
    } else if candidate_b.is_dir() {
        candidate_b
    } else {
        return Err((
            EXIT_USAGE,
            format!(
                "fixture {fixture:?} not found under {} or {}",
                candidate_a.display(),
                candidate_b.display()
            ),
        ));
    };
    let variant_dir = fixtures_root.join(variant);
    if !variant_dir.is_dir() {
        return Err((
            EXIT_USAGE,
            format!(
                "variant {variant:?} not found under {}",
                fixtures_root.display()
            ),
        ));
    }

    let label = format!("{fixture}/{variant}");
    let spec_path = variant_dir.join("variant.toml");
    if !spec_path.is_file() {
        let opt = Options {
            workspace: variant_dir.clone(),
            topology: variant_dir.join("topology.toml"),
            rules: variant_dir.join("closure_rules.toml"),
            out: out_dir.to_path_buf(),
            roots: roots_override.to_vec(),
            fixture: Some(label),
            cargo: cargo.clone(),
            receipts_in: receipts_in.clone(),
        };
        return run(&opt);
    }

    let spec_text = fs::read_to_string(&spec_path)
        .map_err(|e| (EXIT_IO, format!("{}: {e}", spec_path.display())))?;
    let spec: VariantSpec = toml::from_str(&spec_text)
        .map_err(|e| (EXIT_USAGE, format!("{}: {e}", spec_path.display())))?;
    if !is_safe_segment(&spec.source_variant) {
        return Err((
            EXIT_USAGE,
            format!("invalid source_variant {:?}", spec.source_variant),
        ));
    }
    let src_dir = fixtures_root.join(&spec.source_variant);
    if !src_dir.is_dir() {
        return Err((
            EXIT_USAGE,
            format!("source_variant directory {} missing", src_dir.display()),
        ));
    }
    let src_topology_path = src_dir.join("topology.toml");
    let src_topology = load_topology(&src_topology_path).map_err(|e| (EXIT_USAGE, e))?;
    let prod_root = src_topology
        .root
        .iter()
        .find(|r| r.id == spec.root)
        .ok_or_else(|| {
            (
                EXIT_USAGE,
                format!(
                    "variant {label}: root {:?} not declared in {}",
                    spec.root,
                    src_topology_path.display()
                ),
            )
        })?
        .clone();
    let w = metadata(&src_dir, cargo).map_err(|e| (EXIT_USAGE, e))?;
    let triple = host_triple().map_err(|e| (EXIT_IO, e))?;
    fs::create_dir_all(out_dir).map_err(|e| (EXIT_IO, format!("{}: {e}", out_dir.display())))?;

    let presented_path = match spec.mode.as_str() {
        "test-root-receipt" => {
            let mut test_root = prod_root.clone();
            test_root.id = format!("{}-test", prod_root.id);
            test_root.test = true;
            let test_receipt =
                BuildDir::new(fresh_dir(&out_dir.join("capture-test"), &test_root.id))
                    .and_then(|mut dir| capture(&w, &test_root, &mut dir, &triple, cargo))
                    .map_err(|e| (EXIT_IO, format!("variant {label} test capture: {e}")))?;
            let path = out_dir.join(format!("presented-{}-test.json", prod_root.id));
            let text = serde_json::to_string_pretty(&test_receipt)
                .map_err(|e| (EXIT_IO, e.to_string()))?
                + "\n";
            fs::write(&path, text).map_err(|e| (EXIT_IO, format!("{}: {e}", path.display())))?;
            path
        }
        "incomplete-evidence" => {
            let drop_crate = spec.drop_unit_crate.as_deref().ok_or_else(|| {
                (
                    EXIT_USAGE,
                    format!("variant {label}: incomplete-evidence requires drop_unit_crate"),
                )
            })?;
            let mut prod_receipt =
                BuildDir::new(fresh_dir(&out_dir.join("capture-prod"), &prod_root.id))
                    .and_then(|mut dir| capture(&w, &prod_root, &mut dir, &triple, cargo))
                    .map_err(|e| (EXIT_IO, format!("variant {label} prod capture: {e}")))?;
            let before = prod_receipt.units.len();
            prod_receipt.units.retain(|u| u.crate_name != drop_crate);
            if prod_receipt.units.len() == before {
                return Err((
                    EXIT_USAGE,
                    format!(
                        "variant {label}: unit crate `{drop_crate}` was not found in captured receipt for `{}`",
                        prod_root.id
                    ),
                ));
            }
            let path = out_dir.join(format!("presented-{}-incomplete.json", prod_root.id));
            let text = serde_json::to_string_pretty(&prod_receipt)
                .map_err(|e| (EXIT_IO, e.to_string()))?
                + "\n";
            fs::write(&path, text).map_err(|e| (EXIT_IO, format!("{}: {e}", path.display())))?;
            path
        }
        other => {
            return Err((
                EXIT_USAGE,
                format!("variant {label}: unknown mode {other:?}"),
            ));
        }
    };

    let mut presented = receipts_in.clone();
    presented.insert(prod_root.id.clone(), presented_path);
    let roots = if roots_override.is_empty() {
        vec![prod_root.id]
    } else {
        roots_override.to_vec()
    };
    let opt = Options {
        workspace: src_dir.clone(),
        topology: src_topology_path,
        rules: src_dir.join("closure_rules.toml"),
        out: out_dir.to_path_buf(),
        roots,
        fixture: Some(label),
        cargo: cargo.clone(),
        receipts_in: presented,
    };
    run(&opt)
}

// A crate with an unresolved import cannot supply a linked-unit receipt.
// Scan it with the same source rules as the full check. This report has no
// closures or receipts and is never input to the unit-graph verifier.
fn check_imports(dir: &Path, report: &Path) -> Result<u8, String> {
    let manifest: toml::Value =
        toml::from_str(&fs::read_to_string(dir.join("Cargo.toml")).map_err(|e| e.to_string())?)
            .map_err(|e| format!("invalid Cargo.toml: {e}"))?;
    let name = manifest
        .get("package")
        .and_then(|p| p.get("name"))
        .and_then(toml::Value::as_str)
        .ok_or("missing package name")?;
    if !dir.join("src/lib.rs").is_file() {
        return Err(format!("{name}: missing library source"));
    }
    let config = load_rules(Path::new("registries/closure_rules.toml"))?;
    rules(&config)?;
    let layer_of = layers(&config)?;
    let mut checked = Vec::new();
    let mut findings = Vec::new();
    for rule in &config.rule {
        if rule.kind != "forbid-rust-edge"
            || !Matcher::new(&rule.from, &rule.from_layers, &layer_of).hit(name)
        {
            continue;
        }
        checked.push(&rule.name);
        let to = Matcher::new(&rule.to, &rule.to_layers, &layer_of);
        for (target, detail) in ForbidEdge::scan_imports(dir, dir, &to)? {
            findings.push(json!({"rule": rule.name, "from": name, "to": target, "detail": detail}));
        }
    }
    if checked.is_empty() {
        return Err(format!("no registered import rules for {name}"));
    }
    let data = json!({"scope": "source-imports", "package": name, "checked": checked, "findings": findings});
    fs::File::create_new(report)
        .and_then(|mut f| writeln!(f, "{data}"))
        .map_err(|e| format!("{}: {e}", report.display()))?;
    Ok(if findings.is_empty() {
        EXIT_OK
    } else {
        EXIT_VIOLATIONS
    })
}

/// `cargo xtask check-deps [--workspace <dir>] [--topology <toml>]
/// [--rules <toml>] [--out <dir>] [--root <id>]... [--fixture <name>]
/// [--variant <name>] [--receipt <root-id>=<receipt.json>]... [--locked]
/// [--online] [--cargo-home <dir>]`.
///
/// `check-deps --source-imports <crate> --report <path>` runs only the
/// registered Rust import rules on an isolated source tree.
pub fn check(args: &[String]) -> ExitCode {
    if let [mode, dir, flag, report] = args
        && mode == "--source-imports"
        && flag == "--report"
    {
        return match check_imports(Path::new(dir), Path::new(report)) {
            Ok(code) => ExitCode::from(code),
            Err(error) => {
                eprintln!("check-deps: {error}");
                ExitCode::from(EXIT_USAGE)
            }
        };
    }
    let mut opt = Options {
        workspace: PathBuf::from("."),
        topology: PathBuf::from("registries/topology.toml"),
        rules: PathBuf::from("registries/closure_rules.toml"),
        out: PathBuf::from("target/check-deps"),
        roots: Vec::new(),
        fixture: None,
        cargo: CargoEnv::default(),
        receipts_in: BTreeMap::new(),
    };
    let mut variant: Option<String> = None;
    let mut explicit_out = false;
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        match flag.as_str() {
            "--locked" => {
                opt.cargo.locked = true;
                continue;
            }
            "--online" => {
                opt.cargo.online = true;
                continue;
            }
            _ => {}
        }
        let Some(value) = it.next() else {
            eprintln!("check-deps: {flag} needs a value");
            return ExitCode::from(EXIT_USAGE);
        };
        match flag.as_str() {
            "--workspace" => opt.workspace = PathBuf::from(value),
            "--topology" => opt.topology = PathBuf::from(value),
            "--rules" => opt.rules = PathBuf::from(value),
            "--out" => {
                opt.out = PathBuf::from(value);
                explicit_out = true;
            }
            "--root" => opt.roots.push(value.clone()),
            "--fixture" => opt.fixture = Some(value.clone()),
            "--variant" => variant = Some(value.clone()),
            "--cargo-home" => opt.cargo.cargo_home = Some(PathBuf::from(value)),
            "--receipt" => match value.split_once('=') {
                Some((id, path)) => {
                    opt.receipts_in.insert(id.to_string(), PathBuf::from(path));
                }
                None => {
                    eprintln!("check-deps: --receipt takes <root-id>=<receipt.json>");
                    return ExitCode::from(EXIT_USAGE);
                }
            },
            _ => {
                eprintln!("check-deps: unknown flag {flag}");
                return ExitCode::from(EXIT_USAGE);
            }
        }
    }
    let report = match variant {
        Some(variant_name) => {
            let Some(fixture_name) = opt.fixture.as_deref() else {
                eprintln!("check-deps: --variant requires --fixture <name>");
                return ExitCode::from(EXIT_USAGE);
            };
            if !explicit_out {
                opt.out = PathBuf::from("target/check-deps")
                    .join(fixture_name)
                    .join(&variant_name);
            }
            match run_fixture_variant(&FixtureRun {
                base_dir: &opt.workspace,
                fixture: fixture_name,
                variant: &variant_name,
                out_dir: &opt.out,
                roots: &opt.roots,
                cargo: &opt.cargo,
                receipts_in: &opt.receipts_in,
            }) {
                Ok(r) => r,
                Err((code, e)) => {
                    eprintln!("check-deps: {e}");
                    return ExitCode::from(code);
                }
            }
        }
        None => match run(&opt) {
            Ok(r) => r,
            Err((code, e)) => {
                eprintln!("check-deps: {e}");
                return ExitCode::from(code);
            }
        },
    };
    let path = opt.out.join("report.json");
    if let Err(e) = fs::write(&path, format!("{:#}\n", report.to_json())) {
        eprintln!("check-deps: {}: {e}", path.display());
        return ExitCode::from(EXIT_IO);
    }
    let mut stdout = std::io::stdout().lock();
    for f in &report.findings {
        let _ = writeln!(stdout, "{}", report.line(f));
    }
    eprintln!(
        "check-deps: {} closure(s), {} ineligible, {} violation(s); report {}",
        report.closures.len(),
        report.ineligible,
        report.findings.len(),
        path.display()
    );
    ExitCode::from(report.exit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shell_words_handles_cargo_quoting() {
        let w = shell_words(
            r#"rustc --cfg 'feature="rt"' --check-cfg 'cfg(feature, values("a", "b"))' -C metadata=ab x\ y "q\"r""#,
        );
        assert_eq!(
            w,
            [
                "rustc",
                "--cfg",
                "feature=\"rt\"",
                "--check-cfg",
                "cfg(feature, values(\"a\", \"b\"))",
                "-C",
                "metadata=ab",
                "x y",
                "q\"r"
            ]
        );
    }

    #[test]
    fn invocation_parsed() {
        let line = "rustc --crate-name frr_sim --edition=2021 crates/frr-sim/src/main.rs --crate-type bin --cfg 'feature=\"b\"' --cfg 'feature=\"a\"' -C metadata=b37b --out-dir /t/out -L dependency=/t/x --extern frr_core=/t/libfrr_core-1.rlib --extern noprelude:alloc=/t/liballoc.rlib --extern proc_macro";
        let i = parse_invocation(&shell_words(line), Path::new("/ws")).unwrap();
        assert_eq!(i.crate_name, "frr_sim");
        assert_eq!(i.src, Path::new("/ws/crates/frr-sim/src/main.rs"));
        assert_eq!(i.features, ["a", "b"]);
        assert_eq!(i.metadata, "b37b");
        assert_eq!(
            i.externs,
            [
                ("frr_core".to_string(), "/t/libfrr_core-1.rlib".to_string()),
                ("alloc".to_string(), "/t/liballoc.rlib".to_string())
            ]
        );
    }

    #[test]
    fn matcher_prefix_and_layers() {
        let file = RuleFile {
            layer: vec![LayerRow {
                name: "shell".into(),
                crates: vec!["frr-runtime".into()],
                modules: vec![],
            }],
            rule: vec![],
        };
        let l = layers(&file).unwrap();
        let m = Matcher::new(&["fa-*".into()], &["shell".into()], &l);
        assert!(m.hit("fa-journal") && m.hit("frr-runtime") && !m.hit("frr-core"));
    }
}
