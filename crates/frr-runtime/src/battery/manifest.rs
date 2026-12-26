#![cfg(test)]
//! Closed, predeclared coverage for BD-0081.3. A misspelling, duplicate,
//! weaker bound or missing category changes the gate's denominator.
use super::*;
use crate::lab::rt3::{Fault, schedules};
use frr_store::memory::CrashPoint;

pub(super) const SCHEDULE: &str = include_str!("../../fixtures/schedule-suite.json");
pub(super) const RESTART: &str = include_str!("../../fixtures/restart-battery.json");
pub(super) const PROTOCOL: [(&str, Fault); 5] = [
    ("duplicate", Fault::Duplicate),
    ("disconnect", Fault::Disconnect),
    ("cancel", Fault::Cancel),
    ("reply_loss", Fault::ReplyLoss),
    ("supervisor_restart", Fault::SupervisorRestart),
];
pub(super) const SLICES: [&str; 3] = ["slice_yield", "reconnect", "crash_after_second_grant"];
pub(super) const MID: [&str; 2] = ["mid_slice", "mid_drain"];
pub(super) const MUTANTS: [&str; 5] = [
    "mut-rt3-early-ack",
    "mut-rt3-stale-head-first",
    "mut-rt3-key-across-principals",
    "mut-rt2-gc-heads-only",
    "mut-rt1-per-slice-cap-reset",
];

fn required(id: &str) -> Value {
    let protocol = PROTOCOL.iter().any(|(p, _)| id == *p);
    let slice = SLICES.contains(&id);
    let publication = CrashPoint::ALL.iter().any(|p| p.as_str() == id);
    let native = publication || MID.contains(&id);
    let cuts = match id {
        "supervisor_restart" => vec![id],
        "crash_after_second_grant" => vec!["second_grant"],
        _ if native => vec![id],
        _ => vec![],
    };
    let classes = if protocol {
        vec!["publish_first", "interrupt_first"]
    } else if slice {
        vec!["observer_first", "query_first"]
    } else {
        vec!["barrier_sigkill_reopen"]
    };
    let mutations = if protocol {
        &MUTANTS[..3]
    } else if publication {
        &MUTANTS[3..4]
    } else {
        &MUTANTS[4..]
    };
    let seeds: &[u64] = if protocol {
        &schedules::SEEDS
    } else if slice {
        &[2, 3]
    } else {
        &[17, 44]
    };
    json!({"id":id,"seeds":seeds,
        "bounds":{"max_schedules_per_seed":if native {1} else {schedules::PER_ROOT},
            "max_steps":if native {1} else {schedules::MAX_STEPS}},
        "trace_classes":classes,"crash_cuts":cuts,"mutations":mutations})
}

pub(super) fn validate(data: &Value, native: bool) -> Result<(), String> {
    let expected = if native {
        let rows: Vec<_> = CrashPoint::ALL
            .into_iter()
            .map(|p| p.as_str())
            .chain(MID)
            .map(required)
            .collect();
        json!({"schema":"frr.ballast.restart-battery/1","repetitions":2,"scenarios":rows})
    } else {
        let rows: Vec<_> = PROTOCOL
            .into_iter()
            .map(|v| v.0)
            .chain(SLICES)
            .map(required)
            .collect();
        json!({"schema":"frr.ballast.schedule-suite/1","slice_cases":crate::sweep::SLICE_CASES,"scenarios":rows})
    };
    for (i, row) in expected["scenarios"].as_array().unwrap().iter().enumerate() {
        for (name, want) in row.as_object().unwrap() {
            if data["scenarios"][i][name] != *want {
                return Err(format!("{} {name} must be {want}", row["id"]));
            }
        }
    }
    if data != &expected {
        return Err("unexpected coverage, fields, repetitions or slice IDs".into());
    }
    Ok(())
}

pub(super) fn load(native: bool) -> Value {
    let src = if native { RESTART } else { SCHEDULE };
    let data: Value = serde_json::from_str(src).unwrap();
    validate(&data, native).unwrap();
    data
}

pub(super) fn seeds(row: &Value) -> impl Iterator<Item = u64> + '_ {
    row["seeds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_u64().unwrap())
}
