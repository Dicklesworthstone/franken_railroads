//! Build a generated world. No adapter is loaded, and this tool cannot
//! issue evidence for a public network or start a sealed run.
use frr_gen::{generated::generate_world, world::Evaluator};
use serde_json::json;
use std::{fs::File, io::Write, path::Path, process::ExitCode};

const USAGE: &str = "cargo xtask gen-world --card <shortline-mini/v1|shortline/v1> [--seed <u64>] [--claim public-network] --report <path>";

struct Options<'a> {
    card: &'a str,
    report: &'a Path,
    seed: u64,
    public_network: bool,
}

fn parse(args: &[String]) -> Result<Options<'_>, String> {
    let mut args = args.iter().map(String::as_str);
    let (mut card, mut seed, mut report, mut public_network) = (None, None, None, false);
    while let Some(flag) = args.next() {
        let value = args
            .next()
            .filter(|s| !s.is_empty() && !s.starts_with("--"))
            .ok_or_else(|| format!("missing value for {flag}"))?;
        match flag {
            "--card" if card.is_none() => card = Some(value),
            "--seed" if seed.is_none() => {
                seed = Some(value.parse().map_err(|_| "expected an unsigned seed")?)
            }
            "--report" if report.is_none() => report = Some(Path::new(value)),
            "--claim" if !public_network && value == "public-network" => public_network = true,
            _ => return Err(format!("unsupported or repeated option {flag} {value}")),
        }
    }
    Ok(Options {
        card: card.ok_or("--card is required")?,
        report: report.ok_or("--report is required")?,
        seed: seed.unwrap_or(42),
        public_network,
    })
}

fn build(opt: &Options<'_>) -> Result<ExitCode, String> {
    let mut store = Evaluator::default();
    let world = match generate_world(&mut store, opt.card, opt.seed) {
        Ok(world) => world,
        Err(error) => {
            if let Some(exit) = error
                .refusal_code()
                .and_then(frr_core::refusal::row)
                .and_then(|row| row.exit)
            {
                eprintln!("gen-world: {error}");
                return Ok(ExitCode::from(exit.0));
            }
            return Err(error.to_string());
        }
    };
    let mut report = serde_json::to_value(&world.report).map_err(|e| e.to_string())?;
    report["reality"] = json!("synthetic");
    report["built"] = json!(true);
    report["seed"] = json!(opt.seed);
    report["lineage"]["kind"] = json!("Generated");
    report["claims"] = json!([]);
    let status = if opt.public_network {
        // BDX-0010 / OR1-21 leaves the numeric code for review. An adapter
        // receipt is not a gate receipt. Never emit RC-860 for it by analogy.
        report["refusal"] = json!({
            "claim": "public-network", "reason": "missing_adapter_receipt"
        });
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    };
    let mut bytes = serde_json::to_vec_pretty(&report).map_err(|e| e.to_string())?;
    bytes.push(b'\n');
    File::create_new(opt.report)
        .and_then(|mut f| f.write_all(&bytes))
        .map_err(|e| format!("{}: {e}", opt.report.display()))?;
    if opt.public_network {
        eprintln!("gen-world: public-network refused (missing_adapter_receipt)");
    }
    Ok(status)
}

pub fn run(args: &[String]) -> ExitCode {
    if matches!(args, [s] if s == "-h" || s == "--help") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let opt = match parse(args) {
        Ok(opt) => opt,
        Err(reason) => {
            eprintln!("gen-world: {reason}\nUsage: {USAGE}");
            return ExitCode::from(crate::EXIT_USAGE);
        }
    };
    build(&opt).unwrap_or_else(|reason| {
        eprintln!("gen-world: {reason}");
        ExitCode::FAILURE
    })
}
