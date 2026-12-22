//! Bind an authored crew card to this generated corridor and its exact train movements.
use crate::dispatch_crews::input::{CallTerms, CrewRoster};
use frr_core::{
    Digest,
    key::EntityKey,
    service::{AssignmentId, AssignmentRef},
    time::Tick,
};
use frr_kernel::movement::{
    CrewDistrict, CrewMovementPlan, MovementReplay, MovementScript, TrainCrewJob,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Card {
    version: u32,
    #[serde(default)]
    execute_duties: bool,
    west_terminal: u32,
    east_terminal: u32,
    territory: u32,
    jurisdiction: u32,
    roster: CrewRoster,
    actual_roster: Option<CrewRoster>,
    eastbound: CallTerms,
    westbound: CallTerms,
}

pub(super) fn from_bytes(
    bytes: &[u8],
    script: &MovementScript,
    before_work: Option<&BTreeMap<EntityKey, Tick>>,
) -> Result<(CrewMovementPlan, Digest, bool), String> {
    let card: Card = serde_json::from_slice(bytes).map_err(|e| format!("crew card: {e}"))?;
    if card.west_terminal == card.east_terminal {
        return Err("physical crew card requires distinct terminals".into());
    }
    let digest = Digest::hash(bytes);
    let (employees, regimes) = card.roster.facts(digest)?;
    let actual_employees = card
        .actual_roster
        .map(|actual| {
            let (employees, actual_regimes) = actual.facts(digest)?;
            if actual_regimes != regimes {
                return Err("actual crew roster must use the same authored regimes".to_owned());
            }
            Ok(employees)
        })
        .transpose()?;
    let districts = script
        .resources
        .iter()
        .map(|resource| {
            let district = CrewDistrict {
                territory: card.territory,
                jurisdiction: card.jurisdiction,
            };
            (resource.unit, district)
        })
        .collect();
    let [east, west] = script.runs.as_slice() else {
        return Err("physical crew card needs the two corridor trains".into());
    };
    let mut calls = Vec::new();
    let mut terminals = BTreeMap::new();
    for (id, run, terms, origin, destination) in [
        (
            1,
            east,
            &card.eastbound,
            card.west_terminal,
            card.east_terminal,
        ),
        (
            2,
            west,
            &card.westbound,
            card.east_terminal,
            card.west_terminal,
        ),
    ] {
        let first = run.steps.first().ok_or("empty train traversal")?;
        let last = run.steps.last().expect("at least one step");
        for (anchor, terminal) in [(first.from, origin), (last.to, destination)] {
            if terminals
                .insert(anchor, terminal)
                .is_some_and(|previous| previous != terminal)
            {
                return Err("inconsistent terminal pair on generated train routes".into());
            }
        }
        let assignment = AssignmentRef {
            id: AssignmentId::new(id),
            version: card.version,
        };
        let requested = match before_work {
            Some(original) => *original
                .get(&run.train)
                .ok_or("missing original crew departure")?,
            None => first.enter,
        };
        let mut job = terms.job_with_wait(
            assignment,
            origin,
            destination,
            requested,
            first.enter,
            last.clear,
        )?;
        job.operating_carrier = run.railroad;
        calls.push(TrainCrewJob {
            train: run.train,
            job,
        });
    }
    Ok((
        CrewMovementPlan {
            employees,
            actual_employees,
            regimes,
            terminals,
            districts,
            calls,
        },
        digest,
        card.execute_duties,
    ))
}

pub(super) fn report(replay: &MovementReplay, digest: Digest) -> Value {
    let crews = replay
        .crew_coverage()
        .iter()
        .map(|crew| {
            json!({
                "train": format!("{:016x}",crew.train.raw()),
                "assignment": crew.assignment.id.get(),
                "assignment_version": crew.assignment.version,
                "engineer": crew.engineer.serial().to_string(),
                "conductor": crew.conductor.serial().to_string(),
                "operating_carrier": crew.operating_carrier.get(),
                "operate_from_ms": crew.operate_from.get(),
                "operate_until_ms": crew.operate_until.get(),
                "release_ms": crew.release.get(),
                "deadlines": crew.deadlines,
            })
        })
        .collect::<Vec<_>>();
    json!({"card_digest":digest,"coverage":crews})
}
