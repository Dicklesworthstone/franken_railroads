#![cfg(test)]
use super::*;

#[test]
fn an_open_activity_counts_once_without_a_release() {
    let p = person(7);
    let history = worked(p, 11 * H);
    let mut open = view(&history[..1]);
    let key = EventKey {
        t: t(-11 * H),
        ..at()
    };
    open.open = Some(OpenActivity {
        facts: history[1],
        opened_by: key,
    });
    let proposed = proposal(&[released(work(p, 0, H))]);
    let result = assess(
        &[open],
        &proposed,
        &regime(),
        &[],
        &Variants::default(),
        &[],
    )
    .unwrap();
    let member = &result.deadlines.per_employee[0];
    eprintln!("open activity through the common cut: {member:?}");
    assert_eq!(stop(member), t(H));
    assert_eq!(member.operating.as_ref().unwrap().witness, [key, at()]);
    assert_eq!(member.start, StartDecision::Permitted);
}

#[test]
fn invalid_prefix_or_suffix_is_never_a_successful_empty_crew() {
    let p = person(7);
    let history = worked(p, H);
    let good = view(&history);
    let mut wrong = good;
    wrong.through.oseq += 1;
    let query = |prefixes: &[ActivityJournalView<'_>], rows: &[ActivityRecord]| {
        assess(
            prefixes,
            &proposal(rows),
            &regime(),
            &[],
            &Variants::default(),
            &[],
        )
    };
    let suffix = [released(work(p, 0, H))];
    assert_eq!(query(&[], &suffix), Err(DeadlineError::NoMembers));
    assert_eq!(query(&[wrong], &suffix), Err(DeadlineError::Cut(p)));
    assert_eq!(
        query(&[good, good], &suffix),
        Err(DeadlineError::Duplicate(p))
    );
    assert_eq!(query(&[good], &[]), Err(DeadlineError::Proposal(p)));
    for invalid in [
        work(p, 0, H),
        released(work(p, 1, H)),
        released(work(p, 0, 0)),
    ] {
        assert_eq!(query(&[good], &[invalid]), Err(DeadlineError::Proposal(p)));
    }
    let other = person(8);
    assert_eq!(
        query(&[good], &[released(work(other, 0, H))]),
        Err(DeadlineError::Proposal(other))
    );
    eprintln!(
        "inconsistent cuts, duplicate/missing/unknown employees, gap and missing release all rejected"
    );
}

#[test]
fn unknown_anchors_do_not_create_credit() {
    let p = person(7);
    let journal = worked(p, H);
    let proposed = proposal(&[released(work(p, 0, H))]);
    let missing = assess(
        &[view(&journal)],
        &proposed,
        &Clock::new().monthly(),
        &[],
        &Variants::default(),
        &[],
    )
    .unwrap();
    assert_eq!(missing.bindings[0].unsupported, [A1]);
    assert!(missing.deadlines.per_employee[0].operating.is_none());
    let entry = plain(&journal[1..], &proposed.suffix, &regime());
    assert_eq!(
        entry.start,
        StartDecision::Refused {
            clause: A2,
            earliest: None
        }
    );
    assert!(entry.margins.is_empty());
    eprintln!("a missing calendar and an unbounded mid-tour prefix supply no certified allowance");
}

#[test]
fn additional_rest_carries_across_report() {
    let p = person(7);
    let mut r = with_rest();
    r.clauses.push(rule(
        C4,
        HosRule::ExcessRest {
            threshold: t(12 * H),
        },
    ));
    let prefix = [
        rest(p, -34 * H, -1410 * M),
        work(p, -1410 * M, -12 * H),
        released(away(p, -12 * H, -10 * H)),
        rest(p, -10 * H, 0),
    ];
    let member = plain(&prefix, &[released(work(p, 0, H))], &r);
    eprintln!("11.5h on duty + 2h limbo requires another 90 min of rest: {member:?}");
    assert_eq!(
        member.start,
        StartDecision::Refused {
            clause: C4,
            earliest: Some(t(90 * M))
        }
    );
}

#[test]
fn a_closed_month_can_no_longer_bind_the_new_report() {
    let p = person(7);
    let mut clock = Clock::new();
    clock.zero = frr_core::time::CivilDate::new(2026, 2, 1)
        .unwrap()
        .start_of_day()
        .unwrap();
    let prefix = [released(work(p, -20 * H, -10 * H)), rest(p, -10 * H, 0)];
    let h = seed(prefix[0].from, &[(A1, t(270 * H)), (A2, t(0))]);
    let mut input = evidence(p, &h);
    input.facts.calendar = Some(clock.calendar());
    let planned = proposal(&[released(work(p, 0, 2 * H))]);
    let result = assess(
        &[view(&prefix)],
        &planned,
        &clock.monthly(),
        &[],
        &Variants::default(),
        &[input],
    )
    .unwrap();
    let entry = &result.deadlines.per_employee[0];
    eprintln!("January overage, new February account at the cut: {entry:?}");
    assert_eq!(entry.start, StartDecision::Permitted);
    assert_eq!(stop(entry), t(12 * H));
    assert!(entry.margins.contains(&(A1, t(274 * H))));
}

#[test]
fn a_gap_before_a_fixed_commitment_is_not_rest() {
    let p = person(7);
    let prefix = worked(p, H);
    let h = seed(prefix[0].from, &[(A2, t(0))]);
    let mut input = evidence(p, &h);
    let later = [released(work(p, 20 * H, 21 * H))];
    input.commitments = &later;
    let result = assess(
        &[view(&prefix)],
        &proposal(&[released(work(p, 0, H))]),
        &regime(),
        &[],
        &Variants::default(),
        &[input],
    );
    eprintln!("an undocumented 19h gap cannot be converted to rest");
    assert_eq!(result, Err(DeadlineError::Proposal(p)));
}

#[test]
fn tick_oracle_matches_the_two_adjacent_completions() {
    let p = person(7);
    let mut probes = 0;
    for used in 1..=5 {
        for extra in 1..=4 {
            let mut r = regime();
            r.clauses = vec![rule(A2, HosRule::MaxConsecutiveOnDuty { limit: t(10) })];
            let expected = 10 - used - extra;
            for operating in 1..=10 {
                let suffix = [
                    work(p, 0, operating),
                    released(secure(p, operating, operating + extra)),
                ];
                let entry = plain(&worked(p, used), &suffix, &r);
                assert_eq!(
                    entry.start == StartDecision::Permitted,
                    operating <= expected
                );
                assert_eq!(stop(&entry), t(expected));
                assert_eq!(release(&entry), t(10 - used));
                probes += 1;
            }
        }
    }
    eprintln!("exhaustive 10ms horizon: {probes} remaining service and required-tail probes");
}
