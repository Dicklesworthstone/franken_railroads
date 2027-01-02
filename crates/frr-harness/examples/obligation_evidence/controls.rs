//! Independent checks that precede the registry evaluator. In particular,
//! a libtest panic alone cannot establish the cross-unit compile contract.
use super::*;
use frr_core::{
    Blake3,
    money::{Currency, Money},
    quantity::{AmountResult, PairingWitness, SignQuery},
};
use frr_harness::e2elog::{Digest, LogRecord, StepVerdict, validate_log_str};
use std::collections::BTreeSet;

pub(super) fn inventory(list: &str, want: &[&str]) -> Result<()> {
    let names = list
        .lines()
        .filter_map(|l| l.strip_suffix(": test"))
        .collect::<Vec<_>>();
    require(
        names.len() == want.len()
            && names.iter().copied().collect::<BTreeSet<_>>() == want.iter().copied().collect(),
        "binary selection differs from the enrolled inventory",
    )
}

pub(super) fn bind(lane: &Lane, candidate: &str, parent: &str, host: &str) -> Result<()> {
    bind_tools(
        lane,
        candidate,
        parent,
        host,
        &[
            "frr_core",
            "amount_result",
            "typed_eq",
            "xtask",
            "frr-harness",
        ],
    )
}

pub(super) fn bind_tools(
    lane: &Lane,
    candidate: &str,
    parent: &str,
    host: &str,
    tools: &[&str],
) -> Result<()> {
    require(lane.parent == parent, "unrelated parent run")?;
    require(
        lane.candidate == candidate && lane.profile == "debug" && lane.host == host,
        "candidate, profile or host mismatch",
    )?;
    let triple = match host {
        "x86_64-linux" => "x86_64-unknown-linux-gnu",
        "aarch64-macos" => "aarch64-apple-darwin",
        _ => return Err("wrong reference host".into()),
    };
    require(
        lane.toolchain
            .lines()
            .any(|l| l == format!("host: {triple}"))
            && lane.toolchain.lines().any(|l| l == "release: 1.100.0"),
        "toolchain or target differs",
    )?;
    for &name in tools {
        let hash = lane
            .binaries
            .get(name)
            .ok_or("missing executable binding")?;
        require(
            hash.starts_with("sha256:") && Digest::parse(hash).is_ok(),
            "invalid binary digest",
        )?;
    }
    require(
        lane.binaries.values().collect::<BTreeSet<_>>().len() == tools.len()
            && lane.binaries.len() == tools.len(),
        "repeated or additional binary",
    )
}

fn diagnostic(text: &str, code: &str, expr: &str) -> Result<()> {
    let mut hits = 0;
    for line in text.lines() {
        let d: Value = serde_json::from_str(line)?;
        if d["level"] != "error" {
            continue;
        }
        if d["code"].is_null() && d["message"] == "aborting due to 1 previous error" {
            continue;
        }
        let rendered = d["rendered"].as_str().unwrap_or_default();
        require(
            d["code"]["code"] == code
                && rendered.contains("Money")
                && rendered.contains("CarHours")
                && d["spans"].as_array().is_some_and(|spans| {
                    spans.iter().any(|s| {
                        s["is_primary"] == true
                            && s["text"][0]["text"]
                                .as_str()
                                .is_some_and(|line| line.contains(expr))
                    })
                }),
            "case14 unrelated compiler failure",
        )?;
        hits += 1;
    }
    require(hits == 1, "case14 must produce exactly one unit diagnostic")
}

fn activated(report: &Value, id: &str) -> Result<u64> {
    let m = report["mutants"]
        .as_array()
        .and_then(|rows| rows.iter().find(|m| m["id"] == id))
        .ok_or_else(|| format!("unexecuted {id}"))?;
    let count = m["activation"].as_u64().unwrap_or(0);
    require(
        m["verdict"] == "Killed" && m["exit_code"] == 101 && count > 0,
        &format!("inactive or surviving {id}"),
    )?;
    Ok(count)
}

fn check_kills(lane: &Lane, report: &Value) -> Result<()> {
    for (id, failures) in [(MID, 2), (UNITS, 1)] {
        let count = activated(report, id)?;
        let stdout = lane.text(&format!("{id}.stdout"))?;
        let stderr = lane.text(&format!("{id}.stderr"))?;
        let marker = format!("MUTANT_ACTIVATED: {id} ");
        require(
            stderr.lines().filter(|l| l.starts_with(&marker)).count() as u64 == count
                && stdout.lines().any(|l| {
                    l.starts_with("test result: FAILED.")
                        && l.contains(&format!("; {failures} failed;"))
                }),
            &format!("unconfirmed activation or failure for {id}"),
        )?;
        if id == UNITS {
            require(
                stderr.contains("dollars must not order against car-hours")
                    && stderr.contains("Money<CarHours ord=true eq=true; control=true"),
                "case14 unrelated failure",
            )?;
        } else {
            require(
                stderr.contains("case13_bounded_never_point")
                    && stderr.contains("gave Point")
                    && stderr.contains("case13_control")
                    && stderr.contains("left: Point")
                    && stderr.contains("right: Bounded"),
                "case13 unrelated failure",
            )?;
        }
    }
    Ok(())
}

fn child(lane: &Lane) -> Result<()> {
    let run = format!("{}-{}", lane.parent, lane.host);
    let plan = lane.json("plan.json")?;
    let report_sha = digest(lane.text("mutations.json")?.as_bytes());
    require(
        plan["run_id"] == run
            && plan["script"] == CHILD
            && plan["breakdown"]["dr_cases"] == json!([13, 14])
            && plan["breakdown"]["inputs"]["mutation_report_sha256"] == report_sha,
        "child run identity differs",
    )?;
    let log = validate_log_str(lane.text("plan.json")?, lane.text("log.jsonl")?);
    require(
        log.eligible_for_criterion_evidence("BD-0344") && log.records.len() == 5,
        "invalid four-step child log",
    )?;
    for (i, step) in [
        "case13-control",
        "case13-mutant",
        "case14-control",
        "case14-mutant",
    ]
    .iter()
    .enumerate()
    {
        let LogRecord::ArtifactStep(record) = &log.records[i] else {
            return Err("missing child artifact".into());
        };
        let file = format!("{}.json", step.replace('-', "_"));
        let input = lane.text(&file)?;
        require(
            record.step == *step
                && record.script == CHILD
                && record.run_id == run
                && record.object == file
                && record.verdict == StepVerdict::Pass
                && record.child_exit == Some(0)
                && record.digest.as_deref()
                    == Some(Digest::blake3_bytes(input.as_bytes()).as_str())
                && plan["steps"][i]["required"] == true,
            &format!("wrong child reference {step}"),
        )?;
        let obj: Value = serde_json::from_str(input)?;
        match *step {
            "case13-control" | "case14-control" => require(
                obj["test"] == step.replace('-', "_")
                    && obj["exit_code"] == 0
                    && obj["passed"] == 1
                    && obj["failed"] == 0
                    && obj["result_line_found"] == true,
                "wrong case control",
            )?,
            "case13-mutant" => require(
                obj["id"] == MID
                    && obj["outcome"] == "Killed"
                    && obj["baseline"] == "green"
                    && obj["planted"].is_null()
                    && obj["commit"] == lane.candidate
                    && obj["report_sha256"] == report_sha
                    && obj["activation"] == activated(&lane.json("mutations.json")?, MID)?,
                "case13 wrong mutation receipt",
            )?,
            _ => require(
                obj["compile_fail_matched"] == true
                    && obj["mutation_report_sha256"] == report_sha
                    && obj["mutant"]["activation"]
                        == activated(&lane.json("mutations.json")?, UNITS)?
                    && obj["plant_sha256"]
                        == digest(
                            lane.text("case14_lint/registries/equations.toml")?
                                .as_bytes(),
                        )
                    && obj["contracts_exit"] == 3
                    && obj["violations"] == 1
                    && obj["rule_hits"] == 1
                    && obj["rule"] == "contracts/equation-units",
                "case14 wrong contract receipt",
            )?,
        }
    }
    let lint = lane.json("case14_lint/contracts.json")?;
    let hit = &lint["violations"][0];
    require(
        lint["exit"] == 3
            && lint["equations_checked"] == 1
            && lint["violations"].as_array().is_some_and(|v| v.len() == 1)
            && hit["rule"] == "contracts/equation-units"
            && hit["id"] == "EQ-DR14-PLANT-UNITS"
            && hit["detail"].as_str().is_some_and(|s| {
                s.contains("raw integer extracted") && s.contains("Money") && s.contains("CarHours")
            }),
        "case14 missing contracts/equation-units diagnostic",
    )
}

pub(super) fn validate(lane: &Lane) -> Result<()> {
    for (suite, names) in SUITES {
        inventory(lane.text(&format!("{suite}.list"))?, names)?;
    }
    diagnostic(lane.text("units.stderr")?, "E0308", "a == b")?;
    diagnostic(lane.text("sum.stderr")?, "E0369", "a + b")?;
    let mutations = lane.json("mutations.json")?;
    require(
        mutations["commit"] == lane.candidate
            && format!(
                "{}-{}",
                mutations["host"]["arch"].as_str().unwrap_or_default(),
                mutations["host"]["os"].as_str().unwrap_or_default()
            ) == lane.host,
        "mutation identity differs",
    )?;
    check_kills(lane, &mutations)?;
    child(lane)
}

type Amount = AmountResult<Money>;
fn usd(n: i128) -> Money {
    Money::new(n, Currency::Usd)
}

fn claims(unpaired: Amount, paired: Amount) -> Result<()> {
    require(
        unpaired == Amount::bounded(usd(90 - 105), usd(110 - 85))?
            && unpaired.sign() == SignQuery::Unresolved,
        "unpaired minus needs [-15,25] and unresolved sign",
    )?;
    require(
        paired == Amount::point(usd(100 - 95), None)?,
        "keyed witness needs point 5",
    )
}

fn oracle() -> Result<Value> {
    let w = PairingWitness {
        scenario_set: Blake3::from_bytes([1; 32]),
        draws: Blake3::from_bytes([2; 32]),
        support: Blake3::from_bytes([3; 32]),
    };
    let bounded = Amount::sub(
        &Amount::bounded(usd(0), usd(10))?,
        &Amount::point(usd(3), None)?,
        Some(&w),
    )?;
    require(
        bounded == Amount::bounded(usd(-3), usd(7))? && bounded.sign() == SignQuery::Unresolved,
        "case13 bounded minus 3",
    )?;
    let left = Amount::point(usd(100), Some((usd(90), usd(110))))?;
    let right = Amount::point(usd(95), Some((usd(85), usd(105))))?;
    claims(
        Amount::sub(&left, &right, None)?,
        Amount::sub(&left, &right, Some(&w))?,
    )?;
    let draws = [
        (usd(90), usd(88)),
        (usd(100), usd(95)),
        (usd(110), usd(103)),
    ];
    require(
        Amount::paired_difference(&left, &right, &w, &draws)?
            == Amount::point(usd(5), Some((usd(2), usd(7))))?,
        "paired draw enclosure",
    )?;
    Ok(
        json!({"case":13,"unit":"USD minor","bounded":[-3,7],"unpaired":[-15,25],
        "crossing":"Unresolved","witness":"common scenario, draws and support","point":5,"paired_bounds":[2,7]}),
    )
}

pub(super) fn report(lanes: &[Lane; 2]) -> Result<Value> {
    let mut results = Vec::new();
    for lane in lanes {
        let m = lane.json("mutations.json")?;
        results.push(json!({"lane":lane.host,"binaries":lane.binaries,"case13_activations":activated(&m,MID)?,
            "case14_activations":activated(&m,UNITS)?,"child_log":digest(lane.text("log.jsonl")?.as_bytes())}));
    }
    Ok(
        json!({"hosts":results,"quantity":oracle()?,"case14":["E0308","E0369","contracts/equation-units"],
        "profile":"debug","children":lanes.len(),"controls_per_host":SUITES.len()}),
    )
}

fn pin_input(bytes: &[u8], expected: &str) -> Result<()> {
    require(digest(bytes) == expected, "input digest mismatch")
}

pub(super) fn decode(bytes: &[u8], pin: &str) -> Result<Lane> {
    pin_input(bytes, pin)?;
    Ok(serde_json::from_slice(bytes)?)
}

pub(super) fn plants(lane: &Lane, checks: &mut Vec<Value>) -> Result<()> {
    let mut check = |name: &str, result: Result<()>, expected: &str| -> Result<()> {
        let seen = replay::reject(result, expected)?;
        checks.push(json!({"plant":name,"expected":expected,"observed":seen}));
        Ok(())
    };
    let bytes = serde_json::to_vec(lane)?;
    check(
        "wrong-parent",
        bind(
            lane,
            &lane.candidate,
            &format!("{}-other", lane.parent),
            &lane.host,
        ),
        "unrelated parent run",
    )?;
    check(
        "input-digest",
        decode(&bytes, &digest(b"different input")).map(drop),
        "input digest mismatch",
    )?;
    let mut copy = lane.clone();
    copy.files.insert(
        "case13_control.json".into(),
        lane.text("case14_control.json")?.to_owned(),
    );
    check(
        "swapped-child",
        child(&copy),
        "wrong child reference case13-control",
    )?;
    let mut copy = lane.clone();
    copy.files.insert(
        "log.jsonl".into(),
        lane.text("log.jsonl")?
            .replacen("case13-control", "case15-control", 1),
    );
    check(
        "wrong-child-log",
        child(&copy),
        "invalid four-step child log",
    )?;
    let unrelated = lane.text("units.stderr")?.replace("E0308", "E0425");
    check(
        "compiler",
        diagnostic(&unrelated, "E0308", "a == b"),
        "unrelated compiler failure",
    )?;
    let unpaired = Amount::bounded(usd(-15), usd(25))?;
    let paired = Amount::point(usd(5), None)?;
    check("unpaired-point", claims(paired, paired), "unpaired minus")?;
    check(
        "paired-marginals",
        claims(unpaired, unpaired),
        "keyed witness",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paired_difference_oracle() -> Result<()> {
        let out = oracle()?;
        let unpaired = Amount::bounded(usd(-15), usd(25))?;
        let paired = Amount::point(usd(5), None)?;
        assert!(claims(paired, paired).is_err());
        assert!(claims(unpaired, unpaired).is_err());
        eprintln!("paired and unpaired arms with identical nominal difference: {out}");
        Ok(())
    }

    #[test]
    fn case14_specific_failure() -> Result<()> {
        let d=json!({"level":"error","code":{"code":"E0308"},"rendered":"expected Money, found CarHours",
            "spans":[{"is_primary":true,"text":[{"text":"let _ = a == b;"}]}]}).to_string();
        diagnostic(&d, "E0308", "a == b")?;
        for other in [
            d.replace("E0308", "E0432"),
            d.replace("CarHours", "Quantity"),
            d.replace("a == b", "x == y"),
            format!("{d}\n{d}"),
            "compiler crashed".to_owned(),
        ] {
            assert!(diagnostic(&other, "E0308", "a == b").is_err(), "{other}");
        }
        eprintln!("case14 requires one specific type mismatch at the planted expression");
        Ok(())
    }

    #[test]
    fn case13_survival() -> Result<()> {
        let mut report =
            json!({"mutants":[{"id":MID,"verdict":"Killed","activation":2,"exit_code":101}]});
        assert_eq!(activated(&report, MID)?, 2);
        for (key, plant) in [
            ("verdict", json!("Survived")),
            ("activation", json!(0)),
            ("exit_code", json!(1)),
        ] {
            let before = report["mutants"][0][key].take();
            report["mutants"][0][key] = plant;
            eprintln!(
                "case13 {key}: {}",
                replay::reject(activated(&report, MID).map(drop), MID)?
            );
            report["mutants"][0][key] = before;
        }
        Ok(())
    }

    #[test]
    fn wrong_obligation_receipt() -> Result<()> {
        let list = "case14_compile_fail: test\ncase14_control: test\n";
        inventory(list, SUITES[1].1)?;
        for wrong in ["case13_control", "case15_control", "case14_compile_fail"] {
            assert!(inventory(&list.replace("case14_control", wrong), SUITES[1].1).is_err());
        }
        eprintln!("case13, case15 and duplicate controls cannot replace case14");
        Ok(())
    }

    #[test]
    fn prefix_rollback() -> Result<()> {
        let batch = Lane {
            candidate: "a".repeat(40),
            parent: "pinned".into(),
            host: HOSTS[0].into(),
            profile: "debug".into(),
            toolchain: String::new(),
            binaries: BTreeMap::new(),
            files: BTreeMap::new(),
        };
        let bytes = serde_json::to_vec(&batch)?;
        let input = decode(&bytes, &digest(&bytes))?;
        eprintln!(
            "{}",
            replay::reject(
                bind(&input, &batch.candidate, "another", HOSTS[0]),
                "unrelated parent run"
            )?
        );
        eprintln!(
            "{}",
            replay::reject(
                decode(&bytes, &digest(b"other")).map(drop),
                "input digest mismatch"
            )?
        );
        Ok(())
    }
}
