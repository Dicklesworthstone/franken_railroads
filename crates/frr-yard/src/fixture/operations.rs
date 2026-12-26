#![cfg(test)]
use super::*;
use crate::fixture::Service;
use smallvec::smallvec;

pub const MINUTE: i64 = 60_000;
pub const START: i64 = 585 * MINUTE;
pub const FIRST: i64 = 595 * MINUTE;
pub const CUTOFF: i64 = 600 * MINUTE;
pub const LAST: i64 = 605 * MINUTE;
pub const DEPART: i64 = 615 * MINUTE;

pub fn lead(n: u32) -> LeadId {
    LeadId::new_checked(n)
}
pub fn block(n: u32) -> BlockId {
    BlockId::new_checked(n)
}
pub fn cut(n: u64) -> CutId {
    CutId(entity(5, n))
}
pub fn run(n: u32) -> ServiceRun {
    ServiceRun {
        plan: PlanId::new(7),
        version: 3,
        service: ServiceSymbol::new(n),
        date: ServiceDate::new(14),
        section: 0,
    }
}

pub fn boarding() -> Boarding {
    Boarding {
        outbound: run(42),
        stop: 1,
        block: block(12),
    }
}
pub fn opportunity() -> Opportunity {
    Opportunity {
        boarding: boarding(),
        cutoff: Tick::new(CUTOFF),
        departure: Tick::new(DEPART),
        standard: Blake3::hash(b"synthetic connection standard v1"),
    }
}

pub fn table(ms: i64) -> IntQuantileTable {
    Service::Fixed(ms).table().unwrap()
}

pub fn layout(opposite: bool) -> YardSpec {
    let mut spec = flat();
    spec.sort = SortSpec::Flat {
        leads: 1,
        per_cut: CutTimeTable::new(vec![1], vec![1], vec![table(20 * MINUTE)]).unwrap(),
    };
    let mut staging = spec.bowl[5].clone();
    staging.role = TrackRole::Staging;
    staging.id = track(13);
    staging.unit = UnitId::new_checked(13);
    spec.staging.push(staging);
    spec.leads[0].serves.push(track(13));
    if opposite {
        spec.bowl[0].access.push((TrackEnd::B, lead(2)));
        spec.departure[0].access.push((TrackEnd::A, lead(2)));
        spec.leads.push(LeadSpec {
            id: lead(2),
            serves: vec![track(3), track(9)],
            conflicts: vec![],
        });
    }
    spec
}

pub fn dated(track_id: u32, start: i64, end: i64) -> BlockTrackAssignment {
    BlockTrackAssignment::new(
        block(12),
        track(track_id),
        Tick::new(start),
        Tick::new(end),
        AssignmentPurpose::Classify,
        TrackEnd::A,
        lead(1),
        None,
    )
    .unwrap()
}

pub fn classify_plan(assign: Vec<BlockTrackAssignment>) -> BlockToTrackPlan {
    BlockToTrackPlan {
        version: 3,
        assign,
        overflow: OverflowRule::MultiStage,
        formulation: TrackFormulation::Dated,
    }
}

pub fn order() -> SortOrder {
    SortOrder {
        train: train(1),
        cut: cut(88),
        lead: lead(1),
        from: TrackEnd::A,
        overflow: Some((track(13), TrackEnd::A)),
        observe: vec![],
    }
}

pub fn inspected(
    spec: YardSpec,
    rows: &[(u64, u64)],
    assign: Vec<BlockTrackAssignment>,
) -> (YardState, Inputs) {
    let mut yard = state(spec);
    yard.install_plan(classify_plan(assign)).unwrap();
    let mut input = Inputs::default();
    let train = input.add(&mut yard, 1, rows);
    let received = input.reserve(&mut yard, train, track(1), 99);
    let (yard, out) = transition(&yard, &input, at(0), &received).unwrap();
    let (key, event) = completion(&out);
    let (yard, _) = transition(&yard, &input, key, &event).unwrap();
    (yard, input)
}

pub fn pair(spec: YardSpec, book: bool) -> (YardState, Inputs) {
    let (mut yard, inputs) = inspected(
        spec,
        &[(1, 20000), (2, 22000)],
        vec![dated(3, 0, 2 * DEPART)],
    );
    if book {
        for key in [car(1), car(2)] {
            yard.join_plan(key, Tick::new(START), Some(opportunity()))
                .unwrap();
        }
    }
    (yard, inputs)
}

pub fn begin(mut yard: YardState, input: &Inputs, order: SortOrder) -> (YardState, YardOutputs) {
    let start = yard.plan_sort(order).unwrap();
    transition(&yard, input, at(START), &start).unwrap()
}

pub fn next(out: &YardOutputs) -> (EventKey, YardEvent) {
    let [(tick, phase, target, ev)] = out.schedule.as_slice() else {
        panic!("expected a single event: {:?}", out.schedule)
    };
    assert_eq!(*phase, Phase::Yard);
    let mut key = at(tick.get());
    key.target = *target;
    (key, ev.clone())
}

pub fn advance(yard: &YardState, input: &Inputs, out: &YardOutputs) -> (YardState, YardOutputs) {
    let (key, ev) = next(out);
    transition(yard, input, key, &ev).unwrap()
}

/// A sort through the normal admission, inspection, plan and completion paths.
/// The later cutoff is deliberate so both cars are eligible at the end.
pub fn sorted(opposite: bool) -> (YardState, Inputs) {
    sorted_on(layout(opposite))
}

pub fn sorted_on(layout: YardSpec) -> (YardState, Inputs) {
    let (mut yard, input) = pair(layout, false);
    let op = Opportunity {
        cutoff: Tick::new(DEPART + 60 * MINUTE),
        departure: Tick::new(DEPART + 90 * MINUTE),
        ..opportunity()
    };
    for key in [car(1), car(2)] {
        yard.join_plan(key, Tick::new(START), Some(op)).unwrap();
    }
    let (yard, out) = begin(yard, &input, order());
    let (yard, out) = advance(&yard, &input, &out);
    assert!(out.schedule.is_empty());
    assert_eq!(
        yard.tracks[yard.track_slot(track(3)).unwrap()].cars,
        [car(2), car(1)]
    );
    (yard, input)
}

pub fn request(yard: &mut YardState, ids: &[u64], to: u32, end: TrackEnd) -> PullOrder {
    let cars: Vec<_> = ids.iter().map(|&i| car(i)).collect();
    let cut = cut(ids[0]);
    let expected_order = yard.name_cut(cut, cars).unwrap();
    let grant = grant(u64::from(to) + 100);
    let dst = yard.track_slot(track(to)).unwrap();
    yard.tracks[dst].reserved_by = Some(grant);
    PullOrder {
        from: smallvec![CutAccess {
            track: track(3),
            end,
            cut,
            expected_order
        }],
        to: track(to),
        enter: TrackEnd::A,
        lead: lead(if end == TrackEnd::B { 2 } else { 1 }),
        grant,
        outbound: run(42),
        stop: 1,
        securement: vec![],
        wait_cause: WaitCause::AwaitingCrew,
    }
}

pub fn move_cut(
    mut yard: YardState,
    input: &Inputs,
    order: PullOrder,
    t: i64,
) -> (YardState, EventKey) {
    let ev = yard.plan_pull(input, at(t), order).unwrap();
    let (moving, out) = transition(&yard, input, at(t), &ev).unwrap();
    let (end, done) = next(&out);
    let (after, out) = transition(&moving, input, end, &done).unwrap();
    assert!(out.schedule.is_empty());
    (after, end)
}
