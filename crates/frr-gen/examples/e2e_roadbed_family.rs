//! BD-0066 evaluator-side example. Resolve the frozen Roadbed record or
//! reconstruct a synthetic movement table from the named world and seed.
//! Only summaries are written. A different world never receives a report.
#[path = "../../../fixtures/net/linkage/iowa_service.rs"]
mod iowa;

use frr_core::{
    Digest,
    ids::{PrincipalId, PrincipalKind, PrincipalRef},
};
use frr_gen::world::{DrawContext, Evaluator, Role, TopologySpec};
use frr_net_schema::opening::MesoOpening;
use serde_json::{Value, json};
use std::{
    env,
    fs::{self, File},
    io::Write,
    process::ExitCode,
};

type Check<T> = Result<T, String>;
const USAGE: &str = "e2e_roadbed_family projection --receipt <digest> --opening <file> --report <path> | movement --world <digest> [--seed <u64>] --report <path>";

fn resolve(expected: &str, path: &str) -> Check<Value> {
    let bytes = fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    let source = MesoOpening::from_bytes(&bytes).map_err(|e| format!("packet: {e:?}"))?;
    let pin: Digest = iowa::PIN.parse().map_err(|_| "invalid fixture pin")?;
    let (recipe, _, physical) =
        TopologySpec::measured(&source, pin).map_err(|e| format!("pinned opening: {e:?}"))?;
    let TopologySpec::NarnInference {
        projection,
        segmentation,
        footprint,
    } = recipe
    else {
        return Err("wrong projection family".into());
    };
    let receipt = projection.digest();
    if receipt.to_string() != expected
        || Digest::hash(&source.receipt) != receipt
        || source.graph_root() != projection.merkle_root
    {
        return Err("requested receipt absent from the frozen Iowa record".into());
    }
    let recorded = physical
        .report(None)
        .map_err(|e| format!("projection: {e:?}"))?;
    Ok(json!({
        "synthetic":true,"reality":"synthetic","card":iowa::CARD,
        "pin":pin,"opening_digest":Digest::hash(&bytes),
        "projection":receipt,"segmentation":segmentation.digest(),
        "inherited":footprint.digest(),"delivered":recorded.graph.digest(),
        "alignment":recorded.alignment,
        "admissions":source.members.len(),"links":projection.counts.links,
        "sections":physical.intervals().len(),
    }))
}

fn movement(expected: &str, seed: u64) -> Check<Value> {
    let trial = iowa::Trial::open(iowa::OPENING, false).map_err(|e| format!("opening: {e:?}"))?;
    let mut store = Evaluator::default();
    let world = trial
        .with_request(|r| {
            store.generate(
                r,
                &DrawContext::default(),
                Digest::hash(&seed.to_be_bytes()),
            )
        })
        .map_err(|e| e.to_string())?;
    let id = world.commitment().digest();
    if id.to_string() != expected {
        return Err("movement replay differs from the requested world".into());
    }
    let scorer = store.grant(
        PrincipalRef {
            id: PrincipalId::new(1),
            kind: PrincipalKind::Human,
            registry_head: Digest::hash(b"e2e:roadbed/scorer"),
        },
        Role::Scorer,
    );
    let key = store.open(&scorer, &world).map_err(|_| "scorer denied")?;
    let table = key.movements.ok_or("missing movements")?;
    let total = table
        .rows()
        .iter()
        .try_fold(0_i128, |sum, row| {
            let mm = i128::from(row.passage.span.length().get());
            let kg = i128::from(row.gross_mass.get());
            sum.checked_add(mm.checked_mul(kg)?)
        })
        .ok_or("replay mass-distance overflow")?;
    if table.mass_distance().get() != total {
        return Err("movement table and traversal exposure differ".into());
    }
    let mut bytes = b"frr.roadbed.gross.kg-mm/v1\0".to_vec();
    bytes.extend(total.to_be_bytes());
    Ok(json!({
        "synthetic":true,"reality":"synthetic","card":iowa::CARD,"seed":seed,
        "world_digest":id,"movement_table":table.digest().map_err(|e|e.to_string())?,
        "movement_algorithm":table.algorithm(),"traversals":table.rows().len(),
        "mass_distance_kg_mm":total,"accumulator_digest":Digest::hash(&bytes),
    }))
}

fn run() -> Check<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    let (report, path) = match args.as_slice() {
        [
            "projection",
            "--receipt",
            digest,
            "--opening",
            opening,
            "--report",
            file,
        ] => (resolve(digest, opening)?, file),
        ["movement", "--world", id, "--report", file] => (movement(id, 42)?, file),
        ["movement", "--world", id, "--seed", seed, "--report", file] => (
            movement(id, seed.parse().map_err(|_| "invalid seed")?)?,
            file,
        ),
        _ => return Err(USAGE.to_owned()),
    };
    let mut out = File::create_new(path).map_err(|e| format!("{path}: {e}"))?;
    writeln!(out, "{report}").map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Roadbed evaluator: {e}");
            ExitCode::FAILURE
        }
    }
}
