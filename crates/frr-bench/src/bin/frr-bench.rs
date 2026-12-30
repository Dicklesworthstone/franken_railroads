//! `frr-bench` CLI (BD-0045; flags HYPOTHESIS):
//! - `frr-bench run --workload <name> --allocation <unpinned|cores=<list>> --out <dir> [--diag-budget <bytes>]`
//!   writes `<dir>/receipt.json` (exit 0; 2 usage; 5 run or I/O failure);
//! - `--workload t-kern-17` writes a pre-daemon dry run and its pinned `manifest.json` in a new directory.
//! - `--workload native-backlog` measures concurrent native appends and reads with feature `native-store`.
//! - `--workload native-durability` requires feature `native-store`. Use a fresh output
//!   directory to retain the 3 native compartments and the separate publication receipt.
//! - `frr-bench validate <receipt>` prints `{valid, violations, host_contended, calibration_ok}` (exit 0
//!   valid, 3 refused, 2 usage, 5 unreadable).
//! - For T-KERN-17, `validate <receipt> --battery <run-directory>` also
//!   verifies the schedule suite, native restarts and captured mutation kills.

use std::path::PathBuf;
use std::process::ExitCode;

use frr_bench::host::Allocation;
use frr_bench::{RunConfig, workload};
use serde_json::{Value, json};

fn run(args: &[String]) -> Result<u8, (u8, String)> {
    let (mut name, mut alloc, mut out, mut budget) = (None, None, None, 64 * 1024);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let v = it.next().ok_or((2, format!("{a} needs a value")))?;
        match a.as_str() {
            "--workload" => name = Some(v.clone()),
            "--allocation" => alloc = Some(Allocation::parse(v).map_err(|e| (2, e))?),
            "--out" => out = Some(PathBuf::from(v)),
            "--diag-budget" => {
                budget = v.parse().map_err(|_| (2, format!("--diag-budget {v:?}")))?
            }
            _ => return Err((2, format!("unknown argument {a:?}"))),
        }
    }
    let name = name.ok_or((2, "--workload is required".to_string()))?;
    let cfg = RunConfig {
        allocation: alloc.ok_or((2, "--allocation is required".to_string()))?,
        diag_budget_bytes: budget,
    };
    let out = out.ok_or((2, "--out is required".to_string()))?;
    let path = out.join("receipt.json");
    let text = if name == frr_bench::t_kern_17::NAME {
        if out.exists() {
            return Err((2, "t-kern-17 requires a new output directory".into()));
        }
        let run = frr_bench::t_kern_17::measure(&cfg.allocation).map_err(|e| (5, e))?;
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent).map_err(|e| (5, e.to_string()))?;
        }
        std::fs::create_dir(&out).map_err(|e| (5, e.to_string()))?;
        std::fs::write(
            out.join("manifest.json"),
            run.manifest.bytes().map_err(|e| (5, e))?,
        )
        .map_err(|e| (5, e.to_string()))?;
        serde_json::to_string_pretty(&run)
    } else if name == frr_bench::durability::NAME || name == frr_bench::backlog::NAME {
        #[cfg(not(feature = "native-store"))]
        return Err((2, format!("{name} requires the native-store feature")));
        #[cfg(feature = "native-store")]
        {
            let measure = if name == frr_bench::durability::NAME {
                frr_bench::durability::measure
            } else {
                frr_bench::backlog::measure
            };
            let receipt = measure(&cfg.allocation, &out).map_err(|e| (5, e))?;
            serde_json::to_string_pretty(&receipt)
        }
    } else {
        let w = workload::lookup(&name).ok_or((2, format!("unknown workload {name:?}")))?;
        let receipt = frr_bench::run(&w, &cfg).map_err(|e| (5, e))?;
        std::fs::create_dir_all(&out).map_err(|e| (5, format!("{}: {e}", out.display())))?;
        serde_json::to_string_pretty(&receipt)
    }
    .map_err(|e| (5, e.to_string()))?
        + "\n";
    std::fs::write(&path, text).map_err(|e| (5, format!("{}: {e}", path.display())))?;
    println!("{}", path.display());
    Ok(0)
}

fn validate(args: &[String]) -> Result<u8, (u8, String)> {
    let (path, battery) = match args {
        [path] => (path, None),
        [path, flag, dir] if flag == "--battery" => (path, Some(PathBuf::from(dir))),
        _ => {
            return Err((
                2,
                "usage: frr-bench validate <receipt> [--battery <run-directory>]".into(),
            ));
        }
    };
    let text = std::fs::read_to_string(path).map_err(|e| (5, format!("{path}: {e}")))?;
    let v: Value = serde_json::from_str(&text).map_err(|e| (5, format!("{path}: {e}")))?;
    let mut violations = frr_bench::validate(&v);
    let mut coverage = None;
    if let Some(root) = battery {
        if v["schema"] != frr_bench::t_kern_17::SCHEMA {
            return Err((2, "--battery requires a T-KERN-17 dry run".into()));
        }
        match frr_bench::t_kern_17::battery::verify(&root, path.as_ref(), &v) {
            Ok(observed) => coverage = Some(observed),
            Err(why) => violations.push(("bench/ballast-battery", why)),
        }
    }
    if v["schema"] == frr_bench::t_kern_17::SCHEMA {
        let manifest = PathBuf::from(path).with_file_name("manifest.json");
        let actual = std::fs::read(&manifest)
            .map(|b| format!("sha256:{}", frr_harness::criteria::sha256_hex(&b)));
        if actual.ok().as_deref() != v["manifest_sha256"].as_str() {
            violations.push((
                "bench/t-kern-17",
                "missing or changed hand-off manifest".into(),
            ));
        }
    }
    let mut report = json!({
        "valid": violations.is_empty(),
        "violations": violations.iter().map(|(rule, detail)| json!({"rule": rule, "detail": detail})).collect::<Vec<_>>(),
        "rule": violations.first().map(|(rule, _)| *rule),
        "host_contended": v["host_contended"],
        "calibration_ok": v["calibration"]["within_band"],
        "load_milli": v["host"]["load_milli"],
    });
    if v["schema"] == frr_bench::t_kern_17::SCHEMA {
        report["schema"] = v["schema"].clone();
        report["manifest_sha256"] = v["manifest_sha256"].clone();
        report["strata"] = json!(v["strata"].as_array().map(Vec::len));
        if let Some(observed) = coverage {
            report["battery"] = observed;
        }
    }
    if v["schema"] == frr_bench::durability::SCHEMA {
        report["schema"] = v["schema"].clone();
        report["declared_allocation"] = v["declared_allocation"].clone();
        report["classes"] = json!(v["classes"].as_array().map(Vec::len));
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&report).expect("report serializes")
    );
    Ok(if violations.is_empty() { 0 } else { 3 })
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let res = match args.first().map(String::as_str) {
        Some("spike") => frr_bench::workloads::command(&args[1..]),
        Some("run") => run(&args[1..]),
        Some("validate") => validate(&args[1..]),
        _ => Err((2, "usage: frr-bench run --workload <name> --allocation <spec> --out <dir> | frr-bench validate <receipt> | frr-bench spike <allocation> host|cards|calibrate|run <world> <variant>".into())),
    };
    match res {
        Ok(code) => ExitCode::from(code),
        Err((code, msg)) => {
            eprintln!("frr-bench: {msg}");
            ExitCode::from(code)
        }
    }
}
