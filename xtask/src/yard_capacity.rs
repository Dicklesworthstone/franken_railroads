//! Check the joint use of named yard tracks by dated trains and surviving work.
use frr_core::{
    key::TrackId,
    service::{PlanId, ServiceDate, ServiceRun, ServiceSymbol},
    time::{Tick, TickInterval},
};
use frr_plan::check::capacity::{CapacityFault, CapacityWindow, Occupancy, check_capacity};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    io::{self, Write},
    process::ExitCode,
};

const USAGE: &str = "cargo xtask yard-capacity --scenario <scenario.json>";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scenario {
    tracks: Vec<Track>,
    jobs: Vec<Job>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Track {
    id: u32,
    name: String,
    supply: Vec<Window>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Window {
    from_ms: i64,
    to_ms: i64,
    slots: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Job {
    name: String,
    source: JobSource,
    track: u32,
    from_ms: i64,
    to_ms: i64,
    slots: u32,
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum JobSource {
    Occurrence {
        plan: u32,
        version: u32,
        symbol: u32,
        service_day: i32,
        section: u8,
    },
    Commitment {
        id: u64,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Source {
    Occurrence(ServiceRun),
    Commitment(u64),
}

impl JobSource {
    fn key(&self) -> Source {
        match *self {
            Self::Occurrence {
                plan,
                version,
                symbol,
                service_day,
                section,
            } => Source::Occurrence(ServiceRun {
                plan: PlanId::new(plan),
                version,
                service: ServiceSymbol::new(symbol),
                date: ServiceDate::new(service_day),
                section,
            }),
            Self::Commitment { id } => Source::Commitment(id),
        }
    }
}

fn interval(from_ms: i64, to_ms: i64) -> Result<TickInterval, String> {
    TickInterval::new(Tick::new(from_ms), Tick::new(to_ms))
        .map_err(|_| format!("reversed interval [{from_ms}, {to_ms})"))
}

fn assess(bytes: &[u8]) -> Result<(Value, ExitCode), String> {
    let scenario: Scenario = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let mut tracks = BTreeMap::new();
    let mut supply = Vec::new();
    for track in &scenario.tracks {
        let id = TrackId::new_checked(track.id);
        if track.name.trim().is_empty() || tracks.insert(id, &track.name).is_some() {
            return Err(format!(
                "empty track name or duplicate track id {}",
                track.id
            ));
        }
        for window in &track.supply {
            supply.push(CapacityWindow {
                resource: id,
                capacity: window.slots,
                interval: interval(window.from_ms, window.to_ms)?,
            });
        }
    }
    let mut jobs = BTreeMap::new();
    let mut claims = Vec::with_capacity(scenario.jobs.len());
    for job in &scenario.jobs {
        let id = TrackId::new_checked(job.track);
        if !tracks.contains_key(&id) {
            return Err(format!(
                "job {:?} names unknown track {}",
                job.name, job.track
            ));
        }
        let source = job.source.key();
        if job.name.trim().is_empty()
            || jobs
                .insert(source, job)
                .is_some_and(|prior| prior.name != job.name)
        {
            return Err(format!(
                "source {source:?} needs one consistent, nonempty job name"
            ));
        }
        claims.push(Occupancy {
            resource: id,
            source,
            quantity: job.slots,
            interval: interval(job.from_ms, job.to_ms)?,
        });
    }
    let report = check_capacity(&supply, &claims).map_err(|fault| match fault {
        CapacityFault::MissingCapacity {
            resource,
            interval,
            contributors,
        } => {
            let names: Vec<_> = contributors
                .keys()
                .map(|id| jobs[id].name.as_str())
                .collect();
            format!(
                "missing capacity on track {} over [{}, {}) ms for {}",
                resource.get(),
                interval.start.get(),
                interval.end.get(),
                names.join(", ")
            )
        }
        CapacityFault::OverlappingSupply { resource, interval } => format!(
            "ambiguous supply on track {} over [{}, {}) ms",
            resource.get(),
            interval.start.get(),
            interval.end.get()
        ),
        other => format!("invalid capacity input: {other:?}"),
    })?;
    let peaks: Vec<_> = report.peaks.iter().map(|(track, slots)| {
        json!({"track":track.get(), "name":tracks[track], "required_slots":slots.to_string()})
    }).collect();
    let conflicts: Vec<_> = report
        .conflicts
        .iter()
        .map(|conflict| {
            let contributors: Vec<_> = conflict
                .contributors
                .iter()
                .map(|(id, slots)| {
                    let job = jobs[id];
                    json!({"name":job.name, "source":job.source, "slots":slots.to_string()})
                })
                .collect();
            json!({"track":conflict.resource.get(), "name":tracks[&conflict.resource],
            "from_ms":conflict.interval.start.get(), "to_ms":conflict.interval.end.get(),
            "available_slots":conflict.capacity, "required_slots":conflict.required.to_string(),
            "contributors":contributors})
        })
        .collect();
    let fits = conflicts.is_empty();
    Ok((
        json!({"schema":"frr.yard-capacity/v1", "reality":"no-claim",
        "status": if fits {"fits"} else {"overloaded"}, "peaks":peaks, "conflicts":conflicts}),
        if fits {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(3)
        },
    ))
}

pub fn run(args: &[String]) -> ExitCode {
    if matches!(args,[flag] if flag == "--help" || flag == "-h") {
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
            eprintln!("yard-capacity: read {path}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let (report, status) = match assess(&bytes) {
        Ok(result) => result,
        Err(e) => {
            eprintln!("yard-capacity: {e}");
            return ExitCode::from(crate::EXIT_USAGE);
        }
    };
    let mut stdout = io::stdout().lock();
    if let Err(e) = serde_json::to_writer_pretty(&mut stdout, &report)
        .map_err(io::Error::other)
        .and_then(|_| writeln!(stdout))
    {
        eprintln!("yard-capacity: write report: {e}");
        return ExitCode::FAILURE;
    }
    status
}
