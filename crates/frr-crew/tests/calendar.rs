use Role::{Conductor, Engineer};
use frr_core::{
    Digest,
    key::{EntityKey, EntityKindRegistry, RailroadId},
    service::{AssignmentId, AssignmentRef},
    time::{Tick, TickInterval},
};
use frr_crew::{
    calendar::{CalendarError, CrewAssignment, CrewCalendar, SearchBudget},
    hos::synthetic::{
        ActivityKind, ActivityRecord, DutyHistory, DutyProposal, HistoryBasis, HosRegime,
        RollingCap, StartKind,
    },
    roster::{Certification, CrewJob, Employee, Role, RosterRefusal, TerritoryQualification},
};

fn t(ms: i64) -> Tick {
    Tick::new(ms)
}
fn span(from: i64, to: i64) -> TickInterval {
    TickInterval::new(t(from), t(to)).unwrap()
}
fn key(id: u64) -> EntityKey {
    let registry = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(registry.kind(8).unwrap(), id).unwrap()
}
fn profile() -> HosRegime {
    HosRegime {
        scenario: Digest::hash(b"finite crew calendar"),
        id: 1,
        version: 1,
        minimum_rest_ms: 10,
        max_tour_duty_ms: 100,
        rolling: None,
    }
}
fn worker(id: u64, roles: &[Role]) -> Employee {
    Employee {
        id: key(id),
        operating_carriers: vec![RailroadId::new_checked(1)],
        board_rank: id as u32,
        terminal: 10,
        certificates: roles
            .iter()
            .map(|&role| Certification {
                role,
                jurisdiction: 1,
                valid: span(0, 1000),
            })
            .collect(),
        territories: vec![TerritoryQualification {
            territory: 11,
            valid: span(0, 1000),
        }],
        mark_off: vec![],
        rest_windows: vec![span(0, 1000)],
        history: DutyHistory {
            employee: key(id),
            basis: HistoryBasis::DeclaredRested {
                scenario: profile().scenario,
            },
            from: t(0),
            through: t(0),
            records: vec![],
        },
    }
}
fn employees() -> Vec<Employee> {
    vec![worker(1, &[Engineer]), worker(2, &[Conductor])]
}
fn four() -> Vec<Employee> {
    let mut all = employees();
    all.extend([worker(3, &[Engineer]), worker(4, &[Conductor])]);
    all
}
fn job(id: u32, call: i64, report: i64, release: i64, from: u32, to: u32) -> CrewJob {
    CrewJob {
        operating_carrier: RailroadId::new_checked(1),
        id: AssignmentRef {
            id: AssignmentId::new(id),
            version: 1,
        },
        origin: from,
        destination: to,
        territories: vec![11],
        jurisdictions: vec![1],
        call_at: t(call),
        lead_ms: 0,
        duty: DutyProposal {
            start: StartKind::Report,
            suffix: vec![
                ActivityRecord {
                    from: t(report),
                    to: t(release - 2),
                    activity: ActivityKind::Operating,
                },
                ActivityRecord {
                    from: t(release - 2),
                    to: t(release - 1),
                    activity: ActivityKind::Securement,
                },
                ActivityRecord {
                    from: t(release - 1),
                    to: t(release),
                    activity: ActivityKind::AdministrativeHandover,
                },
            ],
        },
    }
}
fn named(job: CrewJob, engineer: u64, conductor: u64) -> CrewAssignment {
    CrewAssignment {
        job,
        engineer: key(engineer),
        conductor: key(conductor),
    }
}
fn pair(assignment: &CrewAssignment) -> (u64, u64) {
    (assignment.engineer.serial(), assignment.conductor.serial())
}
fn saved(calendar: &CrewCalendar) -> serde_json::Value {
    serde_json::Value::Array(
        calendar
            .assignments()
            .iter()
            .map(|a| serde_json::json!({"job": a.job, "pair": pair(a)}))
            .collect(),
    )
}

#[test]
fn preview_tries_alternate_pairs_to_preserve_named_future_calls() {
    let fixed = named(job(10, 50, 55, 70, 10, 20), 1, 2);
    let mut calendar = CrewCalendar::new(four(), vec![profile()], vec![fixed.clone()]).unwrap();
    let before = saved(&calendar);
    let work = job(2, 0, 2, 20, 10, 30);
    let chosen = calendar.preview(&work).unwrap().unwrap();
    assert_eq!(
        pair(&chosen),
        (3, 4),
        "the first pair would strand its future incoming train"
    );
    assert_eq!(saved(&calendar), before, "preview must not reserve a crew");
    assert!(
        matches!(
            calendar.reserve(named(work, 1, 2)),
            Err(CalendarError::Commitment { assignment, .. }) if assignment == fixed.job.id
        ),
        "an explicit reservation cannot strand the future fixed pair"
    );
    assert_eq!(
        saved(&calendar),
        before,
        "failed reservations must be atomic"
    );
    calendar.reserve(chosen).unwrap();
    assert_eq!(calendar.assignments().len(), 2);
    assert_eq!(pair(&calendar.assignments()[1]), (1, 2));
    assert_eq!(
        serde_json::to_value(&calendar.assignments()[1].job).unwrap(),
        serde_json::to_value(&fixed.job).unwrap(),
        "future call times and terms stay fixed"
    );
}

#[test]
fn an_intervening_job_must_return_people_to_the_next_jobs_origin() {
    let future = named(job(3, 40, 45, 55, 10, 20), 1, 2);
    let calendar = CrewCalendar::new(employees(), vec![profile()], vec![future]).unwrap();
    assert!(
        calendar
            .preview(&job(1, 0, 2, 20, 10, 30))
            .unwrap()
            .is_none(),
        "free time alone is not a crew positioning move"
    );
    assert_eq!(
        pair(
            &calendar
                .preview(&job(1, 0, 2, 20, 10, 10))
                .unwrap()
                .unwrap()
        ),
        (1, 2)
    );
}

#[test]
fn returning_crews_need_release_and_rest_at_call_not_just_at_report() {
    let outbound = named(job(1, 0, 0, 10, 10, 20), 1, 2);
    let calendar = CrewCalendar::new(employees(), vec![profile()], vec![outbound]).unwrap();
    for call in [9, 19] {
        assert!(
            calendar
                .preview(&job(2, call, 21, 30, 20, 10))
                .unwrap()
                .is_none(),
            "call at {call} precedes either final release or required rest"
        );
    }
    let mut back = job(2, 20, 21, 30, 20, 10);
    back.lead_ms = 2;
    assert!(
        calendar.preview(&back).unwrap().is_none(),
        "call lead cannot be shortened"
    );
    back.lead_ms = 1;
    assert_eq!(pair(&calendar.preview(&back).unwrap().unwrap()), (1, 2));
    back.origin = 10;
    assert!(
        calendar.preview(&back).unwrap().is_none(),
        "the crew is now at terminal 20"
    );
}

#[test]
fn a_later_fixed_job_keeps_its_rolling_duty_budget() {
    let mut regime = profile();
    regime.rolling = Some(RollingCap {
        window_ms: 100,
        max_duty_ms: 15,
    });
    let future = named(job(2, 60, 60, 70, 10, 20), 1, 2);
    let calendar = CrewCalendar::new(employees(), vec![regime], vec![future]).unwrap();
    assert!(
        calendar
            .preview(&job(1, 0, 0, 10, 10, 10))
            .unwrap()
            .is_none(),
        "both jobs fit individually and minimum rest holds, but combined rolling duty does not"
    );
}

#[test]
fn markoff_qualifications_and_rest_evidence_remain_authoritative() {
    let work = job(1, 20, 25, 35, 10, 20);
    let mut staff = employees();
    staff[0].mark_off = vec![span(10, 20)];
    let calendar = CrewCalendar::new(staff.clone(), vec![profile()], vec![]).unwrap();
    assert!(
        calendar.preview(&work).unwrap().is_some(),
        "mark-off is half-open at the call tick"
    );
    staff[0].mark_off = vec![span(10, 21)];
    assert!(
        CrewCalendar::new(staff.clone(), vec![profile()], vec![])
            .unwrap()
            .preview(&work)
            .unwrap()
            .is_none(),
        "rested employee is still marked off at call"
    );
    staff[0].mark_off.clear();
    staff[0].certificates[0].valid = span(0, 25);
    assert!(
        CrewCalendar::new(staff.clone(), vec![profile()], vec![])
            .unwrap()
            .preview(&work)
            .unwrap()
            .is_none(),
        "certificate must be valid at report"
    );
    staff[0].certificates[0].valid = span(0, 1000);
    staff[0].territories[0].valid = span(0, 34);
    assert!(
        CrewCalendar::new(staff.clone(), vec![profile()], vec![])
            .unwrap()
            .preview(&work)
            .unwrap()
            .is_none(),
        "territory qualification covers final handover"
    );
    staff[0].territories[0].valid = span(0, 1000);
    staff[0].rest_windows = vec![span(0, 19), span(20, 1000)];
    assert!(
        CrewCalendar::new(staff, vec![profile()], vec![])
            .unwrap()
            .preview(&work)
            .unwrap()
            .is_none(),
        "unobserved time cannot become assumed rest"
    );
}

#[test]
fn stale_previews_are_rechecked_atomically_and_assignment_ids_are_unique() {
    let mut calendar = CrewCalendar::new(employees(), vec![profile()], vec![]).unwrap();
    let first = calendar
        .preview(&job(1, 0, 0, 10, 10, 20))
        .unwrap()
        .unwrap();
    let stale = calendar
        .preview(&job(2, 0, 0, 10, 10, 20))
        .unwrap()
        .unwrap();
    calendar.reserve(first.clone()).unwrap();
    let before = saved(&calendar);
    assert!(
        calendar.reserve(stale).is_err(),
        "the other job now owns the same employees"
    );
    assert_eq!(saved(&calendar), before);
    assert_eq!(
        calendar.reserve(first.clone()).unwrap_err(),
        CalendarError::DuplicateAssignment(first.job.id)
    );
    assert!(matches!(
        calendar.preview(&first.job),
        Err(CalendarError::DuplicateAssignment(_))
    ));
}

#[test]
fn fixed_input_permutations_keep_firstout_turns_and_future_commitments() {
    let earlier = named(job(1, 0, 0, 10, 10, 10), 1, 2);
    let later = named(job(3, 60, 60, 70, 10, 30), 3, 4);
    let mut second_regime = profile();
    second_regime.id = 2;
    second_regime.max_tour_duty_ms = 80;
    let mut reversed = four();
    reversed.reverse();
    let first = CrewCalendar::new(
        four(),
        vec![profile(), second_regime.clone()],
        vec![earlier.clone(), later.clone()],
    )
    .unwrap();
    let second = CrewCalendar::new(
        reversed,
        vec![second_regime, profile()],
        vec![later, earlier],
    )
    .unwrap();
    let work = job(2, 30, 30, 40, 10, 30);
    assert_eq!(
        saved(&first),
        saved(&second),
        "fixed jobs have canonical chronological order"
    );
    let a = first.preview(&work).unwrap().unwrap();
    let b = second.preview(&work).unwrap().unwrap();
    assert_eq!(
        pair(&a),
        (1, 2),
        "unused first-out pair must remain for its future call"
    );
    assert_eq!(pair(&a), pair(&b));
    assert_eq!(
        serde_json::to_value(a.job).unwrap(),
        serde_json::to_value(b.job).unwrap()
    );
}

#[test]
fn one_dual_qualified_employee_cannot_fill_two_positions() {
    let staff = vec![worker(1, &[Engineer, Conductor])];
    let work = job(1, 0, 0, 10, 10, 20);
    let mut calendar = CrewCalendar::new(staff.clone(), vec![profile()], vec![]).unwrap();
    assert!(calendar.preview(&work).unwrap().is_none());
    assert!(matches!(calendar.reserve(named(work.clone(), 1, 1)),
        Err(CalendarError::Commitment { refusal, .. })
            if refusal.reason == RosterRefusal::DuplicateRole(key(1))));
    assert!(calendar.assignments().is_empty());
    assert!(CrewCalendar::new(staff, vec![profile()], vec![named(work, 1, 1)]).is_err());
}

#[test]
fn invalid_empty_calendars_and_malformed_jobs_are_errors_not_waits() {
    assert!(matches!(
        CrewCalendar::new(vec![], vec![], vec![]),
        Err(CalendarError::InvalidRegimes)
    ));
    assert!(matches!(
        CrewCalendar::new(vec![], vec![profile(), profile()], vec![]),
        Err(CalendarError::InvalidRegimes)
    ));
    let calendar = CrewCalendar::new(vec![], vec![profile()], vec![]).unwrap();
    let mut invalid = job(1, 0, 0, 10, 10, 20);
    invalid.duty.suffix.clear();
    assert!(matches!(
        calendar.preview(&invalid),
        Err(CalendarError::Roster(_))
    ));
    assert!(
        calendar
            .preview(&job(1, 0, 0, 10, 10, 20))
            .unwrap()
            .is_none()
    );
}

#[test]
fn shared_operator_authorization_keeps_one_history_and_location_per_employee() {
    let owner = RailroadId::new_checked(1);
    let tenant = RailroadId::new_checked(2);
    let mut staff = employees();
    for employee in &mut staff {
        employee.operating_carriers = vec![owner, tenant];
    }
    let first = named(job(1, 0, 0, 10, 10, 10), 1, 2);
    let mut calendar = CrewCalendar::new(staff, vec![profile()], vec![first.clone()]).unwrap();
    let original = saved(&calendar);
    let mut second = job(2, 9, 20, 30, 10, 20);
    second.operating_carrier = tenant;
    assert!(
        calendar.preview(&second).unwrap().is_none(),
        "changing operator cannot release employees still on the first duty"
    );
    assert!(matches!(calendar.reserve(named(second.clone(), 1, 2)),
        Err(CalendarError::Commitment { refusal, .. })
            if matches!(refusal.reason, RosterRefusal::Reserved { by, until, .. }
                if by == first.job.id && until == t(10))));
    assert_eq!(saved(&calendar), original);
    second.call_at = t(19);
    assert!(
        calendar.preview(&second).unwrap().is_none(),
        "the new operator must wait for the same employees' required rest"
    );
    second.call_at = t(20);
    let chosen = calendar.preview(&second).unwrap().unwrap();
    assert_eq!(pair(&chosen), (1, 2));
    calendar.reserve(chosen).unwrap();
    let mut third = job(3, 40, 40, 50, 10, 10);
    assert!(
        calendar.preview(&third).unwrap().is_none(),
        "a return to the owner's board cannot teleport employees from the tenant's destination"
    );
    third.origin = 20;
    let chosen = calendar.preview(&third).unwrap().unwrap();
    assert_eq!(pair(&chosen), (1, 2));
    calendar.reserve(chosen).unwrap();
    assert_eq!(
        calendar
            .assignments()
            .iter()
            .map(|row| row.job.operating_carrier)
            .collect::<Vec<_>>(),
        vec![owner, tenant, owner]
    );
    eprintln!(
        "jointly authorized employees preserve reservation, rest and terminal continuity across three operator changes"
    );
}

#[test]
fn calendar_cannot_reserve_or_restore_a_foreign_operator_pair() {
    let mut work = job(1, 0, 3, 15, 10, 20);
    work.operating_carrier = RailroadId::new_checked(2);
    let mut calendar = CrewCalendar::new(employees(), vec![profile()], vec![]).unwrap();
    assert!(calendar.preview(&work).unwrap().is_none());
    assert!(matches!(calendar.reserve(named(work.clone(), 1, 2)),
    Err(CalendarError::Commitment { refusal, .. })
        if refusal.reason == (RosterRefusal::OperatingCarrier {
            employee: key(1), carrier: RailroadId::new_checked(2),
        })));
    assert!(calendar.assignments().is_empty());
    assert!(
        matches!(CrewCalendar::new(employees(), vec![profile()], vec![named(work, 1, 2)]),
        Err(CalendarError::Commitment { refusal, .. })
            if matches!(refusal.reason, RosterRefusal::OperatingCarrier { .. }))
    );
    eprintln!(
        "first-out preview, explicit reservation and fixed-calendar restore share the same carrier predicate"
    );
}

#[test]
fn batch_backtracks_complete_pairs_in_global_call_order() {
    let mut all = four();
    for employee in &mut all[..2] {
        employee.territories.push(TerritoryQualification {
            territory: 12,
            valid: span(0, 1000),
        });
    }
    let mut calendar = CrewCalendar::new(all, vec![profile()], vec![]).unwrap();
    let early = job(1, 0, 2, 20, 10, 10);
    let mut later = job(2, 10, 15, 30, 10, 20);
    later.territories = vec![12];
    let before = saved(&calendar);
    let selected = calendar
        .preview_batch(&[later.clone(), early.clone()], 1000)
        .unwrap()
        .unwrap();
    assert_eq!(selected.len(), 2);
    assert_eq!(selected[0].job.id, early.id);
    assert_eq!(pair(&selected[0]), (3, 4));
    assert_eq!(selected[1].job.id, later.id);
    assert_eq!(pair(&selected[1]), (1, 2));
    assert_eq!(saved(&calendar), before, "batch preview made a reservation");
    let ordered = calendar
        .preview_batch(&[early, later], 1000)
        .unwrap()
        .unwrap();
    assert_eq!(
        selected.iter().map(pair).collect::<Vec<_>>(),
        ordered.iter().map(pair).collect::<Vec<_>>(),
        "input order changed the chronological first feasible complete batch"
    );
    calendar.reserve_batch(selected).unwrap();
    assert_eq!(calendar.assignments().len(), 2);
    eprintln!(
        "early first-out pair is needed by an overlapping qualified job; batch backtracks to the first complete calendar without mutating preview state"
    );
}

#[test]
fn batch_can_return_employees_before_an_existing_future_call() {
    let future = named(job(3, 60, 65, 80, 10, 30), 1, 2);
    let mut calendar =
        CrewCalendar::new(employees(), vec![profile()], vec![future.clone()]).unwrap();
    let outbound = job(1, 0, 2, 15, 10, 20);
    let returning = job(2, 25, 30, 40, 20, 10);
    assert!(
        calendar.preview(&outbound).unwrap().is_none(),
        "the outbound alone strands the existing call"
    );
    let selected = calendar
        .preview_batch(&[returning, outbound], 100)
        .unwrap()
        .unwrap();
    assert!(selected.iter().all(|assignment| pair(assignment) == (1, 2)));
    calendar.reserve_batch(selected).unwrap();
    let committed = calendar.assignments().last().unwrap();
    assert_eq!(pair(committed), pair(&future));
    assert_eq!(
        serde_json::to_value(&committed.job).unwrap(),
        serde_json::to_value(&future.job).unwrap()
    );
    eprintln!(
        "the full inserted outbound-return cycle restores the existing future crew at its promised terminal after required rest"
    );
}

#[test]
fn batch_reservation_is_atomic_for_duplicate_and_stale_choices() {
    let mut calendar = CrewCalendar::new(four(), vec![profile()], vec![]).unwrap();
    let proposed = [job(1, 0, 2, 20, 10, 10), job(2, 10, 15, 30, 10, 20)];
    let selected = calendar.preview_batch(&proposed, 1000).unwrap().unwrap();
    let before = saved(&calendar);
    assert!(matches!(
        calendar.reserve_batch(vec![selected[0].clone(), selected[0].clone()]),
        Err(CalendarError::DuplicateAssignment(_))
    ));
    assert_eq!(saved(&calendar), before);
    let intervening = named(job(9, 0, 1, 25, 10, 30), 1, 2);
    calendar.reserve(intervening).unwrap();
    let committed = saved(&calendar);
    assert!(calendar.reserve_batch(selected).is_err());
    assert_eq!(
        saved(&calendar),
        committed,
        "a stale batch partially reserved the other crew"
    );
    assert!(
        calendar
            .assignments()
            .iter()
            .all(|a| a.job.id.id.get() == 9)
    );
    eprintln!(
        "duplicate and stale batch reservation failures preserve the exact existing calendar without partial employee commitments"
    );
}

#[test]
fn batch_exhaustion_and_invalid_later_jobs_are_not_infeasibility() {
    let calendar = CrewCalendar::new(four(), vec![profile()], vec![]).unwrap();
    let work = job(1, 0, 2, 20, 10, 20);
    assert_eq!(
        calendar
            .preview_batch(std::slice::from_ref(&work), 0)
            .unwrap_err(),
        CalendarError::SearchExhausted { pair_checks: 0 }
    );
    let chosen = calendar
        .preview_batch(std::slice::from_ref(&work), 1)
        .unwrap()
        .unwrap();
    assert_eq!(pair(&chosen[0]), (1, 2));
    let impossible = job(2, 0, 2, 20, 99, 20);
    let mut malformed = job(3, 25, 30, 40, 10, 20);
    malformed.duty.suffix.clear();
    assert!(matches!(
        calendar.preview_batch(&[impossible.clone(), malformed], 100),
        Err(CalendarError::Roster(_))
    ));
    assert!(matches!(
        calendar.preview_batch(&[impossible.clone(), impossible.clone()], 100),
        Err(CalendarError::DuplicateAssignment(_))
    ));
    assert!(
        calendar
            .preview_batch(&[impossible], 100)
            .unwrap()
            .is_none()
    );
    let oversized = vec![work; frr_crew::calendar::MAX_BATCH_JOBS + 1];
    assert!(matches!(
        calendar.preview_batch(&oversized, 100),
        Err(CalendarError::BatchSize { .. })
    ));
    assert!(calendar.assignments().is_empty());
    eprintln!(
        "bounded search exhaustion stays distinct from an exhaustive no-pair result, and early infeasibility cannot hide a malformed later request"
    );
}

#[test]
fn shared_budget_counts_infeasible_and_successful_candidate_previews() {
    let calendar = CrewCalendar::new(employees(), vec![profile()], vec![]).unwrap();
    let before = saved(&calendar);
    let mut budget = SearchBudget::new(4);
    assert_eq!((budget.checked(), budget.remaining()), (0, 4));

    // Both orientations of the only two employees fail at the wrong terminal.
    let impossible = job(1, 0, 2, 20, 99, 20);
    assert!(
        calendar
            .preview_batch_with_budget(&[impossible], &mut budget)
            .unwrap()
            .is_none()
    );
    assert_eq!((budget.checked(), budget.remaining()), (2, 2));
    let possible = job(2, 0, 2, 20, 10, 20);
    for expected_checked in [3, 4] {
        let selected = calendar
            .preview_batch_with_budget(std::slice::from_ref(&possible), &mut budget)
            .unwrap()
            .unwrap();
        assert_eq!(pair(&selected[0]), (1, 2));
        assert_eq!(budget.checked(), expected_checked);
        assert_eq!(budget.remaining(), 4 - expected_checked);
        assert_eq!(saved(&calendar), before, "a preview reserved employees");
    }
    assert_eq!(
        calendar
            .preview_batch_with_budget(std::slice::from_ref(&possible), &mut budget)
            .unwrap_err(),
        CalendarError::SearchExhausted { pair_checks: 4 },
        "a feasible next candidate must refuse exhaustion, not report no crew"
    );
    assert_eq!((budget.checked(), budget.remaining()), (4, 0));
    assert_eq!(saved(&calendar), before);
    eprintln!(
        "failed and successful candidate previews share exactly four pair checks; exhaustion preserves the calendar and cannot become infeasibility"
    );
}

#[test]
fn shared_budget_charges_failed_branches_before_backtracking() {
    let calendar = CrewCalendar::new(employees(), vec![profile()], vec![]).unwrap();
    let before = saved(&calendar);
    let jobs = [job(1, 0, 2, 20, 10, 10), job(2, 10, 15, 30, 10, 20)];
    // The first complete pair covers the first job, but both orientations fail
    // the overlapping second job. Reversing the first pair is the fourth check.
    let mut short = SearchBudget::new(3);
    assert_eq!(
        calendar
            .preview_batch_with_budget(&jobs, &mut short)
            .unwrap_err(),
        CalendarError::SearchExhausted { pair_checks: 3 }
    );
    assert_eq!((short.checked(), short.remaining()), (3, 0));
    assert_eq!(
        saved(&calendar),
        before,
        "failed branch leaked a reservation"
    );

    let mut complete = SearchBudget::new(4);
    assert!(
        calendar
            .preview_batch_with_budget(&jobs, &mut complete)
            .unwrap()
            .is_none()
    );
    assert_eq!((complete.checked(), complete.remaining()), (4, 0));
    assert_eq!(saved(&calendar), before);
    eprintln!(
        "three checks leave the branch search unfinished; the fourth proves the overlapping batch has no complete pair assignment"
    );
}

#[test]
fn shared_budget_does_not_charge_fixed_calls_or_empty_batches() {
    let earlier = named(job(1, 0, 0, 10, 10, 10), 1, 2);
    let later = named(job(3, 60, 65, 80, 10, 30), 1, 2);
    let calendar = CrewCalendar::new(employees(), vec![profile()], vec![later, earlier]).unwrap();
    let before = saved(&calendar);
    let inserted = job(2, 30, 30, 40, 10, 10);
    let mut budget = SearchBudget::new(1);
    let selected = calendar
        .preview_batch_with_budget(std::slice::from_ref(&inserted), &mut budget)
        .unwrap()
        .unwrap();
    assert_eq!(selected.len(), 1);
    assert_eq!(selected[0].job.id, inserted.id);
    assert_eq!(pair(&selected[0]), (1, 2));
    assert_eq!((budget.checked(), budget.remaining()), (1, 0));
    assert!(
        calendar
            .preview_batch_with_budget(&[], &mut budget)
            .unwrap()
            .unwrap()
            .is_empty()
    );
    assert_eq!((budget.checked(), budget.remaining()), (1, 0));

    let mut zero = SearchBudget::new(0);
    assert!(
        calendar
            .preview_batch_with_budget(&[], &mut zero)
            .unwrap()
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        calendar
            .preview_batch_with_budget(std::slice::from_ref(&inserted), &mut zero)
            .unwrap_err(),
        CalendarError::SearchExhausted { pair_checks: 0 }
    );
    assert_eq!((zero.checked(), zero.remaining()), (0, 0));
    assert_eq!(saved(&calendar), before);
    eprintln!(
        "existing calls replay unchanged around one charged choice; empty batches need no choice budget, while a zero-budget nonempty search refuses"
    );
}
