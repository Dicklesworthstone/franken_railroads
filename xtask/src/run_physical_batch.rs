//! An offline consumer of real runtime admission, sliced physical worlds, and
//! drained ensemble publication. Store receipts have process-local scope.
mod runner;

use crate::gen_topology::write_report;
use crate::run_physical::{ReplayInputs, duties, same_file, source::Operation};
use frr_core::{
    Digest,
    ids::{CellId, IdemKey, Mode, PrincipalId, ProviderLaneId, SchemaId, WorldId},
    key::CompartmentId,
};
use frr_runtime::{
    admission::{AdmissionConfig, AdmissionRequest, RequestClass, SessionId, SessionSurface},
    job::{JobReceipt, SweepLimits, WorldAddr},
    region::DaemonRegion,
    sweep::{
        MAX_SLICE_EVENTS, SweepCells, SweepError, SweepMode, SweepPlan, SweepPool, SweepWorld,
    },
};
use frr_store::{CellRead, GENESIS_COMMIT_REF, memory::MemoryStore};
use runner::PhysicalRunner;
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::{self, Read, Write},
    num::NonZeroUsize,
    path::{Path, PathBuf},
    process::ExitCode,
    sync::Arc,
};

const MIB: u64 = 1024 * 1024;
const MAX_WORLDS: usize = 1_024;
const MAX_WORKERS: usize = 64;
const MAX_FILE_BYTES: u64 = MIB;
const MAX_CHECKPOINT_BYTES: u64 = 64 * MIB;
const MAX_EVENTS: u64 = 1_000_000;
const MAX_WALL_MS: u64 = 86_400_000;
const RESULT_BYTES: u64 = 8_192;
const METADATA_BYTES: u64 = 65_536;
const USAGE: &str = "cargo xtask run-physical-batch --card <shortline-mini/v1|shortline/v1> --seeds <u64,u64,...> [--workers <1..64>] [--compute <drained|scoped-cpu>] [--max-events <1..1000000>] [--slice-events <1..4096>] [--wall-limit-ms <1..86400000>] [--queued-worlds <0..1024>] [--working-bytes <u64>] [--retained-bytes <u64>] [--checkpoint-bytes <1..67108864>] [--freight <scenario.json>] [--equipment <envelope.json>] [--crew <crew.json>] [--crew-pay <rates.json>] [--power <fleet.json>] [--fuel <fuel.json>] [--possessions <work.json>] [--operation <owner|trackage|haulage>] [--checkpoint-dir <directory>] [--report <file>]";

struct Options {
    card: String,
    seeds: Vec<u64>,
    workers: usize,
    compute: Option<&'static str>,
    queued_worlds: usize,
    max_events: u64,
    slice_events: u64,
    wall_limit_ms: u64,
    working_bytes: u64,
    retained_bytes: u64,
    checkpoint_bytes: u64,
    freight: Option<PathBuf>,
    equipment: Option<PathBuf>,
    crew: Option<PathBuf>,
    crew_pay: Option<PathBuf>,
    power: Option<PathBuf>,
    fuel: Option<PathBuf>,
    possessions: Option<PathBuf>,
    operation: Operation,
    checkpoint_dir: Option<PathBuf>,
    report: Option<PathBuf>,
}

#[derive(Clone)]
struct Descriptor {
    seed: u64,
    address: WorldAddr,
    input_root: Digest,
}

#[derive(Clone, Copy)]
struct Projection {
    world_working: u64,
    caller_retained: u64,
    runtime_results: u64,
    journal: u64,
}

fn number(flag: &str, value: &str, min: u64, max: u64) -> Result<u64, String> {
    let number = value
        .parse::<u64>()
        .map_err(|_| format!("invalid unsigned integer for {flag}"))?;
    if !(min..=max).contains(&number) {
        return Err(format!("{flag} must be in {min}..={max}"));
    }
    Ok(number)
}

fn parse(args: &[String]) -> Result<Options, String> {
    let mut seen = BTreeSet::new();
    let (mut card, mut seeds) = (None, None);
    let mut options = Options {
        card: String::new(),
        seeds: Vec::new(),
        workers: 2,
        compute: None,
        queued_worlds: 64,
        max_events: 10_000,
        slice_events: 256,
        wall_limit_ms: 60_000,
        working_bytes: 128 * MIB,
        retained_bytes: 256 * MIB,
        checkpoint_bytes: 4 * MIB,
        freight: None,
        equipment: None,
        crew: None,
        crew_pay: None,
        power: None,
        fuel: None,
        possessions: None,
        operation: Operation::Owner,
        checkpoint_dir: None,
        report: None,
    };
    let mut arguments = args.iter();
    while let Some(flag) = arguments.next() {
        if !seen.insert(flag.as_str()) {
            return Err(format!("repeated option {flag}"));
        }
        let value = arguments
            .next()
            .filter(|value| !value.is_empty() && !value.starts_with("--"))
            .ok_or_else(|| format!("missing value for {flag}"))?;
        match flag.as_str() {
            "--card" => card = Some(value.clone()),
            "--seeds" => {
                let mut unique = BTreeSet::new();
                for token in value.split(',') {
                    if unique.len() == MAX_WORLDS {
                        return Err(format!("at most {MAX_WORLDS} seeds may be enrolled"));
                    }
                    let seed = token
                        .trim()
                        .parse::<u64>()
                        .map_err(|_| "--seeds requires comma-separated unsigned 64-bit integers")?;
                    if !unique.insert(seed) {
                        return Err(format!("duplicate seed {seed}"));
                    }
                }
                seeds = Some(unique.into_iter().collect());
            }
            "--workers" => options.workers = number(flag, value, 1, MAX_WORKERS as u64)? as usize,
            "--compute" => {
                options.compute = Some(match value.as_str() {
                    "drained" => "drained",
                    "scoped-cpu" => "scoped-cpu",
                    _ => return Err("--compute must be drained or scoped-cpu".into()),
                })
            }
            "--queued-worlds" => {
                options.queued_worlds = number(flag, value, 0, MAX_WORLDS as u64)? as usize
            }
            "--max-events" => options.max_events = number(flag, value, 1, MAX_EVENTS)?,
            "--slice-events" => options.slice_events = number(flag, value, 1, MAX_SLICE_EVENTS)?,
            "--wall-limit-ms" => options.wall_limit_ms = number(flag, value, 1, MAX_WALL_MS)?,
            "--working-bytes" => options.working_bytes = number(flag, value, 1, u64::MAX)?,
            "--retained-bytes" => options.retained_bytes = number(flag, value, 1, u64::MAX)?,
            "--checkpoint-bytes" => {
                options.checkpoint_bytes = number(flag, value, 1, MAX_CHECKPOINT_BYTES)?
            }
            "--freight" => options.freight = Some(PathBuf::from(value)),
            "--equipment" => options.equipment = Some(PathBuf::from(value)),
            "--crew" => options.crew = Some(PathBuf::from(value)),
            "--crew-pay" => options.crew_pay = Some(PathBuf::from(value)),
            "--power" => options.power = Some(PathBuf::from(value)),
            "--fuel" => options.fuel = Some(PathBuf::from(value)),
            "--possessions" => options.possessions = Some(PathBuf::from(value)),
            "--operation" => options.operation = Operation::parse(value)?,
            "--checkpoint-dir" => options.checkpoint_dir = Some(PathBuf::from(value)),
            "--report" => options.report = Some(PathBuf::from(value)),
            _ => return Err(format!("unknown option {flag}")),
        }
    }
    options.card = card.ok_or("--card is required")?;
    if !matches!(options.card.as_str(), "shortline-mini/v1" | "shortline/v1") {
        return Err("--card must be shortline-mini/v1 or shortline/v1".into());
    }
    options.seeds = seeds.ok_or("--seeds is required")?;
    if options.power.is_some() && options.freight.is_none() {
        return Err("--power requires --freight with a force-checked locomotive complement".into());
    }
    if options.fuel.is_some() && options.power.is_none() {
        return Err("--fuel requires --power and --freight".into());
    }
    if options.crew_pay.is_some() && options.crew.is_none() {
        return Err("--crew-pay requires --crew with execute_duties enabled".into());
    }
    validate_paths(&options)?;
    Ok(options)
}

/// Resolve an existing prefix, so two outputs beneath an existing symlinked
/// directory cannot silently designate the same future file.
fn identity(path: &Path) -> Result<PathBuf, String> {
    let absolute = std::path::absolute(path).map_err(|error| error.to_string())?;
    let mut prefix = absolute.as_path();
    let mut suffix = Vec::new();
    loop {
        if let Ok(mut resolved) = fs::canonicalize(prefix) {
            for component in suffix.iter().rev() {
                resolved.push(component);
            }
            return Ok(resolved);
        }
        suffix.push(
            prefix
                .file_name()
                .ok_or_else(|| format!("cannot resolve path {}", path.display()))?
                .to_owned(),
        );
        prefix = prefix.parent().ok_or("output path has no parent")?;
    }
}

fn validate_paths(options: &Options) -> Result<(), String> {
    let report = options.report.as_deref().map(identity).transpose()?;
    if options.report.as_ref().is_some_and(|path| path.is_dir()) {
        return Err("--report must name a file".into());
    }
    let mut inputs = BTreeSet::<PathBuf>::new();
    for (role, path) in [
        ("freight", &options.freight),
        ("equipment", &options.equipment),
        ("crew", &options.crew),
        ("crew pay", &options.crew_pay),
        ("power", &options.power),
        ("fuel", &options.fuel),
        ("possessions", &options.possessions),
    ] {
        let Some(path) = path else { continue };
        let file = identity(path)?;
        if report.as_ref().is_some_and(|path| same_file(path, &file)) {
            return Err(format!(
                "{role} input and JSON report must use different files"
            ));
        }
        if inputs.iter().any(|path| same_file(path, &file)) || !inputs.insert(file) {
            return Err(format!("{role} input duplicates another scenario file"));
        }
    }
    if let Some(directory) = &options.checkpoint_dir {
        if directory.exists() && !directory.is_dir() {
            return Err("--checkpoint-dir must name a directory".into());
        }
        if report.as_ref().is_some_and(|report| {
            identity(directory).is_ok_and(|directory| directory.starts_with(report))
        }) {
            return Err("JSON report cannot be the checkpoint directory or its parent".into());
        }
        for seed in &options.seeds {
            let path = directory.join(format!("seed-{seed}.checkpoint"));
            let checkpoint = identity(&path)?;
            if inputs.contains(&checkpoint) || report.as_ref() == Some(&checkpoint) {
                return Err(
                    "scenario inputs, JSON report, and raw checkpoints must use different files"
                        .into(),
                );
            }
            if path.symlink_metadata().is_ok() {
                return Err(format!("checkpoint already exists: {}", path.display()));
            }
        }
    }
    Ok(())
}

fn load_file(role: &str, path: &Option<PathBuf>) -> Result<Option<Vec<u8>>, String> {
    let Some(path) = path else { return Ok(None) };
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|file| file.take(MAX_FILE_BYTES + 1).read_to_end(&mut bytes))
        .map_err(|error| format!("read {role} {}: {error}", path.display()))?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(format!("{role} input exceeds {MAX_FILE_BYTES} bytes"));
    }
    Ok(Some(bytes))
}

fn projections(options: &Options, source_bytes: u64) -> Result<Projection, String> {
    // Bounded inputs and checkpoint caps make these conservative projections
    // explicit. They are admission accounts, not allocator/RSS enforcement.
    // Parser/input ceilings also bound every product below to less than 2^50.
    let count = options.seeds.len() as u64;
    let world_working = 32 * MIB + 2 * options.checkpoint_bytes + 32 * source_bytes;
    let snapshots = (2 * options.checkpoint_bytes + METADATA_BYTES) * count;
    let retained_engines = world_working * options.workers.min(options.seeds.len()) as u64;
    // MemoryStore retains its modeled slice/admission journal. Project it for
    // the maximum number of slices, independently of latest checkpoint data.
    let slices = options.max_events.div_ceil(options.slice_events);
    let journal = slices * count * (8_192 + 1_024 * count);
    let caller_retained = snapshots + retained_engines + journal + source_bytes;
    let runtime_results = RESULT_BYTES * count;
    if count > (options.workers + options.queued_worlds) as u64 {
        return Err("seed count exceeds --workers plus --queued-worlds".into());
    }
    if world_working > options.working_bytes {
        return Err(format!(
            "one world projects {world_working} working bytes, exceeding --working-bytes"
        ));
    }
    if caller_retained + runtime_results > options.retained_bytes {
        return Err(format!(
            "caller checkpoints, live engines, journal and results project {} retained bytes, exceeding --retained-bytes",
            caller_retained + runtime_results
        ));
    }
    Ok(Projection {
        world_working,
        caller_retained,
        runtime_results,
        journal,
    })
}

/// Hash each captured file just once. The order of the slots below is part of
/// the source format. An absent file and a present, empty file are distinct.
#[derive(serde::Serialize)]
struct Scenario {
    operation: &'static str,
    freight: Option<Digest>,
    equipment: Option<Digest>,
    crew: Option<Digest>,
    power: Option<Digest>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fuel: Option<Digest>,
    #[serde(skip_serializing_if = "Option::is_none")]
    possessions: Option<Digest>,
    #[serde(skip_serializing_if = "Option::is_none")]
    crew_pay: Option<Digest>,
    bytes: u64,
}

impl Scenario {
    fn capture(options: &Options) -> Result<(Self, ReplayInputs), String> {
        let inputs = ReplayInputs {
            operation: options.operation,
            freight: load_file("freight", &options.freight)?,
            equipment: load_file("equipment", &options.equipment)?,
            crew: load_file("crew", &options.crew)?,
            crew_pay: options.crew_pay.as_deref().map(duties::read).transpose()?,
            power: load_file("power", &options.power)?,
            fuel: load_file("fuel", &options.fuel)?,
            possessions: load_file("possessions", &options.possessions)?,
        };
        let mut bytes = inputs.crew_pay.as_ref().map_or(0, |card| card.bytes);
        let mut digest = |file: &Option<Vec<u8>>| {
            file.as_deref().map(|data| {
                bytes += data.len() as u64;
                Digest::hash(data)
            })
        };
        let scenario = Self {
            operation: inputs.operation.as_str(),
            freight: digest(&inputs.freight),
            equipment: digest(&inputs.equipment),
            crew: digest(&inputs.crew),
            power: digest(&inputs.power),
            fuel: digest(&inputs.fuel),
            possessions: digest(&inputs.possessions),
            crew_pay: inputs.crew_pay.as_ref().map(|card| card.digest),
            bytes,
        };
        Ok((scenario, inputs))
    }
}

fn descriptors(options: &Options, scenario: &Scenario) -> Vec<Descriptor> {
    let guards = [scenario.equipment, scenario.crew, scenario.power];
    // A new role adds a slot only in jobs that use it. Earlier versions
    // retain their exact byte framing, including the optional freight slot.
    let (domain, version) = if scenario.crew_pay.is_some() {
        (b"frr.physical-batch/source/v5\0", 5)
    } else if scenario.possessions.is_some() {
        (b"frr.physical-batch/source/v4\0", 4)
    } else if scenario.fuel.is_some() {
        (b"frr.physical-batch/source/v3\0", 3)
    } else if options.operation != Operation::Owner || guards.iter().any(Option::is_some) {
        (b"frr.physical-batch/source/v2\0", 2)
    } else {
        (b"frr.physical-batch/source/v1\0", 1)
    };
    options
        .seeds
        .iter()
        .map(|&seed| {
            let mut bytes = domain.to_vec();
            bytes.extend_from_slice(&(options.card.len() as u64).to_be_bytes());
            bytes.extend_from_slice(options.card.as_bytes());
            bytes.extend_from_slice(&seed.to_be_bytes());
            let mut slot = |value: Option<Digest>| match value {
                Some(digest) => {
                    bytes.push(1);
                    bytes.extend_from_slice(digest.as_bytes());
                }
                None => bytes.push(0),
            };
            slot(scenario.freight);
            if version >= 2 {
                for guard in guards {
                    slot(guard);
                }
                if version >= 3 {
                    slot(scenario.fuel);
                }
                if version >= 4 {
                    slot(scenario.possessions);
                }
                if version >= 5 {
                    slot(scenario.crew_pay);
                }
                bytes.extend_from_slice(scenario.operation.as_bytes());
            }
            Descriptor {
                seed,
                address: WorldAddr::new(WorldId::new(seed)),
                input_root: Digest::hash(&bytes),
            }
        })
        .collect()
}

fn config(options: &Options, projection: Projection) -> AdmissionConfig {
    let mut config = AdmissionConfig::reference_default();
    config.sweep_worker_pool_cap = options.workers;
    config.batch.max_inflight = options.workers;
    config.batch.max_active_worlds = options.workers;
    config.batch.max_queue = options.queued_worlds;
    config.batch.max_retained_results = options.seeds.len();
    config.batch.max_input_bytes = options.working_bytes;
    config.batch.max_projected_output_bytes = projection.runtime_results;
    config.finalizer.max_projected_output_bytes = projection.runtime_results;
    config.principal_quota.max_inflight = options.workers + 1;
    config.principal_quota.max_queue = options.queued_worlds;
    config.principal_quota.rate_tokens_per_window = MAX_WORLDS as u64 + 1;
    config.agent_bulkhead_cap = options.workers + 1;
    config.lane_bulkhead_cap = options.workers + 1;
    config
}

fn cells() -> SweepCells {
    SweepCells {
        admission: CellId::from_digest(Digest::hash(b"frr.physical-batch/admission/v1")),
        slices: CellId::from_digest(Digest::hash(b"frr.physical-batch/slices/v1")),
        diagnostics: CellId::from_digest(Digest::hash(b"frr.physical-batch/diagnostics/v1")),
        results: CellId::from_digest(Digest::hash(b"frr.physical-batch/results/v1")),
    }
}

fn plan(
    options: &Options,
    descriptors: &[Descriptor],
    projection: Projection,
) -> Result<SweepPlan, String> {
    let mut bytes = b"frr.physical-batch/request/v1\0".to_vec();
    for descriptor in descriptors {
        bytes.extend_from_slice(descriptor.input_root.as_bytes());
    }
    let read_set = Digest::hash(&bytes);
    Ok(SweepPlan {
        request: AdmissionRequest {
            idem_key: IdemKey::from_digest(read_set),
            principal: PrincipalId::new(1),
            session: SessionId(1),
            surface: SessionSurface::Cli,
            provider_lane: ProviderLaneId::new(1),
            deployment_lane: "offline-physical-batch".into(),
            mode: Mode::Sim,
            read_set,
            verb_version: SchemaId::new("physical.batch", 1).map_err(|error| error.to_string())?,
            input_bytes: 0,
            projected_output_bytes: projection.runtime_results,
            active_worlds: options.workers,
            retained_results: descriptors.len(),
            class: RequestClass::Batch,
        },
        compartment: CompartmentId::new_checked(1),
        limits: SweepLimits {
            active_worlds: NonZeroUsize::new(options.workers).ok_or("zero workers")?,
            queued_worlds: options.queued_worlds,
            retained_results: descriptors.len(),
            working_bytes: options.working_bytes,
            events_per_world: options.max_events,
            wall_limit_ms: options.wall_limit_ms,
        },
        slice_quantum: options.slice_events,
        worlds: descriptors
            .iter()
            .map(|descriptor| SweepWorld {
                address: descriptor.address,
                input_root: descriptor.input_root,
                working_bytes: projection.world_working,
                result_bytes: RESULT_BYTES,
            })
            .collect(),
    })
}

fn receipt(receipt: &JobReceipt) -> Value {
    match receipt {
        JobReceipt::Complete { artifact, anchor } => {
            json!({"kind":"complete", "artifact":artifact, "anchor":anchor})
        }
        JobReceipt::Cancelled { last_safe_snapshot } => {
            json!({"kind":"cancelled", "last_safe_snapshot":last_safe_snapshot})
        }
        JobReceipt::Failed { diagnostic } => {
            json!({"kind":"failed", "diagnostic":diagnostic.digest()})
        }
        JobReceipt::Draining { audit } => json!({"kind":"draining", "audit":audit.digest()}),
    }
}

fn write(options: &Options, report: &Value) -> Result<(), String> {
    let mut bytes = serde_json::to_vec_pretty(report).map_err(|error| error.to_string())?;
    bytes.push(b'\n');
    match options.report.as_deref() {
        Some(path) => write_report(path, &bytes),
        None => io::stdout().lock().write_all(&bytes),
    }
    .map_err(|error| format!("write batch report: {error}"))
}

fn refused(options: &Options, reason: String) -> Result<u8, String> {
    eprintln!("run-physical-batch: {reason}");
    write(
        options,
        &json!({
            "schema":"frr.physical-batch/v1", "status":"refused",
            "aggregate":null, "receipt":{"kind":"refused", "code":"RC-617"},
            "worlds":[], "checkpoints":[], "runner_calls":0, "error":reason,
            "store_scope":"process-local-memory", "successful_manifest":false,
        }),
    )?;
    Ok(4)
}

fn execute(options: &Options) -> Result<u8, String> {
    let (scenario, inputs) = Scenario::capture(options)?;
    let projection = match projections(options, scenario.bytes) {
        Ok(projection) => projection,
        Err(reason) => return refused(options, reason),
    };
    let descriptors = descriptors(options, &scenario);
    let runner = Arc::new(PhysicalRunner::new(
        options,
        &descriptors,
        inputs,
        projection,
    )?);
    let rt = asupersync::runtime::RuntimeBuilder::current_thread()
        .blocking_threads(1, options.workers)
        .scoped_cpu_worker_limit(options.workers)
        .build()
        .map_err(|error| error.to_string())?;
    let daemon = DaemonRegion::new(
        &rt.handle()
            .request_cx_with_budget(asupersync::Budget::INFINITE),
    )
    .map_err(|error| error.to_string())?;
    let cells = cells();
    let pool = SweepPool::new(
        MemoryStore::new(),
        config(options, projection),
        cells,
        options.retained_bytes - projection.caller_retained,
    )
    .map_err(|error| error.to_string())?;
    let plan = plan(options, &descriptors, projection)?;
    let mode = if options.compute == Some("scoped-cpu") {
        SweepMode::ScopedCpu(plan.limits.active_worlds)
    } else {
        SweepMode::Drained
    };
    let clock = frr_runtime::clock::MonotonicDeadlineClock::system();
    let start = clock.mark();
    let handle = match pool.start_in(&daemon, plan, Arc::clone(&runner), mode) {
        Ok(handle) => handle,
        Err(error @ (SweepError::Admission(_) | SweepError::Invalid(_))) => {
            return refused(options, error.to_string());
        }
        Err(error) => return Err(error.to_string()),
    };
    let report = rt.block_on(handle.wait());
    if let Some(compute) = options.compute {
        let elapsed = clock.elapsed_since(start).as_std().as_nanos();
        let progress = handle.progress();
        let m = progress.measurements;
        eprintln!(
            "{}",
            json!({
                "compute":compute, "elapsed_ns":elapsed, "workers":options.workers,
                "enrolled":progress.enrolled, "finished":progress.finished,
                "peak_active":m.peak_active, "peak_retained_maps":m.peak_retained_maps,
                "teams":m.teams, "largest_team":m.largest_team, "team_time_ns":m.team_time_ns,
                "longest_poll_gap_ns":m.longest_poll_gap_ns, "slices_without_poll":m.slices_without_poll,
            })
        );
    }
    runner.retire_and_export(options.checkpoint_dir.as_deref())?;
    let report = match report {
        Ok(report) => report,
        Err(error) => {
            eprintln!("run-physical-batch: {error}");
            write(
                options,
                &json!({
                    "schema":"frr.physical-batch/v1", "status":"failed", "aggregate":null,
                    "receipt":handle.progress().receipt.as_ref().map(receipt),
                    "worlds":[], "checkpoints":runner.rows(None), "runner_calls":runner.calls(),
                    "error":error.to_string(), "store_scope":"process-local-memory",
                    "scenario":scenario, "errors":runner.errors(),
                    "checkpoint_scope":if options.checkpoint_dir.is_some() { "exported-raw-checkpoints" } else { "memory-only; unavailable after this process exits" },
                    "successful_manifest":pool.inspect(|store| store.head(cells.results) != GENESIS_COMMIT_REF),
                }),
            )?;
            return Ok(3);
        }
    };
    let (status, exit) = match &report.receipt {
        JobReceipt::Complete { .. } => ("completed", 0),
        JobReceipt::Cancelled { .. } => ("cancelled", 4),
        JobReceipt::Failed { .. } | JobReceipt::Draining { .. } => ("failed", 3),
    };
    let complete = status == "completed";
    let aggregate = if complete {
        Some(runner.aggregate(report.worlds())?)
    } else {
        None
    };
    let addresses: Vec<_> = report.worlds().iter().map(|world| world.address).collect();
    let worlds = if complete {
        runner.rows(Some(&addresses))
    } else {
        Vec::new()
    };
    let accounts = pool.byte_accounts();
    let successful_manifest = pool.inspect(|store| store.head(cells.results) != GENESIS_COMMIT_REF);
    if successful_manifest != complete {
        return Err("runtime manifest publication disagrees with terminal receipt".into());
    }
    if !complete {
        eprintln!(
            "run-physical-batch: {status}; latest safe checkpoints are reported without a successful aggregate"
        );
    }
    // Keep the runtime report and caller reservation alive through serialization
    // and writing, so retired result buffers never become uncharged early.
    write(
        options,
        &json!({
            "schema":"frr.physical-batch/v1", "status":status, "aggregate":aggregate,
            "scenario":scenario,
            "receipt":receipt(&report.receipt), "worlds":worlds, "checkpoints":runner.rows(None),
            "runner_calls":runner.calls(), "errors":runner.errors(),
            "model":"synthetic offline physical ensemble", "store_scope":"process-local-memory",
            "checkpoint_scope":if options.checkpoint_dir.is_some() { "exported-raw-checkpoints" } else { "memory-only; unavailable after this process exits" },
            "successful_manifest":successful_manifest,
            "limits":{
                "workers":options.workers, "queued_worlds":options.queued_worlds,
                "events_per_world":options.max_events, "slice_events":options.slice_events,
                "wall_limit_ms":options.wall_limit_ms, "working_bytes":options.working_bytes,
                "retained_bytes":options.retained_bytes, "checkpoint_bytes":options.checkpoint_bytes,
            },
            "byte_accounts":{
                "world_working_projection":projection.world_working,
                "caller_retained_projection":runner.retained_bytes(),
                "journal_projection":projection.journal,
                "runtime_working":accounts.working_bytes, "runtime_retained_results":accounts.retained_result_bytes,
            },
            "progress":{
                "enrolled":report.progress.enrolled, "admitted":report.progress.admitted,
                "active":report.progress.active, "finished":report.progress.finished,
            },
        }),
    )?;
    Ok(exit)
}

pub fn run(args: &[String]) -> ExitCode {
    if matches!(args, [flag] if flag == "--help" || flag == "-h") {
        println!(
            "{USAGE}\nDefaults: workers=2, queued-worlds=64, max-events=10000, slice-events=256, wall-limit-ms=60000, working-bytes=134217728, retained-bytes=268435456, checkpoint-bytes=4194304, operation=owner. At most 1024 distinct seeds and 1 MiB per input. --power requires --freight. --fuel requires --power. Checkpoint files are created exclusively."
        );
        return ExitCode::SUCCESS;
    }
    let options = match parse(args) {
        Ok(options) => options,
        Err(error) => {
            eprintln!("{error}\nUsage: {USAGE}");
            return ExitCode::from(crate::EXIT_USAGE);
        }
    };
    match execute(&options) {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            eprintln!("run-physical-batch: {error}");
            ExitCode::from(3)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captured_sources_fix_the_world_before_any_worker_reads_it() {
        let dir = std::env::temp_dir().join(format!("frr-batch-capture-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("roster.json");
        let roster = include_bytes!("../../fixtures/shortline/replay-crews.json");
        let mut file = File::create_new(&path).unwrap();
        file.write_all(roster).unwrap();
        let mut settings = parse(&[
            "--card".into(),
            "shortline-mini/v1".into(),
            "--seeds".into(),
            "42".into(),
        ])
        .unwrap();
        let root = |s: &Scenario| descriptors(&settings, s)[0].input_root;
        let (base, _) = Scenario::capture(&settings).unwrap();
        // Independent pre-guard framing. Protect existing owner jobs, with
        // and without a freight input, from an accidental v2 identity change.
        let mut legacy = b"frr.physical-batch/source/v1\0".to_vec();
        legacy.extend(17_u64.to_be_bytes());
        legacy.extend(b"shortline-mini/v1");
        legacy.extend(42_u64.to_be_bytes());
        legacy.push(0);
        assert_eq!(root(&base), Digest::hash(&legacy));
        let freight = Digest::hash(b"freight content");
        *legacy.last_mut().unwrap() = 1;
        legacy.extend(freight.to_bytes());
        let freight_only = Scenario {
            freight: Some(freight),
            ..base
        };
        assert_eq!(root(&freight_only), Digest::hash(&legacy));

        settings.crew = Some(path);
        let (before, inputs) = Scenario::capture(&settings).unwrap();
        file.write_all(b"!").unwrap();
        drop(file);
        let (after, changed) = Scenario::capture(&settings).unwrap();
        let identity = |s: &Scenario| descriptors(&settings, s)[0].input_root;
        assert_ne!(identity(&before), identity(&after));
        let other_role = Scenario {
            equipment: before.crew,
            crew: None,
            ..before
        };
        assert_ne!(identity(&before), identity(&other_role));
        assert_eq!(inputs.crew.as_deref(), Some(roster.as_slice()));
        assert_eq!(
            crate::run_physical::prepare(&settings.card, 42, &inputs, None)
                .unwrap()
                .replay
                .crew_coverage()
                .len(),
            2
        );
        assert!(crate::run_physical::prepare(&settings.card, 42, &changed, None).is_err());
        eprintln!(
            "v1 roots unchanged, role and file changes alter input identity, admitted roster still supplies two pairs"
        );
    }
}
