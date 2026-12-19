//! BD-0062. Replay M0 foundation admissions from CV-7 unit receipts and
//! check-deps build units. No subprocess, latest-file selection or new schema.
//! `fixtures` includes the SHA-256 of the battery receipt and, on filing,
//! the gate record. The receipt's summary.admission repeats the measured
//! admission with just its input hashes. Each input has a consumer/<hash>
//! and fallback/<hash> test. Its artifacts include the build named by closure.
use crate::{deps, frankensim_spike, ledger, registry::admissions};
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    fs,
    path::{Component, Path},
    process::ExitCode,
};

const SUITE: &str = "GATE-SUITE-1";
const RECONV: &str = "GATE-FSIM-RECONV";
const REQUIRED: [(&str, &str); 3] = [
    ("asupersync", "m0-asupersync-runtime"),
    ("fsqlite", "m0-fsqlite-store-driver"),
    ("fsci-opt", "m0-fsci-opt"),
];

fn digest(bytes: &[u8]) -> String {
    format!("sha256:{}", ledger::sha256_hex(bytes))
}

fn read(repo: &Path, rel: &str) -> Result<Vec<u8>, String> {
    if !Path::new(rel)
        .components()
        .all(|p| matches!(p, Component::Normal(_)))
    {
        return Err(format!("expected repository-relative evidence path: {rel}"));
    }
    fs::read(repo.join(rel)).map_err(|e| format!("{rel}: {e}"))
}

fn files(repo: &Path, dir: &str) -> Result<Vec<String>, String> {
    let mut names = fs::read_dir(repo.join(dir))
        .map_err(|e| format!("{dir}: {e}"))?
        .map(|d| {
            d.map(|f| format!("{dir}/{}", f.file_name().to_string_lossy()))
                .map_err(|e| e.to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    names.sort();
    Ok(names)
}

fn field<'a>(obj: &'a Value, key: &str) -> Result<&'a str, String> {
    obj[key]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| format!("missing {key}"))
}

fn hashes(row: &Value) -> Result<BTreeSet<&str>, String> {
    let values = row["fixtures"].as_array().ok_or("missing fixture list")?;
    let set: BTreeSet<_> = values.iter().filter_map(Value::as_str).collect();
    if set.is_empty()
        || set.len() != values.len()
        || !set.iter().all(|s| admissions::is_content_hash(s))
    {
        return Err("empty, duplicate or invalid fixture hashes".into());
    }
    Ok(set)
}

/// Check the actual target graph, not every dependency mentioned in the
/// manifest or every unit present on the host. The topology owns the root.
pub fn replay_closure(repo: &Path, row: &Value, build: &[u8]) -> Result<(), String> {
    if row["closure"] != digest(build) {
        return Err("build digest differs".into());
    }
    let receipt: deps::BuildReceipt = serde_json::from_slice(build).map_err(|e| e.to_string())?;
    let root = deps::load_topology(&repo.join("registries/topology.toml"))?
        .root
        .into_iter()
        .find(|r| r == &receipt.root && !r.test)
        .ok_or("unregistered production root")?;
    let pin = &row["pin"];
    let name = field(&pin["artifact"], "id")?;
    let version = field(&pin["artifact"], "version")?;
    let allowed = match name {
        "asupersync" => {
            version == "0.7.0"
                && matches!(
                    root.package.as_str(),
                    "frr-runtime" | "frr-cli" | "frr-bench"
                )
        }
        "fsqlite" => version == "0.5.1" && root.id == "frr-runtime-native-store",
        "fsci-opt" => {
            version == "0.5.2" && matches!(root.package.as_str(), "frr-plan-solve" | "frr-recon")
        }
        _ => false,
    };
    if !allowed
        || pin["owner"]["crate_name"] != root.package
        || receipt.target.0.is_empty()
        || receipt.binary.is_empty()
        || !receipt.binary_sha256.starts_with("sha256:")
        || !admissions::is_content_hash(&receipt.binary_sha256)
        || receipt
            .units
            .iter()
            .map(|u| &u.id)
            .collect::<BTreeSet<_>>()
            .len()
            != receipt.units.len()
    {
        return Err("wrong foundation pin, owner or repeated build unit".into());
    }
    let mut ws = deps::Workspace::default();
    for unit in &receipt.units {
        let info = deps::package_from_id(&unit.package.0);
        if info.name == root.package
            && unit.id == receipt.root_unit
            && info.source.starts_with("path+")
        {
            // Cargo's artifact list stores basenames, while the receipt
            // identifies the selected output relative to the target dir.
            let file = Path::new(&receipt.binary)
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or("invalid target output")?;
            let target = match root.target.strip_prefix("bin:") {
                Some(name) => {
                    unit.kind == "bin"
                        && unit.crate_name == name.replace('-', "_")
                        && file.strip_suffix(".exe").unwrap_or(file) == name
                }
                None => {
                    root.target == "lib"
                        && matches!(unit.kind.as_str(), "lib" | "rlib")
                        && unit.crate_name == root.package.replace('-', "_")
                        && file.ends_with(".rlib")
                }
            };
            if !target || !unit.outputs.iter().any(|output| output == file) {
                return Err("root target or emitted artifact differs".into());
            }
            ws.members
                .insert(root.package.clone(), unit.package.clone());
        }
        ws.packages.insert(unit.package.clone(), info);
    }
    if !ws.members.contains_key(&root.package) {
        return Err("consumer root absent".into());
    }
    let (closure, faults) = deps::closure(
        &root,
        &receipt,
        deps::BuildReceiptRef {
            path: receipt.binary.clone(),
            sha256: digest(build),
            binary_sha256: receipt.binary_sha256.clone(),
        },
        &ws,
    );
    if !faults.is_empty() {
        return Err(format!("incomplete build: {faults:?}"));
    }
    if !closure
        .package_features
        .get(&closure.root)
        .is_some_and(|observed| {
            root.features
                .iter()
                .all(|feature| observed.contains(feature))
        })
    {
        return Err("root did not enable the registered features".into());
    }
    let linked = |pkg: &str| {
        closure
            .resolved_packages
            .iter()
            .filter(|id| closure.name(id) == pkg)
            .cloned()
            .collect::<Vec<_>>()
    };
    let packages = linked(name);
    let [id] = packages.as_slice() else {
        return Err(format!("expected one linked {name}"));
    };
    let selected = &ws.packages[id];
    let mut features: Vec<String> =
        serde_json::from_value(pin["features"].clone()).map_err(|e| e.to_string())?;
    features.sort();
    if selected.version != version || closure.package_features.get(id) != Some(&features) {
        return Err("version or resolved features differ".into());
    }
    let lock: toml::Table = fs::read_to_string(repo.join("Cargo.lock"))
        .map_err(|e| e.to_string())?
        .parse::<toml::Table>()
        .map_err(|e| e.to_string())?;
    let locked = |pkg: &str, ver: &str, source: &str| {
        lock.get("package")
            .and_then(toml::Value::as_array)
            .into_iter()
            .flatten()
            .any(|p| {
                let get = |key: &str| p.get(key).and_then(toml::Value::as_str);
                get("name") == Some(pkg)
                    && get("version") == Some(ver)
                    && get("source").is_some_and(|s| s.split('#').next() == Some(source))
            })
    };
    if !locked(name, version, &selected.source) {
        return Err(format!("{name} absent from locked source"));
    }
    let runtime = linked("asupersync");
    if name == "fsci-opt" {
        if !runtime.is_empty() {
            return Err("pure solver links a runtime".into());
        }
    } else if runtime.len() != 1
        || ws.packages[&runtime[0]].version != "0.7.0"
        || !locked("asupersync", "0.7.0", &ws.packages[&runtime[0]].source)
    {
        return Err("consumer requires one locked asupersync 0.7.0".into());
    } else if name == "fsqlite" && !closure.links_from(id, "asupersync") {
        return Err("store branch does not link asupersync".into());
    }
    Ok(())
}

/// Check the consumer's declared size cap before selecting a sibling call.
/// M0 size probes name the quantity in the callee's units, e.g. tasks <= 64.
pub fn size_check(
    support: &str,
    quantity: &str,
    count: u64,
) -> Result<(), frr_core::refusal::RefusalCode> {
    if support.split_once("<=").is_some_and(|(unit, limit)| {
        !quantity.is_empty()
            && unit.trim() == quantity
            && limit.trim().parse::<u64>().is_ok_and(|max| count <= max)
    }) {
        Ok(())
    } else {
        Err(frr_core::refusal::RefusalCode::RC_533)
    }
}

/// A green summary cannot replace a skipped input, failed baseline, or a
/// battery measured on a different revision.
pub fn battery(row: &Value, cv: &Value) -> Result<(), String> {
    let errors = receipt_errors(cv)?;
    if !errors.is_empty() || cv["bead"] != "BD-0062" || cv["kind"] != "unit_tests" {
        return Err(format!("invalid CV-7 unit receipt {errors:?}"));
    }
    let mut measured = cv["summary"]["admission"].clone();
    let cases = hashes(&measured)?;
    if cases.len() < 2 || !cases.is_subset(&hashes(row)?) {
        return Err("battery omitted inputs".into());
    }
    let revision = field(&cv["summary"], "revision")?;
    let valid_revision = match field(&row["pin"]["artifact"], "id")? {
        "asupersync" => revision == "d4e24e82e22d0d87efab0534d2de9dc39d4cb282",
        "fsqlite" => revision == "b6586d7a50645dbda4e94afb06d4a3a2c789a2ab",
        "fsci-opt" => revision == "620d9a77e501480ed9461d721a89bf34aefc43bc",
        _ => false,
    };
    if !valid_revision {
        return Err("battery revision differs from inspection".into());
    }
    let probe = &cv["summary"]["size_probe"];
    let units = field(probe, "units")?;
    let limit = probe["limit"].as_u64().ok_or("missing size probe")?;
    let support = field(row, "supported_size")?;
    if size_check(support, units, limit).is_err()
        || size_check(
            support,
            units,
            limit.checked_add(1).ok_or("no above-cap probe")?,
        )
        .is_ok()
        || probe["code"] != "RC-533"
        || probe["exit"] != 8
        || probe["sibling_calls"] != 0
    {
        return Err("unverified size refusal at the admitted boundary".into());
    }
    let mut names = BTreeSet::new();
    for test in cv["tests"].as_array().ok_or("missing tests")? {
        if test["verdict"] != "pass" || !names.insert(field(test, "name")?) {
            return Err("failed, skipped or duplicate test".into());
        }
    }
    for hash in cases {
        for run in ["consumer", "fallback"] {
            if !names.contains(format!("{run}/{hash}").as_str()) {
                return Err(format!("unrun {run} on {hash}"));
            }
        }
    }
    if !names.contains("out_of_class_call_refused_rc533") || !names.contains("overflow_refused") {
        return Err("missing out-of-class or overflow control".into());
    }
    measured["fixtures"] = row["fixtures"].clone();
    if measured != *row {
        return Err("battery measured another capability, pin, fallback, size or closure".into());
    }
    Ok(())
}

fn battery_path(repo: &Path, row: &Value, key: &str) -> Result<String, String> {
    let declared = hashes(row)?;
    let mut found = None;
    let dir = "docs/delivery/receipts/BD-0062";
    for path in files(repo, dir)?
        .into_iter()
        .filter(|p| p.ends_with(".json"))
    {
        let bytes = read(repo, &path)?;
        let receipt = digest(&bytes);
        if !declared.contains(receipt.as_str()) {
            continue;
        }
        let cv: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        battery(row, &cv)?;
        // Only the battery and its optional CV-1 filing can supplement
        // the measured inputs. No extra, unexercised fixture may ride along.
        let mut expected = hashes(&cv["summary"]["admission"])?;
        if !expected.insert(&receipt) {
            return Err("receipt used as its own input".into());
        }
        if expected != declared {
            let (_, filing) = gate(repo, SUITE, key)?;
            if !expected.insert(&filing) || expected != declared {
                return Err("fixture without consumer and fallback runs".into());
            }
        }
        let artifact = cv["artifacts"]
            .as_array()
            .and_then(|a| a.iter().find(|a| a["sha256"] == row["closure"]))
            .ok_or("battery has no linked build receipt")?;
        replay_closure(repo, row, &read(repo, field(artifact, "path")?)?)?;
        if found.replace(path).is_some() {
            return Err("ambiguous battery".into());
        }
    }
    found.ok_or_else(|| "no digest-matched BD-0062 battery".into())
}

pub fn licence(repo: &Path, record: &Value) -> Result<(), String> {
    let decision = &record["licence_decision"];
    for key in [
        "licence",
        "source_file_digest",
        "decision",
        "decided_by",
        "date",
    ] {
        field(decision, key)?;
    }
    // The LICENSE bytes are identical at all three inspected revisions.
    // The fsci manifest's short identifier alone misses the rider.
    if decision["source_file_digest"]
        != "sha256:32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509"
        || !ledger::is_date(field(decision, "date")?)
        || !matches!(
            field(decision, "decision")?,
            "Allow" | "Approve" | "Approved"
        )
    {
        return Err("licence decision is missing, invalid or not affirmative".into());
    }
    if !record["evidence_links"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .any(|p| read(repo, p).is_ok_and(|bytes| digest(&bytes) == decision["source_file_digest"]))
    {
        return Err("licence source digest is not linked".into());
    }
    Ok(())
}

/// Read exactly one CV-1 filing for a declared BD-0062 key.
pub fn gate(repo: &Path, gate: &str, key: &str) -> Result<(Value, String), String> {
    if !(gate == SUITE
        && (REQUIRED.iter().any(|(_, k)| key == *k)
            || matches!(key, "m0-planted-mutants" | "m0-lift-headers"))
        || gate == RECONV && key == "m0-week4-first-evaluation")
    {
        return Err(format!("undeclared foundation key: {gate}/{key}"));
    }
    let dir = format!("docs/delivery/gates/{gate}");
    let mut found = None;
    for path in files(repo, &dir)?
        .into_iter()
        .filter(|p| p.ends_with(&format!("-{key}.md")))
    {
        let bytes = read(repo, &path)?;
        let fields = ledger::front_matter(std::str::from_utf8(&bytes).map_err(|e| e.to_string())?)?;
        let errors = ledger::record_problems(&fields, false);
        if !errors.is_empty() {
            return Err(format!("{path}: {errors:?}"));
        }
        let v = json!(fields);
        if v["gate"] != gate
            || v["check"] != key
            || v["filer"] != "BD-0062"
            || v["kind"] != "Integrity"
            || path != format!("{dir}/{}-{key}.md", field(&v, "date")?)
        {
            return Err(format!("wrong gate binding: {path}"));
        }
        if found.replace((v, digest(&bytes))).is_some() {
            return Err(format!("ambiguous filing: {key}"));
        }
    }
    found.ok_or_else(|| format!("missing {key}"))
}

fn receipt_errors(cv: &Value) -> Result<Vec<String>, String> {
    let schema: Value = serde_json::from_str(include_str!(
        "../../../docs/delivery/_template/receipt.schema.json"
    ))
    .map_err(|e| e.to_string())?;
    Ok(ledger::schema_errors(&schema, cv))
}

/// The surrounding ledger check verifies indexing. Bind the content and
/// the named test to this build, rather than trusting an arbitrary digest.
fn passing_run(repo: &Path, record: &Value, name: &str) -> Result<(), String> {
    let expected = field(&record["evidence"], name)?;
    for link in record["evidence_links"]
        .as_array()
        .ok_or("missing evidence links")?
        .iter()
        .filter_map(Value::as_str)
        .filter(|s| s.starts_with("docs/delivery/receipts/") && s.ends_with(".json"))
    {
        let bytes = read(repo, link)?;
        if digest(&bytes) != expected {
            continue;
        }
        let cv: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        if receipt_errors(&cv)?.is_empty()
            && cv["commit"] == record["commit"]
            && matches!(cv["kind"].as_str(), Some("unit_tests" | "e2e"))
            && cv["tests"].as_array().is_some_and(|tests| {
                tests.iter().any(|t| t["name"] == name)
                    && tests.iter().all(|t| t["verdict"] == "pass")
            })
        {
            return Ok(());
        }
    }
    Err(format!(
        "missing linked passing {name} receipt for this commit"
    ))
}

/// Week-4 is an evaluation, not a requirement that frankensim pass.
/// Replay the measured identities instead of accepting a free verdict.
pub fn reconvergence(
    repo: &Path,
    v: &Value,
    measured: frankensim_spike::ReconvReport,
) -> Result<(), String> {
    for lock in [&measured.committed, &measured.working] {
        if lock.asupersync_ids.len() != lock.count
            || lock.count == 0
            || !lock.asupersync_ids.windows(2).all(|pair| pair[0] < pair[1])
            || !admissions::is_content_hash(&lock.lock_digest)
            || lock
                .asupersync_ids
                .iter()
                .any(|p| p.name != "asupersync" || p.source.is_empty() || p.version.is_empty())
        {
            return Err("missing or inconsistent lock measurement".into());
        }
    }
    let replay = frankensim_spike::evaluate_reconv(
        measured.committed.clone(),
        measured.working.clone(),
        &measured.upstream_toolchain,
        &measured.workspace_toolchain,
        "0.7.0",
    );
    if replay != measured
        || measured.upstream_toolchain.is_empty()
        || measured.workspace_toolchain.is_empty()
    {
        return Err("reconvergence report differs from replay".into());
    }
    match measured.verdict {
        frankensim_spike::ReconvVerdict::Pass if v["verdict"] == "Pass" => {
            passing_run(repo, v, "focused_build")?;
            passing_run(repo, v, "oracle")
        }
        frankensim_spike::ReconvVerdict::Fail { .. }
            if v["verdict"] == "Fail"
                && ["KILL-KERN-FSDEP", "KILL-MAT-2"].iter().all(|k| {
                    v["evidence"]["kills"]
                        .as_array()
                        .is_some_and(|a| a.iter().any(|e| e == k))
                }) =>
        {
            Ok(())
        }
        _ => Err("reconvergence verdict lacks its required evidence or standing kills".into()),
    }
}

fn filed_controls(repo: &Path) -> Result<(), String> {
    let report = ledger::run(&ledger::Options {
        repo: repo.to_owned(),
        base: None,
    })?;
    if report.exit() != 0 {
        return Err(format!(
            "delivery ledger has {} violations",
            report.violations.len()
        ));
    }
    for key in ["m0-planted-mutants", "m0-lift-headers"] {
        if gate(repo, SUITE, key)?.0["verdict"] != "Pass" {
            return Err(format!("{key} did not pass"));
        }
    }
    let (v, _) = gate(repo, RECONV, "m0-week4-first-evaluation")?;
    let rel = field(&v["evidence"], "reconv_report")?;
    let bytes = read(repo, rel)?;
    if !v["evidence_links"]
        .as_array()
        .is_some_and(|a| a.iter().any(|p| p == rel))
        || !v["inputs"]
            .as_array()
            .is_some_and(|a| a.contains(&json!(digest(&bytes))))
    {
        return Err("unbound reconvergence report".into());
    }
    reconvergence(
        repo,
        &v,
        serde_json::from_slice(&bytes).map_err(|e| e.to_string())?,
    )
}

pub fn inspect(repo: &Path, rel: &str, gates: bool) -> Result<Value, String> {
    let mut violations = Vec::new();
    admissions::check_problem_classes(repo, admissions::PROBLEM_CLASSES_PATH, &mut violations);
    admissions::check_consumer_admissions(repo, rel, &mut violations);
    let mut errors: Vec<_> = violations
        .iter()
        .map(|v| json!({"rule":v.rule,"detail":v.detail}))
        .collect();
    let mut accepted = Vec::new();
    if errors.is_empty() {
        let doc: toml::Table = fs::read_to_string(repo.join(rel))
            .map_err(|e| e.to_string())?
            .parse::<toml::Table>()
            .map_err(|e| e.to_string())?;
        let registry = json!(doc);
        let rows = registry["admission"]
            .as_array()
            .map_or(&[][..], Vec::as_slice);
        for (pkg, key) in REQUIRED {
            let mut seen = BTreeSet::new();
            for row in rows
                .iter()
                .filter(|r| r["pin"]["artifact"]["id"] == pkg && r["fixture"] != true)
            {
                let cap = field(row, "capability")?;
                let result = (|| -> Result<_, String> {
                    if row["pin"]["posture"] != "Depend"
                        || row["pin"]["gate"] != SUITE
                        || row["pin"]["artifact"]["kind"] != "Package"
                        || !seen.insert((cap, field(&row["pin"]["owner"], "crate_name")?))
                    {
                        return Err("duplicate or incorrect foundation binding".into());
                    }
                    let path = battery_path(repo, row, key)?;
                    if gates {
                        let (record, sha) = gate(repo, SUITE, key)?;
                        if record["verdict"] != "Pass"
                            || !hashes(row)?.contains(sha.as_str())
                            || !record["evidence_links"]
                                .as_array()
                                .is_some_and(|a| a.iter().any(|s| s == &path))
                        {
                            return Err("missing matching pass or battery link".into());
                        }
                        licence(repo, &record)?;
                    }
                    Ok(path)
                })();
                match result {
                    Ok(path) => accepted.push(json!({"key":key,"capability":cap,"battery":path})),
                    Err(detail) => errors
                        .push(json!({"rule":"suite/evidence","capability":cap,"detail":detail})),
                }
            }
            if seen.is_empty() {
                errors.push(json!({"rule":"suite/missing-admission","package":pkg}));
            }
        }
        if gates && let Err(detail) = filed_controls(repo) {
            errors.push(json!({"rule":"suite/filing","detail":detail}));
        }
    }
    Ok(
        json!({"check":"suite-admissions","ok":errors.is_empty(),"admitted":accepted,"gates":gates,"violations":errors}),
    )
}

pub(super) fn check(repo: &Path, rel: &str, gates: bool) -> ExitCode {
    match inspect(repo, rel, gates) {
        Ok(report) => {
            println!("{report}");
            if report["ok"] == true {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(3)
            }
        }
        Err(e) => {
            eprintln!("plan-check --admissions: {e}");
            ExitCode::from(super::EXIT_IO)
        }
    }
}
