#![cfg(test)]
use super::*;
use crate::fixture::test_support::{operations::*, *};
use frr_core::service::EvidenceId;

pub(crate) fn rule() -> BrakeTestRuleRef {
    BrakeTestRuleRef::new_checked(Blake3::hash(b"synthetic brake clause"))
}
pub(crate) fn role() -> QualifiedRoleRef {
    QualifiedRoleRef::new_checked(Blake3::hash(b"synthetic qualified tester"))
}
fn requirement(n: u8, scope: TestedScope) -> BrakeRequirement {
    BrakeRequirement {
        obligation: ObligationRef::new_checked(Blake3::hash(&[n])),
        scope,
        test: rule(),
        role: role(),
        carryover: None,
        exception: None,
    }
}

fn revise(yard: &YardState, input: &mut Inputs, rev: u32) {
    let cars = &yard.tracks[yard.track_slot(track(9)).unwrap()].cars;
    input.runs.insert(
        run(42),
        ConsistRevision {
            train: train(42),
            rev,
            digest: cut_order(cars),
        },
    );
}

fn assembled() -> (YardState, Inputs) {
    let (mut yard, mut input) = sorted(false);
    let order = request(&mut yard, &[2, 1], 9, TrackEnd::A);
    let (yard, end) = move_cut(yard, &input, order, LAST);
    assert_eq!(end.t, Tick::new(DEPART));
    revise(&yard, &mut input, 1);
    (yard, input)
}

fn test_job(
    yard: &YardState,
    input: &Inputs,
    start: i64,
    n: u64,
    scope: TestedScope,
    result: TestResult,
) -> (YardState, EventKey) {
    let id = BrakeTestId(n);
    let (mut pending, out) = yard.start_air_test(input, at(start), run(42), id).unwrap();
    let (key, ev) = next(&out);
    let YardEvent::AirTestDone { done, tested, .. } = ev else {
        panic!()
    };
    assert_eq!(key.t, Tick::new(start + 900_000));
    let record = BrakeTestRecord {
        id,
        kind: BrakeTestKind::Rule(rule()),
        scope,
        result,
        role: role(),
        location: yard.spec,
        key,
        evidence: EvidenceRef {
            id: EvidenceId::new(n as u32),
            version: 1,
        },
        tested,
    };
    pending.supply_test(done, record.clone()).unwrap();
    assert!(pending.brake_test(id).is_none());
    let (yard, out) = transition(&pending, input, key, &ev).unwrap();
    assert_eq!(yard.brake_test(id), Some(&record));
    assert_eq!(out.obs.as_slice(), [YardObs::Tested { record: id, done }]);
    let (again, out) = transition(&yard, input, key, &ev).unwrap();
    assert_eq!(again, yard);
    assert!(out.cars.is_empty() && out.state.writes.is_empty());
    (yard, key)
}

pub(crate) fn check(
    yard: &mut YardState,
    input: &Inputs,
    t: i64,
    rows: Vec<(BrakeRequirement, Discharge)>,
) -> Result<YardEvent, YardFault> {
    let release = BrakeReadiness {
        id: BrakeReadinessId(5),
        consist: input.runs[&run(42)],
        at: at(t),
        obligations: rows.iter().map(|(r, d)| (r.obligation, *d)).collect(),
    };
    yard.plan_readiness(
        input,
        run(42),
        rows.into_iter().map(|r| r.0).collect(),
        release,
    )
}

pub(crate) fn direct(id: u64) -> Vec<(BrakeRequirement, Discharge)> {
    vec![(
        requirement(1, TestedScope::WholeConsist),
        Discharge::ByTest(BrakeTestId(id)),
    )]
}

#[test]
fn brake_block_swap() {
    // Three real placements on three tracks. Initially assemble 2,1, test
    // both blocks, move 2 to staging, then attach 3 at the free end.
    let mut second = dated(4, 0, 2 * DEPART);
    second.block = block(13);
    let mut third = dated(5, 0, 2 * DEPART);
    third.block = block(14);
    let (mut yard, mut input) = inspected(
        layout(false),
        &[(1, 20000), (2, 22000), (3, 21000)],
        vec![dated(3, 0, 2 * DEPART), second, third],
    );
    for id in 1..=3 {
        let block = block(11 + id as u32);
        input.cars.get_mut(&car(id)).unwrap().block = Some(block);
        let op = Opportunity {
            boarding: Boarding {
                block,
                ..boarding()
            },
            cutoff: Tick::new(DEPART + 60 * MINUTE),
            departure: Tick::new(DEPART + 90 * MINUTE),
            ..opportunity()
        };
        yard.join_plan(car(id), Tick::new(START), Some(op)).unwrap();
    }
    let (yard, out) = begin(yard, &input, order());
    let (mut yard, _) = advance(&yard, &input, &out);
    let mut order = request(&mut yard, &[1], 9, TrackEnd::A);
    let expected_order = yard.name_cut(cut(2), vec![car(2)]).unwrap();
    order.from.push(CutAccess {
        track: track(4),
        end: TrackEnd::A,
        cut: cut(2),
        expected_order,
    });
    let (yard, end) = move_cut(yard, &input, order, LAST);
    assert_eq!(end.t, Tick::new(DEPART));
    let dst = yard.track_slot(track(9)).unwrap();
    assert_eq!(yard.tracks[dst].cars, [car(2), car(1)]);
    revise(&yard, &mut input, 1);
    let (mut yard, key) = test_job(
        &yard,
        &input,
        DEPART,
        1,
        TestedScope::WholeConsist,
        TestResult::Pass,
    );
    let mut set_out = request(&mut yard, &[2], 13, TrackEnd::A);
    set_out.from[0].track = track(9);
    let (mut yard, key) = move_cut(yard, &input, set_out, key.t.get() + 1);
    assert_eq!(
        yard.tracks[yard.track_slot(track(13)).unwrap()].cars,
        [car(2)]
    );
    let mut replace = request(&mut yard, &[3], 9, TrackEnd::A);
    replace.grant = grant(1109);
    yard.tracks[dst].reserved_by = Some(replace.grant);
    replace.from[0].track = track(5);
    let (yard, key) = move_cut(yard, &input, replace, key.t.get() + 1);
    assert_eq!(yard.tracks[dst].cars, [car(3), car(1)]);
    assert_eq!(yard.tracks[dst].used_mm, 41000);
    assert_eq!(yard.work_credits().iter().map(|w| w.moves).sum::<u16>(), 4);
    revise(&yard, &mut input, 2);
    let (mut yard, key) = test_job(
        &yard,
        &input,
        key.t.get() + 1,
        2,
        TestedScope::Blocks(vec![block(14)]),
        TestResult::Pass,
    );
    let now = key.t.get() + 1;
    let clause = BrakeTestRuleRef::new_checked(Blake3::hash(b"intact-block carryover"));
    let mut keep = requirement(1, TestedScope::Blocks(vec![block(12)]));
    let new = requirement(2, TestedScope::Blocks(vec![block(14)]));
    let discharge = Discharge::ByCarryover {
        record: BrakeTestId(1),
        rule: clause,
    };
    let retest = Discharge::ByTest(BrakeTestId(2));
    assert_eq!(
        check(
            &mut yard,
            &input,
            now,
            vec![(keep.clone(), discharge), (new.clone(), retest)]
        ),
        Err(YardFault::MissingBrakeEvidence)
    );
    keep.carryover = Some((BrakeTestId(1), clause));
    let mut wrong = new.clone();
    wrong.carryover = keep.carryover;
    assert_eq!(
        check(
            &mut yard,
            &input,
            now,
            vec![(keep.clone(), discharge), (wrong, discharge)]
        ),
        Err(YardFault::MissingBrakeEvidence)
    );
    let ready = check(
        &mut yard,
        &input,
        now,
        vec![(keep, discharge), (new, retest)],
    )
    .unwrap();
    let (yard, out) = transition(&yard, &input, at(now), &ready).unwrap();
    assert!(matches!(out.obs.as_slice(), [YardObs::Ready { .. }]));
    let proof = yard.readiness(BrakeReadinessId(5)).unwrap();
    assert_eq!(proof.consist.rev, 2);
    assert_eq!(proof.obligations[0].1, discharge);
    assert_eq!(proof.obligations[1].1, retest);
    eprintln!(
        "block 12 carried by clause, replacement 14 needed its own tested scope, four actual cut moves and two tests"
    );
}

#[test]
fn brake_reorder_requires_test() {
    let (yard, mut input) = assembled();
    let (mut yard, key) = test_job(
        &yard,
        &input,
        DEPART,
        1,
        TestedScope::WholeConsist,
        TestResult::Pass,
    );
    let t = key.t.get() + 1;
    let mut fresh = yard.clone();
    let ready = check(&mut yard, &input, t, direct(1)).unwrap();
    let slot = yard.track_slot(track(9)).unwrap();
    yard.tracks[slot].cars.reverse();
    assert_eq!(
        transition(&yard, &input, at(t), &ready),
        Err(YardFault::MissingBrakeEvidence)
    );
    revise(&yard, &mut input, 2);
    assert_eq!(
        transition(&yard, &input, at(t), &ready),
        Err(YardFault::MissingBrakeEvidence)
    );
    fresh.tracks[slot].cars.reverse();
    revise(&fresh, &mut input, 2);
    assert_eq!(
        check(&mut fresh, &input, t, direct(1)),
        Err(YardFault::MissingBrakeEvidence)
    );
    let mut block_rule = requirement(1, TestedScope::Blocks(vec![block(12)]));
    block_rule.carryover = Some((BrakeTestId(1), rule()));
    assert_eq!(
        check(
            &mut fresh,
            &input,
            t,
            vec![(
                block_rule,
                Discharge::ByCarryover {
                    record: BrakeTestId(1),
                    rule: rule()
                }
            )]
        ),
        Err(YardFault::MissingBrakeEvidence)
    );
    let mut excepted = fresh.clone();
    let mut req = requirement(1, TestedScope::WholeConsist);
    let exception = ExceptionRef::new_checked(Blake3::hash(b"admitted exception"));
    assert_eq!(
        check(
            &mut excepted,
            &input,
            t,
            vec![(req.clone(), Discharge::Exception(exception))]
        ),
        Err(YardFault::MissingBrakeEvidence)
    );
    req.exception = Some(exception);
    let event = check(
        &mut excepted,
        &input,
        t,
        vec![(req, Discharge::Exception(exception))],
    )
    .unwrap();
    transition(&excepted, &input, at(t), &event).unwrap();
    let (mut yard, end) = test_job(
        &fresh,
        &input,
        t,
        2,
        TestedScope::WholeConsist,
        TestResult::Pass,
    );
    let t = end.t.get() + 1;
    let event = check(&mut yard, &input, t, direct(2)).unwrap();
    transition(&yard, &input, at(t), &event).unwrap();
    eprintln!(
        "reorder invalidated release, old pass and carryover. Verified actual re-test and separate admitted exception."
    );
}

#[test]
fn generic_air_test_cannot_ready() {
    let (mut yard, input) = assembled();
    let id = BrakeTestId(7);
    let checked = input.runs[&run(42)];
    let forged = YardEvent::TrainReady {
        outbound: run(42),
        checked,
        release: BrakeReadinessId(5),
    };
    assert_eq!(
        transition(&yard, &input, at(DEPART), &forged),
        Err(YardFault::MissingBrakeEvidence)
    );
    assert_eq!(
        check(&mut yard, &input, DEPART, direct(7)),
        Err(YardFault::MissingBrakeEvidence)
    );
    assert_eq!(
        check(&mut yard, &input, DEPART, vec![]),
        Err(YardFault::MissingBrakeEvidence)
    );
    let (pending, out) = yard
        .start_air_test(&input, at(DEPART), run(42), id)
        .unwrap();
    let (key, ev) = next(&out);
    assert_eq!(
        transition(&pending, &input, key, &ev),
        Err(YardFault::MissingBrakeEvidence)
    );
    assert!(pending.brake_test(id).is_none());
    assert!(pending.readiness(BrakeReadinessId(5)).is_none());
    assert!(
        pending
            .start_air_test(&input, key, run(42), BrakeTestId(8))
            .is_err()
    );
    eprintln!("no ready receipt from an absent, empty or merely scheduled test");
}

#[test]
fn readiness_not_pressure() {
    let (yard, input) = assembled();
    let (mut yard, end) = test_job(
        &yard,
        &input,
        DEPART,
        1,
        TestedScope::WholeConsist,
        TestResult::Pass,
    );
    let t = end.t.get() + 1;
    let event = check(&mut yard, &input, t, direct(1)).unwrap();
    let (yard, out) = transition(&yard, &input, at(t), &event).unwrap();
    let release = BrakeReadinessId(5);
    assert!(yard.readiness(release).is_some());
    assert!(out.cars.is_empty() && out.schedule.is_empty());
    assert_eq!(
        yard.tracks[yard.track_slot(track(9)).unwrap()].cars,
        [car(1), car(2)]
    );
    assert_eq!(yard.attempts(car(1))[0].left, None);
    // The kernel delays physical departure to this later recharge boundary.
    let pressure_available = at(t + 90_000);
    let (departed, out, visits) = yard
        .departed(&input, pressure_available, run(42), release)
        .unwrap();
    assert_eq!(out.cars.len(), 2);
    assert_eq!(visits.len(), 2);
    for visit in visits {
        assert!(visit.dwell.balanced());
        assert_eq!(visit.dwell.depart, pressure_available.t);
        assert_eq!(visit.attempts[0].left, Some(pressure_available));
        assert_eq!(
            visit.dwell.stages.last(),
            Some(&(Stage::AwaitDeparture, Tick::new(90_001)))
        );
        assert!(
            visit
                .dwell
                .stages
                .contains(&(Stage::DepartureTest, Tick::new(900_000)))
        );
    }
    assert!(
        departed
            .departed(&input, pressure_available, run(42), release)
            .is_err()
    );
    eprintln!(
        "compliance changed no occupancy. Train Sheet departure 90 s later alone earned connection and closed visits."
    );
}

#[test]
fn failed_retest_and_wrong_role_block_release() {
    let (yard, input) = assembled();
    let (mut yard, t) = test_job(
        &yard,
        &input,
        DEPART,
        1,
        TestedScope::WholeConsist,
        TestResult::Pass,
    );
    let mut rows = direct(1);
    rows[0].0.role = QualifiedRoleRef::new_checked(Blake3::hash(b"different role"));
    assert_eq!(
        check(&mut yard, &input, t.t.get() + 1, rows),
        Err(YardFault::MissingBrakeEvidence)
    );
    let (mut yard, t) = test_job(
        &yard,
        &input,
        t.t.get() + 5,
        2,
        TestedScope::WholeConsist,
        TestResult::Fail { cars: vec![car(2)] },
    );
    for id in [1, 2] {
        assert_eq!(
            check(&mut yard, &input, t.t.get() + 1, direct(id)),
            Err(YardFault::MissingBrakeEvidence)
        );
    }
    let (mut yard, t) = test_job(
        &yard,
        &input,
        t.t.get() + 5,
        3,
        TestedScope::WholeConsist,
        TestResult::Pass,
    );
    let event = check(&mut yard, &input, t.t.get() + 1, direct(3)).unwrap();
    transition(&yard, &input, at(t.t.get() + 1), &event).unwrap();
    eprintln!(
        "old pass cannot cover a later failure. Qualified successful re-test restored eligibility."
    );
}

#[test]
fn brake_types_single_declaration() {
    let python = std::env::var_os("PYTHON").unwrap_or_else(|| "python3".into());
    let output = std::process::Command::new(python)
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .args(["-IB", "xtask/tests/frr_yard/brake_types.py"])
        .output()
        .expect("run BDX-0011 declaration scanner");
    let log = String::from_utf8(output.stdout).unwrap();
    eprintln!("{log}{}", String::from_utf8_lossy(&output.stderr));
    assert!(output.status.success());
    assert!(
        log.contains("6 single owners")
            && log.contains("crates/frr-yard/src/brake.rs:")
            && log.contains("crates/frr-kernel/src/duplicate_readiness.rs:")
    );
}
