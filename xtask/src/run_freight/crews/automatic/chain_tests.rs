#![cfg(test)]
//! Bounded complete-chain search, including stops whose physical window only
//! works after an earlier crew changes the outgoing release-work duration.
use super::*;
use frr_core::key::{EntityKindRegistry, UnitId};
use frr_kernel::movement::{RunStep, TrainRun};
use frr_net_schema::AnchorId;

fn terms(securement: u64, handover: u64) -> Value {
    json!({
        "territories": [7],
        "jurisdictions": [1],
        "call_before_ms": 1,
        "lead_ms": 1,
        "prepare_ms": 2,
        "securement_ms": securement,
        "handover_ms": handover
    })
}

fn call(securement: u64, handover: u64) -> Call {
    serde_json::from_value(json!({
        "train": 1,
        "terms": terms(securement, handover)
    }))
    .unwrap()
}

fn candidate(step: u32, terminal: u32, assignment: u32, terms: Value) -> relief::Relief {
    serde_json::from_value(json!({
        "train": 1,
        "after_step": step,
        "terminal": terminal,
        "incoming_assignment": assignment,
        "terms": terms
    }))
    .unwrap()
}

fn run(times: &[(i64, i64, i64)]) -> TrainRun {
    let registry = EntityKindRegistry::built_in().unwrap();
    TrainRun {
        train: EntityKey::new_checked(registry.kind(2).unwrap(), 1).unwrap(),
        railroad: frr_crew::roster::default_operating_carrier(),
        steps: times
            .iter()
            .enumerate()
            .map(|(index, &(enter, exit, clear))| RunStep {
                unit: UnitId::new_checked(index as u32 + 1),
                from: AnchorId::new(index as u128 + 1),
                to: AnchorId::new(index as u128 + 2),
                enter: Tick::new(enter),
                exit: Tick::new(exit),
                clear: Tick::new(clear),
            })
            .collect(),
    }
}

fn journey<'a>(call: &'a Call, run: &'a TrainRun) -> relief::Journey<'a> {
    relief::Journey {
        call,
        run,
        version: 1,
        origin: 10,
        destination: 40,
        requested_departure: run.steps[0].enter,
    }
}

fn calendar() -> CrewCalendar {
    let employees: Vec<_> = [(1, "engineer"), (2, "conductor")]
        .into_iter()
        .map(|(employee, role)| {
            json!({
                "employee": employee,
                "terminal": 10,
                "board_rank": employee,
                "certificates": [{
                    "role": role,
                    "jurisdiction": 1,
                    "valid": {"start": 0, "end": 1000}
                }],
                "territories": [{
                    "territory": 7,
                    "valid": {"start": 0, "end": 1000}
                }],
                "rest_windows": [{"start": 0, "end": 1000}],
                "history": {
                    "basis": "declared_rested",
                    "from_ms": 0,
                    "through_ms": 0,
                    "records": []
                }
            })
        })
        .collect();
    let roster: CrewRoster = serde_json::from_value(json!({
        "regimes": [{
            "id": 1,
            "version": 1,
            "minimum_rest_ms": 10,
            "max_tour_duty_ms": 1000,
            "rolling": null
        }],
        "employees": employees
    }))
    .unwrap();
    let (employees, regimes) = roster
        .facts(Digest::hash(b"automatic chain boundary unit fixture"))
        .unwrap();
    CrewCalendar::new(employees, regimes, Vec::new()).unwrap()
}

#[test]
fn chains_cover_every_small_combination_by_width_then_route_order() {
    for points in 0..=8 {
        // Build the oracle from bit sets, independently of the iterator's
        // increasing-width combination successor algorithm.
        let mut expected: Vec<Vec<usize>> = (1usize..(1usize << points))
            .map(|mask| {
                (0..points)
                    .filter(|&index| mask & (1usize << index) != 0)
                    .collect()
            })
            .collect();
        expected.sort_by(|left, right| left.len().cmp(&right.len()).then_with(|| left.cmp(right)));
        let actual = CandidateChains::new(points)
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(
            actual, expected,
            "incomplete or misordered {points}-stop search"
        );
        assert_eq!(actual.len(), (1usize << points) - 1);
    }
    eprintln!(
        "zero through eight stops enumerate every nonempty combination once, with fewer handovers first and route-lexicographic ties"
    );
}

#[test]
fn chain_limit_refuses_the_first_unchecked_candidate_after_exactly_4096() {
    let complete = CandidateChains::new(12)
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(complete.len(), 4095, "all twelve-stop chains fit the bound");

    let mut chains = CandidateChains::new(13);
    let checked = chains
        .by_ref()
        .take(4096)
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(checked.len(), 4096);
    assert_eq!(checked.iter().collect::<BTreeSet<_>>().len(), 4096);
    assert_eq!(checked.last().unwrap(), &[0, 1, 2, 3, 4, 5, 6]);
    let error = chains
        .next()
        .expect("unchecked combinations remain after the bound")
        .unwrap_err();
    assert_eq!(
        error,
        "crew relief chain search exhausted after 4096 candidate chains"
    );
    assert!(
        chains.next().is_none(),
        "exhaustion must terminate the iterator"
    );
    eprintln!(
        "4095 combinations finish exhaustively; a larger search yields 4096 distinct chains and then an explicit exhaustion error"
    );
}

#[test]
fn physically_infeasible_chains_consume_the_bound_without_claiming_no_solution() {
    let call = call(6, 1);
    let times: Vec<_> = (0..14)
        .map(|index| {
            let enter = 10 + index * 10;
            (enter, enter + 5, enter + 7)
        })
        .collect();
    let run = run(&times);
    let points: Vec<_> = (0..13)
        .map(|index| candidate(index, 20 + index, 2 + index, terms(1, 1)))
        .collect();
    let mut choices = alternatives(journey(&call, &run), &points).unwrap();
    let error = choices
        .next()
        .expect("unsearched physical chains must produce exhaustion, not None")
        .err()
        .expect("seven release-work ticks cannot fit a five-tick stopped window");
    assert_eq!(
        error,
        "crew relief chain search exhausted after 4096 candidate chains"
    );
    assert!(choices.next().is_none());
    eprintln!(
        "physically impossible first handovers still consume all 4096 attempted chains and propagate exhaustion through Alternatives"
    );
}

#[test]
fn an_unreachable_first_stop_can_follow_an_earlier_shorter_release_crew() {
    let call = call(6, 4);
    let run = run(&[(10, 20, 22), (40, 50, 52), (55, 70, 72)]);
    let journey = journey(&call, &run);
    // Reverse the authored order deliberately. The base crew needs ten ticks
    // after the head stops; the earlier incoming crew needs only two.
    let points = [
        candidate(1, 30, 3, terms(1, 1)),
        candidate(0, 20, 2, terms(1, 1)),
    ];
    assert!(
        relief::candidate_jobs(journey, &[&points[0]])
            .unwrap()
            .is_none(),
        "the base crew releases at 60, after the next entry at 55"
    );
    let proposals = alternatives(journey, &points)
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    let selected_steps: Vec<Vec<_>> = proposals
        .iter()
        .map(|proposal| proposal.reliefs.iter().map(|row| row.after_step).collect())
        .collect();
    assert_eq!(selected_steps, vec![vec![0], vec![0, 1]]);
    let chain = &proposals[1];
    assert_eq!(chain.calls.len(), 3);
    assert_eq!(
        chain
            .reliefs
            .iter()
            .map(|row| row.at.get())
            .collect::<Vec<_>>(),
        vec![30, 52],
        "the middle crew's own release work must determine the second takeover"
    );
    assert_eq!(
        chain
            .calls
            .iter()
            .map(|row| (row.job.id.id.get(), row.job.origin, row.job.destination))
            .collect::<Vec<_>>(),
        vec![(1, 10, 20), (2, 20, 30), (3, 30, 40)]
    );
    assert_eq!(chain.reliefs[0].incoming, chain.reliefs[1].outgoing);
    assert_eq!(
        chain.calls[2].job.duty.suffix.last().unwrap().to,
        Tick::new(74)
    );
    eprintln!(
        "a stop infeasible under the base crew's release work remains available after an earlier handover, with complete ordered duties at ticks 30 and 52"
    );
}

#[test]
fn malformed_unused_candidate_terms_refuse_even_when_the_whole_duty_is_legal() {
    let call = call(6, 4);
    let run = run(&[(10, 20, 22), (40, 50, 52), (55, 70, 72)]);
    let journey = journey(&call, &run);
    let (primary, handovers) = relief::jobs(journey, &[]).unwrap();
    assert!(handovers.is_empty());
    let jobs: Vec<_> = primary.into_iter().map(|row| row.job).collect();
    assert!(
        calendar().preview_batch(&jobs, 16).unwrap().is_some(),
        "the delivered whole-duty pair is a feasible control"
    );
    for (field, invalid, reason) in [
        ("prepare_ms", json!(0), "preparation before the handover"),
        (
            "securement_ms",
            json!(0),
            "positive operating and securement",
        ),
        ("territories", json!([]), "territory and jurisdiction"),
        ("jurisdictions", json!([]), "territory and jurisdiction"),
        ("handover_ms", json!(u64::MAX), "scenario clock"),
    ] {
        let mut incoming = terms(1, 1);
        incoming[field] = invalid;
        let points = [candidate(1, 30, 3, incoming)];
        let error = alternatives(journey, &points)
            .err()
            .expect("an unused, physically unreachable candidate still needs valid terms");
        assert!(error.contains(reason), "{field}: {error}");
    }
    eprintln!(
        "a calendar-feasible whole duty cannot hide missing preparation, securement, qualifications or overflow in an unused candidate"
    );
}
