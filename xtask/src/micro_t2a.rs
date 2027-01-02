//! BD-0085.3. Compile the generated Shortline operating cut outside replay.
//! Only verified, canonical integer rows cross into downstream simulation.

mod probe;
mod shortline;

use frr_core::Blake3;
use frr_micro::{
    table::{AdhesionClass, RunTimeTable, load_pinned_table},
    tpc::{Cards, LoadingFamily, ServiceMinimum},
};
use serde_json::{Value, json};
use shortline::{CONTROL_MASS, DAVIS, FUEL, PUBLIC_LAYOUT, Scenario, TEDB};
use std::{fs, io::Write, path::Path, process::ExitCode, time::Instant};

/// Source identity of the compiler, independent of Git checkout, host, time
/// and build directory. The exact generated operating inputs are bound in
/// each loading family and the manifest identifies all three physical cards.
fn code_rev() -> Blake3 {
    let mut bytes = b"frr.micro.t2a-compiler.v1\0".to_vec();
    let sources: &[&[u8]] = &[
        include_bytes!("micro_t2a.rs"),
        include_bytes!("micro_t2a/shortline.rs"),
        include_bytes!("run_physical/equipment.rs"),
        include_bytes!("gen_world/shortline/routes.rs"),
        include_bytes!("../../crates/frr-core/src/timing.rs"),
        include_bytes!("../../crates/frr-net-schema/src/profile_control.rs"),
        include_bytes!("../../crates/frr-micro/src/ltd/grade.rs"),
        include_bytes!("../../crates/frr-micro/src/ltd/consist.rs"),
        include_bytes!("../../crates/frr-micro/src/tpc.rs"),
        include_bytes!("../../crates/frr-micro/src/tpc/cards.rs"),
        include_bytes!("../../crates/frr-micro/src/tpc/path.rs"),
        include_bytes!("../../crates/frr-micro/src/tpc/rating.rs"),
        include_bytes!("../../crates/frr-micro/src/tpc/run.rs"),
        include_bytes!("../../crates/frr-micro/src/table.rs"),
        include_bytes!("../../crates/frr-micro/src/table/key.rs"),
        include_bytes!("../../crates/frr-micro/src/table/quantize.rs"),
        include_bytes!("../../crates/frr-micro/src/table/wire.rs"),
    ];
    for source in sources {
        bytes.extend((source.len() as u64).to_le_bytes());
        bytes.extend_from_slice(source);
    }
    Blake3::hash(&bytes)
}

struct Compilation {
    table: RunTimeTable,
    bytes: Vec<u8>,
    manifest: Value,
}

fn compile(s: &Scenario, tedb: &str) -> Result<Compilation, String> {
    let start = Instant::now();
    let cards = Cards::parse(DAVIS, tedb, FUEL).map_err(|e| e.to_string())?;
    let mut runs = Vec::new();
    let mut tonnage = Vec::new();
    let mut classes = Vec::new();
    let mut blocked_starts = Vec::new();
    let mut train_ms = 0.0;
    for fleet in &s.fleets {
        let (track, entry) = s.track(fleet)?;
        let mut id = b"frr.micro.sl1-loading.v1\0".to_vec();
        id.extend(s.world.as_bytes());
        id.extend(s.infra.as_bytes());
        id.extend(fleet.name.as_bytes());
        let family_id = Blake3::hash(&id);
        // §14.4 checks the uninterrupted ruling grade at 11 m/s. The
        // synthetic local has a separate service policy on the full spine.
        let minimum = ServiceMinimum {
            sustain_mm_s: if fleet.control { 11000 } else { 4000 },
            require_start: true,
        };
        classes.push(json!({
            "name":fleet.name,"class":fleet.class.0,"segment":if fleet.control {1}else{2},
            "vehicles":fleet.consist.vehicles().len(),"gross_kg":fleet.consist.mass_kg(),
            "length_mm":fleet.consist.length_mm(),"sustain_mm_s":minimum.sustain_mm_s,
            "loading_family":family_id,
        }));
        for bin in [AdhesionClass::DRY, AdhesionClass::WET, AdhesionClass::LOW] {
            let model = fleet.model(&cards, &track, bin);
            let context = |e| format!("{} {bin:?}: {e}", fleet.name);
            let train = fleet.train();
            let start = model.forces(train, entry, 0).map_err(context)?;
            let rating = if start.effort_n <= start.resistance_n() {
                // The isolated control cannot start in low adhesion. Keep
                // the checked denial, never a fabricated time or bound.
                let family = LoadingFamily {
                    id: family_id,
                    cases: &[train],
                };
                let denied = model.rate(family, minimum).map_err(context)?;
                if denied.row.max_admitted_gross_kg.is_some() {
                    return Err("SL1 admitted a load without starting effort".into());
                }
                blocked_starts.push(json!({"class":fleet.class.0,"adhesion":bin.0,
                    "effort_n":start.effort_n,"resistance_n":start.resistance_n()}));
                denied
            } else {
                let (run, rating) = model
                    .run_and_rate(train, family_id, minimum)
                    .map_err(context)?;
                if run.unsupported_curvature || !run.envelopes.is_empty() {
                    return Err("SL1 traversal requires fully supported rail geometry".into());
                }
                train_ms += run.raw.run_ms_f64;
                runs.push(run.raw);
                rating
            };
            if rating.unsupported_curvature || !rating.envelopes.is_empty() {
                return Err("SL1 requires fully supported rail geometry".into());
            }
            tonnage.push(rating.row);
        }
    }
    let table =
        RunTimeTable::compile(s.manifest(&cards), &runs, tonnage).map_err(|e| e.to_string())?;
    let bytes = table.canonical_bytes().map_err(|e| e.to_string())?;
    let nanos = u64::try_from(start.elapsed().as_nanos()).map_err(|_| "compile clock overflow")?;
    if nanos == 0 || train_ms <= 0.0 {
        return Err("zero compile duration or coverage".into());
    }
    let rate = train_ms / 3_600_000.0 / (nanos as f64 / 1e9);
    let manifest = json!({
        "bead":"BD-0085.3","family":"gen:shortline/v1","layout":PUBLIC_LAYOUT,
        "output_digest":table.digest,"code_rev":table.producer.code_rev,
        "world":s.world,"infra":s.infra,"cards":table.producer.cards,
        "profile":table.producer.profile.to_content_hash(),"variant":"T2aPointMass",
        "pneumatic":"SimpleOnly","determinism":"D2","fuel_basis":"Estimated","fuel_card":FUEL.digest(),
        "classes":classes,"rows":table.rows.len(),"bounds":table.bounds.len(),"tonnage":table.tonnage.len(),
        "blocked_starts":blocked_starts,
        "quantum_ms":table.quantum_ms,"bytes":bytes.len(),"claim_type":"TARGET","reality":"no-claim",
        "train_ms":train_ms,"compile_ns":nanos,"train_hours_per_second":rate,
        "target_train_hours_per_second":1000,"target_met":rate>=1000.0,
    });
    Ok(Compilation {
        table,
        bytes,
        manifest,
    })
}

fn verify(s: &Scenario, c: &Compilation) -> Result<RunTimeTable, String> {
    let loaded = load_pinned_table(
        &c.bytes,
        c.table.digest,
        &s.world_cards,
        s.rail.profile_digest(),
        &s.store(),
    )
    .map_err(|e| e.to_string())?;
    if loaded != c.table {
        return Err("SL1 reload changed the table".into());
    }
    Ok(loaded)
}

fn controls(t: &RunTimeTable) -> Result<Value, String> {
    let mut result = Vec::new();
    for (class, powered) in [(1, 2), (2, 1)] {
        let mut matches = t.tonnage.iter().filter(|r| {
            r.traversal.class.0 == class
                && r.traversal.seg.get() == 1
                && r.traversal.adhesion == AdhesionClass::DRY
        });
        let r = matches.next().ok_or("missing §14.4 dry control")?;
        if matches.next().is_some()
            || r.supported_gross_kg != [CONTROL_MASS]
            || t.row(r.traversal).is_none()
        {
            return Err("incomplete or ambiguous SL1 tonnage control".into());
        }
        result.push(json!({"powered":powered,"admitted":r.admits(CONTROL_MASS),"basis":r.basis}));
    }
    if result[0]["admitted"] != true || result[1]["admitted"] != false {
        return Err("§14.4 requires both powered to sustain 11 m/s".into());
    }
    let mut absent = t.tonnage.iter().filter(|r| t.row(r.traversal).is_none());
    let stalled = absent.next().ok_or("missing isolated start denial")?;
    if absent.next().is_some()
        || stalled.traversal.seg.get() != 1
        || stalled.traversal.class.0 != 2
        || stalled.traversal.adhesion != AdhesionClass::LOW
        || stalled.supported_gross_kg != [CONTROL_MASS]
        || stalled.max_admitted_gross_kg.is_some()
        || t.bounds.iter().any(|(key, _, _)| *key == stalled.traversal)
    {
        return Err("unexpected SL1 travel gap or permission for a stalled train".into());
    }
    Ok(
        json!({"gross_kg":CONTROL_MASS,"two_powered":result[0],"one_isolated":result[1],
              "low_adhesion":{"basis":stalled.basis,"admitted":stalled.admits(CONTROL_MASS),
              "has_travel":t.row(stalled.traversal).is_some()}}),
    )
}

fn create(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut file = fs::File::create_new(path).map_err(|e| format!("{}: {e}", path.display()))?;
    file.write_all(bytes)
        .and_then(|()| file.sync_all())
        .map_err(|e| e.to_string())
}

fn run(args: &[String]) -> Result<Value, String> {
    let s = Scenario::load()?;
    if let [flag, step, dir, path] = args
        && flag == "--probe"
        && dir == "--dir"
    {
        return probe::run(&s, step, Path::new(path));
    }
    let c = compile(&s, TEDB)?;
    let loaded = verify(&s, &c)?;
    let mut report = c.manifest;
    report["controls"] = controls(&loaded)?;
    match args {
        [] => (),
        [flag, output] if flag == "--output" => create(Path::new(output), &c.bytes)?,
        [flag] if flag == "--export" => report["canonical_bytes"] = json!(c.bytes),
        _ => return Err(
            "usage: cargo xtask micro-t2a [--output NEW_FILE | --export | --probe STEP --dir DIR]"
                .into(),
        ),
    }
    Ok(report)
}

pub fn check(args: &[String]) -> ExitCode {
    match run(args) {
        Ok(report) => {
            println!("{report}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("micro-t2a: {e}");
            ExitCode::from(2)
        }
    }
}
