//! BD-0081. Check the actual trial roster and outcomes before the three
//! battery reports can accompany a T-KERN-17 dry run. This does not admit
//! the daemon or set latency budgets.
use crate::gate_record::suite::{recovered_head, yard};
use frr_bench::t_kern_17::{HANDOFF_V1, Receipt};
use frr_core::Digest;
use frr_store::{BlobRef, GENESIS_COMMIT_REF, memory::CrashPoint};
use serde_json::{Value as Json, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    process::ExitCode,
};

const SCHEDULE: &str = include_str!("../../crates/frr-runtime/fixtures/schedule-suite.json");
const RESTART: &str = include_str!("../../crates/frr-runtime/fixtures/restart-battery.json");

fn ensure(ok: bool, why: &str) -> Result<(), String> {
    ok.then_some(()).ok_or_else(|| why.to_owned())
}

fn read(dir: &Path, file: &str) -> Result<Json, String> {
    let data = fs::read(dir.join(file)).map_err(|e| format!("{file}: {e}"))?;
    serde_json::from_slice(&data).map_err(|e| format!("{file}: {e}"))
}
fn array<'a>(v: &'a Json, key: &str) -> Result<&'a [Json], String> {
    v[key]
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| format!("missing {key}"))
}
fn number(v: &Json, key: &str) -> Result<u64, String> {
    v[key].as_u64().ok_or_else(|| format!("invalid {key}"))
}
fn pin(value: &Json) -> Result<String, String> {
    let data = serde_json::to_vec(value).map_err(|e| e.to_string())?;
    Ok(Digest::hash(&data).to_string())
}
fn address(value: &Json) -> bool {
    value.as_str().is_some_and(|s| {
        s.len() == 64
            && s.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

/// Compare a selection from a mutation report with the compiled registry.
/// Callers still check their exact roster, baselines and execution evidence.
/// Matching a failure to the report's own kill list alone would let a
/// substituted suite certify itself.
fn verify_mutation_targets(rows: &[Json]) -> Result<(), String> {
    let rules: crate::mutants::Registry = toml::from_str(include_str!(
        "../../crates/frr-harness/mutations/registry.toml"
    ))
    .map_err(|e| e.to_string())?;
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

fn reopened(v: &Json, id: &str, seed: u64) -> Result<(), String> {
    let store = &v["store"];
    let before = &store["before"];
    let after = &store["after"];
    let retry = &v["restart"];
    let w = &v["worker"];
    let trace = if let Some(point) = CrashPoint::ALL.into_iter().find(|p| p.as_str() == id) {
        let process = &v["native"];
        let prior = yard(
            GENESIS_COMMIT_REF.digest(),
            1,
            vec![BlobRef::for_bytes(b"record").digest()],
        );
        let head = recovered_head(
            prior,
            point,
            u16::try_from(seed).map_err(|_| "publication seed")?,
        );
        ensure(
            retry["reopen"] == "verified"
                && process["pid"] == w["writer_pid"]
                && number(process, "pid")? > 0
                && w["scope"] == "process_local_dispatch"
                && w["retirement"] == "writer_reaped"
                && process["signal"] == 9
                && process["seed"] == seed
                && process["cut"] == id
                && process["verified"] == true
                && process["prefix_verified"] == true
                && process["disposition_verified"] == true
                && process["anchor_before"] == prior.to_string()
                && v["checkpoint"] == process["anchor_before"]
                && before["heads"] == json!([prior.to_string()])
                && after["heads"] == json!([head.to_string()])
                && before["epoch"] == 1
                && after["epoch"] == 2
                && before["idempotency_rows"] == 1
                && after["idempotency_rows"]
                    == if point == CrashPoint::Acknowledgement {
                        2
                    } else {
                        1
                    }
                && v["queue"]["scope"] == "direct_drained_dispatch"
                && v["queue"]["admitted"] == w["permits_held"]
                && ["anchor_after", "expected", "head"]
                    .iter()
                    .all(|&field| process[field] == head.to_string()),
            "publication trial did not reopen its committed prefix",
        )?;
        json!([id, seed, prior.to_string(), head.to_string(), true])
    } else {
        let phase = match id {
            "mid_slice" => "Running",
            "mid_drain" => "Draining",
            _ => return Err(format!("unregistered cut {id}")),
        };
        sweep_settlement(v, true, 2)?;
        ensure(
            retry["phase"] == phase
                && retry["reopen"] == "verified_twice"
                && retry["repeated_settlements"] == 0
                && v["signal"] == 9
                && number(v, "pid")? > 0
                && store["reopened"] == *before
                && v["replay"]["skip_slice_settlement"] == false
                && retry["admissions_aborted"] == before["open_admissions"],
            "interrupted work was not recovered and retired exactly once",
        )?;
        json!([
            seed,
            id,
            phase,
            before["run"],
            before["generation"],
            before["sequence"],
            v["checkpoint"],
            after["charged"],
            after["reservations"]
        ])
    };
    ensure(
        v["schedule_trace_digest"] == pin(&trace)?,
        "restart trace differs from its trial",
    )
}

// Both batteries interrupt the same five-event plan at the second
// two-event grant. An uncertain grant is charged once, never retried.
fn sweep_settlement(v: &Json, interrupted: bool, requests: u64) -> Result<(), String> {
    let before = &v["store"]["before"];
    let after = &v["store"]["after"];
    let (generation, charged, remaining) = if interrupted { (2, 4, 1) } else { (3, 5, 0) };
    ensure(
        before["run"] == v["key"]
            && after["run"] == v["key"]
            && before["generation"] == 2
            && before["sequence"] == 3
            && before["charged"] == 2
            && before["remaining"] == 3
            && before["reservations"] == 3
            && before["open_admissions"] == 2
            && before["idempotency_rows"] == 2
            && before["request_count"] == 2
            && before["result_absent"] == true
            && after["result_absent"] == true
            && after["open_admissions"] == 0
            && after["request_count"] == requests
            && after["idempotency_rows"] == requests
            && after["generation"] == generation
            && after["charged"] == charged
            && after["remaining"] == remaining,
        "sweep settlement differs from granted work or outstanding admissions",
    )
}

// Reconstruct RT-3's scoped client key without trusting either snapshot.
// All five protocols run the same move in the east yard, session 18,
// generation 5. The transport fault does not change operation identity.
fn protocol_key(seed: u64) -> String {
    let mut scope = b"rt3/operation/v1\0".to_vec();
    scope.extend(frr_core::ids::PrincipalId::new(3).to_bytes());
    scope.extend(Digest::hash(b"east/yard").to_bytes());
    scope.extend(18_u64.to_be_bytes());
    scope.extend(5_u64.to_be_bytes());
    scope.extend(Digest::hash(&seed.to_be_bytes()).to_bytes());
    scope.extend(b"move/1");
    Digest::hash(&scope).to_string()
}

fn scheduled(v: &Json, id: &str) -> Result<(), String> {
    let reopen = &v["restart"]["reopen"];
    ensure(v["schedule"].is_u64(), "missing DPOR schedule")?;
    match id {
        "reconnect" | "slice_yield" | "crash_after_second_grant" => {
            ensure(reopen == "same_process", "wrong sweep restart scope")?;
            sweep_settlement(v, id == "crash_after_second_grant", 3)
        }
        _ => {
            let before = &v["store"]["before"];
            let after = &v["store"]["after"];
            // Admission always leaves one row. A publication adds a second,
            // even when its reply is lost. Only an interrupt that settles
            // the admission before publish can preclude that second row.
            let interrupted = v["trace_class"] == "interrupt_first"
                && matches!(id, "disconnect" | "cancel" | "supervisor_restart");
            let rows = if interrupted { 1 } else { 2 };
            let expected = if id == "supervisor_restart" {
                "memory"
            } else {
                "not_requested"
            };
            ensure(
                reopen == expected
                    && v["key"] == protocol_key(number(v, "seed")?)
                    && v["queue"]["admitted"] == 1
                    && v["queue"]["depth"] == 0
                    && v["worker"]["permits_held"] == 1
                    && before["request_key"] == v["key"]
                    && after["request_key"] == v["key"]
                    && array(before, "heads")?.len() == 1
                    && array(after, "heads")?.len() == 1
                    && before["heads"][0] == v["checkpoint"]
                    && after["heads"] != before["heads"]
                    && before["idempotency_rows"] == 1
                    && after["idempotency_rows"] == rows
                    && before["object_reservations"] == 0
                    && before["reservations"] == 1
                    && before["disposition_seq"] == 0
                    && after["disposition_seq"] == 1
                    && after["object_reservations"] == 0,
                "protocol restart or disposition differs from the admitted request",
            )
        }
    }
}

fn resources(v: &Json) -> Result<(), String> {
    let w = &v["worker"];
    let q = &v["queue"];
    ensure(
        number(q, "admitted")? > 0
            && number(w, "permits_held")? > 0
            && ["depth", "age_ms", "refused"]
                .iter()
                .all(|&k| q[k].is_u64())
            && w["permits_held"] == w["permits_released_at_retirement"]
            && w["permits_remaining"] == 0,
        "missing queue observation or outstanding worker permit",
    )?;
    for side in ["before", "after"] {
        let state = &v["store"][side];
        let heads = array(state, "heads")?;
        ensure(
            !heads.is_empty()
                && heads.iter().all(address)
                && state["idempotency_rows"].is_u64()
                && state["reservations"].is_u64(),
            "missing store evidence",
        )?;
    }
    ensure(
        v["store"]["after"]["reservations"] == 0
            && v["restart"]["obligations_resolved"] == true
            && v["publication_verified"] == true
            && v["fence_verified"] == true
            && v.get("failure") == Some(&Json::Null)
            && ["checkpoint", "key", "schedule_trace_digest"]
                .iter()
                .all(|&k| address(&v[k])),
        "unresolved obligation, missing trace, publication or fence failure",
    )
}

fn coverage(run: &Json, native: bool, mutants: &mut BTreeSet<String>) -> Result<(), String> {
    let src = if native { RESTART } else { SCHEDULE };
    let declared: Json = serde_json::from_str(src).map_err(|e| e.to_string())?;
    let scenarios = array(&declared, "scenarios")?;
    let items = array(run, "items")?;
    ensure(
        run["schema"] == "frr.ballast.run/1"
            && run["manifest"] == declared
            && run["manifest_blake3"] == Digest::hash(src.as_bytes()).to_string()
            && run["bounds"] == scenarios[0]["bounds"]
            && run["executed"] == items.len()
            && run["passed"] == true
            && run["failures"] == json!([])
            && [
                "lost_obligations",
                "orphan_publications",
                "fence_violations",
            ]
            .iter()
            .all(|&key| run[key] == 0),
        "inconsistent manifest, denominator or terminal result",
    )?;
    let mut seeds = 0usize;
    let mut distinct = BTreeSet::new();
    let mut traces = BTreeSet::new();
    for scenario in scenarios {
        let id = scenario["id"].as_str().ok_or("missing scenario id")?;
        for name in array(scenario, "mutations")? {
            mutants.insert(name.as_str().ok_or("invalid mutation")?.to_owned());
        }
        let mut counts = BTreeMap::new();
        for seed in array(scenario, "seeds")? {
            counts.insert(seed.as_u64().ok_or("invalid root seed")?, 0_u64);
        }
        seeds += counts.len();
        let mut classes = BTreeSet::new();
        let max = number(&scenario["bounds"], "max_schedules_per_seed")?;
        for item in items.iter().filter(|v| v["scenario"] == id) {
            let root = number(item, "root_seed")?;
            let seed = number(item, "seed")?;
            let class = item["trace_class"].as_str().ok_or("missing trace class")?;
            let count = counts.get_mut(&root).ok_or("unregistered trial root")?;
            ensure(
                *count != 0 || seed == root,
                "first trial must exercise its registered root",
            )?;
            *count += 1;
            ensure(
                [
                    "seeds",
                    "bounds",
                    "trace_classes",
                    "crash_cuts",
                    "mutations",
                ]
                .iter()
                .all(|&field| item[field] == scenario[field])
                    && array(scenario, "trace_classes")?.contains(&item["trace_class"])
                    && (1..=number(&scenario["bounds"], "max_steps")?)
                        .contains(&number(item, "steps")?)
                    && distinct.insert((id, root, seed))
                    && traces.insert(
                        item["schedule_trace_digest"]
                            .as_str()
                            .ok_or("missing trace identity")?,
                    )
                    && item["restart"].get("cut")
                        == Some(scenario["crash_cuts"].get(0).unwrap_or(&Json::Null)),
                &format!("{id}/{root}: duplicate, displaced or incomplete trial"),
            )?;
            classes.insert(class);
            resources(item).map_err(|e| format!("{id}/{root}: {e}"))?;
            if native {
                ensure(root == seed, "restart seed changed")?;
                reopened(item, id, seed).map_err(|e| format!("{id}/{root}: {e}"))?;
            } else {
                scheduled(item, id).map_err(|e| format!("{id}/{root}: {e}"))?;
            }
        }
        ensure(
            counts.values().all(|&n| (1..=max).contains(&n))
                && classes.len() == array(scenario, "trace_classes")?.len(),
            &format!("{id}: incomplete or out-of-bounds exploration"),
        )?;
    }
    let traces: Vec<_> = items.iter().map(|i| &i["schedule_trace_digest"]).collect();
    ensure(
        distinct.len() == items.len()
            && run["seed_count"] == seeds
            && run["trace_digest"] == pin(&json!(traces))?,
        "trial count, scenario or ordered trace changed",
    )?;
    if native {
        for side in ["before", "after"] {
            let heads: Vec<_> = items.iter().map(|v| &v["store"][side]["heads"]).collect();
            let key = format!("anchor_{side}");
            ensure(
                run[&key] == pin(&json!(heads))? && run[&key] == run["additional"][&key],
                "restart anchors changed",
            )?;
        }
        ensure(
            run["anchor_before"] != run["anchor_after"],
            "no committed publication",
        )?;
    } else {
        let slices = array(&run["additional"], "slice_cases")?;
        let names = frr_runtime::sweep::SLICE_CASES;
        ensure(
            declared["slice_cases"] == json!(names)
                && slices.len() == names.len()
                && slices.iter().zip(names).all(|(v, name)| {
                    v["case"] == name
                        && v["test"] == format!("sweep::tests::{name}")
                        && v["exit"] == 0
                        && address(&v["transcript_blake3"])
                }),
            "sweep case missing or changed",
        )?;
    }
    Ok(())
}

fn mutations(root: &Path, expected: &BTreeSet<String>) -> Result<(), String> {
    let m = read(root, "mutations.json")?;
    let report = read(root, "registered.json")?;
    let rows = array(&report, "mutants")?;
    let bases = array(&report, "baselines")?;
    let summary = &report["summary"];
    verify_mutation_targets(rows)?;
    ensure(
        m["report"] == report
            && m["runner_exit"] == 0
            && m["passed"] == true
            && m["failed"] == json!([])
            && report["schema"] == "frr-mutation-report/1"
            && m["declared"] == json!(expected)
            && rows.len() == expected.len()
            && bases.len() == 3
            && summary["killed"] == expected.len()
            && summary["survived"] == 0
            && summary["invalid_run"] == 0,
        "incomplete mutation run",
    )?;
    let mut targets = BTreeSet::new();
    for name in expected {
        let row = rows
            .iter()
            .find(|r| r["id"] == *name)
            .ok_or_else(|| format!("missing {name}"))?;
        let package = row["package"].as_str().ok_or("missing package")?;
        let test = row["test"].as_str().ok_or("missing target")?;
        targets.insert((package, test));
        let streams = |suffix: &str| {
            fs::read_to_string(root.join("activation").join(format!("{name}.{suffix}")))
                .map_err(|e| format!("{name}: {e}"))
        };
        let out = streams("stdout")?;
        let err = streams("stderr")?;
        let activated = err
            .lines()
            .filter(|l| {
                l.strip_prefix("MUTANT_ACTIVATED: ")
                    .and_then(|s| s.split_whitespace().next())
                    == Some(name.as_str())
            })
            .count();
        let mut observed: Vec<_> = out
            .lines()
            .filter_map(|l| l.strip_prefix("test ")?.strip_suffix(" ... FAILED"))
            .collect();
        observed.sort_unstable();
        let matches = |field: &str| -> Result<bool, String> {
            let mut wanted: Vec<_> = array(row, field)?
                .iter()
                .map(|f| f.as_str().ok_or("missing test name"))
                .collect::<Result<_, _>>()?;
            wanted.sort_unstable();
            Ok(observed == wanted)
        };
        ensure(
            bases.iter().any(|b| {
                b["package"] == package
                    && b["test"] == test
                    && b["ok"] == true
                    && b["exit_code"] == 0
                    && b.get("reason") == Some(&Json::Null)
            }) && row["exit_code"] == 101
                && row["verdict"] == "Killed"
                && row.get("reason") == Some(&Json::Null)
                && row["activation"] == activated
                && activated > 0
                && !observed.is_empty()
                && matches("kills")?
                && matches("failed")?
                && out.contains("test result: FAILED."),
            &format!("{name}: kill does not match activation, baseline or failing tests"),
        )?;
    }
    ensure(
        targets.len() == bases.len(),
        "mutation target lacks a distinct baseline",
    )
}

/// Replay a complete directory produced by m1_ballast_battery.sh.
fn verify(root: &Path) -> Result<Json, String> {
    let dry: Receipt =
        serde_json::from_value(read(root, "dry/receipt.json")?).map_err(|e| e.to_string())?;
    dry.validate()?;
    let bytes = fs::read(root.join("dry/manifest.json")).map_err(|e| e.to_string())?;
    ensure(
        dry.manifest.bytes()? == bytes,
        "dry run manifest bytes do not match handoff",
    )?;
    let schedule = read(root, "schedule.json")?;
    let restart = read(root, "restart.json")?;
    let mut expected = BTreeSet::new();
    coverage(&schedule, false, &mut expected)?;
    coverage(&restart, true, &mut expected)?;
    mutations(root, &expected)?;
    Ok(
        json!({"handoff_sha256":HANDOFF_V1,"schedule_trace":schedule["trace_digest"],"restart_trace":restart["trace_digest"],
        "schedule_seeds":schedule["seed_count"],"schedules":schedule["executed"],"restart_trials":restart["executed"],
        "mutation_kills":expected}),
    )
}

pub(crate) fn check(args: &[String]) -> ExitCode {
    let [root] = args else {
        eprintln!("usage: xtask ballast-battery <run-directory>");
        return ExitCode::from(2);
    };
    let (code, report) = match verify(Path::new(root)) {
        Ok(battery) => (0, json!({"valid":true,"battery":battery})),
        Err(detail) => (
            3,
            json!({"valid":false,"rule":"bench/ballast-battery","detail":detail}),
        ),
    };
    println!("{report}");
    ExitCode::from(code)
}
