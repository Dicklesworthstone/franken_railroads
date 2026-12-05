//! `frr doctor`, `frr doctor plan` and `frr doctor apply <digest>` (plan §31.9).
//!
//! [`DoctorEnv::gather`] reads everything doctor looks at; [`checks`] is a pure function of it.
//! Each check reports `pass`, `fail` or `missing-capability` (an absent component is never
//! `pass`). A failing environment-class check exits 4. `plan` emits the repairs for the failing
//! checks under one digest; `apply` executes that plan only when given that digest, and refuses any
//! other with RC-632 before touching anything (PO-CAB-3, proved in BD-0167).

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::PathBuf;

use frr_core::digest::Digest;
use frr_verbs::seeds;
use serde_json::{Value, json};

use crate::Context;
use crate::out::{Emit, intent, meta_event};
use crate::table::{Resolved, cli_words, registry, resolve};

/// Where doctor reads BD-0320's milestone exit report (the evaluator's default output path;
/// HYPOTHESIS, as BD-0320 states). Doctor takes no crate dependency on the evaluator.
pub const EXIT_REPORT_REL: &str = "docs/delivery/reports/exit-eval-M0.json";

/// The package whose build closure the asupersync check walks.
const FRR_PACKAGE: &str = "frr-cli";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Pass,
    Fail,
    MissingCapability,
}

impl Status {
    pub fn wire(self) -> &'static str {
        match self {
            Self::Pass => "pass",
            Self::Fail => "fail",
            Self::MissingCapability => {
                if cfg!(feature = "mut-cli-doctor-missing-as-pass") {
                    eprintln!(
                        "MUTANT_ACTIVATED: mut-cli-doctor-missing-as-pass (absent component reported pass)"
                    );
                    "pass"
                } else {
                    "missing-capability"
                }
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Environment,
    Integrity,
    Parity,
    Gate,
}

impl Class {
    fn wire(self) -> &'static str {
        match self {
            Self::Environment => "environment",
            Self::Integrity => "integrity",
            Self::Parity => "parity",
            Self::Gate => "gate",
        }
    }
}

/// A repair doctor can plan and apply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Repair {
    CreateDir(PathBuf),
}

#[derive(Debug, Clone)]
pub struct Check {
    pub id: String,
    pub class: Class,
    pub status: Status,
    pub detail: String,
    pub repair: Option<Repair>,
    pub extra: Value,
}

impl Check {
    fn new(id: &str, class: Class, status: Status, detail: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            class,
            status,
            detail: detail.into(),
            repair: None,
            extra: Value::Null,
        }
    }

    fn wire(&self) -> Value {
        let mut v = json!({
            "id": self.id,
            "class": self.class.wire(),
            "status": self.status.wire(),
            "detail": self.detail,
            "repair": self.repair.as_ref().map(repair_wire),
        });
        if let Value::Object(extra) = &self.extra {
            for (k, x) in extra {
                v[k] = x.clone();
            }
        }
        v
    }
}

fn repair_wire(r: &Repair) -> Value {
    match r {
        Repair::CreateDir(p) => json!({"action": "create_dir", "path": p.display().to_string()}),
    }
}

/// The state directory as doctor found it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DirKind {
    /// Neither `XDG_STATE_HOME` nor `HOME` is set.
    #[default]
    NoStateHome,
    Missing,
    Dir,
    NotADir,
}

/// Everything doctor reads, gathered from disk so [`checks`] stays pure.
#[derive(Debug, Clone, Default)]
pub struct DoctorEnv {
    pub repo: Option<PathBuf>,
    pub lockfile: Option<Result<String, String>>,
    pub licence_positions: Option<Result<String, String>>,
    pub policy_matrix: Option<Result<String, String>>,
    pub exit_report: Option<Result<Value, String>>,
    pub state_dir: Option<PathBuf>,
    pub state_dir_kind: DirKind,
}

fn read_rel(repo: Option<&PathBuf>, rel: &str) -> Option<Result<String, String>> {
    let p = repo?.join(rel);
    p.exists()
        .then(|| std::fs::read_to_string(&p).map_err(|e| format!("{rel}: {e}")))
}

/// BD-0320's report for M0, when the repository holds one.
pub fn exit_report(ctx: &Context) -> Option<Result<Value, String>> {
    read_rel(ctx.repo_root().as_ref(), EXIT_REPORT_REL).map(|r| {
        r.and_then(|t| serde_json::from_str(&t).map_err(|e| format!("{EXIT_REPORT_REL}: {e}")))
    })
}

impl DoctorEnv {
    pub fn gather(ctx: &Context) -> Self {
        let repo = ctx.repo_root();
        let state_dir = ctx.state_home.as_ref().map(|h| h.join("frr"));
        let state_dir_kind = match &state_dir {
            None => DirKind::NoStateHome,
            Some(p) if p.is_dir() => DirKind::Dir,
            Some(p) if p.exists() => DirKind::NotADir,
            Some(_) => DirKind::Missing,
        };
        Self {
            lockfile: read_rel(repo.as_ref(), "Cargo.lock"),
            licence_positions: read_rel(repo.as_ref(), LICENCE_POSITIONS_REL),
            policy_matrix: read_rel(repo.as_ref(), POLICY_MATRIX_REL),
            exit_report: exit_report(ctx),
            repo,
            state_dir,
            state_dir_kind,
        }
    }
}

/// The asupersync packages in `root`'s closure per `Cargo.lock` (dev and optional edges
/// included, so this over-approximates the binary's closure and never misses a duplicate).
pub fn asupersync_packages(lock: &str, root: &str) -> Result<Vec<String>, String> {
    let t: toml::Table = toml::from_str(lock).map_err(|e| format!("Cargo.lock: {e}"))?;
    let pkgs: Vec<(String, String, Vec<String>)> = t
        .get("package")
        .and_then(toml::Value::as_array)
        .ok_or("Cargo.lock has no [[package]]")?
        .iter()
        .filter_map(|p| {
            let name = p.get("name")?.as_str()?.to_owned();
            let version = p.get("version")?.as_str()?.to_owned();
            let deps = p
                .get("dependencies")
                .and_then(toml::Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|d| d.as_str().map(str::to_owned))
                        .collect()
                })
                .unwrap_or_default();
            Some((name, version, deps))
        })
        .collect();
    let find = |spec: &str| -> Vec<usize> {
        let mut it = spec.split_whitespace();
        let (name, version) = (it.next().unwrap_or(""), it.next());
        (0..pkgs.len())
            .filter(|&i| pkgs[i].0 == name && version.is_none_or(|v| pkgs[i].1 == v))
            .collect()
    };
    let start = find(root);
    if start.is_empty() {
        return Err(format!("`{root}` is not in Cargo.lock"));
    }
    let (mut seen, mut q) = (BTreeSet::new(), VecDeque::from(start));
    while let Some(i) = q.pop_front() {
        if seen.insert(i) {
            for d in &pkgs[i].2 {
                q.extend(find(d));
            }
        }
    }
    Ok(seen
        .into_iter()
        .filter(|&i| pkgs[i].0 == "asupersync")
        .map(|i| format!("asupersync {}", pkgs[i].1))
        .collect())
}

/// The unmet uses in an evaluator report, each with its unsatisfied predicate and the evidence
/// that would meet it.
pub fn unmet_uses(report: &Value) -> Vec<Value> {
    let item = |m: &Value| match m {
        Value::Object(o) if o.len() == 1 => {
            let (k, v) = o.iter().next().expect("one entry");
            format!(
                "{k}: {}",
                v.as_str().map_or_else(|| v.to_string(), str::to_owned)
            )
        }
        Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    report["uses"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|u| u["met"] == json!(false))
        .map(|u| {
            json!({
                "use": u["use_path"],
                "gate": u["gate"].as_str().map_or_else(|| u["gate"].to_string(), str::to_owned),
                "consumer": u["consumer"],
                "missing": u["unsatisfied"]["missing"].as_array().into_iter().flatten().map(item).collect::<Vec<_>>(),
                "would_meet": u["unsatisfied"]["would_meet"],
            })
        })
        .collect()
}

/// The licence-position registry (BD-0064, OD-01).
pub const LICENCE_POSITIONS_REL: &str = "registries/licence_positions.toml";
/// The policy-matrix seed (BD-0064, OD-02, OD-03).
pub const POLICY_MATRIX_REL: &str = "registries/policy_matrix.toml";

/// One registry check: `missing-capability` only when there is no repository at all; an absent file, an
/// unreadable one, or one `validate` rejects is a failure naming the file and the first offending row.
fn registry_check(
    id: &str,
    rel: &str,
    text: &Option<Result<String, String>>,
    no_repo: bool,
    validate: impl Fn(&str) -> Result<String, Vec<seeds::SeedViolation>>,
) -> Check {
    use Class::Environment;
    match text {
        None if no_repo => missing(id, Environment, &format!("no repository holds {rel}")),
        None => Check::new(id, Environment, Status::Fail, format!("{rel} is missing")),
        Some(Err(e)) => Check::new(id, Environment, Status::Fail, e.clone()),
        Some(Ok(t)) => match validate(t) {
            Ok(detail) => {
                let mut c = Check::new(id, Environment, Status::Pass, detail);
                c.extra = json!({"file": rel, "digest": Digest::hash(t.as_bytes()).to_string()});
                c
            }
            Err(found) => {
                let first = found.first().map_or(String::new(), |v| match v.row {
                    Some(n) => format!("row {n}: {} ({})", v.detail, v.rule),
                    None => format!("{} ({})", v.detail, v.rule),
                });
                let mut c = Check::new(
                    id,
                    Environment,
                    Status::Fail,
                    format!("{rel}: {} finding(s); {first}", found.len()),
                );
                c.extra = json!({"file": rel, "digest": Digest::hash(t.as_bytes()).to_string(), "findings": found});
                c
            }
        },
    }
}

fn missing(id: &str, class: Class, detail: &str) -> Check {
    Check::new(id, class, Status::MissingCapability, detail)
}

/// Every doctor check over `env`.
pub fn checks(env: &DoctorEnv) -> Vec<Check> {
    use Class::{Environment, Gate, Integrity, Parity};
    let mut out = Vec::new();

    // PO-CAB-11: one asupersync package id per binary (proved in BD-0214).
    out.push(match &env.lockfile {
        None => missing(
            "frr.asupersync_single_package",
            Integrity,
            "no Cargo.lock beside the registries (an installed frr carries none)",
        ),
        Some(Err(e)) => Check::new(
            "frr.asupersync_single_package",
            Integrity,
            Status::Fail,
            e.clone(),
        ),
        Some(Ok(text)) => match asupersync_packages(text, FRR_PACKAGE) {
            Ok(p) => {
                let mut c = Check::new(
                    "frr.asupersync_single_package",
                    Integrity,
                    if p.len() == 1 {
                        Status::Pass
                    } else {
                        Status::Fail
                    },
                    format!(
                        "{} asupersync package(s) in frr's lockfile closure",
                        p.len()
                    ),
                );
                c.extra = json!({"packages": p});
                c
            }
            Err(e) => missing("frr.asupersync_single_package", Integrity, &e),
        },
    });

    // Registry parity: the CLI table is generated from the registry, so every CLI verb must
    // resolve to itself; the other surfaces do not exist yet (BD-0213).
    let reg = registry();
    let bad: Vec<String> = reg
        .verbs
        .iter()
        .filter(|e| e.verb.surfaces.cli)
        .filter(|e| {
            let words: Vec<String> = cli_words(&e.verb.name.0).split(' ').map(str::to_owned).collect();
            !matches!(resolve(&words), Resolved::Verb { entry, .. } if entry.verb.name == e.verb.name)
        })
        .map(|e| e.verb.name.0.clone())
        .collect();
    let mut cli = Check::new(
        "registry.parity.cli",
        Parity,
        if bad.is_empty() {
            Status::Pass
        } else {
            Status::Fail
        },
        format!(
            "{} CLI verbs, {} not resolving to themselves",
            reg.verbs.iter().filter(|e| e.verb.surfaces.cli).count(),
            bad.len()
        ),
    );
    cli.extra = json!({"unresolved": bad});
    out.push(cli);
    for s in ["mcp", "tui", "annex"] {
        out.push(missing(
            &format!("registry.parity.{s}"),
            Parity,
            "surface not built at M0 (BD-0213)",
        ));
    }

    out.push(missing(
        "store.hash_chains",
        Integrity,
        "no world store at M0 (frrd, BD-0164)",
    ));
    out.push(missing(
        "sealed_families.integrity",
        Integrity,
        "no sealed-family store at M0",
    ));
    // BD-0064: both registries are read at start; a missing or invalid one fails (environment class,
    // exit 4), naming the file or the row.
    let no_repo = env.repo.is_none();
    let licence = registry_check(
        "licence_positions.present",
        LICENCE_POSITIONS_REL,
        &env.licence_positions,
        no_repo,
        |t| {
            let reg = seeds::parse_licence(t).map_err(|e| vec![e])?;
            let schema: Vec<_> = seeds::validate_licence(&reg)
                .into_iter()
                .filter(|v| v.rule != "licence_positions_unique_scope")
                .collect();
            if schema.is_empty() {
                Ok(format!(
                    "{} position row(s), schema version {}",
                    reg.row.len(),
                    reg.schema_version
                ))
            } else {
                Err(schema)
            }
        },
    );
    out.push(licence);
    out.push(registry_check(
        "provider_lanes.consistency",
        LICENCE_POSITIONS_REL,
        &env.licence_positions,
        no_repo,
        |t| {
            let reg = seeds::parse_licence(t).map_err(|e| vec![e])?;
            let dup: Vec<_> = seeds::validate_licence(&reg)
                .into_iter()
                .filter(|v| v.rule == "licence_positions_unique_scope")
                .collect();
            if dup.is_empty() {
                Ok(
                    "one position per exact (provider, operation, executor, recipient, use basis)"
                        .into(),
                )
            } else {
                Err(dup)
            }
        },
    ));
    out.push(registry_check(
        "policy_matrix.seed",
        POLICY_MATRIX_REL,
        &env.policy_matrix,
        no_repo,
        |t| {
            let m = seeds::parse_matrix(t).map_err(|e| vec![e])?;
            let found = seeds::validate_matrix(&m);
            if found.is_empty() {
                Ok(format!(
                    "{} cells, envelope_real {}, OD-03 {}",
                    seeds::CELLS,
                    m.envelope_real,
                    if m.od03.is_some() {
                        "present"
                    } else {
                        "absent"
                    }
                ))
            } else {
                Err(found)
            }
        },
    ));
    out.push(missing(
        "policy_matrix.digest_equality",
        Integrity,
        "frrd and frr-release are absent at M0",
    ));
    out.push(missing(
        "belief_twin.stale_feeds",
        Environment,
        "no real mode at M0",
    ));
    out.push(missing(
        "deployment.identity_custody",
        Integrity,
        "no deployment identity and custody manifest at M0",
    ));

    out.push(match (env.state_dir_kind, &env.state_dir) {
        (DirKind::Dir, _) => Check::new(
            "state_dir.present",
            Environment,
            Status::Pass,
            "frr's state directory exists",
        ),
        (DirKind::Missing, Some(p)) => {
            let mut c = Check::new(
                "state_dir.present",
                Environment,
                Status::Fail,
                format!("{} does not exist", p.display()),
            );
            c.repair = Some(Repair::CreateDir(p.clone()));
            c
        }
        (DirKind::NotADir, Some(p)) => Check::new(
            "state_dir.present",
            Environment,
            Status::Fail,
            format!("{} is not a directory", p.display()),
        ),
        _ => Check::new(
            "state_dir.present",
            Environment,
            Status::Fail,
            "neither XDG_STATE_HOME nor HOME is set",
        ),
    });

    // BD-0320: each unmet exit use, rendered from its typed unsatisfied predicate.
    match &env.exit_report {
        None => out.push(missing(
            "milestone.M0.exit_uses",
            Gate,
            &format!("no evaluator report at {EXIT_REPORT_REL} (run frr-harness exit-eval M0)"),
        )),
        Some(Err(e)) => out.push(Check::new(
            "milestone.M0.exit_uses",
            Gate,
            Status::Fail,
            e.clone(),
        )),
        Some(Ok(rep)) => {
            let unmet = unmet_uses(rep);
            if unmet.is_empty() {
                out.push(Check::new(
                    "milestone.M0.exit_uses",
                    Gate,
                    Status::Pass,
                    "every registered M0 use is met",
                ));
            }
            for u in unmet {
                let use_path = u["use"].as_str().unwrap_or("?").to_owned();
                let mut c = Check::new(
                    &format!("milestone.M0.use:{use_path}"),
                    Gate,
                    Status::Fail,
                    format!(
                        "{} is unmet for {use_path}",
                        u["gate"].as_str().unwrap_or("?")
                    ),
                );
                c.extra = json!({"predicate": {"missing": u["missing"], "would_meet": u["would_meet"]}, "gate": u["gate"], "use": use_path});
                out.push(c);
            }
        }
    }
    out
}

fn summary(cs: &[Check]) -> Value {
    let count = |s: Status| cs.iter().filter(|c| c.status == s).count();
    let by_id: BTreeMap<&str, &str> = cs
        .iter()
        .map(|c| (c.id.as_str(), c.status.wire()))
        .collect();
    json!({
        "pass": count(Status::Pass),
        "fail": count(Status::Fail),
        "missing": count(Status::MissingCapability),
        "environment_fail": cs.iter().filter(|c| c.class == Class::Environment && c.status == Status::Fail).count(),
        "parity_cli": by_id.get("registry.parity.cli"),
        "parity_mcp": by_id.get("registry.parity.mcp"),
        "parity_tui": by_id.get("registry.parity.tui"),
        "parity_annex": by_id.get("registry.parity.annex"),
        "policy_matrix": by_id.get("policy_matrix.digest_equality"),
        "licence_positions": by_id.get("licence_positions.present"),
        "licence_positions_detail": cs.iter().find(|c| c.id == "licence_positions.present").map(|c| c.detail.as_str()),
        "licence_positions_row": cs.iter().find(|c| c.id == "licence_positions.present").and_then(|c| c.extra["findings"][0]["row"].as_u64()),
        "provider_lanes": by_id.get("provider_lanes.consistency"),
        "policy_matrix_seed": by_id.get("policy_matrix.seed"),
        "asupersync_packages": cs.iter().find(|c| c.id == "frr.asupersync_single_package").and_then(|c| c.extra["packages"].as_array()).map(Vec::len),
    })
}

/// `frr doctor`.
pub(crate) fn doctor(ctx: &Context) -> Emit {
    let cs = checks(&DoctorEnv::gather(ctx));
    let env_fail = cs
        .iter()
        .any(|c| c.class == Class::Environment && c.status == Status::Fail);
    let mut e = Emit::ok(
        "frr.doctor",
        json!({"checks": cs.iter().map(Check::wire).collect::<Vec<_>>(), "summary": summary(&cs)}),
    );
    e.exit = if env_fail { 4 } else { 0 };
    if cs.iter().any(|c| c.repair.is_some()) {
        e.next.push(intent(
            "doctor-plan",
            meta_event("frr.doctor.plan.input"),
            "frr doctor plan".into(),
            "review the repairs for the failing checks",
        ));
    }
    for c in cs
        .iter()
        .filter(|c| c.class == Class::Gate && c.status == Status::Fail)
    {
        e.next.push(intent(
            "exit-eval",
            meta_event("frr.exit.eval.input"),
            "frr-harness exit-eval M0".into(),
            &format!(
                "file the evidence that would meet {}, then re-evaluate",
                c.id
            ),
        ));
    }
    e
}

/// The repairs for the current failing checks, and their digest.
pub fn plan_of(env: &DoctorEnv) -> (Vec<(String, Repair)>, String) {
    let steps: Vec<(String, Repair)> = checks(env)
        .into_iter()
        .filter(|c| c.status == Status::Fail)
        .filter_map(|c| c.repair.map(|r| (c.id, r)))
        .collect();
    let wire = steps_wire(&steps);
    (steps, Digest::hash(wire.to_string().as_bytes()).to_string())
}

fn steps_wire(steps: &[(String, Repair)]) -> Value {
    json!(
        steps
            .iter()
            .map(|(id, r)| {
                let mut v = repair_wire(r);
                v["check"] = json!(id);
                v
            })
            .collect::<Vec<_>>()
    )
}

/// `frr doctor plan`.
pub(crate) fn plan(ctx: &Context) -> Emit {
    let (steps, digest) = plan_of(&DoctorEnv::gather(ctx));
    let mut e = Emit::ok(
        "frr.doctor.plan",
        json!({"plan": steps_wire(&steps), "digest": digest}),
    );
    e.next.push(intent(
        "doctor-apply",
        meta_event("frr.doctor.apply.input"),
        format!("frr doctor apply {digest}"),
        "execute exactly this plan",
    ));
    e
}

/// `frr doctor apply <digest>`: executes the current plan only if `digest` is its digest.
pub(crate) fn apply(ctx: &Context, digest: &str) -> Emit {
    let (steps, want) = plan_of(&DoctorEnv::gather(ctx));
    let matches = digest == want;
    if !matches && cfg!(feature = "mut-cli-apply-any-digest") {
        eprintln!(
            "MUTANT_ACTIVATED: mut-cli-apply-any-digest (applied a plan under another digest)"
        );
    } else if !matches {
        let mut e = Emit::ok(
            "frr.doctor.apply",
            json!({"requested": digest, "plan_digest": want, "executed": []}),
        );
        e.refusal = Some(632);
        e.next.push(intent(
            "doctor-plan",
            meta_event("frr.doctor.plan.input"),
            "frr doctor plan".into(),
            "review the current plan and its digest",
        ));
        return e;
    }
    let mut failed = false;
    let executed: Vec<Value> = steps
        .iter()
        .map(|(id, r)| {
            let res = match r {
                Repair::CreateDir(p) => std::fs::create_dir_all(p),
            };
            failed |= res.is_err();
            let mut v = repair_wire(r);
            v["check"] = json!(id);
            v["ok"] = json!(res.is_ok());
            v["error"] = json!(res.err().map(|e| e.to_string()));
            v
        })
        .collect();
    let mut e = Emit::ok(
        "frr.doctor.apply",
        json!({"digest": want, "executed": executed}),
    );
    if failed {
        e.refusal = Some(613);
    }
    e
}
