//! Verify ordered producer logs and the bytes behind each observation.
use super::{
    CARDS, Checked, Digest, Json, Receipt, bytes, decode, digest, hash, items, json, ledger,
    require,
};
use std::collections::{BTreeMap, BTreeSet};
const ISOLATION: &[&str] = &[
    "twin_pair",
    "twin_bytes",
    "report_leak",
    "cross_firm_delivery",
    "renamed_real_graph",
    "wall_locations",
];
const DISCLOSURE: &[&str] = &["disclosures", "draws", "bundle"];
pub(super) const WALLS: &[&str] = &[
    "serializer",
    "store",
    "command_registry",
    "observations",
    "reports",
    "scores",
];
const CHECKS: &[&str] = &[
    "truth_field_in_report_rejected",
    "illicit_truth_fork_rejected",
    "cross_firm_delivery_rejected",
    "twin_ab_bytes_equal",
    "twin_ab_refusal_leak_detected",
    "twin_ab_timestamp_leak_detected",
    "twin_ab_mask_and_reward_leak_detected",
    "wall_location_matrix",
    "privileged_channels_disabled_in_scoring",
    "no_projection_receipt",
    "renamed_real_graph_refused",
    "answer_key_leak_planted_fails",
];

// Match the terminal status, the ordered step log and each executed
// object's exact bytes. An exit 2 for the wrong reason is not a detection.
fn replay(r: &Receipt, steps: &[&str], plant: Option<(&str, &str)>) -> Checked<Vec<Json>> {
    let (script, bead) = if steps == ISOLATION {
        ("gen_isolation_generated", "BD-0329")
    } else {
        ("gen_disclosure_draws", "BD-0083")
    };
    let clean = r.body["summary"]["run_id"]
        .as_str()
        .ok_or("missing control run")?;
    let run = plant.map_or_else(|| clean.to_owned(), |(p, _)| format!("plant-{p}"));
    let dir = format!("/{script}/{run}/");
    let read = |name: &str| bytes(r, &format!("{dir}{name}"));
    let manifest = decode(read("run_manifest.json")?)?;
    let plan = decode(read("plan.json")?)?;
    let declared = items(&plan["steps"])?;
    let tag = json!(plant.map(|(p, _)| p));
    require(
        [&plan, &manifest].iter().all(|v| {
            v["bead"] == bead
                && v["script"] == script
                && v["run_id"] == run
                && v["plant"] == tag
                && v["self_test"] == false
                && v["runner"] == "frr-harness-e2e/1"
        }) && manifest["plan"] == "plan.json"
            && declared.len() == steps.len(),
        "producer manifest or plan mismatch",
    )?;
    let validation = decode(read("validate_log.json")?)?;
    let log = read("log.jsonl")?;
    // CV-7 cites the exact JSONL bytes. A validator report can agree on
    // every parsed field while describing a different byte stream.
    let citation = digest(log);
    if let Some((name, step)) = plant {
        // Older receipts cite the artifacts alone. Where a producer also
        // supplies a control inventory, each replay must match its own row.
        if let Some(declared) = r.body.get("negative_controls") {
            let count = if steps == ISOLATION { 3 } else { 1 };
            require(
                declared.as_array().is_some_and(|rows| {
                    rows.len() == count
                        && rows.iter().any(|row| {
                            row["plant"] == name
                                && row["exit_code"] == 2
                                && row["first_failing"] == step
                                && row["run_dir_digest"] == citation
                        })
                }),
                "plant log citation mismatch",
            )?;
        }
    } else {
        require(
            r.field("run_dir_digest") == citation
                && r.body.get("script_exit").is_none_or(|code| *code == 0),
            "control log citation mismatch",
        )?;
    }
    let records: Vec<Json> = std::str::from_utf8(log)
        .map_err(|_| "invalid log")?
        .lines()
        .map(|s| decode(s.as_bytes()))
        .collect::<Checked<_>>()?;
    let failure = plant.map(|(_, k)| k);
    let passed = match failure {
        Some(step) => steps
            .iter()
            .position(|&k| k == step)
            .ok_or("unregistered plant boundary")?,
        None => steps.len(),
    };
    let failed = usize::from(plant.is_some());
    require(
        r.field("bead") == bead
            && r.field("kind") == "e2e"
            && r.field("runner") == "e2e/lib/runner.sh"
            && records.len() == steps.len() + 1
            && items(&validation["records"])? == records
            && validation["verdict"]["verdict"] == "Valid"
            && validation["verdict"]["met"] == plant.is_none()
            && validation["exit_code"] == 2 * failed
            && validation["plan_bead"] == bead
            && validation["plan_plant"] == json!(plant.map(|(p, _)| p))
            && validation["plan_self_test"] == false,
        "runner validation and log disagree",
    )?;
    let summary = &records[steps.len()];
    require(
        summary["run_manifest"] == "run_manifest.json"
            && summary["tag"] == "summary"
            && summary["script"] == script
            && summary["bead"] == bead
            && summary["run_id"] == run
            && summary["plant"] == json!(plant.map(|(p, _)| p))
            && summary["denominator"] == steps.len()
            && summary["passed"] == passed
            && summary["failed"] == failed
            && summary["skipped"] == 0
            && summary["faults"] == 0
            && summary["unexecuted"] == steps.len() - passed - failed
            && summary["first_failing"] == json!(failure)
            && (plant.is_some() || *summary == r.body["summary"]),
        "wrong terminal result or enrollment",
    )?;
    let mut observed = Vec::new();
    for (i, &step) in steps.iter().enumerate() {
        let row = &records[i];
        let definition = &declared[i];
        require(
            definition["step"] == step
                && definition["kind"] == "artifact_step"
                && definition["required"] == true
                && definition["object"] == format!("{step}.json"),
            "missing required access fixture",
        )?;
        let verdict = if i < passed {
            "pass"
        } else if i == passed {
            "fail"
        } else {
            "unexecuted"
        };
        require(
            row["step"] == step
                && row["tag"] == "artifact_step"
                && row["script"] == script
                && row["run_id"] == run
                && row["verdict"] == verdict,
            "reordered or substituted step",
        )?;
        if i <= passed {
            let name = format!("{step}.json");
            let data = read(&name)?;
            require(
                row["object"] == name && row["digest"] == digest(data) && row["child_exit"] == 0,
                "unbound step output",
            )?;
            let actual = decode(data)?;
            require(
                row["predicate"] == definition["predicate"]
                    && items(&definition["record"])?
                        .iter()
                        .all(|key| key.as_str().is_some_and(|k| row.get(k) == actual.get(k))),
                "runner projection does not match observation",
            )?;
            observed.push(actual);
        }
    }
    Ok(observed)
}

pub(super) fn isolation(r: &Receipt) -> Checked<Vec<String>> {
    let checks = items(&r.body["tests"])?;
    require(
        checks.len() == CHECKS.len()
            && CHECKS.iter().all(|&n| {
                checks
                    .iter()
                    .any(|t| t["name"] == n && t["verdict"] == "pass")
            }),
        "isolation test missing",
    )?;
    let run = replay(r, ISOLATION, None)?;
    require(
        run.iter().all(|v| {
            v["world"] == CARDS[1].0 && v["synthetic"] == true && v["reality"] == "no-claim"
        }),
        "unrecognized isolation world",
    )?;
    let twins = &run[0]["trial"];
    let worlds = items(&twins["worlds"])?;
    let same = &run[1]["trial"];
    let frames = items(&same["receipts"])?;
    let draw = frr_gen::isolation_fixtures::GeneratedPair::draw(CARDS[1].0, 42)
        .and_then(|pair| pair.inspect())
        .map_err(|_| "cannot reproduce isolation pair")?;
    require(
        *twins == json!(draw)
            && draw.unchanged_tables >= 18
            && twins["generated"] == true
            && twins["projections"] == 0
            && twins["hidden_differences"] == 1
            && worlds.len() == 2
            && hash(&worlds[0])? != hash(&worlds[1])?
            && same["frames"] == 8
            && same["disclosure_ms"] == 23000
            && same["bytes_equal"] == true
            && same["differences"] == json!([])
            && same["receipts_equal"] == true
            && frames.len() == 2
            && hash(&frames[0])? == hash(&frames[1])?
            && same["diverged_at_disclosure"] == true,
        "twin noninterference failed",
    )?;
    let leak = &run[2]["trial"];
    let cross = &run[3]["trial"];
    let graph = &run[4]["trial"];
    require(
        leak["copied"] == false
            && leak["delivered"] == 0
            && leak["issued"] == 0
            && leak["refusal"]["code"] == 525
            && cross["delivered_rows"] == 0
            && cross["unchanged"] == true
            && cross["authorized_rows"] == 1
            && cross["refusal"]["code"] == 303
            && graph["generated"] == true
            && graph["projections"] == 0
            && graph["refused_by_fingerprint"] == true,
        "access or topology escape",
    )?;
    let wall = &run[5]["trial"];
    let access = items(&wall["locations"])?;
    require(
        access.len() == WALLS.len()
            && wall["privileged_denials"] == 6
            && wall["rejections"] == 6
            && wall["fork"]["actor_branches"] == 0
            && wall["fork"]["authorized_branches"] == 1
            && wall["fork"]["unchanged"] == true
            && wall["fork"]["refusal"]["code"] == 603,
        "unblocked branch or incomplete wall",
    )?;
    for ((point, &name), code) in access.iter().zip(WALLS).zip([0, 302, 302, 303, 525, 302]) {
        require(
            point["location"] == name
                && point["control_passed"] == true
                && point["filtered"] == (code == 0)
                && if code == 0 {
                    point.get("refusal") == Some(&Json::Null)
                } else {
                    point["refusal"]["code"] == code
                },
            "access path failed its control or let truth through",
        )?;
    }
    let leak_run = replay(r, ISOLATION, Some(("leak_passes", "report_leak")))?;
    let bad = &leak_run[2]["trial"];
    let wrong = replay(r, ISOLATION, Some(("wrong_refusal", "cross_firm_delivery")))?;
    let skew = replay(r, ISOLATION, Some(("unequal_twin_bytes", "twin_bytes")))?;
    let bytes = &skew[1]["trial"];
    require(
        bad["copied"] == true
            && bad["issued"] == 1
            && bad["delivered"] == 1
            && bad.get("refusal") == Some(&Json::Null)
            && wrong[3]["trial"]
                == json!({"authorized_rows":1,"delivered_rows":0,"unchanged":true,"refusal":{"code":301,"family":"Authority","exit":7}})
            && bytes["bytes_equal"] == false
            && bytes["differences"] == json!(["actor_bytes"])
            && bytes["receipts_equal"] == true,
        "isolation plant did not activate at its intended boundary",
    )?;
    Ok(draw.worlds.iter().map(|v| format!("blake3:{v}")).collect())
}

pub(super) fn case_bundle(
    r: &Receipt,
    figures: &mut Json,
    inputs: &mut Vec<String>,
    cases: &BTreeSet<&str>,
) -> Checked<()> {
    let run = replay(r, DISCLOSURE, None)?;
    let bundle = &run[2];
    let groups = &bundle["groups"];
    require(
        bundle["errors"] == json!([])
            && bundle["closure"]["forbidden"] == json!([])
            && bundle["closure"]["blocked_controls"] == json!(["WP-07", "BD-0036", "BD-0305"])
            && groups.as_object().is_some_and(|o| o.len() == 4),
        "wrong disclosure closure or groups",
    )?;
    for (po, n) in [
        ("PO-GEN-3", 21),
        ("PO-GEN-4", 2),
        ("PO-GEN-5", 3),
        ("PO-GEN-6", 9),
    ] {
        require(
            groups[po]["cases"]
                .as_object()
                .is_some_and(|m| m.len() == n)
                && !items(&groups[po]["seeds"])?.is_empty(),
            "missing proof cases or seeds",
        )?;
        figures["seeds"][po] = groups[po]["seeds"].clone();
    }
    let mut operators = BTreeSet::new();
    let folder = format!(
        "/gen_disclosure_draws/{}/",
        r.body["summary"]["run_id"]
            .as_str()
            .ok_or("missing run id")?
    );
    let mut seen = BTreeSet::new();
    let mut seeds: BTreeMap<String, Vec<Json>> = BTreeMap::new();
    for (report, (step, n)) in run.iter().zip([("disclosures", 21), ("draws", 14)]) {
        let data = bytes(r, &format!("{folder}{step}-cases.json"))?;
        let table = decode(data)?;
        let rows = items(&table)?;
        let sha = ledger::sha256_hex(data);
        let log = bytes(r, &format!("{folder}{step}.log"))?;
        require(
            report["reality"] == "no-claim"
                && report["binary_exit"] == 0
                && report["errors"] == json!([])
                && report["cases"] == n
                && rows.len() == n
                && report["case_sha256"] == sha
                && report["log_sha256"] == ledger::sha256_hex(log)
                && report["receipts"].as_object().is_some_and(|v| v.len() == n),
            "unbound disclosure or draw cases",
        )?;
        let prefix = if step == "disclosures" {
            "BD00831 "
        } else {
            "BD00832 "
        };
        let output = std::str::from_utf8(log).map_err(|_| "invalid case transcript")?;
        let mut logged = output
            .lines()
            .filter_map(|s| s.strip_prefix(prefix))
            .map(|s| decode(s.as_bytes()))
            .collect::<Checked<Vec<_>>>()?;
        logged.sort_by(|a, b| a["case"].as_str().cmp(&b["case"].as_str()));
        require(
            logged == rows
                && output.contains(&format!(
                    "test result: ok. {n} passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;"
                )),
            "case observations do not match the test execution",
        )?;
        let binary = hash(&report["binary_sha256"])?;
        figures["binaries"][step] = json!(format!("sha256:{binary}"));
        inputs.push(format!("sha256:{sha}"));
        for row in rows {
            let name = row["case"].as_str().ok_or("case name")?;
            let po = row["po"].as_str().ok_or("case group")?;
            let receipt = &row["receipt"];
            require(groups.get(po).is_some(), "unknown proof group")?;
            let observed = seeds.entry(po.to_owned()).or_default();
            for key in ["seed", "seed_byte", "rotation_byte", "seeds"] {
                if let Some(value) = receipt.get(key) {
                    let seed = json!({(key):value});
                    if !observed.contains(&seed) {
                        observed.push(seed);
                    }
                }
            }
            if let Some(value) = receipt["predicate"].get("movement_seed") {
                observed.push(json!({"movement_seed":value}));
            }
            let encoded = serde_json::to_vec(receipt).map_err(|_| "receipt encoding")?;
            let root = Digest::hash(&encoded).to_string();
            let selected = &groups[po]["cases"][name];
            require(
                cases.contains(name)
                    && seen.insert(name.to_owned())
                    && (step == "disclosures") == (po == "PO-GEN-3")
                    && groups[po]["fixture_sha256"] == sha
                    && row["digest"] == root
                    && report["receipts"][name] == root
                    && selected["receipt"] == root
                    && row["denominator"].as_u64().is_some_and(|n| n > 0)
                    && selected["denominator"] == row["denominator"]
                    && [row, receipt]
                        .iter()
                        .all(|v| v["survivors"].is_null() || v["survivors"] == json!([])),
                "case digest, support or planted control changed",
            )?;
            if po == "PO-GEN-3" {
                let reports = items(&receipt["reports"])?;
                require(
                    row["denominator"] == reports.len(),
                    "missing disclosure reports",
                )?;
                for sample in reports {
                    require(
                        sample["manifest"]["purpose"] == "Discovery"
                            && !items(&sample["manifest"]["unverified"])?.is_empty(),
                        "unqualified operator used outside discovery",
                    )?;
                    operators.insert(hash(&sample["rule"]["operator"])?.to_owned());
                }
                if name == "ep724_16_2_3" {
                    require(
                        receipt["predicate"]["hours_x1000"] == 16667
                            && receipt["predicate"]["unweighted"] == 15000,
                        "eligible-visit weighting changed",
                    )?;
                }
            }
        }
    }
    require(
        json!(seeds) == figures["seeds"],
        "reported seeds do not match producer cases",
    )?;
    require(
        seen.contains("ep724_16_2_3") && operators.len() == 13 && run[0]["average_plant"] == false,
        "missing operator evidence",
    )?;
    figures["discovery_only"] = json!(operators);
    let fault = replay(r, DISCLOSURE, Some(("average_of_means", "disclosures")))?;
    let raw = bytes(
        r,
        "/gen_disclosure_draws/plant-average_of_means/disclosures.log",
    )?;
    let text = std::str::from_utf8(raw).map_err(|_| "invalid average plant log")?;
    require(
        fault[0]["binary_sha256"] == run[0]["binary_sha256"]
            && fault[0]["binary_exit"] == 101
            && fault[0]["average_plant"] == true
            && fault[0]["cases"] == 20
            && fault[0]["log_sha256"] == ledger::sha256_hex(raw)
            && text.contains("service::ep724_16_2_3")
            && text.contains("left: 15000\n right: 16667")
            && text.contains(
                "test result: FAILED. 20 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out;",
            ),
        "weighted-mean plant did not reach the dwell assertion",
    )?;
    Ok(())
}
