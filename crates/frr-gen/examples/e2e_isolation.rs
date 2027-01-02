//! Produce one synthetic BD-0329 or BD-0067 artifact. Exit indicates driver health.
//! The harness evaluates the observed access decision, including a leak.
#[path = "e2e_isolation/roadbed.rs"]
mod roadbed;
use frr_core::refusal::CV6_PENDING_NOTE;
use frr_gen::{
    generated::BlindedExclusion,
    isolation_fixtures::{Check, DeliveryTarget, GeneratedPair, Plant},
    world::WorldUse,
};
use serde_json::{Value, json};
use std::{env, fs::File, io::Write, process::ExitCode};

const USAGE: &str = "e2e_isolation CASE --world CARD --report PATH";

fn measure(case: &str, id: &str) -> Check<Value> {
    let seed = match id {
        roadbed::CARD => return roadbed::measure(case),
        "gen:shortline-mini/v1" => 42,
        "gen:shortline/v1" => 17,
        _ => return Err(format!("unknown generated world {id}")),
    };
    let twins = GeneratedPair::draw(id, seed)?;
    let draw = twins.inspect()?;
    let [a, b] = twins.arms()?;
    let report = match case {
        "draw_twins" => json!(draw),
        "twin_bytes" | "unequal_twin_bytes" => {
            let plant = if case == "twin_bytes" {
                Plant::None
            } else {
                Plant::Bytes
            };
            json!(a.replay(plant)?.compare(&b.replay(plant)?)?)
        }
        "planted_report_leak" => json!(a.plant_report()?),
        "cross_firm_delivery" => json!(a.try_delivery(DeliveryTarget::OtherFirm)?),
        "wrong_refusal" => json!(a.try_delivery(DeliveryTarget::WrongDesk)?),
        "renamed_real_graph" => {
            let forward = twins.screen_renamed(false)?;
            let reverse = twins.screen_renamed(true)?;
            let denied = forward == Some(BlindedExclusion::RealAdjacency) && reverse == forward;
            json!({
                "requested_use":WorldUse::BlindedPolicyQualification,
                "refused_by_fingerprint":denied,
                "refusal":denied.then_some(CV6_PENDING_NOTE),
                "generated":draw.generated, "projections":draw.projections,
            })
        }
        "wall_locations" => {
            let walls = a.walls()?;
            json!({
                "rejections":walls.iter().filter(|wall|wall.rejected()).count(),
                "locations":walls,
                "privileged_denials":a.privileged_denials()?,
                "fork":a.try_fork()?,
            })
        }
        _ => return Err(format!("unknown case {case}")),
    };
    Ok(json!({"world":id, "synthetic":true, "reality":"no-claim", "trial":report}))
}

fn run() -> Check<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [case, world, id, report, path] = args.as_slice() else {
        return Err(USAGE.into());
    };
    if world != "--world" || report != "--report" {
        return Err(USAGE.into());
    }
    let result = measure(case, id)?;
    let mut out = File::create_new(path).map_err(|e| format!("{path}: {e}"))?;
    writeln!(out, "{result}").map_err(|e| e.to_string())?;
    eprintln!("{case} {id} wrote {path}");
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            eprintln!("isolation driver: {reason}");
            ExitCode::from(3)
        }
    }
}
