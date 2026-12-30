//! BDX-0048. Replay the reviewed week-one snapshot and evaluate a separate
//! candidate registry. A parsed status is never by itself a proof.
use super::{ObligationRegistry, ObligationRow, ObligationStatus, PlanObligationIndex, ReceiptRef};
use crate::criteria::sha256_hex;
use crate::fixtures::VerificationReport;
use crate::harn1::is_sha256_digest;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path};

pub const WEEK_ONE: &str = include_str!("../../data/obligations-week1.toml");
pub const REVISION: &str = "3cb3260e3f256dd7f277925936f83c48f6971f29";
const PIN: &str = "6ac496984e2e968aff3ce1502c541d4d2c9175f81d31a4cbe798f9396cfa62a1";
const INDEX: &str = "docs/delivery/_index.jsonl";
const LANES: [&str; 2] = ["x86_64-linux", "aarch64-macos"];
const MUTANTS: &str = include_str!("../../mutations/registry.toml");
// Owner-reviewed 2026-12-24/25 (Gauge, runtime). Pin the complete ordered scopes, excluding
// only filing state. The historical reader continues to pin WEEK_ONE.
const ACCESS: &str = "PO-EPI-10";
const FORECAST: &str = "PO-EPI-13";
fn migration(id: &str) -> Option<&'static str> {
    Some(match id {
        "PO-EPI-1" => "sha256:8c442f86acd884f2af63ac7fcbd7fde512b873346a221f3cb9a6665252eeced6",
        "PO-EPI-2" => "sha256:17ca10b3d1dc32dc5c13119053d8a1e27e2d81889f9d4969dded95768c665a4b",
        "PO-EPI-3" => "sha256:f6da9e1f7bfe900660835c3444a89bdbe509bdce136f5f5a34030c3a8539abfa",
        "PO-EPI-4" => "sha256:796504b65906e38778196530b6039817efd8eb915042ebb735309458f8bda0b1",
        "PO-EPI-5" => "sha256:e6a9bf43027c205fcd6f982c84cdf745b3172a09509c978420e2bee61142fd1a",
        ACCESS => "sha256:d6d0ad04ff88ed81bbd64eda792a5688b4c95aad808ce6616354d6f655425c07",
        FORECAST => "sha256:9fccaa2b33589a4f5608cf0800de76f6e5bc7c433db5f6be4b39d747c2269e92",
        "PO-RT-1" => "sha256:973dc70a3b7596685a578949b7805779eba3fa85c6a77782fbeb43ae6cd8f95b",
        "PO-RT-2" => "sha256:4e99175d492bfd10d9eced984f63a6754b8773a026129a41c09a56d04c30d577",
        "PO-RT-3" => "sha256:03e374b4badd9c9cfa67d0b6299d2d28521ab1388255c00b68053e6742c14438",
        "PO-RT-4" => "sha256:4a7afcc20de179745635db368506b5b068fed175ab8c2620517943fa5c8dc196",
        _ => return None,
    })
}

pub fn historical(text: &str) -> Result<ObligationRegistry, String> {
    let registry = ObligationRegistry::load_from_str(text).map_err(|e| e.to_string())?;
    if !registry.all_pending() || registry.entries().is_empty() {
        return Err("week-one obligations must all be pending".into());
    }
    if sha256_hex(text.as_bytes()) != PIN {
        return Err(format!("week-one digest differs from {REVISION}"));
    }
    Ok(registry)
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvidenceReport {
    pub baseline_revision: String,
    pub candidate: Option<String>,
    /// Every materialized input, keyed by its repository-relative name.
    pub inputs: BTreeMap<String, String>,
    pub total: usize,
    pub pending: usize,
    pub substantiated: usize,
    pub stale: usize,
    pub invalid: usize,
    pub results: BTreeMap<String, String>,
    pub errors: Vec<String>,
}

impl EvidenceReport {
    pub fn valid(&self) -> bool {
        self.total > 0
            && self.errors.is_empty()
            && self.invalid == 0
            && self.stale == 0
            && self.total == self.pending + self.substantiated
    }
}

fn digest(bytes: &[u8]) -> String {
    format!("sha256:{}", sha256_hex(bytes))
}

fn hex(s: &str, n: usize) -> bool {
    s.len() == n && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

#[derive(Deserialize)]
struct IndexRow {
    path: String,
    sha256: String,
    prev: String,
    filed_at: String,
    supersedes: Option<String>,
}

#[derive(Default)]
struct Snapshot {
    paths: BTreeMap<String, String>,
    superseded: BTreeSet<String>,
    files: BTreeMap<String, Result<Vec<u8>, String>>,
}

impl Snapshot {
    fn load(index: &str) -> Result<Self, String> {
        let mut snapshot = Self::default();
        let mut prev = format!("sha256:{}", "0".repeat(64));
        for (i, line) in index.lines().enumerate() {
            let source = format!("{INDEX}:{}", i + 1);
            let row: IndexRow = serde_json::from_str(line).map_err(|e| format!("{source}: {e}"))?;
            let path = &row.path;
            if row.prev != prev
                || !is_sha256_digest(&row.sha256)
                || row.filed_at.is_empty()
                || snapshot.paths.contains_key(path)
            {
                return Err(format!("{source}: broken chain or repeated object {path}"));
            }
            if let Some(old) = row.supersedes {
                if !snapshot.paths.contains_key(&old) {
                    return Err(format!("{source}: missing predecessor {old}"));
                }
                snapshot.superseded.insert(old);
            }
            snapshot.paths.insert(row.path, row.sha256);
            prev = digest(line.as_bytes());
        }
        Ok(snapshot)
    }

    fn resolve(&self, reference: &str) -> Result<&str, String> {
        let matches = |&(p, h): &(&String, &String)| p == reference || h == reference;
        let mut rows = self.paths.iter().filter(matches);
        let Some((path, _)) = rows.next() else {
            return Err(format!("unindexed receipt {reference}"));
        };
        if rows.next().is_some()
            || !path.starts_with("docs/delivery/receipts/")
            || !path.ends_with(".json")
        {
            return Err(format!("ambiguous or non-receipt reference {reference}"));
        }
        if self.superseded.contains(path) {
            return Err(format!("stale: superseded {path}"));
        }
        Ok(path)
    }

    fn capture(&mut self, root: &Path, name: &str, inputs: &mut BTreeMap<String, String>) {
        self.files.entry(name.to_owned()).or_insert_with(|| {
            let mut path = root.to_path_buf();
            for part in Path::new(name).components() {
                let Component::Normal(c) = part else {
                    return Err(format!("invalid evidence path {name}"));
                };
                path.push(c);
                if path.is_symlink() {
                    return Err(format!("evidence symlink {name}"));
                }
            }
            let bytes = fs::read(path).map_err(|e| format!("{name}: {e}"))?;
            inputs.insert(name.into(), digest(&bytes));
            Ok(bytes)
        });
    }

    fn bytes(&self, path: &str, expected: &str) -> Result<&[u8], String> {
        let Some(file) = self.files.get(path) else {
            return Err(format!("missing evidence {path}"));
        };
        let bytes = file.as_ref().map_err(Clone::clone)?;
        if digest(bytes) != expected {
            return Err(format!("digest mismatch {path}"));
        }
        Ok(bytes)
    }
}

/// Read one immutable selection. The tested revision is supplied by the
/// batch, independently of the commit that later filed the receipts.
pub fn evaluate(
    root: &Path,
    plan: &PlanObligationIndex,
    fixtures: Option<&VerificationReport>,
    candidate: Option<String>,
) -> EvidenceReport {
    let mut report = EvidenceReport {
        baseline_revision: REVISION.into(),
        candidate,
        ..Default::default()
    };
    for (name, text) in [
        ("crates/frr-harness/data/obligations-week1.toml", WEEK_ONE),
        ("crates/frr-harness/mutations/registry.toml", MUTANTS),
    ] {
        report.inputs.insert(name.into(), digest(text.as_bytes()));
    }
    if let Some(v) = fixtures {
        let path = "fixtures/permanent/MANIFEST.toml";
        report.inputs.insert(path.into(), v.manifest_digest.clone());
    }
    if let Err(e) = evaluate_rows(root, plan, fixtures, &mut report) {
        report.errors.push(e);
    }
    report
}

fn evaluate_rows(
    root: &Path,
    plan: &PlanObligationIndex,
    fixtures: Option<&VerificationReport>,
    report: &mut EvidenceReport,
) -> Result<(), String> {
    let baseline = historical(WEEK_ONE)?;
    let mut read = |name: &str| {
        let text = fs::read_to_string(root.join(name)).map_err(|e| format!("{name}: {e}"))?;
        report.inputs.insert(name.into(), digest(text.as_bytes()));
        Ok::<_, String>(text)
    };
    let text = read(crate::week1::OBLIGATIONS_REL_PATH)?;
    let current =
        ObligationRegistry::load_from_str(&text).map_err(|e| format!("live registry: {e}"))?;
    report.total = current.entries().len();
    let mut ledger = Snapshot::load(&read(INDEX)?)?;
    if let Err(e) = current.validate_against_plan(plan) {
        report.errors.push(format!("live plan: {e}"));
    }
    let errors = &mut report.errors;
    for id in baseline.live_ids().difference(&current.live_ids()) {
        errors.push(format!("{id} missing from live registry"));
    }
    for old in baseline.tombstones() {
        if !current.tombstones().contains(old) {
            errors.push(format!("changed tombstone {}", old.id));
        }
    }
    // Materialize all selected receipts and their referenced artifacts once,
    // before counting any outcome. Never resolve a second version mid-run.
    for entry in current.entries() {
        let ObligationStatus::Evidenced { receipts } = &entry.status else {
            continue;
        };
        for reference in receipts {
            let Ok(path) = ledger.resolve(reference.as_str()).map(str::to_owned) else {
                continue;
            };
            ledger.capture(root, &path, &mut report.inputs);
            if let Ok(data) = ledger.bytes(&path, &ledger.paths[&path])
                && let Ok(receipt) = serde_json::from_slice::<Receipt>(data)
            {
                for a in receipt.artifacts {
                    ledger.capture(root, &a.path, &mut report.inputs);
                }
            }
        }
    }
    let rules: Rules = toml::from_str(MUTANTS).map_err(|e| e.to_string())?;
    let candidate = report.candidate.as_deref();
    for entry in current.entries() {
        let id = entry.row.id.as_str();
        let old = baseline.get(id);
        let changed = match migration(id) {
            Some(pin) => scope_digest(&entry.row)? != pin,
            None => old.is_some_and(|o| o.row != entry.row),
        };
        let result = match (old, &entry.status) {
            (Some(old), _) if changed || old.plan_line != entry.plan_line => {
                Err("foundation changed; reviewed migration required".to_owned())
            }
            (_, ObligationStatus::Pending) => {
                report.pending += 1;
                report.results.insert(id.into(), "pending".into());
                continue;
            }
            (None, _) => Err("new obligation must start pending".into()),
            (_, ObligationStatus::Evidenced { receipts }) => {
                verify(&ledger, &entry.row, receipts, fixtures, candidate, &rules)
            }
        };
        let verdict = match result {
            Ok(()) => {
                report.substantiated += 1;
                "substantiated".into()
            }
            Err(e) => {
                if e.starts_with("stale:") {
                    report.stale += 1;
                } else {
                    report.invalid += 1;
                }
                report.errors.push(format!("{id}: {e}"));
                e
            }
        };
        report.results.insert(id.into(), verdict);
    }
    report.errors.sort();
    Ok(())
}

#[derive(Deserialize)]
struct Rules {
    mutant: Vec<Rule>,
}
#[derive(Deserialize)]
struct Rule {
    id: String,
    package: String,
    test: String,
    bead: String,
    kills: Vec<String>,
}

/// Compare a selection from a mutation report with the compiled registry.
/// Callers still check their exact roster, baselines and execution evidence.
/// Matching a failure to the report's own kill list alone would let a
/// substituted suite certify itself.
pub fn verify_mutation_targets(rows: &[Value]) -> Result<(), String> {
    let rules: Rules = toml::from_str(MUTANTS).map_err(|e| e.to_string())?;
    let mut seen = BTreeSet::new();
    for row in rows {
        let id = row["id"].as_str().ok_or("missing mutant identifier")?;
        let mut declarations = rules.mutant.iter().filter(|rule| rule.id == id);
        let rule = declarations
            .next()
            .ok_or_else(|| format!("unregistered mutant {id}"))?;
        if !seen.insert(id)
            || declarations.next().is_some()
            || row["package"] != rule.package
            || row["test"] != rule.test
            || row["bead"] != rule.bead
            || rule.kills.is_empty()
            || row["kills"] != serde_json::json!(rule.kills)
        {
            return Err(format!("{id}: duplicate or substituted mutation target"));
        }
    }
    Ok(())
}

// CV-7 permits producer-specific fields. A unit receipt advances a PO
// only with its checked test binaries' enumeration and output plus the
// existing frr-mutation-report/1. Other filings remain historical.
#[derive(Deserialize)]
struct Receipt {
    bead: String,
    kind: String,
    date: String,
    commit: String,
    lane: String,
    runner: Value,
    run_dir_digest: Value,
    tests: Vec<Test>,
    artifacts: Vec<Artifact>,
    summary: Summary,
}
#[derive(Deserialize)]
struct Test {
    name: String,
    verdict: String,
}
#[derive(Deserialize)]
struct Artifact {
    path: String,
    sha256: String,
    role: String,
    exit_code: Option<i32>,
}
#[derive(Deserialize)]
struct Summary {
    po: String,
    scope_sha256: String,
    fixtures: BTreeMap<String, String>,
    profile: String,
    selected: usize,
    attempted: usize,
    passed: usize,
    skipped: usize,
    failed: usize,
}

/// Bind the complete reviewed claim and control roster without the filing
/// reference. Including the reference would create a digest cycle.
pub fn scope_digest(row: &ObligationRow) -> Result<String, String> {
    serde_json::to_vec(row)
        .map(|b| digest(&b))
        .map_err(|e| e.to_string())
}

fn verify(
    ledger: &Snapshot,
    row: &ObligationRow,
    refs: &[ReceiptRef],
    fixtures: Option<&VerificationReport>,
    candidate: Option<&str>,
    rules: &Rules,
) -> Result<(), String> {
    // BD-0080 owns the slice contract. Neither half can stand in for the other.
    let split = row.id.as_str() == "PO-RT-1";
    let mut lanes = BTreeSet::new();
    let mut profile = None;
    let scope = scope_digest(row)?;
    let mut expected = BTreeMap::new();
    for id in &row.fixtures {
        let fixture = fixtures
            .and_then(|v| v.fixtures.iter().find(|f| f.id == id.as_str()))
            .ok_or_else(|| format!("missing verified fixture {id}"))?;
        expected.insert(fixture.id.clone(), fixture.digest.clone());
    }
    for reference in refs {
        let path = ledger.resolve(reference.as_str())?;
        let bytes = ledger.bytes(path, &ledger.paths[path])?;
        let receipt: Receipt = serde_json::from_slice(bytes).map_err(|e| {
            format!("{path}: missing or invalid CV-7 proof binding ({e}); rerun the producer")
        })?;
        let summary = &receipt.summary;
        if summary.po != row.id.as_str() || summary.scope_sha256 != scope {
            return Err(format!("{path}: wrong PO or scope"));
        }
        let commit = receipt.commit.as_str();
        if !hex(commit, 40) || Some(commit) != candidate {
            return Err(format!("stale: {path} @ {commit}, need {candidate:?}"));
        }
        let lane = (receipt.lane.clone(), split && receipt.bead == "BD-0080");
        if !LANES.contains(&receipt.lane.as_str()) || !lanes.insert(lane) {
            return Err(format!("{path}: wrong or repeated host {}", receipt.lane));
        }
        let shared = profile.get_or_insert_with(|| summary.profile.clone());
        if !matches!(shared.as_str(), "debug" | "release") || *shared != summary.profile {
            return Err(format!("{path}: inconsistent profile"));
        }
        let prefix = format!("docs/delivery/receipts/{}/{}-", receipt.bead, receipt.date);
        if receipt.kind != "unit_tests"
            || !receipt.runner.is_null()
            || !receipt.run_dir_digest.is_null()
            || receipt.date.len() != 10
            || !path.starts_with(&prefix)
        {
            return Err(format!("{path}: wrong kind, filing date or producer"));
        }
        if summary.fixtures != expected {
            return Err(format!("{path}: fixture set or digest differs"));
        }
        let mut artifacts = BTreeMap::new();
        let mut paths = BTreeSet::new();
        for art in &receipt.artifacts {
            let bytes = ledger.bytes(&art.path, &art.sha256)?;
            let data = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
            let role = art.role.as_str();
            let case9 = summary.po == ACCESS && role.starts_with("case9:");
            if art.exit_code != Some(if case9 { 101 } else { 0 }) {
                return Err(format!("{path}: unexpected producer exit for {role}"));
            }
            if !paths.insert(&art.path) || artifacts.insert(role, data).is_some() {
                return Err(format!("{path}: duplicate artifact {role}"));
            }
        }
        check_runs(&receipt, row, &artifacts, rules).map_err(|e| format!("{path}: {e}"))?;
    }
    if lanes.len() != LANES.len() * (1 + usize::from(split)) {
        return Err(format!("required hosts {LANES:?}, found {lanes:?}"));
    }
    Ok(())
}

// A single libtest invocation, including all case lines, must agree with
// its enumeration. A case-9 control must fail on the access path itself.
fn complete(out: &str, names: &BTreeSet<&str>, plant: Option<&str>) -> bool {
    const CASE: &str = "train_speed_and_withheld_hours";
    let count = names.len();
    let failed = usize::from(plant.is_some());
    let status = if failed == 0 { "ok" } else { "FAILED" };
    if let Some(id) = plant {
        let marker = format!("MUTANT_ACTIVATED: {id}");
        let header = format!("\n---- {CASE} stdout ----\n");
        let (_, failure) = out.split_once(&header).unwrap_or_default();
        let (body, _) = failure.split_once("\nfailures:\n").unwrap_or_default();
        let active = |l: &str| l.split_once(" (").map_or(l, |p| p.0) == marker;
        if !names.contains(CASE) || body.contains("\n---- ") || !body.lines().any(active) {
            return false;
        }
    }
    let mut expected = BTreeSet::new();
    for name in names {
        let result = if *name == CASE { status } else { "ok" };
        expected.insert(format!("test {name} ... {result}"));
    }
    let matching = |prefix: &'static str| out.lines().filter(move |l| l.starts_with(prefix));
    let header = format!("running {count} test{}", if count == 1 { "" } else { "s" });
    let passed = count - failed;
    let summary = format!(
        "test result: {status}. {passed} passed; {failed} failed; 0 ignored; 0 measured; 0 filtered out;"
    );
    let last = out.trim_end().lines().next_back().unwrap_or_default();
    matching("running ").eq([header.as_str()])
        && matching("test result:").eq([last])
        && last.starts_with(&summary)
        && matching("test ")
            .filter(|l| *l != last)
            .all(|l| expected.remove(l))
        && expected.is_empty()
}

fn check_runs(
    receipt: &Receipt,
    row: &ObligationRow,
    artifacts: &BTreeMap<&str, &str>,
    rules: &Rules,
) -> Result<(), String> {
    let artifact = |role: &str| match artifacts.get(role) {
        Some(&data) => Ok(data),
        None => Err(format!("missing {role} artifact")),
    };
    let report: Value = serde_json::from_str(artifact("mutations")?).map_err(|e| e.to_string())?;
    let host = &report["host"];
    let arch = host["arch"].as_str().unwrap_or_default();
    let os = host["os"].as_str().unwrap_or_default();
    let lane = format!("{arch}-{os}");
    if report["schema"] != "frr-mutation-report/1"
        || report["commit"] != receipt.commit
        || lane != receipt.lane
    {
        return Err("mutation report revision, host or schema differs".into());
    }
    let path = row.crate_path.as_str();
    let package = path.strip_prefix("crates/").unwrap_or(path);
    let baselines = report["baselines"].as_array().ok_or("missing controls")?;
    let mutants = report["mutants"].as_array().ok_or("missing mutant runs")?;
    let mut suites = BTreeSet::new();
    let mut repeats = Vec::new();
    let mut required = BTreeSet::new();
    let po = row.id.as_str();
    let slice = receipt.bead == "BD-0080";
    let forecast = po == FORECAST;
    let runtime = migration(po).is_some() && po.starts_with("PO-RT-");
    let gauge = migration(po).is_some() && !forecast && !runtime;
    let owner = match po {
        FORECAST => "BD-0023.3",
        "PO-EPI-5" => "BD-0023.1",
        ACCESS => "BD-0023.2",
        _ if gauge => "BD-0070",
        "PO-RT-1" if slice => "BD-0080",
        "PO-RT-1" | "PO-RT-4" => "BD-0046.3",
        "PO-RT-2" => "BD-0046.1",
        "PO-RT-3" => "BD-0046.2",
        _ => &receipt.bead,
    };
    if receipt.bead != owner {
        return Err(format!("wrong {po} receipt producer"));
    }
    let mut controls = BTreeSet::new();
    let mut selected = 0;
    for (index, id) in row.mutations.iter().enumerate() {
        if po == "PO-RT-1" && (index == 2) != slice {
            continue;
        }
        selected += 1;
        let Some(rule) = rules.mutant.iter().find(|r| r.id == id.as_str()) else {
            return Err(format!("unregistered mutant {id}"));
        };
        // Ordered scopes pin these producer partitions. A lib: filter is a
        // mutation baseline. An unfiltered binary proves the movement cases.
        let (producer, package, suite) = match (po, index) {
            ("PO-EPI-5", _) => (owner, package, "po_epi_05"),
            (ACCESS, 0..7) => (owner, package, "po_epi_10"),
            (ACCESS, _) => {
                if rule.kills != ["train_speed_known_answer"] {
                    return Err(format!("wrong reducer control for {id}"));
                }
                repeats.push(id);
                ("BD-0019.4", package, "reduce")
            }
            (FORECAST, 0..4) => ("BD-0022.1", package, "forecast_admit"),
            (FORECAST, _) => ("BD-0022.2", package, "lib:forecast::close::tests"),
            ("PO-RT-1", 2) => (owner, package, "lib:sweep::tests"),
            ("PO-RT-1", _) => (owner, package, "lib:job::rt1_drain::tests"),
            ("PO-RT-2", 3) => (owner, "frr-runtime", "lib:native_store::rt2::tests"),
            ("PO-RT-2", _) => (owner, package, "lib:suite::memory::tests"),
            ("PO-RT-3", _) => (owner, package, "lib:lab::rt3::tests"),
            ("PO-RT-4", _) => (owner, package, "lib:lab::rt4::tests"),
            _ => (owner, package, rule.test.as_str()),
        };
        let origin = (&*rule.bead, &*rule.package, &*rule.test);
        if origin != (producer, package, suite) || rule.kills.is_empty() {
            return Err(format!("wrong producer or missing kill selector for {id}"));
        }
        controls.insert((package, suite));
        let control = baselines
            .iter()
            .find(|b| b["test"] == suite && b["package"] == package)
            .ok_or_else(|| format!("missing baseline {package}/{suite}"))?;
        if control["ok"] != true || control["exit_code"] != 0 || !control["reason"].is_null() {
            return Err(format!("failed control for {id}"));
        }
        let Some(run) = mutants.iter().find(|m| m["id"] == id.as_str()) else {
            return Err(format!("unexecuted {id}"));
        };
        let failed: Vec<String> =
            serde_json::from_value(run["failed"].clone()).map_err(|e| e.to_string())?;
        let kills: BTreeSet<_> = rule.kills.iter().collect();
        if run["package"] != package
            || run["test"] != suite
            || run["bead"] != rule.bead
            || run["kills"] != serde_json::json!(rule.kills)
            || run["verdict"] != "Killed"
            || run["activation"].as_u64().unwrap_or(0) == 0
            || run["exit_code"] != 101
            || !run["reason"].is_null()
            || failed.len() != kills.len()
            || rule.kills.len() != kills.len()
            || failed.iter().collect::<BTreeSet<_>>() != kills
        {
            return Err(format!("inactive, invalid or surviving mutant {id}"));
        }
        let target = if runtime {
            format!("{package}/lib")
        } else {
            suites.insert(suite);
            suite.to_owned()
        };
        required.extend(kills.iter().map(|k| format!("{target}::{k}")));
    }
    let summary = &report["summary"];
    if mutants.len() != selected
        || baselines.len() != controls.len()
        || summary["registered"] != rules.mutant.len()
        || summary["killed"] != mutants.len()
        || summary["survived"] != 0
        || summary["invalid_run"] != 0
    {
        return Err("mutation roster or totals mismatch".into());
    }
    let mut observed = BTreeSet::new();
    // The third suite supplies the nine end-to-end cases. Its test capture
    // is mandatory in addition to both green mutation baselines.
    if forecast {
        suites.insert("po_epi_13");
    }
    if runtime {
        for selector in &row.tests {
            let name = selector.as_str();
            let (binary, test) = name.split_once("::").ok_or("missing runtime binary")?;
            if po != "PO-RT-1" || test.starts_with("sweep::tests::") == slice {
                suites.insert(binary);
                required.insert(name.to_owned());
            }
        }
    }
    if artifacts.len() != 1 + 2 * suites.len() + repeats.len() {
        return Err("artifact roster differs".into());
    }
    for suite in suites {
        let list = artifact(&format!("list:{suite}"))?;
        let out = artifact(&format!("stdout:{suite}"))?;
        let cases = list.lines().filter_map(|l| l.strip_suffix(": test"));
        let names: BTreeSet<_> = cases.clone().collect();
        let count = names.len();
        let pinned = gauge || (forecast && suite == "po_epi_13");
        let prefix = format!("{suite}::");
        let scope = row.tests.iter().filter(|t| t.as_str().starts_with(&prefix));
        if count == 0
            || count != cases.count()
            || (pinned && count != scope.count())
            || !complete(out, &names, None)
        {
            return Err(format!("invalid selection or incomplete run for {suite}"));
        }
        if suite == "po_epi_10" {
            for id in &repeats {
                if !complete(artifact(&format!("case9:{id}"))?, &names, Some(id.as_str())) {
                    return Err(format!("incomplete case 9 control for {id}"));
                }
            }
        }
        observed.extend(names.iter().map(|t| format!("{suite}::{t}")));
    }
    // The reviewed DR controls use PO-DET-8 as a group label. A lexical
    // PO match is insufficient, including on a green unmutated binary.
    if row.id.as_str() == "PO-DET-8" {
        required.extend(
            [
                "amount_result::case13_control",
                "amount_result::case13_bounded_never_point",
                "amount_result::unpaired_bounded",
                "amount_result::paired_point",
                "amount_result::pairing_label_plants",
                "amount_result::sign_crossing",
                "amount_result::overflow_bound",
                "amount_result::unsupported_point_unresolved",
                "amount_result::constructor_checks",
                "typed_eq::case14_control",
                "typed_eq::case14_compile_fail",
            ]
            .map(str::to_owned),
        );
        if observed != required {
            return Err("test selection differs from reviewed PO-DET-8 inventory".into());
        }
    } else if !runtime {
        let tests = row.tests.iter().map(|t| t.as_str());
        let controls = row.counterexamples.iter().map(|c| c.control.as_str());
        for name in tests.chain(controls) {
            let matches = |n: &String| n == name || n.rsplit("::").next() == Some(name);
            if name == po || !observed.iter().any(matches) {
                return Err(format!("missing executable selector for {name}"));
            }
        }
    }
    let s = &receipt.summary;
    let n = observed.len();
    let passed = receipt.tests.iter().filter(|t| t.verdict == "pass");
    let listed: BTreeSet<_> = passed.map(|t| t.name.clone()).collect();
    if n == 0
        || !required.is_subset(&observed)
        || receipt.tests.len() != n
        || listed != observed
        || [s.selected, s.attempted, s.passed] != [n; 3]
        || s.failed != 0
        || s.skipped != 0
    {
        return Err(format!("selection, outcomes or counts differ (n={n})"));
    }
    Ok(())
}
