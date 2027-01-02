//! The local E-SRC rebuild. A scope can request committed objects and
//! return recomputed digests. It cannot select the object directory or
//! supply a verdict. The OS sandbox and DNS probe belong to the e2e run.
use frr_core::{ContentHash, lane::LicenceLane};
use frr_ingest::{
    SnapshotId,
    excerpts::offline::{self, Address, Store},
};
use frr_net::{carrier, narn};
use frr_verbs::grammar::Input;
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeSet,
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
};

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    Usage,
    Input,
    Different,
    LiveFetch,
    SecondRegistry,
}

struct Artifact {
    name: &'static str,
    snapshots: Vec<SnapshotId>,
    expected: ContentHash,
    actual: ContentHash,
    detail: Value,
}

type Result<T> = std::result::Result<T, Fault>;
struct Scope {
    name: &'static str,
    region: Option<&'static str>,
    run: fn(&dyn Store) -> Result<Vec<Artifact>>,
}

const SCOPES: &[Scope] = &[
    Scope {
        name: "golden",
        region: None,
        run: golden,
    },
    Scope {
        name: "roadbed-s1",
        region: Some("IA"),
        run: iowa,
    },
    Scope {
        name: "r1-720-755",
        region: None,
        run: r1,
    },
];

fn r1(store: &dyn Store) -> Result<Vec<Artifact>> {
    use frr_ingest::excerpts::{R1_720, R1_755, offline::R1Error};
    let result = offline::r1(store).map_err(|e| match e {
        R1Error::Input(_) => Fault::Input,
        R1Error::Different => Fault::Different,
    })?;
    let reg = crate::r1::registry().map_err(|_| Fault::Input)?;
    let pair = reg.pair("720AD", "755L104").map_err(|_| Fault::Input)?;
    let c = result
        .products
        .compare(pair, None)
        .map_err(|_| Fault::Input)?;
    let mut rows = Vec::new();
    for ((name, value), expected) in [R1_720, R1_755]
        .into_iter()
        .zip(c.operands)
        .zip(result.expected)
    {
        rows.push(Artifact {
            name,
            snapshots: vec![value.snapshot],
            actual: value.table,
            expected: expected.0,
            detail: json!({"operand":value.operand, "million_gtm":value.million_gtm,
                "source":"SRC-US-094","synthetic":false,"quarantined_test_only":true}),
        });
    }
    let bytes = result
        .products
        .known_answers(&reg)
        .map_err(|_| Fault::Input)?;
    let expected = include_bytes!("../../../../fixtures/ingest/SRC-US-094/1.0/known_answers.json");
    if bytes != expected {
        return Err(Fault::Different);
    }
    rows.push(Artifact {
        name: "r1.known_answers",
        snapshots: c.operands.map(|v| v.snapshot).to_vec(),
        expected: ContentHash::hash(expected),
        actual: ContentHash::hash(&bytes),
        detail: json!({"source":"SRC-US-094","synthetic":false,"quarantined_test_only":true,
            "receipt":std::str::from_utf8(&bytes).map_err(|_|Fault::Input)?}),
    });
    Ok(rows)
}

fn golden(store: &dyn Store) -> Result<Vec<Artifact>> {
    let comparisons = offline::golden(store).map_err(|_| Fault::Input)?;
    Ok(comparisons
        .into_iter()
        .map(|c| Artifact {
            name: c.parser,
            snapshots: vec![c.result.snapshot],
            expected: c.expected.0,
            actual: c.result.canonical.0,
            detail: json!({
                "source":c.result.schema.source, "schema":c.result.schema,
                "parser":c.result.parser.0, "interpretation_id":c.result.id().0,
                "synthetic":c.synthetic,"quarantined_test_only":c.quarantined_test_only,
            }),
        })
        .collect())
}

fn iowa(store: &dyn Store) -> Result<Vec<Artifact>> {
    let ia = offline::iowa(store).map_err(|_| Fault::Input)?;
    let l = crate::net::release("SRC-NA-001", &ia.lines);
    let n = crate::net::release("SRC-NA-002", &ia.nodes);
    let (arcs, nodes) =
        narn::sources(&ia.lines.table.rows, &ia.nodes.table.rows).map_err(|_| Fault::Input)?;
    let built =
        carrier::build(LicenceLane::Open, &l, &n, &arcs, &nodes).map_err(|_| Fault::Input)?;
    let coverage = carrier::coverage(&l, &arcs, &built.footprints(&arcs), &built.census)
        .map_err(|_| Fault::Input)?;
    if coverage.source_arc_mm != coverage.covered_mm
        || !coverage.uncovered.is_empty()
        || !coverage.overlaps.is_empty()
    {
        return Err(Fault::Different);
    }
    Ok(vec![Artifact {
        name: "roadbed-s1.IA",
        snapshots: vec![l.snapshot, n.snapshot],
        expected: ia.expected,
        actual: built.root(),
        detail: json!({
            "lines":ia.lines.table.digest.0,"nodes":ia.nodes.table.digest.0,
            "arcs":arcs.len(),"endpoints":nodes.len(),"links":built.links.len(),
            "source_mm":coverage.source_arc_mm,"covered_mm":coverage.covered_mm,
            "coherence":null,"synthetic":false
        }),
    }])
}

const MAX_BLOB: u64 = 16 * 1024 * 1024;
struct Boundary<'a> {
    root: &'a Path,
    inputs: RefCell<BTreeSet<SnapshotId>>,
    failure: Cell<Option<Fault>>,
}

impl<'a> Boundary<'a> {
    fn new(root: &'a Path) -> Self {
        Self {
            root,
            inputs: RefCell::default(),
            failure: Cell::new(None),
        }
    }
    fn path(&self, key: Address) -> Result<PathBuf> {
        let lane = if key.quarantine { "quarantine" } else { "open" };
        let mut path = self.root.to_owned();
        for component in [
            "store",
            lane,
            "raw",
            &key.snapshot.0.to_string(),
            &key.blob.to_string(),
        ] {
            path.push(component);
            let meta = fs::symlink_metadata(&path).map_err(|_| Fault::Input)?;
            if meta.is_symlink() {
                // Never follow an object-store redirect, even if the target
                // happens to contain bytes with the expected digest.
                let target = fs::read_link(&path).map_err(|_| Fault::SecondRegistry)?;
                let remote = target
                    .to_str()
                    .and_then(|s| s.split_once("://"))
                    .is_some_and(|(scheme, _)| {
                        scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("http")
                    });
                return Err(if remote {
                    Fault::LiveFetch
                } else {
                    Fault::SecondRegistry
                });
            }
        }
        Ok(path)
    }
    fn object(&self, key: Address) -> Result<Vec<u8>> {
        let path = self.path(key)?;
        let m = fs::symlink_metadata(&path).map_err(|_| Fault::Input)?;
        if !m.is_file() || m.len() > MAX_BLOB {
            return Err(Fault::Input);
        }
        let mut bytes = Vec::new();
        File::open(&path)
            .and_then(|f| f.take(MAX_BLOB + 1).read_to_end(&mut bytes))
            .map_err(|_| Fault::Input)?;
        if bytes.len() as u64 > MAX_BLOB || ContentHash::hash(&bytes) != key.blob.content_hash() {
            return Err(Fault::Input);
        }
        self.inputs.borrow_mut().insert(key.snapshot);
        Ok(bytes)
    }
    fn deny(&self, f: Fault) -> Option<Vec<u8>> {
        if self.failure.get().is_none() {
            self.failure.set(Some(f));
        }
        None
    }
}

impl Store for Boundary<'_> {
    fn read(&self, key: Address) -> Option<Vec<u8>> {
        match self.object(key) {
            Ok(bytes) => Some(bytes),
            Err(f) => self.deny(f),
        }
    }
}

/// The runner owns the comparison. No scope can return success with an
/// empty list, duplicate artifacts, unmeasured inputs or a swallowed error.
fn measure(scope: &Scope, root: &Path) -> Result<Value> {
    let store = Boundary::new(root);
    let results = (scope.run)(&store);
    if let Some(cause) = store.failure.get() {
        return Err(cause);
    }
    let mut names = BTreeSet::new();
    let mut snapshots = BTreeSet::new();
    let mut artifacts = Vec::new();
    for item in results? {
        if item.name.is_empty() || !names.insert(item.name) || item.snapshots.is_empty() {
            return Err(Fault::Input);
        }
        snapshots.extend(item.snapshots.iter().copied());
        let equal = item.actual == item.expected;
        if !equal {
            return Err(Fault::Different);
        }
        artifacts.push(json!({
            "name":item.name,"snapshots":item.snapshots,
            "expected":item.expected,"digest":item.actual,"equal":equal,
            "detail":item.detail,
        }));
    }
    if artifacts.is_empty() || snapshots != store.inputs.into_inner() {
        return Err(Fault::Input);
    }
    let bytes = serde_json::to_vec(&snapshots).map_err(|_| Fault::Input)?;
    Ok(json!({
        "verb":"src.interpret","scope":scope.name,"region":scope.region,
        "offline":true,"admitted":false,"artifacts":artifacts,
        "snapshot_set":snapshots,"snapshot_digest":ContentHash::hash(&bytes),
    }))
}

/// Evaluate a typed, local rebuild request. Snapshot and parser requests
/// keep their own dispatch. An exact scope and region are required.
pub fn rebuild(input: &Input<'_>, dir: &Path) -> Option<Result<Value>> {
    if input.entry().verb.name.0 != "src.interpret" {
        return None;
    }
    let fields = input.fields().as_object()?;
    let get = |k: &str| fields.get(k).and_then(Value::as_str);
    if get("rebuild") != Some("true") && get("offline") != Some("true") {
        return None;
    }
    if get("rebuild") != Some("true")
        || get("offline") != Some("true")
        || fields.keys().any(|k| {
            !matches!(
                k.as_str(),
                "rebuild" | "offline" | "scope" | "region" | "key"
            )
        })
    {
        return Some(Err(Fault::Usage));
    }
    let mut scopes = SCOPES
        .iter()
        .filter(|s| get("scope") == Some(s.name) && get("region") == s.region);
    let Some(scope) = scopes.next() else {
        return Some(Err(Fault::Usage));
    };
    if scopes.next().is_some() {
        return Some(Err(Fault::Usage));
    }
    Some(measure(scope, dir))
}
