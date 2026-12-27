#![cfg(test)]
//! BD-0092.3. Numerical examples exercise the guard and its actual inputs.
use super::*;
use crate::project::Cause;
use frr_core::key::Phase;
mod boundaries;
mod scenarios;
use scenarios::*;

fn stop(e: &EmployeeDeadlines) -> Tick {
    e.operating.as_ref().unwrap().at
}
fn release(e: &EmployeeDeadlines) -> Tick {
    e.final_release.as_ref().unwrap().at
}

#[test]
fn two_member_limiting() {
    let result = result_pair();
    eprintln!("4h and 11h served, suffix supplied in reverse member order: {result:?}");
    let entries = &result.per_employee;
    assert_eq!(entries.len(), 2);
    assert_eq!(
        [entries[0].employee, entries[1].employee],
        [person(5), person(2)]
    );
    assert_eq!(stop(&entries[0]), t(8 * H));
    assert_eq!(stop(&entries[1]), t(H));
    assert_eq!(entries.iter().map(stop).min(), Some(t(H)));
    assert!(
        entries
            .iter()
            .all(|entry| entry.start == StartDecision::Permitted)
    );
}

#[test]
fn same_tick_envelope() {
    let p = person(1);
    let prefix = worked(p, 12 * H);
    let mut view = view(&prefix);
    let mut q = proposal(&[released(work(p, 0, 1))]);
    for phase in [Phase::Movement, Phase::Crew, Phase::Decision] {
        view.through.phase = phase;
        q.at = view.through;
        let result = deadline(&[view], &q, &regime(), &[], &Variants::default());
        let entry = &result.per_employee[0];
        eprintln!("same tick, phase {phase:?}, movement must stop at zero: {entry:?}");
        assert_eq!(stop(entry), t(0));
        assert_eq!(
            entry.start,
            StartDecision::Refused {
                clause: A2,
                earliest: None
            }
        );
    }
}

#[test]
fn projected_through_final_release() {
    let result = with_tail();
    let entry = &result.deadlines.per_employee[0];
    eprintln!("11h + 30min operating + 20min securement + 120min release deadhead: {entry:?}");
    assert_eq!(entry.start, StartDecision::Permitted);
    assert_eq!(stop(entry), t(40 * M));
    assert_eq!(release(entry), t(180 * M));
    assert_eq!(entry.operating.as_ref().unwrap().clause, A2);
    assert_eq!(entry.margins, [(A1, t(276 * H - 830 * M)), (A2, t(10 * M))]);
}

#[test]
fn mutant_single_deadline_minus_securement_fails() {
    let pair = result_pair();
    let fixed = pair.per_employee.iter().map(release).min().unwrap();
    assert!(pair.per_employee.iter().any(|e| stop(e) != fixed));
    let result = with_tail();
    let member = &result.deadlines.per_employee[0];
    let shortcut = t(release(member).get() - 20 * M);
    eprintln!(
        "a shared limit {fixed:?} loses A's slack and {shortcut:?} wrongly admits deadhead as movement"
    );
    assert_ne!(stop(member), shortcut);
}

#[test]
fn rest_start_refused() {
    let p = person(1);
    let journal = [rest(p, -5 * H, 0)];
    let history = seed(t(-5 * H), &[(A2, t(0)), (A3, t(0))]);
    let duty = proposal(&[released(work(p, 0, H))]);
    let report = assess(
        &[view(&journal)],
        &duty,
        &with_rest(),
        &[],
        &Variants::default(),
        &[evidence(p, &history)],
    )
    .unwrap();
    let member = &report.deadlines.per_employee[0];
    eprintln!("five hours into a ten-hour break: {member:?}");
    assert_eq!(
        member.start,
        StartDecision::Refused {
            clause: A3,
            earliest: Some(t(5 * H))
        }
    );
    assert_eq!(member.operating, None);
    assert_eq!(member.final_release, None);
}

#[test]
fn regained_eligibility_permitted() {
    let p = person(1);
    let prefix = [
        rest(p, -37 * H, -25 * H),
        released(work(p, -25 * H, -12 * H)),
        rest(p, -12 * H, 0),
    ];
    let member = plain(&prefix, &[released(work(p, 0, H))], &with_rest());
    eprintln!("a previous 13h tour followed by 12h rest: {member:?}");
    assert_eq!(member.start, StartDecision::Permitted);
    assert_eq!(stop(&member), t(12 * H));
}

#[test]
fn inclusive_boundary() {
    let p = person(1);
    for extra in [0, 1] {
        let entry = plain(
            &worked(p, 11 * H),
            &[released(work(p, 0, H + extra))],
            &regime(),
        );
        eprintln!("last tick and neighbour, extra {extra}ms: {entry:?}");
        assert_eq!(entry.start == StartDecision::Permitted, extra == 0);
        assert_eq!(entry.margins, [(A2, t(-extra))]);
        assert_eq!(stop(&entry), t(H));
        assert_eq!(release(&entry), t(H));
    }
}

#[test]
fn tied_clauses_preserved() {
    let clock = Clock::new();
    let p = person(1);
    let journal = worked(p, 11 * H);
    let h = seed(journal[0].from, &[(A1, t(264 * H)), (A2, t(0))]);
    let mut input = evidence(p, &h);
    input.facts.calendar = Some(clock.calendar());
    let suffix = proposal(&[released(work(p, 0, H))]);
    let result = assess(
        &[view(&journal)],
        &suffix,
        &clock.monthly(),
        &[],
        &Variants::default(),
        &[input],
    )
    .unwrap();
    let member = &result.deadlines.per_employee[0];
    assert_eq!(member.margins, [(A1, t(0)), (A2, t(0))]);
    let binding = &result.bindings[0];
    eprintln!("A1 and A2 meet at the inclusive limit, reverse rule order: {binding:?}");
    for set in [&binding.operating, &binding.final_release] {
        assert_eq!(set.iter().map(|d| d.clause).collect::<Vec<_>>(), [A1, A2]);
        for d in set {
            assert_eq!(d.at, t(H));
            assert_eq!(d.rows, [LawVersionId::new_checked(100 + d.clause.0)]);
            assert_eq!(d.witness, [at()]);
        }
    }
    assert_eq!(member.operating.as_ref(), binding.operating.first());
}

#[test]
fn us_d_extension_scoped() {
    let p = person(1);
    let q = person(2);
    let left = worked(p, 11 * H);
    let right = worked(q, 11 * H);
    let mut r = regime();
    r.clauses.push(rule(
        D,
        HosRule::EmergencyExtension {
            extra: t(4 * H),
            per: t(24 * H),
            applies_to: CrewRoleSet(1),
        },
    ));
    let source = ExoEventId::try_from(EventKey {
        t: t(-H),
        phase: Phase::Exogenous,
        ..at()
    })
    .unwrap();
    let event = Cause {
        source,
        reference: CauseRef(digest()),
        kind: ExceptionKind::WreckOrReliefTrain,
        prevented_advance: true,
        unforeseeable: true,
        cleared: None,
    };
    let exception = HosException {
        source,
        kind: event.kind,
        crews: CrewSelector::Employees(vec![p]),
        window: (t(-H), t(6 * H)),
        ended_by: None,
    };
    let prefix = seed(left[0].from, &[(A2, t(0)), (D, t(0))]);
    let committed = [event];
    let input = |employee| {
        let mut input = evidence(employee, &prefix);
        input.facts.roles = Some(CrewRoleSet(1));
        input.facts.committed = &committed;
        input
    };
    let cited = |employee| {
        released(ActivityRecord {
            cause: Some(event.reference),
            ..work(employee, 0, H)
        })
    };
    let proposal = proposal(&[cited(p), cited(q)]);
    let result = assess(
        &[view(&left), view(&right)],
        &proposal,
        &r,
        &[exception],
        &Variants::default(),
        &[input(q), input(p)],
    )
    .unwrap();
    let entries = &result.deadlines.per_employee;
    eprintln!("one committed event, two nearby crews, one selected: {entries:?}");
    assert_eq!(stop(&entries[0]), t(5 * H));
    assert_eq!(stop(&entries[1]), t(H));
    assert!(
        entries[0]
            .operating
            .as_ref()
            .unwrap()
            .witness
            .contains(&source.key())
    );
    assert!(
        !entries[1]
            .operating
            .as_ref()
            .unwrap()
            .witness
            .contains(&source.key())
    );
}

#[test]
fn missing_history_refused() {
    let p = person(1);
    let clock = Clock::new();
    let journal = worked(p, H);
    let suffix = proposal(&[released(work(p, 0, H))]);
    let missing = DutyHistory::missing(vec![A1], None).unwrap();
    let mut input = evidence(p, &missing);
    input.facts.calendar = Some(clock.calendar());
    let result = assess(
        &[view(&journal)],
        &suffix,
        &clock.monthly(),
        &[],
        &Variants::default(),
        &[input],
    )
    .unwrap();
    let entry = &result.deadlines.per_employee[0];
    eprintln!("uncovered A1 forbids certification of either deadline: {entry:?}");
    assert_eq!(result.bindings[0].unsupported, [A1]);
    assert_eq!(
        entry.start,
        StartDecision::Refused {
            clause: A1,
            earliest: None
        }
    );
    assert!(entry.margins.is_empty() && entry.operating.is_none() && entry.final_release.is_none());
}

#[test]
fn history_plus_commitments() {
    let p = person(1);
    let clock = Clock::new();
    let journal = [rest(p, -10 * H, 0)];
    let h = seed(journal[0].from, &[(A1, t(270 * H)), (A2, t(0)), (A3, t(0))]);
    let mut r = clock.monthly();
    r.clauses
        .push(rule(A3, HosRule::MinOffDutyInPrior24h { min: t(10 * H) }));
    let suffix = proposal(&[released(work(p, 0, 2 * H))]);
    let later = [
        rest(p, 2 * H, 20 * H),
        released(work(p, 20 * H, 22 * H)),
        rest(p, 22 * H, 40 * H),
        released(work(p, 40 * H, 43 * H)),
    ];
    let mut input = evidence(p, &h);
    input.facts.calendar = Some(clock.calendar());
    for n in [0, 2, 4] {
        input.commitments = &later[..n];
        let result = assess(
            &[view(&journal)],
            &suffix,
            &r,
            &[],
            &Variants::default(),
            &[input],
        )
        .unwrap();
        let entry = &result.deadlines.per_employee[0];
        eprintln!(
            "270h seed, 2h proposal and {} fixed commitments: {entry:?}",
            n / 2
        );
        assert_eq!(entry.start == StartDecision::Permitted, n < 4);
        if n == 4 {
            assert_eq!(
                entry.start,
                StartDecision::Refused {
                    clause: A1,
                    earliest: None
                }
            );
            assert_eq!(stop(entry), t(H));
            assert!(entry.margins.contains(&(A1, t(-H))));
        }
    }
}

#[test]
fn securement_proof_activities_count() {
    let p = person(1);
    let history = worked(p, 11 * H);
    for minutes in [20, 35] {
        let suffix = [
            work(p, 0, 20 * M),
            secure(p, 20 * M, 35 * M),
            released(secure(p, 35 * M, (20 + minutes) * M)),
        ];
        let entry = plain(&history, &suffix, &regime());
        eprintln!("real proposed means and verification total {minutes}min: {entry:?}");
        assert_eq!(stop(&entry), t((60 - minutes) * M));
        assert_eq!(release(&entry), t(H));
    }
}

#[test]
fn deterministic_output() {
    let (a, b, proposal) = pair();
    let prefixes = [view(&a), view(&b)];
    let rules = regime();
    let compute = || deadline(&prefixes, &proposal, &rules, &[], &Variants::default());
    let golden = compute();
    assert_eq!(
        golden
            .per_employee
            .iter()
            .map(|m| m.employee)
            .collect::<Vec<_>>(),
        [person(5), person(2)]
    );
    let bytes = serde_json::to_vec(&golden).unwrap();
    assert_eq!(
        serde_json::from_slice::<DutyDeadlines>(&bytes).unwrap(),
        golden
    );
    for round in 1..=1_000 {
        assert_eq!(
            serde_json::to_vec(&compute()).unwrap(),
            bytes,
            "run {round}"
        );
    }
    eprintln!(
        "same factual cut and suffix, 1000 repeated responses of {} bytes",
        bytes.len()
    );
}

#[cfg(any(
    feature = "mut-crew-average-member",
    feature = "mut-crew-single-deadline"
))]
pub(super) fn replace_individual_limits(
    members: &mut [EmployeeDeadlines],
    _proposal: &DutyProposal,
) {
    #[cfg(feature = "mut-crew-average-member")]
    if members.len() > 1 && members.iter().all(|e| e.operating.is_some()) {
        eprintln!("MUTANT_ACTIVATED: mut-crew-average-member");
        let total: i128 = members.iter().map(|e| i128::from(stop(e).get())).sum();
        let mean = i64::try_from(total / i128::try_from(members.len()).unwrap()).unwrap();
        for e in members.iter_mut() {
            e.operating.as_mut().unwrap().at = t(mean);
        }
    }
    #[cfg(feature = "mut-crew-single-deadline")]
    if let Some(first) = members
        .iter()
        .filter_map(|m| m.final_release.as_ref())
        .min_by_key(|d| d.at)
        .cloned()
    {
        eprintln!("MUTANT_ACTIVATED: mut-crew-single-deadline");
        let securement = _proposal
            .suffix
            .iter()
            .filter(|row| {
                row.employee == members[0].employee
                    && matches!(row.activity, ActivityKind::Securement { .. })
            })
            .map(|row| row.to.get() - row.from.get())
            .sum::<i64>();
        for e in members.iter_mut() {
            if let Some(stop) = &mut e.operating {
                stop.at = t(first.at.get().saturating_sub(securement));
            }
        }
    }
}
