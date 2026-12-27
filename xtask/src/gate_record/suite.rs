//! BD-0081.1. Replay one storage criterion from indexed CV-7 observations.
//! The semantic oracle runs independently of the supplied native reports.
use super::{Decision, Evidence, Json, Rule, json, ledger};
use frr_core::Digest;
use frr_store::{
    BlobRef,
    memory::CrashPoint,
    suite::{self, SuiteReport},
};
use std::collections::BTreeMap;

pub(crate) const GATE: &str = "GATE-SUITE-3";
const OWNER: &str = "§34.4 GATE-SUITE-3";
const ROW: &str = "| GATE-SUITE-3 | Store and stream fitness. | Same semantic suite against memory and native drivers, crash recovery at every publication cut, isolation, reopen and measured backlog under concurrent append and queries. |\n";
const FILER: &str = "BD-0081.1";
const CONSEQUENCE: &str = "KILL-SUITE-2. Retain the memory driver as the owned baseline. Native storage is unqualified for this scope.";

const fn rule(
    key: &'static str,
    criterion: &'static str,
    kind: &'static str,
    judge: fn(&mut Evidence) -> Decision,
) -> Rule {
    Rule {
        gate: GATE,
        key,
        filer: FILER,
        owner: OWNER,
        owner_row: ROW,
        criterion,
        kind,
        judge,
    }
}

pub(super) const RULES: &[Rule] = &[
    rule(
        "suite-parity",
        "Same semantic suite against memory and native drivers",
        "Integrity",
        |e| judge(e, "suite-parity"),
    ),
    rule(
        "crash-cuts",
        "crash recovery at every publication cut",
        "Integrity",
        |e| judge(e, "crash-cuts"),
    ),
    rule("isolation", "isolation", "Integrity", |e| {
        judge(e, "isolation")
    }),
    rule("reopen", "reopen", "Integrity", |e| judge(e, "reopen")),
    rule(
        "backlog",
        "measured backlog under concurrent append and queries",
        "Performance",
        |e| judge(e, "backlog"),
    ),
];

// Check the entire registered set even for a single-key decision. No
// numeric backlog target is registered in this version of the owner row.
pub(crate) fn check_keys(table: &toml::Table) -> super::Result<()> {
    if table.get("owner_row").and_then(|v| v.as_str()) != Some(OWNER) {
        return Err(super::usage("wrong GATE-SUITE-3 owner row"));
    }
    let keys = table
        .get("keys")
        .and_then(|v| v.as_table())
        .ok_or_else(|| super::usage("missing keys"))?;
    for rule in RULES {
        let t = keys
            .get(rule.key)
            .ok_or_else(|| super::usage(&format!("missing {}", rule.key)))?;
        if t.get("retired").is_some()
            || t.get("filer").and_then(|f| f.as_str()) != Some(FILER)
            || t.get("criterion").and_then(|f| f.as_str()) != Some(rule.criterion)
            || t.get("kind").and_then(|f| f.as_str()) != Some(rule.kind)
        {
            return Err(super::usage(&format!(
                "{} changed. A new threshold requires an ADR and a new gate version",
                rule.key
            )));
        }
    }
    for (name, key) in keys {
        if key.get("retired").is_none() && !RULES.iter().any(|r| r.key == name) {
            return Err(super::usage(&format!("undeclared key {name}")));
        }
    }
    Ok(())
}

enum Problem {
    Missing(&'static str),
    Invalid(String),
}
type Check<T> = Result<T, Problem>;
fn require(ok: bool, why: &str) -> Check<()> {
    ok.then_some(()).ok_or_else(|| Problem::Invalid(why.into()))
}

struct Inputs(BTreeMap<String, Json>);
impl Inputs {
    fn read(e: &Evidence, key: &str) -> Check<Self> {
        let mut data = BTreeMap::new();
        let first = e.receipts.first().ok_or(Problem::Missing("no receipts"))?;
        for r in &e.receipts {
            require(
                r.field("commit") == first.field("commit")
                    && !r.field("lane").is_empty()
                    && r.field("lane") == first.field("lane"),
                "different or absent execution lanes or commits",
            )?;
            require(
                matches!(r.field("bead"), FILER | "BD-0046.1")
                    && matches!(r.field("kind"), "unit_tests" | "e2e" | "digest"),
                "wrong producer or receipt kind",
            )?;
            let mut found = false;
            for (path, bytes) in &r.artifacts {
                if !path.ends_with(".json") {
                    continue;
                }
                let v: Json = serde_json::from_slice(bytes)
                    .map_err(|err| Problem::Invalid(format!("{path}: {err}")))?;
                let id = match v["schema"].as_str() {
                    Some(frr_bench::backlog::SCHEMA) => "backlog",
                    Some("frr.store.semantic/1") => "semantic",
                    Some("frr.store.fault-model/1") => "fault-model",
                    Some("frr.store.reopen/1") => "reopen",
                    _ => match v["cut"].as_str() {
                        Some(cut) if CrashPoint::ALL.iter().any(|c| c.as_str() == cut) => cut,
                        _ => continue,
                    },
                };
                require(
                    (id == "backlog") == (key == "backlog"),
                    "merged Integrity and Performance evidence",
                )?;
                let name = id.to_owned();
                require(
                    data.insert(name.clone(), v).is_none(),
                    &format!("duplicate {name} observations"),
                )?;
                found = true;
            }
            require(found, "receipt has no store observations")?;
        }
        Ok(Self(data))
    }

    fn get(&self, key: &str) -> Check<&Json> {
        self.0.get(key).ok_or(Problem::Missing(
            "missing native observation for this platform",
        ))
    }
}

// Use the same scope as the native driver. The external object fault
// model never qualifies the database or the device for power loss.
fn scope(d: &mut Decision, profile: &Json, lane: &str, platform: &Json) -> Check<String> {
    let arch = platform["arch"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| Problem::Invalid("missing target architecture".into()))?;
    let driver = frr_runtime::DRIVER_VERSION;
    require(platform["driver"] == driver, "driver version mismatch")?;
    let manifest: toml::Table = include_str!("../../../Cargo.toml")
        .parse()
        .map_err(|e: toml::de::Error| Problem::Invalid(e.to_string()))?;
    let rev = manifest["workspace"]["dependencies"]["fsqlite"]["rev"].as_str();
    require(
        profile["schema"] == "frr.native.durability/1"
            && profile["fsqlite"] == "0.5.1"
            && rev.is_some()
            && profile["revision"].as_str() == rev
            && profile["features"] == json!(["native"])
            && profile["extensions"] == json!([])
            && profile["journal"] == "wal"
            && profile["synchronous"] == "full"
            && profile["install"]
                == json!([
                    "write",
                    "file_sync_all",
                    "verify",
                    "atomic_rename",
                    "directory_sync_all"
                ])
            && profile["scope"] == "process reopen only"
            && profile["power_loss_qualified"] == false
            && profile["os"].as_str().is_some_and(|s| !s.is_empty())
            && profile["filesystem_id"]
                .as_str()
                .is_some_and(|s| !s.is_empty()),
        "unrecognized durability profile",
    )?;
    let digest = Digest::hash(profile.to_string().as_bytes()).to_string();
    d.scope = format!(
        "frr-runtime native-store {driver}, fsqlite 0.5.1, {lane}/{arch}, {}, profile {digest}, process reopen only",
        profile["os"].as_str().unwrap_or_default()
    );
    d.inputs.push(format!("blake3:{digest}"));
    Ok(digest)
}

fn metric(d: &mut Decision, name: &str, value: u64) {
    d.measured
        .push(json!({"name":name,"value":value.to_string()}));
    d.figures.push(json!({"name":name,"value":value}));
}

fn benchmark(d: &mut Decision, v: &Json, lane: &str) -> Check<bool> {
    let errors = frr_bench::validate(v);
    require(
        errors.is_empty() && v["schema"] == frr_bench::backlog::SCHEMA,
        &format!("invalid native backlog receipt {errors:?}"),
    )?;
    scope(d, &v["native"]["profile"], lane, v)?;
    d.host = Some(v["host"].clone());
    let m = &v["measurements"];
    for field in [
        "appends_per_second_milli",
        "query_p50_ns",
        "query_p99_ns",
        "wall_ns",
    ] {
        metric(
            d,
            field,
            m[field]
                .as_u64()
                .ok_or_else(|| Problem::Invalid(field.into()))?,
        );
    }
    let peak = m["backlog"]
        .as_array()
        .and_then(|s| s.iter().filter_map(|t| t[1].as_u64()).max())
        .ok_or_else(|| Problem::Invalid("empty backlog".into()))?;
    metric(d, "peak_pending_appends", peak);
    d.inputs.push(format!(
        "blake3:{}",
        v["workload"]["input_digest"].as_str().unwrap_or_default()
    ));
    d.summary = format!(
        "HYPOTHESIS. The criterion requires a complete measurement. No numeric threshold is registered. Four appenders, eight readers, 32 commits and 64 queries. Host-contended = {}. The receipt retains all dispatch and drain times.",
        v["host_contended"]
    );
    Ok(true)
}

fn semantic(d: &mut Decision, v: &Json, key: &str) -> Check<bool> {
    let reference = suite::memory::run_full(44);
    let expected =
        serde_json::to_value(&reference).map_err(|err| Problem::Invalid(err.to_string()))?;
    require(
        v["memory"] == expected && reference.all_passed(),
        "memory results differ from the seed-44 reference",
    )?;
    let mut passed = true;
    let mut count = 0;
    for engine in ["drained_memory", "native"] {
        let actual: SuiteReport = serde_json::from_value(v[engine].clone())
            .map_err(|err| Problem::Invalid(err.to_string()))?;
        require(
            actual.seed == reference.seed && actual.results.len() == reference.results.len(),
            "missing or extra semantic cases",
        )?;
        for (control, row) in reference.results.iter().zip(&actual.results) {
            require(
                row.case == control.case && row.crash_point == control.crash_point,
                "case or cut order mismatch",
            )?;
            if match key {
                "suite-parity" => true,
                "isolation" => matches!(
                    row.case.as_str(),
                    "isolation" | "reader_pin_survives_reclaim" | "retained_reader_resume"
                ),
                "crash-cuts" => row.crash_point.is_some(),
                _ => false,
            } {
                count += 1;
                if !row.is_pass() {
                    passed = false;
                    d.summary.push_str(&format!(
                        " {engine} failed {} {:?}.",
                        row.case, row.crash_point
                    ));
                }
            }
        }
        if key == "suite-parity" && actual.backlog_samples != reference.backlog_samples {
            passed = false;
            d.summary.push_str(" Semantic backlog differs.");
        }
    }
    require(count > 0, "empty case selection")?;
    metric(d, "drained and native comparisons", count);
    Ok(passed)
}

fn flag(v: &Json, field: &str) -> Check<bool> {
    v[field]
        .as_bool()
        .ok_or_else(|| Problem::Invalid(format!("missing observation {field}")))
}
fn address(v: &Json, field: &str) -> Check<()> {
    require(
        v[field]
            .as_str()
            .is_some_and(|s| s.parse::<Digest>().is_ok()),
        &format!("invalid {field}"),
    )
}

fn recovery(
    d: &mut Decision,
    data: &Inputs,
    profile: &Json,
    tag: &str,
    platform: &Json,
) -> Check<bool> {
    let mut survived = true;
    for point in CrashPoint::ALL {
        let v = data.get(point.as_str())?;
        let before = &v["anchor_before"];
        let after = &v["anchor_after"];
        require(
            v["seed"] == 44
                && v["pid"].as_u64().is_some_and(|p| p > 0)
                && v["signal"] == 9
                && v["profile_digest"] == tag,
            "missing native process identity, profile, seed or signal",
        )?;
        for field in ["anchor_before", "anchor_after", "expected"] {
            address(v, field)?;
        }
        // The SIGKILL before COMMIT still leaves the previous root visible.
        let ack = point == CrashPoint::Acknowledgement;
        survived &=
            flag(v, "verified")? & flag(v, "prefix_verified")? & flag(v, "disposition_verified")?
                && after == &v["expected"]
                && (after != before) == ack;
    }
    metric(d, "process failure cuts", CrashPoint::ALL.len() as u64);
    let fault = data.get("fault-model")?;
    require(
        fault["arch"] == platform["arch"]
            && fault["os"] == platform["os"]
            && fault["driver"] == platform["driver"],
        "fault evidence from another platform",
    )?;
    let model = &fault["observation"]["storage_fault_model"];
    require(
        model["profile"] == *profile
            && model["model"] == "external-object-drop-unsynced/1"
            && model["metadata"] == "actual closed database preserved"
            && model["lost_directory_control"] == "cell_corrupted",
        "wrong fault model or insensitive missing-directory control",
    )?;
    let durable = flag(model, "survived")?
        & flag(model, "file_sync")?
        & flag(model, "directory_sync")?
        & flag(model, "live_readback")?;
    metric(
        d,
        "external object fault model survived",
        u64::from(durable),
    );
    d.summary.push_str(&format!(" Five process cuts survived = {survived}. External-object cache-loss experiment survived = {durable}. Database power loss is outside this scope."));
    Ok(survived && durable)
}

fn assess(key: &str, e: &Evidence, d: &mut Decision) -> Check<bool> {
    let data = Inputs::read(e, key)?;
    let lane = e.receipts[0].field("lane");
    if key == "backlog" {
        return benchmark(d, data.get(key)?, lane);
    }
    let platform = data.get(if key == "reopen" {
        "reopen"
    } else {
        "semantic"
    })?;
    let v = &platform["observation"];
    let profile = &v["profile"];
    require(platform["os"] == profile["os"], "driver OS mismatch")?;
    let tag = scope(d, profile, lane, platform)?;
    if key == "reopen" {
        for field in ["before", "after", "first"] {
            address(v, field)?;
        }
        let roots = v["objects"]
            .as_u64()
            .ok_or_else(|| Problem::Invalid("missing reachable object count".into()))?;
        metric(d, "reachable objects after reopen", roots);
        return Ok(flag(v, "intact")? & flag(v, "retry")?
            && v["commits"] == 1
            && roots == 2
            && v["before"] == v["after"]
            && v["after"] == v["first"]
            && v["external"] == BlobRef::for_bytes(b"freight").to_string());
    }
    d.summary =
        "Compared with the independently executed BD-0024.3 memory suite at seed 44.".into();
    let matched = semantic(d, v, key)?;
    if key == "crash-cuts" {
        if !matched {
            return Ok(false);
        }
        return recovery(d, &data, profile, &tag, platform);
    }
    Ok(matched)
}

fn judge(e: &mut Evidence, key: &str) -> Decision {
    let mut d = Decision {
        verdict: "not-run",
        reason: None,
        summary: String::new(),
        scope: "native-store".into(),
        figures: Vec::new(),
        measured: Vec::new(),
        host: None,
        inputs: e.receipts.iter().map(|r| r.sha256.clone()).collect(),
    };
    match assess(key, e, &mut d) {
        Ok(true) => d.verdict = "pass",
        Ok(false) => {
            d.verdict = "fail";
            d.reason = Some("KILL-SUITE-2");
            d.summary.push(' ');
            d.summary.push_str(CONSEQUENCE);
        }
        Err(Problem::Missing(cause)) => {
            d.reason = Some(cause);
            d.summary.push_str(&format!(
                " Scope limit for {key}. {cause}. Ineligible for M1 exit."
            ));
        }
        Err(Problem::Invalid(why)) => e.reject(key, why),
    }
    d
}

// A failed measurement carries its actual scope and links into the kill
// event. A missing run or unreadable input must never trigger a kill.
pub(super) fn event(
    repo: &std::path::Path,
    record: &str,
) -> super::Result<(std::path::PathBuf, String)> {
    let t = ledger::front_matter(record).map_err(super::fault)?;
    let date = t["date"]
        .as_str()
        .ok_or_else(|| super::fault("missing record date"))?;
    let data = json!({
        "gate":"KILL-SUITE-2","event":"KillFired","date":date,"filer":FILER,
        "reviewer":t["reviewer"],"evidence_links":t["evidence_links"],
        "fallback":"frr-store memory driver","consequence":CONSEQUENCE,
        "scope":t["scope"],"check":t["check"]
    });
    let body = toml::to_string(&data).map_err(super::fault)?;
    let text = format!("+++\n{body}+++\n\n# KILL-SUITE-2\n\n{CONSEQUENCE}\n");
    let problems = ledger::event_problems(&ledger::front_matter(&text).map_err(super::fault)?);
    if !problems.is_empty() {
        return Err(super::fault(problems.join(", ")));
    }
    Ok((
        repo.join(format!("docs/delivery/events/{date}-kill-suite-2-fired.md")),
        text,
    ))
}
