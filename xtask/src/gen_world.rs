//! Build a synthetic operating world. No adapter is loaded, and this tool cannot
//! issue evidence for a public network or start a sealed run.
mod mini;
mod roadbed;
mod shortline;

pub(crate) use shortline::{line_speed, timing_inputs};

/// Probe the already enrolled family on a public layout. This uses the
/// generator's full witness and paired-law checks without opening a pool
/// member or disclosing the address order to the registering tool.
pub(crate) fn mini_reference(store: &mut Evaluator) -> Result<serde_json::Value, String> {
    const PUBLIC_LAYOUT: u64 = 42;
    let world = generate_world(store, frr_gen::generated::mini::ID, PUBLIC_LAYOUT)
        .map_err(|e| e.to_string())?;
    let mut report = json!({});
    mini::check(store, &world, &mut report)?;
    mini::compare(store, &world, PUBLIC_LAYOUT, &mut report)?;
    Ok(report)
}

use frr_gen::{
    generated::{
        generate_world,
        hump::{self, HumpCard},
    },
    world::Evaluator,
};
use serde_json::json;
use std::{
    fs::File,
    io::{Read, Write},
    path::Path,
    process::ExitCode,
};

const USAGE: &str = "cargo xtask gen-world --card <shortline-mini/v1|shortline/v1|hump-fixture/v1|roadbed-iowa/v1> [--seed <u64>] [--family-rotation <u64>] [--load-per-mille <600..950 in steps of 50>] [--claim public-network] --report <path>\n  --family-rotation reads 32 raw bytes of evaluator material from stdin for Shortline discovery only\n  roadbed-iowa/v1 accepts [--opening <pinned packet>] [--junction recorded|missed] for synthetic inference only";

struct Options<'a> {
    card: &'a str,
    report: &'a Path,
    seed: u64,
    rotation: Option<u64>,
    load: Option<u16>,
    public_network: bool,
    opening: Option<&'a Path>,
    missed: bool,
}

fn parse(args: &[String]) -> Result<Options<'_>, String> {
    let mut args = args.iter().map(String::as_str);
    let (mut card, mut seed, mut report, mut public_network) = (None, None, None, false);
    let mut load = None;
    let mut rotation = None;
    let mut opening = None;
    let mut missed = None;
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
            "--family-rotation" if rotation.is_none() => {
                rotation = Some(
                    value
                        .parse()
                        .map_err(|_| "expected a family rotation number")?,
                );
            }
            "--load-per-mille" if load.is_none() => {
                load = Some(
                    value
                        .parse()
                        .map_err(|_| "expected an unsigned load per mille")?,
                )
            }
            "--report" if report.is_none() => report = Some(Path::new(value)),
            "--opening" if opening.is_none() => opening = Some(Path::new(value)),
            "--junction" if missed.is_none() => {
                missed = Some(match value {
                    "recorded" => false,
                    "missed" => true,
                    _ => return Err("--junction requires recorded or missed".into()),
                })
            }
            "--claim" if !public_network && value == "public-network" => public_network = true,
            _ => return Err(format!("unsupported or repeated option {flag} {value}")),
        }
    }
    let card = card.ok_or("--card is required")?;
    if (opening.is_some() || missed.is_some()) && !roadbed::accepts(card) {
        return Err("--opening and --junction require the Roadbed Iowa card".into());
    }
    if load.is_some() && !matches!(card, hump::ID | "hump-fixture/v1") {
        return Err("--load-per-mille is only valid for the hump fixture".into());
    }
    if rotation.is_some()
        && !matches!(
            card,
            "shortline/v1" | "gen:shortline/v1" | "shortline-mini/v1" | "gen:shortline-mini/v1"
        )
    {
        return Err("--family-rotation requires a Shortline world".into());
    }
    Ok(Options {
        card,
        rotation,
        load,
        report: report.ok_or("--report is required")?,
        seed: seed.unwrap_or(42),
        public_network,
        opening,
        missed: missed.unwrap_or(false),
    })
}

fn build(opt: &Options<'_>) -> Result<ExitCode, String> {
    let mut store = Evaluator::default();
    if roadbed::accepts(opt.card) {
        let (report, status) = roadbed::build(&mut store, opt)?;
        return write_report(opt, report, status);
    }
    if let Some(rotation) = opt.rotation {
        // A secret on the command line, in logs, or derived from the
        // public layout seed would expose the scoring law.
        let bad_input = "expected 32 raw bytes of evaluator material on stdin";
        let mut bytes = Vec::with_capacity(33);
        std::io::stdin()
            .lock()
            .take(33)
            .read_to_end(&mut bytes)
            .map_err(|_| bad_input)?;
        store
            .seal_shortline(rotation, bytes.try_into().map_err(|_| bad_input)?)
            .map_err(|_| "Shortline family could not be sealed")?;
    }
    let generated = match opt.load {
        None => generate_world(&mut store, opt.card, opt.seed),
        Some(load) => {
            HumpCard::load(Some(load)).and_then(|card| card.generate(&mut store, opt.seed))
        }
    };
    let world = match generated {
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
    if world.report.card == "gen:shortline/v1" {
        report["shortline"] = shortline::check(&store, &world)?;
    } else if world.report.card == frr_gen::generated::mini::ID {
        mini::check(&store, &world, &mut report)?;
    }
    if opt.rotation.is_some() {
        mini::compare(&mut store, &world, opt.seed, &mut report)?;
        report["use_case"] = json!("discovery");
        // Tie a clean rerun to the workspace that compiled this executable.
        report["workspace_sha256"] = json!(crate::ledger::sha256_hex(include_bytes!(
            "../../Cargo.toml"
        )));
    }
    report["reality"] = json!("synthetic");
    report["built"] = json!(true);
    report["status"] = json!("built");
    report["world_digest"] = json!(world.report.world_commitment);
    if let Some(hump) = world.report.hump {
        report["fx_hump_1_digest"] = json!(hump.fx_hump_1_digest);
    } else {
        report["fx_flat_1_digest"] = json!(frr_core::Digest::hash(include_bytes!(
            "../../fixtures/yard/fx-flat-1.toml"
        )));
    }
    report["seed"] = json!(opt.seed);
    report["lineage"]["kind"] = json!("Generated");
    write_report(opt, report, ExitCode::SUCCESS)
}

fn write_report(
    opt: &Options<'_>,
    mut report: serde_json::Value,
    default: ExitCode,
) -> Result<ExitCode, String> {
    report["claims"] = json!([]);
    let refuse_claim = opt.public_network && report["built"] == true;
    let status = if refuse_claim {
        // BDX-0010 / OR1-21 leaves the numeric code for review. An adapter
        // receipt is not a gate receipt. Never emit RC-860 for it by analogy.
        report["refusal"] = json!({
            "claim": "public-network", "reason": "missing_adapter_receipt"
        });
        ExitCode::FAILURE
    } else {
        default
    };
    let mut bytes = serde_json::to_vec_pretty(&report).map_err(|e| e.to_string())?;
    bytes.push(b'\n');
    File::create_new(opt.report)
        .and_then(|mut f| f.write_all(&bytes))
        .map_err(|e| format!("{}: {e}", opt.report.display()))?;
    if refuse_claim {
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
