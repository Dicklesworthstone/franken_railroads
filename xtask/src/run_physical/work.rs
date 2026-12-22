//! Connect the generated meet to the journey's existing protection calendar.
//! Planned windows and holds are separate from the committed work cursor.
use crate::run_freight::{maintenance_report, protect_replay};
use frr_core::{
    Digest,
    key::{EntityKey, EventKey},
    time::Tick,
};
use frr_kernel::movement::{
    CrewMovementPlan, MovementReplay, MovementScript, PossessionStage, ScheduledPossession,
    TrackResource,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub(crate) struct Program {
    pub tracker: Tracker,
    pub(super) requested: BTreeMap<EntityKey, Tick>,
    resources: Vec<TrackResource>,
}

pub(super) fn bind(
    bytes: &[u8],
    script: &mut MovementScript,
    trains: &mut [Value],
) -> Result<(Vec<ScheduledPossession>, Program), String> {
    let original = script
        .runs
        .iter()
        .map(|run| {
            let first = run.steps.first().ok_or("missing original route")?;
            let last = run.steps.last().ok_or("missing original terminal")?;
            Ok((run.train, (first.enter, last.exit, last.clear)))
        })
        .collect::<Result<BTreeMap<_, _>, String>>()?;
    let plans = protect_replay(bytes, script)?;
    let mut requested = BTreeMap::new();
    let mut schedule = Vec::new();
    for (run, row) in script.runs.iter().zip(trains) {
        let &(entry, exit, clear) = original
            .get(&run.train)
            .ok_or("maintenance changed train identity")?;
        let first = run.steps.first().ok_or("missing protected route")?;
        let last = run.steps.last().ok_or("missing protected terminal")?;
        let hold = u64::try_from(i128::from(first.enter.get()) - i128::from(entry.get()))
            .map_err(|_| "maintenance moved a train before its scheduled entry")?;
        requested.insert(run.train, entry);
        row["planned_head_arrival_ms"] = json!(last.exit);
        row["planned_tail_clear_ms"] = json!(last.clear);
        schedule.push(json!({
            "train": format!("{:016x}",run.train.raw()),
            "original": { "entry_ms":entry, "head_arrival_ms":exit, "tail_clear_ms":clear },
            "hold_ms": hold,
            "entry_ms": first.enter, "head_arrival_ms": last.exit, "tail_clear_ms": last.clear,
        }));
    }
    let plan = json!({
        "card_digest": Digest::hash(bytes), "programs": plans.len(),
        "priority":"original_entry_then_train", "trains": schedule,
    });
    Ok((
        plans,
        Program {
            requested,
            resources: script.resources.clone(),
            tracker: Tracker {
                plan,
                ..Default::default()
            },
        },
    ))
}

impl Program {
    pub(super) fn record_calls(&mut self, crews: &CrewMovementPlan) -> Result<(), String> {
        let mut calls = Vec::new();
        for call in &crews.calls {
            let report = call
                .job
                .duty
                .suffix
                .first()
                .ok_or("missing work call duty")?
                .from;
            calls.push(json!({
                "train":format!("{:016x}", call.train.raw()), "called_ms":call.job.call_at,
                "report_ms":report,
            }));
        }
        self.tracker.plan["crew_calls"] = json!(calls);
        Ok(())
    }

    pub(super) fn report(mut self, replay: &MovementReplay) -> Value {
        let mut report = maintenance_report(&self.resources, replay);
        report["summary"] = self.tracker.snapshot(replay);
        let mut departures = BTreeMap::new();
        for car in replay.departures() {
            departures.entry(car.train).or_insert(car.committed_by);
        }
        report["departures"] = json!(
            departures
                .into_iter()
                .map(|(train, key)| json!({
                    "train":format!("{:016x}",train.raw()), "committed_by": key,
                }))
                .collect::<Vec<_>>()
        );
        report
    }
}

/// The only retained schedule is for the two trains. Every factual counter
/// advances on the kernel event, even for a pause within a single tick.
#[derive(Default)]
pub(crate) struct Tracker {
    plan: Value,
    seen: usize,
    grants: usize,
    starts: usize,
    finishes: usize,
    overruns: usize,
    releases: usize,
    last: Option<EventKey>,
}

impl Tracker {
    pub(crate) fn snapshot(&mut self, replay: &MovementReplay) -> Value {
        for event in replay.possession_events_since(self.seen) {
            match event.stage {
                PossessionStage::Proposed => (),
                PossessionStage::Granted => self.grants += 1,
                PossessionStage::WorkStarted => self.starts += 1,
                PossessionStage::WorkCompleted => self.finishes += 1,
                PossessionStage::Overrun => self.overruns += 1,
                PossessionStage::Released => self.releases += 1,
            }
            self.seen += 1;
            self.last = Some(event.committed_by);
        }
        json!({
            "plan":self.plan, "event_count":self.seen, "last_commit":self.last,
            "granted":self.grants, "active":self.grants - self.releases, "started":self.starts,
            "finished_work":self.finishes, "overruns":self.overruns, "released":self.releases,
        })
    }
}
