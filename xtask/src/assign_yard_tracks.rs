//! Allocate dated yard jobs while preserving fixed track commitments.

use std::{
    collections::{BTreeMap, BTreeSet},
    io::{self, Write},
    process::ExitCode,
};

use frr_core::{
    Digest,
    key::{BlockId, LeadId, TrackEnd, TrackId},
    quantity::{DurationMs, Mm},
    service::{AssignmentId, AssignmentPurpose, BlockTrackAssignment},
    time::Tick,
};
use frr_plan::check::blocking_dated::{SwitchWork, TrackLimits, TrackUse, YardLimits};
use frr_plan_solve::yardtrack::{
    AllocationStatus, TrackJob, TrackOption, TrackPlan, assign_tracks,
};
use serde::Deserialize;
use serde_json::{Value, json};

const USAGE: &str = "cargo xtask assign-yard-tracks --scenario <scenario.json>";
const DEFAULT_NODES: u64 = 100_000;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scenario {
    cost_unit: String,
    max_search_nodes: Option<u64>,
    tracks: Vec<Track>,
    blocks: Vec<Block>,
    #[serde(default)]
    switch_rates: Vec<Rate>,
    /// Fixed jobs have exactly one option and retain this array's tie order.
    #[serde(default)]
    fixed: Vec<Job>,
    jobs: Vec<Job>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Track {
    id: u32,
    name: String,
    clear_mm: u64,
    access: Vec<Access>,
    #[serde(default)]
    co_storage: Vec<[u32; 2]>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Access {
    end: End,
    lead: u32,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
enum End {
    A,
    B,
}

impl End {
    fn typed(self) -> TrackEnd {
        match self {
            Self::A => TrackEnd::A,
            Self::B => TrackEnd::B,
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Block {
    id: u32,
    name: String,
    length_mm: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Rate {
    lead: u32,
    per_move_ms: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Job {
    id: u64,
    name: String,
    block: u32,
    from_ms: i64,
    to_ms: i64,
    purpose: Purpose,
    cutoff_ms: Option<i64>,
    options: Vec<Placement>,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Purpose {
    Classify,
    Assemble,
    Stage { pass: u8 },
    Rehandle { moves: u16 },
}

impl Purpose {
    fn typed(&self) -> AssignmentPurpose {
        match *self {
            Self::Classify => AssignmentPurpose::Classify,
            Self::Assemble => AssignmentPurpose::Assemble,
            Self::Stage { pass } => AssignmentPurpose::Stage { pass },
            Self::Rehandle { moves } => AssignmentPurpose::Rehandle { moves },
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Placement {
    id: u32,
    track: u32,
    lead: u32,
    enter: End,
    access: End,
    cost: i64,
    work: Option<Work>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Work {
    start_ms: i64,
    crew: u32,
}

impl Job {
    fn typed(&self) -> TrackJob {
        TrackJob {
            id: self.id,
            block: BlockId::new_checked(self.block),
            from: Tick::new(self.from_ms),
            to: Tick::new(self.to_ms),
            purpose: self.purpose.typed(),
            cutoff: self.cutoff_ms.map(Tick::new),
            options: self
                .options
                .iter()
                .map(|p| TrackOption {
                    id: p.id,
                    track: TrackId::new_checked(p.track),
                    lead: LeadId::new_checked(p.lead),
                    enter: p.enter.typed(),
                    access: p.access.typed(),
                    cost: p.cost,
                    work: p.work.as_ref().map(|w| SwitchWork {
                        start: Tick::new(w.start_ms),
                        crew: AssignmentId::new(w.crew),
                    }),
                })
                .collect(),
        }
    }
}

impl Scenario {
    fn inputs(&self) -> Result<(YardLimits, Vec<TrackUse>, Vec<TrackJob>), String> {
        if self.cost_unit.trim().is_empty() {
            return Err("cost_unit must be nonempty".into());
        }
        let mut yard = YardLimits::default();
        for block in &self.blocks {
            if block.name.trim().is_empty()
                || block.length_mm == 0
                || yard
                    .block_lengths
                    .insert(BlockId::new_checked(block.id), Mm::new(block.length_mm))
                    .is_some()
            {
                return Err(format!(
                    "block {} needs a unique ID, name and positive length",
                    block.id
                ));
            }
        }
        for track in &self.tracks {
            let access: BTreeSet<_> = track
                .access
                .iter()
                .map(|a| (a.end.typed(), LeadId::new_checked(a.lead)))
                .collect();
            if access.len() != track.access.len() {
                return Err(format!("duplicate access on track {}", track.id));
            }
            let mut co_storage = BTreeSet::new();
            for &[a, b] in &track.co_storage {
                let a = BlockId::new_checked(a);
                let b = BlockId::new_checked(b);
                if a == b
                    || !yard.block_lengths.contains_key(&a)
                    || !yard.block_lengths.contains_key(&b)
                    || !co_storage.insert((a.min(b), a.max(b)))
                {
                    return Err(format!(
                        "invalid or duplicate co-storage pair on track {}",
                        track.id
                    ));
                }
            }
            if track.name.trim().is_empty()
                || yard
                    .tracks
                    .insert(
                        TrackId::new_checked(track.id),
                        TrackLimits {
                            clear_length: Mm::new(track.clear_mm),
                            access,
                            co_storage,
                        },
                    )
                    .is_some()
            {
                return Err(format!(
                    "track {} needs a unique ID and nonempty name",
                    track.id
                ));
            }
        }
        for rate in &self.switch_rates {
            if rate.per_move_ms == 0
                || yard
                    .switch_time
                    .insert(
                        LeadId::new_checked(rate.lead),
                        DurationMs::new(rate.per_move_ms),
                    )
                    .is_some()
            {
                return Err(format!(
                    "lead {} needs one positive switching rate",
                    rate.lead
                ));
            }
        }
        let mut ids = BTreeSet::new();
        for job in self.fixed.iter().chain(&self.jobs) {
            if job.name.trim().is_empty() || !ids.insert(job.id) {
                return Err(format!(
                    "job {} needs a unique ID and nonempty name",
                    job.id
                ));
            }
        }
        let mut fixed = Vec::new();
        for job in &self.fixed {
            if job.options.len() != 1 {
                return Err(format!("fixed job {} requires exactly one option", job.id));
            }
            let typed = job.typed();
            let p = &typed.options[0];
            fixed.push(TrackUse {
                assignment: BlockTrackAssignment::new(
                    typed.block,
                    p.track,
                    typed.from,
                    typed.to,
                    typed.purpose,
                    p.access,
                    p.lead,
                    typed.cutoff,
                )
                .map_err(|e| format!("fixed job {}: {e:?}", job.id))?,
                enter: p.enter,
                work: p.work,
            });
        }
        Ok((yard, fixed, self.jobs.iter().map(Job::typed).collect()))
    }

    fn plan_report(&self, plan: &TrackPlan) -> Value {
        let jobs: BTreeMap<_, _> = self.jobs.iter().map(|job| (job.id, job)).collect();
        let tracks: BTreeMap<_, _> = self.tracks.iter().map(|track| (track.id, track)).collect();
        let blocks: BTreeMap<_, _> = self.blocks.iter().map(|block| (block.id, block)).collect();
        let assignments: Vec<_> = plan
            .selections
            .iter()
            .map(|selection| {
                let row = &selection.track_use;
                let mut value = use_report(row);
                value["job_id"] = json!(selection.job.to_string());
                value["job_name"] = json!(jobs[&selection.job].name);
                value["option_id"] = json!(selection.option);
                value["cost"] = json!(selection.cost.to_string());
                value["track_name"] = json!(tracks[&row.assignment.track.get()].name);
                value["block_name"] = json!(blocks[&row.assignment.block.get()].name);
                value
            })
            .collect();
        let peaks: Vec<_> = plan
            .usage
            .peak_length
            .iter()
            .map(|(track, length)| {
                json!({
                    "track": track.get(),
                    "name": tracks[&track.get()].name,
                    "used_mm": length.get(),
                    "clear_mm": tracks[&track.get()].clear_mm,
                })
            })
            .collect();
        let switching: Vec<_> = plan
            .usage
            .switching
            .iter()
            .map(|work| {
                json!({
                    "block": work.block.get(),
                    "lead": work.lead.get(),
                    "crew": work.crew.get(),
                    "moves": work.moves,
                    "start_ms": work.start.get(),
                    "finish_ms": work.finish.get(),
                })
            })
            .collect();
        json!({
            "total_cost": plan.total_cost.to_string(),
            "assignments": assignments,
            "peak_length": peaks,
            "switching_work": switching,
        })
    }
}

fn use_report(row: &TrackUse) -> Value {
    let a = &row.assignment;
    let purpose = match &a.purpose {
        AssignmentPurpose::Classify => json!({"kind": "classify"}),
        AssignmentPurpose::Assemble => json!({"kind": "assemble"}),
        AssignmentPurpose::Stage { pass } => json!({"kind": "stage", "pass": pass}),
        AssignmentPurpose::Rehandle { moves } => json!({"kind": "rehandle", "moves": moves}),
    };
    let end = |end| match end {
        TrackEnd::A => "a",
        TrackEnd::B => "b",
    };
    json!({
        "block": a.block.get(),
        "track": a.track.get(),
        "lead": a.lead.get(),
        "from_ms": a.from().get(),
        "to_ms": a.to().get(),
        "purpose": purpose,
        "cutoff_ms": a.cutoff().map(Tick::get),
        "enter": end(row.enter),
        "access": end(a.access),
        "work": row.work.map(|w| json!({"start_ms": w.start.get(), "crew": w.crew.get()})),
    })
}

fn allocate(bytes: &[u8]) -> Result<(Value, ExitCode), String> {
    let scenario: Scenario = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let (yard, fixed, jobs) = scenario.inputs()?;
    let limit = scenario.max_search_nodes.unwrap_or(DEFAULT_NODES);
    let result = assign_tracks(&yard, &fixed, &jobs, limit)
        .map_err(|e| format!("yard allocation: {e:?}"))?;
    let (status, plan, exit) = match &result.status {
        AllocationStatus::Optimal(plan) => ("optimal", Some(plan), ExitCode::SUCCESS),
        AllocationStatus::Infeasible => ("infeasible", None, ExitCode::from(3)),
        AllocationStatus::BudgetExhausted { incumbent } => {
            ("budget_exhausted", incumbent.as_ref(), ExitCode::from(4))
        }
    };
    let commitments: Vec<_> = scenario
        .fixed
        .iter()
        .zip(&fixed)
        .map(|(job, row)| {
            let mut value = use_report(row);
            value["job_id"] = json!(job.id.to_string());
            value["job_name"] = json!(job.name);
            value
        })
        .collect();
    Ok((
        json!({
            "schema": "frr.yard-track-allocation/v1",
            "reality": "no-claim",
            "status": status,
            "input_digest": Digest::hash(bytes),
            "cost_unit": scenario.cost_unit,
            "cost_scope": "new jobs over supplied alternatives",
            "search": {
                "checked_nodes": result.searched_nodes,
                "limit": limit,
                "complete": status != "budget_exhausted",
            },
            "allocation": plan.map(|p| scenario.plan_report(p)),
            "fixed_assignments": commitments,
            "last_rejection": result.last_conflict.as_ref().map(|c| json!({
                "job_id": c.job.to_string(),
                "option_id": c.option,
                "finding": format!("{:?}", c.finding),
            })),
        }),
        exit,
    ))
}

pub fn run(args: &[String]) -> ExitCode {
    if matches!(args, [flag] if flag == "--help" || flag == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let [flag, path] = args else {
        eprintln!("{USAGE}");
        return ExitCode::from(crate::EXIT_USAGE);
    };
    if flag != "--scenario" {
        eprintln!("{USAGE}");
        return ExitCode::from(crate::EXIT_USAGE);
    }
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) => {
            eprintln!("assign-yard-tracks: read {path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let (report, status) = match allocate(&bytes) {
        Ok(result) => result,
        Err(e) => {
            eprintln!("assign-yard-tracks: {e}");
            return ExitCode::from(crate::EXIT_USAGE);
        }
    };
    let mut stdout = io::stdout().lock();
    if let Err(e) = serde_json::to_writer_pretty(&mut stdout, &report)
        .map_err(io::Error::other)
        .and_then(|()| writeln!(stdout))
    {
        eprintln!("assign-yard-tracks: write report: {e}");
        return ExitCode::FAILURE;
    }
    status
}
