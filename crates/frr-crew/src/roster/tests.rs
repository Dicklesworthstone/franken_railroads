#![cfg(test)]
use super::call::*;
use crate::{
    hos::*,
    plan::{DutyDeadlines, StartDecision},
};
use frr_core::time::TickInterval;
mod fixture;
mod scan;
use QualificationGap as Gap;
use RosterRefusal as Refusal;
use fixture::*;

fn gap(employee: EmployeeRef, kind: CertKind, gap: Gap) -> Refusal {
    Refusal::Unqualified {
        employee,
        kind,
        gap,
    }
}

#[test]
fn s6_twelve_months() {
    let mut f = dated(2028, 7, 1);
    let last = t(-366 * DAY);
    f.q.last[0].at = last;
    let refusal = f.check().unwrap_err();
    eprintln!(
        "The anniversary includes 29 February. Last {last:?}, report 2028-07-01, {refusal:?}"
    );
    assert_eq!(
        refusal,
        gap(
            person(1),
            CertKind::CaLocomotiveEngineer,
            Gap::NotExercised { last }
        )
    );
    f.q.last[0].at = t(last.get() + 1);
    assert!(
        f.check().is_ok(),
        "one millisecond short of the local anniversary"
    );
}
#[test]
fn s6_one_day_less() {
    let f = dated(2028, 7, 1);
    assert_eq!(f.q.last[0].at, t(-365 * DAY));
    let answer = f.check().unwrap();
    eprintln!("2027-07-02 to 2028-07-01 is one day short of 12 months: {answer:?}");
    assert_eq!(answer.per_employee.len(), 2);
    assert!(
        answer
            .per_employee
            .iter()
            .all(|d| d.start == StartDecision::Permitted)
    );
}
#[test]
fn publication_day_switch_mutant_fails() {
    for (year, month, day) in [(2026, 7, 1), (2028, 6, 30), (2028, 7, 1)] {
        let mut f = dated(year, month, day);
        f.q.certs[0].1.carried_forward = false;
        f.q.last.clear();
        let verdict = f.check();
        eprintln!("No carry-forward or exercise witness on {year}-{month}-{day}: {verdict:?}");
        if (year, month, day) == (2028, 7, 1) {
            assert_eq!(
                verdict,
                Err(gap(person(1), CertKind::CaLocomotiveEngineer, Gap::Missing))
            );
        } else {
            verdict.unwrap();
        }
    }
}
#[test]
fn blanket_invalidation_mutant_fails() {
    let mut f = dated(2028, 7, 1);
    assert!(f.q.certs[0].1.carried_forward);
    let deadlines = f
        .check()
        .expect("an unexpired carried certificate survives the switch");
    eprintln!("Former instrument remains admitted with exercise witness: {deadlines:?}");
    f.q.certs[0].1.carried_forward = false;
    assert!(matches!(
        f.check(),
        Err(Refusal::Unqualified {
            gap: Gap::Missing,
            ..
        })
    ));
}
#[test]
fn third_anniversary_and_operative_version() {
    let mut f = dated(2029, 6, 15);
    eprintln!("2026-06-15 issue reaches the third anniversary before the authored expiry");
    assert!(matches!(
        f.check(),
        Err(Refusal::Unqualified {
            gap: Gap::Expired,
            ..
        })
    ));
    assert!(dated(2029, 6, 14).check().is_ok());
    for (_, c) in &mut f.q.certs {
        c.instrument = law(141);
        c.issued = t(-DAY);
        c.valid.0 = c.issued;
        c.carried_forward = false;
    }
    assert!(f.check().is_ok());
    f.q.certs[0].1.instrument = law(999);
    assert!(matches!(
        f.check(),
        Err(Refusal::Unqualified {
            gap: Gap::Missing,
            ..
        })
    ));
    f.q.certs[0].1.instrument = law(141);
    f.q.certs[0].1.valid.1 = t(0);
    assert!(matches!(
        f.check(),
        Err(Refusal::Unqualified {
            gap: Gap::Expired,
            ..
        })
    ));
}

#[test]
fn incomplete_crew() {
    let mut f = case();
    f.job().roles[0].1 = CraftSet::CONDUCTOR;
    eprintln!("Two assigned conductors give zero engineer credit");
    assert_eq!(
        f.check(),
        Err(Refusal::IncompleteCrew {
            missing: CraftSet::ENGINEER
        })
    );
}
#[test]
fn duplicate_role() {
    let mut f = case();
    f.job().roles.push((person(1), CraftSet::CONDUCTOR));
    eprintln!("A second binding and a combined mask both count as two roles");
    assert_eq!(f.check(), Err(Refusal::DuplicateRole(person(1))));
    f.job().roles.pop();
    f.job().roles[0].1 = CraftSet(3);
    assert_eq!(f.check(), Err(Refusal::DuplicateRole(person(1))));
}
#[test]
fn duplicate_member() {
    let mut f = case();
    f.call.employees[1] = person(1);
    eprintln!("Repeated employee cannot increase the size of the consist");
    assert_eq!(f.check(), Err(Refusal::DuplicateMember(person(1))));
}
#[test]
fn dated_size_exception() {
    let mut f = case();
    f.job().size.min = 3;
    let mut exc = SizeException {
        row: law(8),
        valid: interval(-H, 0),
        min: 2,
        required: CraftSet(3),
    };
    f.job().size.exceptions.push(exc);
    assert_eq!(
        f.check(),
        Err(Refusal::IncompleteCrew {
            missing: CraftSet(0)
        })
    );
    exc.valid = interval(0, H);
    f.job().size.exceptions.push(exc);
    eprintln!("Only the size row beginning at report applies");
    assert!(f.check().is_ok());
    f.job().size.exceptions.push(exc);
    assert!(matches!(f.check(), Err(Refusal::IncompleteCrew { .. })));
}
#[test]
fn check_order() {
    let mut f = case();
    f.call.employees.pop();
    f.q.certs.clear();
    assert_eq!(
        f.check(),
        Err(Refusal::IncompleteCrew {
            missing: CraftSet::CONDUCTOR
        })
    );
    let mut f = case();
    let second = f.q.certs.pop().unwrap();
    f.q.last[0].at = t(-366 * DAY);
    f.q.territory.clear();
    f.job().mark_off.push((person(2), interval(0, 5 * H)));
    f.job().rule.lead = lead(2 * H);
    f.regimes[0].clauses[0] = clause(CA_LIMIT, HosRule::MaxConsecutiveOnDuty { limit: t(6 * H) });
    eprintln!(
        "Later member certificate precedes exercise, then territory, mark-off, lead, projection"
    );
    assert_eq!(
        f.check(),
        Err(gap(person(2), CertKind::CaConductor, Gap::Missing))
    );
    f.q.certs.push(second);
    assert!(matches!(
        f.check(),
        Err(Refusal::Unqualified {
            gap: Gap::NotExercised { .. },
            ..
        })
    ));
    f.q.last[0].at = t(-DAY);
    assert!(matches!(
        f.check(),
        Err(Refusal::Unqualified {
            gap: Gap::Territory(_),
            ..
        })
    ));
    f.q.territory = case().q.territory;
    assert_eq!(
        f.check(),
        Err(Refusal::Unavailable {
            employee: person(2),
            until: Some(t(5 * H))
        })
    );
    f.job().mark_off.clear();
    assert_eq!(
        f.check(),
        Err(Refusal::Unavailable {
            employee: person(1),
            until: Some(t(H))
        })
    );
    f.job().rule.lead = lead(H);
    assert!(matches!(f.check(), Err(Refusal::Hos(_))));
}
#[test]
fn territory_expired() {
    let mut f = case();
    f.q.territory[1].2 = t(0);
    eprintln!("Expiry at report on segment two and expiry before final release both refuse");
    for expiry in [t(0), t(8 * H - 1)] {
        f.q.territory[1].2 = expiry;
        assert_eq!(
            f.check(),
            Err(gap(
                person(1),
                CertKind::CaLocomotiveEngineer,
                Gap::Territory(seg(2))
            ))
        );
    }
    f.q.territory[1].2 = t(8 * H);
    assert!(f.check().is_ok());
}
#[test]
fn reserved_by_other_action() {
    let mut f = case();
    let by = ActionId(11);
    let e = person(2);
    f.job().reserved.push((e, interval(8 * H - 1, 10 * H), by));
    eprintln!("One millisecond of overlap retains competing action {by:?}");
    assert_eq!(f.check(), Err(Refusal::Reserved { employee: e, by }));
    f.job().reserved[0].1 = interval(8 * H, 10 * H);
    f.job().mark_off.push((e, interval(-2 * H, -H)));
    assert!(f.check().is_ok());
}
#[test]
fn rest_not_complete() {
    let mut f = case();
    f.view.reported[0].from = t(-3 * H);
    let expected = Err(Refusal::Unavailable {
        employee: person(1),
        until: Some(t(7 * H)),
    });
    eprintln!("After three hours, both agreement and prior-day checks need seven more");
    assert_eq!(f.check(), expected);
    f.job().rule.rest_option = None;
    let min = ClauseId(3);
    f.regimes[0].clauses.push(clause(
        min,
        HosRule::MinOffDutyInPrior24h { min: t(10 * H) },
    ));
    for p in [person(1), person(2)] {
        let start = f
            .view
            .reported
            .iter()
            .find(|r| r.employee == p)
            .unwrap()
            .from;
        let history = DutyHistory::evidenced(
            CrewPlanRef(f.job().calendar.local.digest()),
            start,
            vec![(CA_LIMIT, t(0)), (min, t(0))],
        )
        .unwrap();
        f.job().history.push((p, history));
    }
    assert_eq!(f.check(), expected);
}

#[test]
fn hos_through_final_release() {
    let mut f = case();
    f.crossing();
    f.regimes[1].clauses[0] = clause(CA_LIMIT, HosRule::MaxConsecutiveOnDuty { limit: t(16 * H) });
    let last = f.job().proposed.last_mut().unwrap();
    last.to = t(11 * H);
    last.release = None;
    let tail = ActivityRecord {
        activity: ActivityKind::Securement {
            train: at(0).target,
        },
        from: t(11 * H),
        to: t(13 * H),
        release: Some(ReleaseKind::Final),
        ..*last
    };
    f.job().proposed.push(tail);
    let Err(Refusal::Hos(h)) = f.check() else {
        panic!("US-A2 must catch securement after 11h operating")
    };
    eprintln!("Binding deadline for second employee through securement: {h:?}");
    assert_eq!(h.binding.clause, US_A2);
    assert_eq!(h.binding.at, t(12 * H));
    assert_eq!(h.binding.rows, [law(102)]);
    assert!(h.binding.witness.contains(&at(0)));
    assert_eq!(h.as_of, f.view.as_of);
    assert!(h.repairs.is_empty());
    f.job().proposed.last_mut().unwrap().to = t(12 * H);
    let d = f.check().unwrap();
    assert_eq!(d.per_employee[1].operating.as_ref().unwrap().at, t(11 * H));
}
#[test]
fn crossing_run_needs_ca_cert() {
    let mut f = case();
    f.crossing();
    f.q.certs.remove(0);
    eprintln!("US engineer certificate alone has no implied Canadian recognition");
    assert_eq!(
        f.check(),
        Err(gap(
            person(1),
            CertKind::CaLocomotiveEngineer,
            Gap::Jurisdiction(Jurisdiction::Ca)
        ))
    );
    let row = Recognition {
        row: law(21),
        valid: interval(0, 10 * H),
        from: Jurisdiction::Us,
        kind: CertKind::Engineer49Cfr240,
        instrument: law(240),
        as_kind: CertKind::CaLocomotiveEngineer,
        in_jurisdiction: Jurisdiction::Ca,
    };
    f.job().recognition.push(row);
    assert!(f.check().is_ok());
    f.job().recognition[0].valid = interval(-H, 0);
    assert!(matches!(
        f.check(),
        Err(Refusal::Unqualified {
            gap: Gap::Jurisdiction(Jurisdiction::Ca),
            ..
        })
    ));
}
#[test]
fn crossing_run_binds_earliest_regime() {
    let mut f = case();
    f.crossing();
    let ca = clause(CA_LIMIT, HosRule::MaxConsecutiveOnDuty { limit: t(7 * H) });
    f.regimes[1].clauses[0] = ca;
    let result = f.check();
    eprintln!("Eight hours in the proposal, US 12h, CA-shaped 7h: {result:?}");
    let Err(Refusal::Hos(h)) = &result else {
        panic!("checking only the first regime admits this call")
    };
    assert_eq!((h.binding.at, h.binding.clause), (t(7 * H), CA_LIMIT));
    assert_eq!(h.binding.rows, [law(132)]);
    f.regimes.reverse();
    assert_eq!(result, f.check());
    f.regimes[1].clauses[0] = clause(US_A2, HosRule::MaxConsecutiveOnDuty { limit: t(6 * H) });
    let Err(Refusal::Hos(both)) = f.check() else {
        panic!("both regimes bind")
    };
    assert_eq!((both.binding.at, both.binding.clause), (t(6 * H), US_A2));
}
#[test]
fn crossing_preserves_member_margins_and_rows() {
    let mut f = case();
    f.crossing();
    f.regimes[1].clauses[0] = clause(CA_LIMIT, HosRule::MaxConsecutiveOnDuty { limit: t(9 * H) });
    let result = f.check().unwrap();
    f.regimes.reverse();
    assert_eq!(result, f.check().unwrap());
    eprintln!("Success must also keep both signed margins and the earlier row: {result:?}");
    for d in result.per_employee {
        assert_eq!(d.margins, [(US_A2, t(4 * H)), (CA_LIMIT, t(H))]);
        let limit = d.final_release.unwrap();
        assert_eq!((limit.at, limit.rows), (t(9 * H), vec![law(132)]));
    }
    f.regimes.pop();
    assert!(matches!(
        f.check(),
        Err(Refusal::Unavailable { until: None, .. })
    ));
}

#[test]
fn delivery_and_lead_are_counted_once() {
    let mut f = case();
    assert!(f.check().is_ok());
    f.job().rule.lead = lead(H + 1);
    eprintln!("One extra millisecond beyond the delivered lead is binding");
    assert_eq!(
        f.check(),
        Err(Refusal::Unavailable {
            employee: person(1),
            until: Some(t(1))
        })
    );
    f.job().rule.lead = lead(H);
    f.job().delivered_at = t(-2 * H);
    assert!(f.check().is_ok());
    f.job().delivered_at = t(-H + 1);
    assert!(matches!(
        f.check(),
        Err(Refusal::Unavailable { until: None, .. })
    ));
}

#[test]
fn callback_disruption_and_recovery() {
    let mut f = case();
    f.crossing();
    let employee = person(1);
    f.regimes[0].clauses.push(clause(
        ClauseId(5),
        HosRule::QuietPeriod {
            covers: QuietSet {
                statutory: true,
                interim: true,
                additional: true,
            },
        },
    ));
    f.job().protected.push(ProtectedRest {
        employee,
        interval: interval(-10 * H, 0),
        kind: Protection::Statutory,
    });
    let request = CrewContact {
        employee,
        carrier: RailroadId::new_checked(3),
        at: at(-2 * H),
        initiator: ContactInitiator::Employee,
        channel: 2,
        purpose: 7,
        related_contact: None,
        evidence: None,
    };
    let callback = CrewContact {
        at: at(-H),
        initiator: ContactInitiator::Carrier,
        related_contact: Some(request.at),
        evidence: Some(evidence()),
        ..request
    };
    f.view.contacts = vec![callback, request];
    let permission = ContactPermission {
        employee,
        at: callback.at,
        evidence: evidence(),
        basis: ContactBasis::Callback {
            request: request.at,
        },
    };
    f.job().permissions.push(permission);
    let accepted = f.check().unwrap();
    let same_prefix = f.view.reported.clone();
    let same_duty = f.job().proposed.clone();
    f.job().permissions.clear();
    let refusal = f.check();
    eprintln!("Same rows, authorized callback {accepted:?}, disruption {refusal:?}");
    assert_eq!(
        refusal,
        Err(Refusal::Unavailable {
            employee,
            until: Some(t(9 * H))
        })
    );
    assert_eq!(f.view.reported, same_prefix);
    assert_eq!(f.job().proposed, same_duty);
    f.job().permissions.push(permission);
    f.view.contacts.pop();
    assert!(
        f.check().is_err(),
        "unobserved request cannot authorize a callback"
    );
    f.job().permissions[0].basis = ContactBasis::Emergency;
    assert!(f.check().is_ok());
    f.view.contacts[0].evidence = None;
    assert!(
        f.check().is_err(),
        "an asserted emergency without the matching evidence is disruptive"
    );
    f.job().permissions.clear();
    f.view.reported[0].from = t(-16 * H);
    f.job().protected[0].interval = interval(-16 * H, -6 * H);
    f.view.contacts[0].at = at(-11 * H);
    assert!(
        f.check().is_ok(),
        "ten new quiet hours reach delivery exactly"
    );
    f.view.contacts[0].at = at(-11 * H + 1);
    assert_eq!(
        f.check(),
        Err(Refusal::Unavailable {
            employee,
            until: Some(t(-H + 1))
        })
    );
}

#[test]
fn delivered_facts_round_trip_and_reject_wrong_cuts() {
    let mut f = case();
    let delivered = f.view.canonical_bytes().unwrap();
    let action = f.call.canonical_bytes().unwrap();
    assert_eq!(
        DeliveredTimekeeping::from_canonical_bytes(&delivered).unwrap(),
        f.view
    );
    assert_eq!(
        CrewCallAction::from_canonical_bytes(&action).unwrap(),
        f.call
    );
    let mut wrong = f.call.clone();
    wrong.job.version += 1;
    assert!(eligible(&f.view, &wrong, &f.q, &f.regimes, &[], &Variants::default()).is_err());
    f.view.calls.push(f.view.calls[0].clone());
    assert!(
        f.check().is_err(),
        "two contradictory candidates cannot be disambiguated"
    );
    f.view.calls.clear();
    assert!(f.check().is_err());
    let mut f = case();
    f.q.last[0].at = t(-366 * DAY);
    f.q.last.push(LastPerformed {
        at: t(0),
        ..f.q.last[0]
    });
    assert!(matches!(
        f.check(),
        Err(Refusal::Unqualified {
            gap: Gap::NotExercised { .. },
            ..
        })
    ));
    f.q.last[1].at = t(-DAY);
    f.q.last[0].at = t(-DAY);
    f.job().proposed.remove(0);
    eprintln!("A report in the future cannot supply missing history or missing rest");
    assert!(matches!(
        f.check(),
        Err(Refusal::Unavailable { until: None, .. })
    ));
}
#[test]
fn missing_clock_route_and_balances_fail_closed() {
    let mut f = case();
    f.job().calendar.epoch = frr_core::time::ScenarioEpoch::new(
        f.job().calendar.epoch.origin(),
        frr_core::Digest::hash(b"another calendar"),
    );
    assert!(f.check().is_err());
    let mut f = case();
    f.job().segments.clear();
    assert!(f.check().is_err());
    f.job().segments.push(seg(1));
    f.job().proposed[1].jurisdiction = Jurisdiction::Us;
    assert!(f.check().is_err());
    let mut f = case();
    f.regimes[0].clauses.push(clause(
        ClauseId(1),
        HosRule::MonthlyCap {
            cap: t(276 * H),
            counts: CountSet {
                on_duty: true,
                limbo: true,
                other_mandatory: true,
                scope: CountScope::PerEmployeeCarrier,
            },
        },
    ));
    f.regimes[0].calendar.zone = CalendarZone::Fixed(TzRef(f.job().calendar.local.digest()));
    assert!(matches!(
        f.check(),
        Err(Refusal::Unavailable { until: None, .. })
    ));
    for i in 1..=2 {
        let history = DutyHistory::evidenced(
            CrewPlanRef(f.job().calendar.local.digest()),
            t(-10 * H),
            vec![(ClauseId(1), t(267 * H)), (CA_LIMIT, t(0))],
        )
        .unwrap();
        f.job().history.push((person(i), history));
    }
    let response = f.check().unwrap();
    eprintln!("Delivered July opening balances and a pinned August boundary: {response:?}");
    assert_eq!(response.per_employee.len(), 2);
}

#[test]
fn candidates_at_the_same_report_are_not_interchangeable() {
    let mut f = case();
    let mut other = f.view.calls[0].clone();
    other.roles[0].0 = person(3);
    for row in &mut other.proposed {
        if row.employee == person(1) {
            row.employee = person(3);
        }
    }
    other.mark_off.push((person(2), interval(0, H)));
    f.view.calls.insert(0, other);
    f.call.employees.reverse();
    let result = f.check().expect("the selected pair has a unique proposal");
    eprintln!("Employee order and distinct nominated crews at one report: {result:?}");
    assert_eq!(result.per_employee[0].employee, person(2));
    assert_eq!(result.per_employee[1].employee, person(1));
    f.call.employees[1] = person(3);
    assert!(matches!(f.check(),Err(Refusal::Unqualified{employee,..}) if employee==person(3)));
}

#[test]
fn single_predicate_scan() {
    scan::check();
}
