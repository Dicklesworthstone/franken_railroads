use Role::{Conductor, Engineer};
use frr_core::{
    Digest,
    key::{EntityKey, EntityKindRegistry, RailroadId},
    service::{AssignmentId, AssignmentRef},
    time::{Tick, TickInterval},
};
use frr_crew::{
    hos::synthetic::{
        ActivityKind, ActivityRecord, DutyFault, DutyHistory, DutyProposal, HistoryBasis,
        HosRegime, StartKind,
    },
    roster::{
        CallOutcome, Certification, CrewJob, Employee, Role, Roster, RosterError, RosterRefusal,
        TerritoryQualification, eligible,
    },
};

fn t(ms: i64) -> Tick {
    Tick::new(ms)
}
fn span(from: i64, to: i64) -> TickInterval {
    TickInterval::new(t(from), t(to)).unwrap()
}
fn key(id: u64) -> EntityKey {
    let reg = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(reg.kind(8).unwrap(), id).unwrap()
}
fn profile() -> HosRegime {
    HosRegime {
        scenario: Digest::hash(b"synthetic test board"),
        id: 1,
        version: 1,
        minimum_rest_ms: 10,
        max_tour_duty_ms: 100,
        rolling: None,
    }
}
fn worker(id: u64, roles: &[Role]) -> Employee {
    let id = key(id);
    Employee {
        id,
        operating_carriers: vec![RailroadId::new_checked(1)],
        board_rank: id.serial() as u32,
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
            employee: id,
            basis: HistoryBasis::DeclaredRested {
                scenario: profile().scenario,
            },
            from: t(0),
            through: t(0),
            records: vec![],
        },
    }
}
fn job(id: u32, call: i64, report: i64, release: i64) -> CrewJob {
    use ActivityKind::*;
    CrewJob {
        operating_carrier: RailroadId::new_checked(1),
        id: AssignmentRef {
            id: AssignmentId::new(id),
            version: 1,
        },
        origin: 10,
        destination: 20,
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
                    activity: Operating,
                },
                ActivityRecord {
                    from: t(release - 2),
                    to: t(release - 1),
                    activity: Securement,
                },
                ActivityRecord {
                    from: t(release - 1),
                    to: t(release),
                    activity: AdministrativeHandover,
                },
            ],
        },
    }
}
fn named() -> [(Role, EntityKey); 2] {
    [(Engineer, key(1)), (Conductor, key(2))]
}
fn basic() -> Roster {
    Roster::new(vec![worker(1, &[Engineer]), worker(2, &[Conductor])]).unwrap()
}
fn call(outcome: CallOutcome) -> (EntityKey, EntityKey) {
    match outcome {
        CallOutcome::Call {
            engineer,
            conductor,
            ..
        } => (engineer, conductor),
        CallOutcome::Hold { rejections } => {
            panic!("expected a complete crew; refusals {rejections:?}")
        }
    }
}

#[test]
fn dual_qualified_employee_yields_the_first_complete_board_pair_and_one_duty_each() {
    let mut roster = Roster::new(vec![
        worker(3, &[Conductor]),
        worker(1, &[Engineer, Conductor]),
        worker(2, &[Engineer]),
    ])
    .unwrap();
    let work = job(1, 0, 3, 15);
    assert_eq!(
        call(roster.assign(&work, &[profile()]).unwrap()),
        (key(2), key(1))
    );
    for id in [1, 2] {
        let e = roster.employee(key(id)).unwrap();
        assert_eq!((e.terminal, e.history.through), (20, t(15)));
        assert_eq!(e.history.records[0].activity, ActivityKind::Rest);
        assert_eq!(e.history.records[1..], work.duty.suffix);
    }
    assert_eq!(roster.employee(key(3)).unwrap().terminal, 10);
    assert_eq!(
        roster.assign(&work, &[profile()]).unwrap_err(),
        RosterError::AlreadyAssigned(work.id)
    );
}

#[test]
fn named_refusal_is_atomic_and_checks_crew_before_qualifications() {
    let mut engineer = worker(1, &[Engineer]);
    engineer.certificates[0].valid = span(0, 3);
    let mut board = Roster::new(vec![engineer, worker(2, &[Conductor])]).unwrap();
    let work = job(1, 0, 3, 15);
    assert_eq!(
        eligible(
            &board,
            &work,
            &[(Conductor, key(2)), (Conductor, key(1))],
            &[profile()]
        ),
        Err(RosterRefusal::IncompleteCrew { missing: Engineer })
    );
    assert_eq!(
        eligible(
            &board,
            &work,
            &[(Engineer, key(1)), (Conductor, key(1))],
            &[profile()]
        ),
        Err(RosterRefusal::DuplicateRole(key(1)))
    );
    assert_eq!(
        eligible(
            &board,
            &work,
            &[(Engineer, key(1)), (Engineer, key(1)), (Conductor, key(2))],
            &[profile()]
        ),
        Err(RosterRefusal::DuplicateMember(key(1)))
    );
    assert!(matches!(
        board.assign_named(&work, &named(), &[profile()]),
        Err(RosterRefusal::ExpiredCertificate { role: Engineer, .. })
    ));
    assert_eq!(board.employee(key(2)).unwrap().terminal, 10);
    assert!(board.employee(key(2)).unwrap().history.records.is_empty());
    let earlier = job(2, 0, 2, 14);
    assert!(board.assign_named(&earlier, &named(), &[profile()]).is_ok());
}

#[test]
fn each_entered_jurisdiction_and_full_route_qualification_are_required() {
    let mut work = job(1, 0, 3, 15);
    work.jurisdictions.push(2);
    let mut employees = vec![worker(1, &[Engineer]), worker(2, &[Conductor])];
    let absent = Roster::new(employees.clone()).unwrap();
    assert!(matches!(
        eligible(&absent, &work, &named(), &[profile()]),
        Err(RosterRefusal::MissingCertificate {
            jurisdiction: 2,
            ..
        })
    ));
    for e in &mut employees {
        let mut cert = e.certificates[0].clone();
        cert.jurisdiction = 2;
        cert.valid = span(3, 4);
        e.certificates.push(cert);
        e.territories[0].valid = span(3, 15);
    }
    let exact = Roster::new(employees.clone()).unwrap();
    assert!(eligible(&exact, &work, &named(), &[profile()]).is_ok());
    employees[0].territories[0].valid = span(3, 14);
    assert!(
        matches!(eligible(&Roster::new(employees).unwrap(),&work,&named(),&[profile()]),Err(RosterRefusal::Territory{employee,..}) if employee==key(1))
    );
}

#[test]
fn reserve_until_release_then_rest_at_call_and_rejoin_the_destination_board() {
    let mut board = basic();
    let out = job(1, 0, 0, 10);
    board.assign_named(&out, &named(), &[profile()]).unwrap();
    let mut back = job(2, 9, 20, 30);
    back.origin = 20;
    back.destination = 10;
    assert!(
        matches!(eligible(&board,&back,&named(),&[profile()]),Err(RosterRefusal::Reserved{by,..}) if by==out.id)
    );
    back.call_at = t(19);
    assert!(
        matches!(eligible(&board,&back,&named(),&[profile()]),Err(RosterRefusal::Unavailable{until,..}) if until==t(20))
    );
    back.call_at = t(20);
    back.origin = 10;
    assert!(matches!(
        eligible(&board, &back, &named(), &[profile()]),
        Err(RosterRefusal::WrongTerminal {
            at: 20,
            needed: 10,
            ..
        })
    ));
    back.origin = 20;
    board.assign_named(&back, &named(), &[profile()]).unwrap();
    assert_eq!(board.employee(key(1)).unwrap().terminal, 10);
    assert_eq!(board.employee(key(2)).unwrap().history.through, t(30));
}

#[test]
fn lookahead_includes_securement_and_handover_under_every_profile() {
    let board = basic();
    let work = job(1, 0, 0, 12);
    let mut strict = profile();
    strict.id = 2;
    strict.max_tour_duty_ms = 11;
    assert!(eligible(&board, &work, &named(), &[profile()]).is_ok());
    assert!(matches!(
        eligible(&board, &work, &named(), &[profile(), strict]),
        Err(RosterRefusal::HosInRegime {
            regime_id: 2,
            fault: DutyFault::LimitExceeded { .. },
            ..
        })
    ));
}

#[test]
fn gaps_need_authored_rest_and_lead_starts_at_delivery() {
    let mut employees = vec![worker(1, &[Engineer]), worker(2, &[Conductor])];
    employees[0].rest_windows = vec![span(0, 3), span(4, 20)];
    let mut work = job(1, 1, 5, 20);
    work.lead_ms = 5;
    let board = Roster::new(employees.clone()).unwrap();
    assert_eq!(
        eligible(&board, &work, &named(), &[profile()]),
        Err(RosterRefusal::CallLead {
            earliest_report: t(6)
        })
    );
    work.lead_ms = 4;
    assert!(matches!(
        eligible(&board, &work, &named(), &[profile()]),
        Err(RosterRefusal::Hos(DutyFault::HistoryMissing { .. }))
    ));
    employees[0].rest_windows.push(span(3, 4));
    employees[0].mark_off.push(span(20, 30));
    assert!(
        eligible(
            &Roster::new(employees.clone()).unwrap(),
            &work,
            &named(),
            &[profile()]
        )
        .is_ok()
    );
    employees[0].mark_off.push(span(19, 20));
    assert!(
        matches!(eligible(&Roster::new(employees).unwrap(),&work,&named(),&[profile()]),Err(RosterRefusal::Unavailable{until,..}) if until==t(20))
    );
}

#[test]
fn held_job_leaves_single_dual_certified_employee_available_for_later_turn() {
    let mut board = Roster::new(vec![worker(1, &[Engineer, Conductor])]).unwrap();
    let work = job(1, 0, 0, 6);
    let CallOutcome::Hold { rejections } = board.assign(&work, &[profile()]).unwrap() else {
        panic!("one employee cannot crew a train")
    };
    assert!(
        rejections
            .iter()
            .any(|r| r.reason == RosterRefusal::DuplicateRole(key(1)))
    );
    assert!(board.employee(key(1)).unwrap().history.records.is_empty());
    assert_eq!(
        board.assign(&work, &[profile()]).unwrap_err(),
        RosterError::OutOfOrder
    );
}

#[test]
fn fifo_release_turn_follows_waiting_employees_before_returned_duty_pair() {
    let mut board = Roster::new(vec![
        worker(1, &[Engineer]),
        worker(2, &[Conductor]),
        worker(3, &[Engineer]),
        worker(4, &[Conductor]),
    ])
    .unwrap();
    let mut work = job(1, 0, 0, 10);
    work.destination = 10;
    assert_eq!(
        call(board.assign(&work, &[profile()]).unwrap()),
        (key(1), key(2))
    );
    let mut next = job(2, 30, 31, 46);
    next.destination = 10;
    assert_eq!(
        call(board.assign(&next, &[profile()]).unwrap()),
        (key(3), key(4))
    );
    let third = job(3, 60, 60, 70);
    assert_eq!(
        call(board.assign(&third, &[profile()]).unwrap()),
        (key(1), key(2))
    );
}

#[test]
fn firstout_matches_all_distinct_pairs_on_small_boards() {
    let work = job(1, 0, 3, 15);
    // Every worker is engineer-only, conductor-only, or dual-qualified.
    for mask in 0..81 {
        let mut n = mask;
        let employees = (1..=4)
            .map(|id| {
                let roles: &[Role] = match n % 3 {
                    0 => &[Engineer],
                    1 => &[Conductor],
                    _ => &[Engineer, Conductor],
                };
                n /= 3;
                worker(id, roles)
            })
            .collect();
        let mut board = Roster::new(employees).unwrap();
        let mut choices = Vec::new();
        for e in 1..=4 {
            for c in 1..=4 {
                if e != c
                    && eligible(
                        &board,
                        &work,
                        &[(Engineer, key(e)), (Conductor, key(c))],
                        &[profile()],
                    )
                    .is_ok()
                {
                    choices.push(((e.min(c), e.max(c), e), (key(e), key(c))));
                }
            }
        }
        let expected = choices.into_iter().min().map(|(_, pair)| pair);
        let actual = match board.assign(&work, &[profile()]).unwrap() {
            CallOutcome::Call {
                engineer,
                conductor,
                ..
            } => Some((engineer, conductor)),
            CallOutcome::Hold { .. } => None,
        };
        assert_eq!(actual, expected, "board pattern {mask}");
    }
}

#[test]
fn crew_job_wire_preserves_identity_and_all_duty_fields() {
    let job = job(14, 4, 7, 20);
    let mut wire = serde_json::to_value(&job).unwrap();
    assert_eq!(wire["id"], serde_json::json!([14, 1]));
    let round: CrewJob = serde_json::from_value(wire.clone()).unwrap();
    assert_eq!(serde_json::to_value(round).unwrap(), wire);
    for invalid in [
        serde_json::json!([14]),
        serde_json::json!([14, 1, 0]),
        serde_json::json!(14),
        serde_json::json!([-1, 1]),
    ] {
        wire["id"] = invalid;
        assert!(serde_json::from_value::<CrewJob>(wire.clone()).is_err());
    }
}

#[test]
fn invalid_or_duplicate_rules_fail_even_on_an_empty_board() {
    let mut roster = Roster::new(vec![]).unwrap();
    let work = job(1, 0, 3, 15);
    let mut invalid = profile();
    invalid.max_tour_duty_ms = 0;
    assert!(roster.assign(&work, &[invalid]).is_err());
    assert!(roster.assign(&work, &[profile(), profile()]).is_err());
    assert!(matches!(
        roster.assign(&work, &[profile()]),
        Ok(CallOutcome::Hold { .. })
    ));
}

#[test]
fn roster_reports_the_first_breached_profile_inside_the_same_long_work_interval() {
    use frr_crew::hos::synthetic::{Clause, RollingCap};
    let work = job(1, 0, 0, 90);
    let mut tour = profile();
    tour.id = 1;
    tour.max_tour_duty_ms = 12;
    let mut rolling = profile();
    rolling.id = 2;
    rolling.rolling = Some(RollingCap {
        window_ms: 20,
        max_duty_ms: 4,
    });
    let expected = Err(RosterRefusal::HosInRegime {
        regime_id: 2,
        regime_version: 1,
        fault: DutyFault::LimitExceeded {
            clause: Clause::RollingDuty,
            at: t(5),
            used_ms: 5,
            limit_ms: 4,
        },
    });
    let board = basic();
    assert_eq!(
        eligible(&board, &work, &named(), &[tour.clone(), rolling.clone()]),
        expected
    );
    assert_eq!(
        eligible(&board, &work, &named(), &[rolling, tour]),
        expected
    );
}

#[test]
fn firstout_and_named_calls_require_the_actual_operating_carrier() {
    let tenant = RailroadId::new_checked(2);
    let mut staff = vec![
        worker(1, &[Engineer]),
        worker(2, &[Conductor]),
        worker(3, &[Engineer]),
        worker(4, &[Conductor]),
    ];
    for employee in &mut staff[2..] {
        employee.operating_carriers = vec![tenant];
    }
    let mut work = job(1, 0, 3, 15);
    work.operating_carrier = tenant;
    let mut board = Roster::new(staff).unwrap();
    let refusal = board
        .assign_named(&work, &named(), &[profile()])
        .unwrap_err();
    assert_eq!(
        refusal,
        RosterRefusal::OperatingCarrier {
            employee: key(1),
            carrier: tenant
        }
    );
    assert_eq!(refusal.code(), "operating_carrier");
    for id in 1..=4 {
        assert!(
            board.employee(key(id)).unwrap().history.records.is_empty(),
            "a refused named pair changed employee {id}"
        );
    }
    assert_eq!(
        call(board.assign(&work, &[profile()]).unwrap()),
        (key(3), key(4)),
        "earlier-ranked owner-board employees cannot operate the tenant's train"
    );
    assert!(board.employee(key(1)).unwrap().history.records.is_empty());
    assert_eq!(board.employee(key(3)).unwrap().history.through, t(15));

    let mut unauthorized = worker(1, &[Engineer]);
    unauthorized.operating_carriers.clear();
    let board = Roster::new(vec![unauthorized, worker(2, &[Conductor])]).unwrap();
    assert_eq!(
        eligible(&board, &job(1, 0, 3, 15), &named(), &[profile()]),
        Err(RosterRefusal::OperatingCarrier {
            employee: key(1),
            carrier: RailroadId::new_checked(1),
        }),
        "an explicitly empty authorization list is not the legacy default"
    );
    eprintln!(
        "first-out and exact named calls share operator authorization without consuming another carrier's crew"
    );
}

#[test]
fn operator_wire_defaults_preserve_owner_bytes_and_explicit_authorizations() {
    let employee = worker(1, &[Engineer]);
    let original_employee = serde_json::to_value(&employee).unwrap();
    assert!(original_employee.get("operating_carriers").is_none());
    let decoded: Employee = serde_json::from_value(original_employee.clone()).unwrap();
    assert_eq!(decoded.operating_carriers, vec![RailroadId::new_checked(1)]);
    assert_eq!(serde_json::to_value(&decoded).unwrap(), original_employee);
    let original_job = serde_json::to_value(job(1, 0, 3, 15)).unwrap();
    assert!(original_job.get("operating_carrier").is_none());
    let decoded: CrewJob = serde_json::from_value(original_job.clone()).unwrap();
    assert_eq!(decoded.operating_carrier, RailroadId::new_checked(1));
    assert_eq!(serde_json::to_value(decoded).unwrap(), original_job);

    let mut explicit_owner = original_employee.clone();
    explicit_owner["operating_carriers"] = serde_json::json!([1]);
    assert_eq!(
        serde_json::to_value(serde_json::from_value::<Employee>(explicit_owner).unwrap()).unwrap(),
        original_employee,
        "explicit legacy owner authorization has the same canonical wire value"
    );
    let mut multiple = original_employee;
    multiple["operating_carriers"] = serde_json::json!([2, 1, 2]);
    let board = Roster::new(vec![serde_json::from_value(multiple).unwrap()]).unwrap();
    assert_eq!(
        board.employee(key(1)).unwrap().operating_carriers,
        vec![RailroadId::new_checked(1), RailroadId::new_checked(2)]
    );
    let mut tenant_job = original_job;
    tenant_job["operating_carrier"] = serde_json::json!(2);
    let decoded: CrewJob = serde_json::from_value(tenant_job.clone()).unwrap();
    assert_eq!(decoded.operating_carrier, RailroadId::new_checked(2));
    assert_eq!(serde_json::to_value(decoded).unwrap(), tenant_job);
    let mut empty = serde_json::to_value(employee).unwrap();
    empty["operating_carriers"] = serde_json::json!([]);
    let decoded: Employee = serde_json::from_value(empty.clone()).unwrap();
    assert!(decoded.operating_carriers.is_empty());
    assert_eq!(serde_json::to_value(decoded).unwrap(), empty);
    eprintln!(
        "legacy owner JSON is byte-compatible while tenant, shared and empty authorizations remain explicit"
    );
}
