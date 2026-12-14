//! Keep one authored crew board across empty and loaded freight execution.
//! Only completed kernel journals can move employees into the later phase.

use super::*;
use frr_crew::{
    hos::{DutyHistory, HistoryBasis},
    roster::{Employee, Role, Roster},
};
use frr_kernel::movement::CrewDutyJournal;

pub(in crate::run_freight) struct Continuation {
    pub(in crate::run_freight) card: Value,
    pub(in crate::run_freight) released_at: Option<Tick>,
}

/// Validate identities across both phases before filtering declarations. A
/// dormant train retains its call so ordinary binding still validates its terms.
pub(in crate::run_freight) fn partition(
    value: &Value,
    empty: &BTreeSet<EntityKey>,
    loaded: &BTreeSet<EntityKey>,
) -> Result<(Value, Value), String> {
    let card: Card =
        serde_json::from_value(value.clone()).map_err(|e| format!("freight crew card: {e}"))?;
    if !card.execute_duties {
        return Err("empty crew continuity requires execute_duties:true".into());
    }
    if !empty.is_disjoint(loaded) {
        return Err("empty and loaded crew phases share a train identity".into());
    }
    let all: BTreeSet<_> = empty.union(loaded).copied().collect();
    let mut calls = BTreeSet::new();
    for call in &card.calls {
        let train = super::super::physical::key(2, call.train)?;
        if !all.contains(&train) || !calls.insert(train) {
            return Err("freight crew has an unknown or repeated train call".into());
        }
        call.terms.validate()?;
        if let Some(transport) = &call.release_transport
            && (transport.to_terminal == 0 || transport.duration_ms == 0)
        {
            return Err(
                "crew release transport requires a nonzero destination and positive duration_ms"
                    .into(),
            );
        }
    }
    if calls != all {
        return Err("freight crew needs one call for every declared physical train".into());
    }
    automatic::validate(&card.calls, &card.reliefs, &card.relief_candidates)?;
    for relief in card.reliefs.iter().chain(&card.relief_candidates) {
        if !calls.contains(&super::super::physical::key(2, relief.train)?) {
            return Err("crew relief has no declared train call".into());
        }
    }
    let select = |trains: &BTreeSet<EntityKey>| -> Result<Value, String> {
        let mut selected = value.clone();
        for name in ["calls", "reliefs", "relief_candidates"] {
            if let Some(rows) = selected.get_mut(name) {
                rows.as_array_mut()
                    .ok_or("freight crew declarations must be arrays")?
                    .retain(|row| {
                        row["train"]
                            .as_u64()
                            .is_some_and(|id| trains.iter().any(|train| train.serial() == id))
                    });
            }
        }
        Ok(selected)
    };
    Ok((select(empty)?, select(loaded)?))
}

/// Loaded calls themselves must follow the completed empty phase. Checking
/// departure alone would let the rebased board answer a call before it existed.
pub(in crate::run_freight) fn validate_continuation(
    plan: &CrewMovementPlan,
    released_at: Tick,
) -> Result<(), String> {
    if plan.calls.iter().any(|call| call.job.call_at < released_at) {
        return Err("loaded crew call precedes final empty crew release".into());
    }
    Ok(())
}

/// Carry proposal evidence and evaluator evidence separately. Proposal history
/// advances through the issued jobs. Actual history comes from committed duty
/// journals, including securement, handover and any final road transport.
pub(in crate::run_freight) fn continue_after(
    loaded: &Value,
    plan: &CrewMovementPlan,
    replay: &MovementReplay,
) -> Result<Continuation, String> {
    check_source(loaded, plan)?;
    let journals = replay
        .crew_duty_journals()
        .map_err(|e| format!("empty crew duty journals: {e}"))?
        .ok_or("empty crew continuity requires executed duty journals")?;
    let coverage = replay.crew_coverage();
    if coverage.len() != plan.calls.len() || journals.len() != coverage.len() * 2 {
        return Err("empty crew continuation requires every issued duty to complete".into());
    }
    let mut calls: Vec<_> = plan.calls.iter().collect();
    calls.sort_by_key(|call| (call.job.call_at, call.job.id, call.train));
    let mut proposed = Roster::new(plan.employees.clone()).map_err(|e| e.to_string())?;
    let actual_source = plan.actual_employees.as_ref().unwrap_or(&plan.employees);
    Roster::new(actual_source.clone()).map_err(|e| e.to_string())?;
    let mut actual = actual_source.clone();
    let mut returns = BTreeMap::new();
    let mut seen = BTreeSet::new();
    let mut released_at: Option<Tick> = None;
    for call in calls {
        if !seen.insert((call.train, call.job.id)) {
            return Err("empty crew continuation repeats an issued assignment".into());
        }
        let crew = coverage
            .iter()
            .find(|crew| crew.train == call.train && crew.assignment == call.job.id)
            .ok_or("empty crew continuation is missing issued coverage")?;
        if crew.engineer == crew.conductor {
            return Err("empty crew continuation repeats a crew member".into());
        }
        proposed
            .assign_named(
                &call.job,
                &[
                    (Role::Engineer, crew.engineer),
                    (Role::Conductor, crew.conductor),
                ],
                &plan.regimes,
            )
            .map_err(|e| format!("empty crew proposal continuation: {e:?}"))?;
        for id in [crew.engineer, crew.conductor] {
            let mut matches = journals.iter().filter(|journal| {
                journal.train == call.train
                    && journal.assignment == call.job.id
                    && journal.employee == id
            });
            let journal = matches
                .next()
                .ok_or("empty crew continuation has no actual member journal")?;
            if matches.next().is_some() {
                return Err("empty crew continuation repeats an actual member journal".into());
            }
            let release = completed(journal, call)?;
            if crew.release != release {
                return Err("empty crew actual release differs from its issued coverage".into());
            }
            let employee = actual
                .iter_mut()
                .find(|employee| employee.id == id)
                .ok_or("empty crew continuation names an unknown employee")?;
            if journal.report_terminal != employee.terminal
                || !extends(&journal.history, &employee.history)
            {
                return Err(
                    "empty crew journal resets employee location or prior history".into(),
                );
            }
            let mut history = journal.history.clone();
            let records: Vec<_> = journal.closed.iter().map(|row| row.record).collect();
            frr_crew::plan::advance_history(&mut history, &records)
                .map_err(|e| format!("empty crew actual history continuation: {e:?}"))?;
            if history.through != release {
                return Err("empty crew actual history does not end at release".into());
            }
            employee.history = history;
            employee.terminal = journal.release_terminal;
            returns.insert(id, (release, call.job.id));
            released_at = Some(released_at.map_or(release, |prior| prior.max(release)));
        }
    }
    let projected = plan
        .employees
        .iter()
        .map(|employee| {
            proposed
                .employee(employee.id)
                .cloned()
                .ok_or_else(|| "empty crew proposal lost an employee".to_owned())
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut card = loaded.clone();
    let mut actual_card = card
        .get("actual_roster")
        .filter(|value| !value.is_null())
        .unwrap_or(&card["roster"])
        .clone();
    write_roster(&mut card["roster"], &projected, &returns)?;
    write_roster(&mut actual_card, &actual, &returns)?;
    card["actual_roster"] = actual_card;
    Ok(Continuation { card, released_at })
}

fn check_source(value: &Value, plan: &CrewMovementPlan) -> Result<(), String> {
    let card: Card = serde_json::from_value(value.clone())
        .map_err(|e| format!("loaded freight crew card: {e}"))?;
    if !card.execute_duties {
        return Err("empty crew continuity requires execute_duties:true".into());
    }
    let digest = plan
        .regimes
        .first()
        .ok_or("empty crew continuity has no authored duty regime")?
        .scenario;
    let (employees, regimes) = card.roster.facts(digest)?;
    let actual = card
        .actual_roster
        .map(|roster| roster.facts(digest))
        .transpose()?;
    let same = |left: &[Employee], right: &[Employee]| -> Result<bool, String> {
        let encoded = |rows: &[Employee]| serde_json::to_value(rows).map_err(|e| e.to_string());
        Ok(encoded(left)? == encoded(right)?)
    };
    if regimes != plan.regimes || !same(&employees, &plan.employees)? {
        return Err("loaded crew card changes the original proposal roster".into());
    }
    match (&actual, &plan.actual_employees) {
        (None, None) => {}
        (Some((employees, regimes)), Some(expected))
            if *regimes == plan.regimes && same(employees, expected)? => {}
        _ => return Err("loaded crew card changes the original actual roster".into()),
    }
    Ok(())
}

fn completed(journal: &CrewDutyJournal, call: &TrainCrewJob) -> Result<Tick, String> {
    let first = call
        .job
        .duty
        .suffix
        .first()
        .ok_or("empty issued crew duty")?;
    let last = call
        .job
        .duty
        .suffix
        .last()
        .ok_or("empty issued crew duty")?;
    let release = journal
        .released_by
        .ok_or("empty crew continuation requires actual final release")?;
    if journal.open.is_some()
        || journal.reported_by.t != first.from
        || release.t != last.to
        || journal.report_terminal != call.job.origin
        || journal.release_terminal != call.job.destination
        || journal.closed.len() != call.job.duty.suffix.len()
        || journal
            .closed
            .iter()
            .zip(&call.job.duty.suffix)
            .any(|(actual, expected)| {
                actual.record != *expected
                    || actual.opened_by.t != actual.record.from
                    || actual.closed_by.t != actual.record.to
            })
    {
        return Err("empty crew continuation lacks the complete committed issued duty".into());
    }
    Ok(release.t)
}

fn extends(later: &DutyHistory, earlier: &DutyHistory) -> bool {
    later.employee == earlier.employee
        && later.basis == earlier.basis
        && later.from == earlier.from
        && later.through >= earlier.through
        && later.records.starts_with(&earlier.records)
}

/// A fresh Roster treats every member as an initial turn. Flatten the original
/// first-out order (untouched turns, then returns by release/assignment) into
/// ranks before starting the next phase; qualifications and rest remain authored.
fn write_roster(
    value: &mut Value,
    employees: &[Employee],
    returns: &BTreeMap<EntityKey, (Tick, AssignmentRef)>,
) -> Result<(), String> {
    let mut order: Vec<_> = employees.iter().collect();
    order.sort_by_key(|employee| {
        (
            returns.get(&employee.id).copied(),
            employee.board_rank,
            employee.id,
        )
    });
    let ranks = order
        .iter()
        .enumerate()
        .map(|(rank, employee)| {
            u32::try_from(rank)
                .map(|rank| (employee.id, rank))
                .map_err(|_| "crew board exceeds rank range")
        })
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    for row in value["employees"]
        .as_array_mut()
        .ok_or("freight crew roster requires employees")?
    {
        let employee = employees
            .iter()
            .find(|employee| Some(employee.id.serial()) == row["employee"].as_u64())
            .ok_or("crew continuation lost an authored employee")?;
        row["terminal"] = json!(employee.terminal);
        row["board_rank"] = json!(ranks[&employee.id]);
        row["history"] = json!({
            "basis": match employee.history.basis {
                HistoryBasis::Missing => "missing",
                HistoryBasis::Observed => "observed",
                HistoryBasis::DeclaredRested { .. } => "declared_rested",
            },
            "from_ms": employee.history.from.get(),
            "through_ms": employee.history.through.get(),
            "records": employee.history.records,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run_physical::source;
    use frr_core::{key::YardId, quantity::DurationMs};
    use frr_crew::{hos::ActivityRecord, roster::CallOutcome};
    use frr_kernel::movement::ReplayGuards;

    fn fixture() -> Value {
        let fixture: Value = serde_json::from_slice(include_bytes!(
            "../../../../fixtures/shortline/crew-pay-journey.json"
        ))
        .unwrap();
        fixture["physical"]["crew"].clone()
    }

    fn fixed_card() -> Value {
        let mut card = fixture();
        card.as_object_mut().unwrap().remove("wait_for_crew");
        card["calls"].as_array_mut().unwrap().truncate(2);
        for call in card["calls"].as_array_mut().unwrap() {
            call["terms"]["call_before_ms"] = json!(1);
            call["terms"]["lead_ms"] = json!(1);
            call["terms"]["prepare_ms"] = json!(2);
            call["terms"]["securement_ms"] = json!(5);
            call["terms"]["handover_ms"] = json!(1);
        }
        for employee in card["roster"]["employees"].as_array_mut().unwrap() {
            employee["mark_off"] = json!([]);
        }
        card
    }

    fn replay(card: &Value) -> (CrewMovementPlan, MovementReplay) {
        let source = source::meet("shortline-mini/v1", 42).unwrap();
        let yards = [
            YardAnchorBinding {
                yard: YardId::new(1),
                anchor: source.topology.yard,
            },
            YardAnchorBinding {
                yard: YardId::new(2),
                anchor: source.topology.interchange,
            },
        ];
        let binding = super::super::bind_with_reliefs(
            card,
            &source.script,
            &yards,
            &source.requested_departures,
            Digest::hash(b"empty-crew-continuation-unit"),
        )
        .unwrap();
        let replay = MovementReplay::with_crew_duties(
            source.script,
            source.options,
            ReplayGuards {
                crews: Some(binding.plan.clone()),
                ..ReplayGuards::default()
            },
        )
        .unwrap();
        (binding.plan, replay)
    }

    fn facts(card: &Value, actual: bool, digest: Digest) -> Vec<Employee> {
        let card: Card = serde_json::from_value(card.clone()).unwrap();
        if actual {
            card.actual_roster.unwrap().facts(digest).unwrap().0
        } else {
            card.roster.facts(digest).unwrap().0
        }
    }

    #[test]
    fn partition_validates_the_whole_card_before_separating_phases() {
        let key = |id| super::super::super::physical::key(2, id).unwrap();
        let empty = BTreeSet::from([key(1), key(2)]);
        let loaded = BTreeSet::from([key(3), key(4)]);
        let original = fixture();
        let (a, b) = partition(&original, &empty, &loaded).unwrap();
        assert_eq!(a["calls"].as_array().unwrap().len(), 2);
        assert_eq!(b["calls"].as_array().unwrap().len(), 2);
        assert_eq!(a["roster"], original["roster"]);
        assert_eq!(b["roster"], original["roster"]);
        for (name, field, value) in [
            ("unknown", "/calls/3/train", json!(99)),
            ("duplicate", "/calls/3/train", json!(1)),
            ("dormant-terms", "/calls/3/terms/securement_ms", json!(0)),
            ("planned-only", "/execute_duties", json!(false)),
        ] {
            let mut card = original.clone();
            *card.pointer_mut(field).unwrap() = value;
            assert!(partition(&card, &empty, &loaded).is_err(), "{name}");
        }
        let mut collision = original;
        collision["reliefs"] = json!([{
            "train": 1, "after_step": 0, "terminal": 9,
            "incoming_assignment": 3, "terms": collision["calls"][0]["terms"]
        }]);
        assert!(partition(&collision, &empty, &loaded).is_err());
        eprintln!(
            "phase partition retains one original roster and rejects hidden unknown, duplicate, malformed, unexecuted and colliding assignment declarations"
        );
    }

    #[test]
    fn actual_release_carries_history_rest_and_firstout_into_the_next_phase() {
        let card = fixed_card();
        let (plan, mut replay) = replay(&card);
        let released = plan
            .calls
            .iter()
            .map(|call| call.job.duty.suffix.last().unwrap().to)
            .max()
            .unwrap();
        replay
            .run_until(Tick::new(released.get() - 1), u64::MAX)
            .unwrap();
        assert!(continue_after(&card, &plan, &replay).is_err());
        replay.run(u64::MAX).unwrap();
        let next = continue_after(&card, &plan, &replay).unwrap();
        assert_eq!(next.released_at, Some(released));
        let digest = plan.regimes[0].scenario;
        let actual = facts(&next.card, true, digest);
        for journal in replay.crew_duty_journals().unwrap().unwrap() {
            let employee = actual
                .iter()
                .find(|row| row.id == journal.employee)
                .unwrap();
            let mut history = journal.history.clone();
            let work: Vec<_> = journal.closed.iter().map(|row| row.record).collect();
            frr_crew::plan::advance_history(&mut history, &work).unwrap();
            assert_eq!(employee.history, history);
            assert_eq!(employee.terminal, journal.release_terminal);
            let original = plan
                .employees
                .iter()
                .find(|row| row.id == employee.id)
                .unwrap();
            assert_eq!(employee.certificates, original.certificates);
            assert_eq!(employee.territories, original.territories);
            assert_eq!(employee.rest_windows, original.rest_windows);
        }
        let projected = facts(&next.card, false, digest);
        let engineer = projected
            .iter()
            .find(|employee| employee.id.serial() == 101)
            .unwrap();
        let actual_engineer = actual
            .iter()
            .find(|employee| employee.id == engineer.id)
            .unwrap();
        assert_ne!(
            engineer.history.records, actual_engineer.history.records,
            "proposal rest split at call time must not replace the actual journal history"
        );
        let depart = released.checked_add(DurationMs::new(7_200_100)).unwrap();
        let terms: CallTerms =
            serde_json::from_value(card["calls"][0]["terms"].clone()).unwrap();
        let job = terms
            .job(
                AssignmentRef {
                    id: AssignmentId::new(3),
                    version: 1,
                },
                2,
                1,
                depart,
                depart.checked_add(DurationMs::new(100)).unwrap(),
            )
            .unwrap();
        let mut roster = Roster::new(projected.clone()).unwrap();
        match roster.assign(&job, &plan.regimes).unwrap() {
            CallOutcome::Call {
                engineer,
                conductor,
                ..
            } => {
                assert_eq!((engineer.serial(), conductor.serial()), (301, 302));
            }
            CallOutcome::Hold { rejections } => panic!("untouched board held: {rejections:?}"),
        }
        let pair: Vec<_> = projected
            .into_iter()
            .filter(|employee| [101, 102].contains(&employee.id.serial()))
            .collect();
        assert!(matches!(
            Roster::new(pair.clone())
                .unwrap()
                .assign(&job, &plan.regimes)
                .unwrap(),
            CallOutcome::Call { .. }
        ));
        let undocumented = pair
            .into_iter()
            .map(|mut employee| {
                employee.rest_windows.clear();
                employee
            })
            .collect();
        assert!(matches!(
            Roster::new(undocumented)
                .unwrap()
                .assign(&job, &plan.regimes)
                .unwrap(),
            CallOutcome::Hold { .. }
        ));
        let mut loaded_plan = plan.clone();
        loaded_plan.calls[0].job.call_at = Tick::new(released.get() - 1);
        assert!(validate_continuation(&loaded_plan, released).is_err());
        for call in &mut loaded_plan.calls {
            call.job.call_at = released;
        }
        assert!(validate_continuation(&loaded_plan, released).is_ok());
        eprintln!(
            "real kernel releases carry exact duty history and terminals; untouched turns precede returns, rest remains evidenced, and early loaded calls are refused"
        );
    }

    #[test]
    fn evaluator_history_remains_independent_of_the_proposal_roster() {
        let mut card = fixed_card();
        card["actual_roster"] = card["roster"].clone();
        for employee in card["actual_roster"]["employees"].as_array_mut().unwrap() {
            employee["history"] = json!({
                "basis": "observed", "from_ms": -172_800_000, "through_ms": -86_400_000,
                "records": [
                    ActivityRecord {
                        from: Tick::new(-172_800_000), to: Tick::new(-90_000_000),
                        activity: ActivityKind::Rest,
                    },
                    ActivityRecord {
                        from: Tick::new(-90_000_000), to: Tick::new(-86_400_000),
                        activity: ActivityKind::OtherMandatoryService,
                    },
                ],
            });
        }
        let (plan, mut replay) = replay(&card);
        replay.run(u64::MAX).unwrap();
        let next = continue_after(&card, &plan, &replay).unwrap();
        let actual = facts(&next.card, true, plan.regimes[0].scenario);
        let projected = facts(&next.card, false, plan.regimes[0].scenario);
        for employee in &actual {
            assert_eq!(employee.history.basis, HistoryBasis::Observed);
            assert_eq!(
                employee.history.records[1].activity,
                ActivityKind::OtherMandatoryService
            );
            let proposal = projected
                .iter()
                .find(|row| row.id == employee.id)
                .unwrap();
            assert!(matches!(
                proposal.history.basis,
                HistoryBasis::DeclaredRested { .. }
            ));
        }
        let mut changed = card;
        changed["actual_roster"]["employees"][0]["terminal"] = json!(99);
        assert!(continue_after(&changed, &plan, &replay).is_err());
        eprintln!(
            "kernel execution preserves evaluator-only prior work and its observed basis; a later card cannot reset either roster"
        );
    }
}
