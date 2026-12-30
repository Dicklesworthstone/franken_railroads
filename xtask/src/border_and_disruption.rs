//! BDX-0126. Emit raw results from the production adapter. The independent
//! comparisons and all planted output changes live in the offline driver.
#[path = "../../fixtures/kernel/border_and_disruption.rs"]
mod fixture;

use frr_core::{ContentHash, service::BorderCrossingId};
use frr_kernel::{
    KernelFault,
    passage::{CODEC, PassageReplay, PassageWorld, TABLE_VERSION},
    scheduler::Payload,
};
use serde_json::{Value, json};
use std::{io::Read, process::ExitCode};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
type Cut = (ContentHash, Vec<u8>);

fn capture(replay: &PassageReplay<'_>) -> Cut {
    let snapshot = replay.checkpoint();
    (snapshot.digest(), snapshot.bytes().to_vec())
}

fn reported(replay: &PassageReplay<'_>) -> Result<Value> {
    let events = replay
        .observations()?
        .into_iter()
        .map(|(key, event)| json!({"key":key,"body":event.encode()}))
        .collect::<Vec<_>>();
    Ok(json!({
        "checkpoint":replay.checkpoint().digest(),
        "trace":replay.trace(),
        "events":events,
        "effects":replay.effects()?,
        "journal":replay.journal(fixture::train(1))?,
    }))
}

fn refused(result: std::result::Result<PassageReplay<'_>, KernelFault>) -> String {
    match result {
        Err(fault) => format!("{fault:?}"),
        Ok(_) => "accepted".to_owned(),
    }
}

fn produce(args: &[String]) -> Result<Value> {
    let [mode, crew, document, causes] = args else {
        return Err("expected bind|run|resume through|relief none|40|67 quiet|disrupted".into());
    };
    let relief = match crew.as_str() {
        "through" => false,
        "relief" => true,
        _ => return Err("unknown roster".into()),
    };
    let at = match document.as_str() {
        "none" => None,
        "40" => Some(40),
        "67" => Some(67),
        _ => return Err("unknown notice time".into()),
    };
    let disturbed = match causes.as_str() {
        "quiet" => false,
        "disrupted" => true,
        _ => return Err("unknown disturbance set".into()),
    };
    let movement = fixture::motion(94, false);
    let mut manifest = fixture::manifest(&movement, relief, at, disturbed);
    let world = PassageWorld::bind(&movement, manifest.clone())?;
    let mut result = json!({
        "identity":world.config().identity(),
        "physical":movement.checkpoint().digest(),
        "codec":CODEC,
        "table_version":TABLE_VERSION,
    });
    match mode.as_str() {
        "bind" => {
            result["binding"] = serde_json::from_slice(world.binding_bytes())?;
            let limits = world.config().limits();
            result["limits"] = json!([limits.r_max, limits.e_max]);
            result["initial"] = json!(world.start()?.checkpoint().digest());
        }
        "run" => {
            let mut replay = world.start()?;
            let mut cuts = vec![capture(&replay)];
            while replay.step()?.is_some() {
                cuts.push(capture(&replay));
            }
            result["result"] = reported(&replay)?;
            result["cuts"] = json!(cuts);
        }
        "resume" => {
            // Materialize a fresh process from the previous invocation's
            // actual checkpoints. No new run may fill a missing cut.
            let cuts: Vec<Cut> =
                serde_json::from_reader(std::io::stdin().lock().take(4 * 1024 * 1024))?;
            let (digest, initial) = cuts.first().ok_or("no checkpoint input")?;
            manifest.crossings[0].crossing = BorderCrossingId::new(24);
            let swapped = PassageWorld::bind(&movement, manifest)?;
            result["swap"] = json!(refused(swapped.restore(initial, *digest)));
            let legacy = movement.checkpoint();
            result["legacy"] = json!(refused(world.restore(legacy.bytes(), legacy.digest())));
            let mut restored = Vec::with_capacity(cuts.len());
            for (digest, bytes) in cuts {
                let mut replay = world.restore(&bytes, digest)?;
                let start = replay.checkpoint();
                let position = replay.observations()?.len();
                while replay.step()?.is_some() {}
                restored.push(json!({
                    "cut":position,"reencoded":start.bytes()==bytes,
                    "digest":start.digest(),"result":reported(&replay)?,
                }));
            }
            result["restored"] = json!(restored);
        }
        _ => return Err("unknown border-replay mode".into()),
    }
    Ok(result)
}

pub(super) fn run(args: &[String]) -> ExitCode {
    match produce(args) {
        Ok(value) => {
            println!("{value}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("border-replay: {error}");
            ExitCode::from(crate::EXIT_USAGE)
        }
    }
}
