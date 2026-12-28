//! The generated yards have no dedicated staging tracks. Use a vacant,
//! separately reserved bowl track for the rehandle. Lead 1 reaches the A
//! end of the source and both named targets in both yards.
use super::{classification::*, fixtures::yards, steps::*};
use frr_yard::*;

fn standing(yard: &FixtureYard) -> (Desk, EntityKey, EntityKey) {
    let mut pair = booked(yard, offsets(yard), 580 * MIN, false);
    let out = pair.desk.advance(&pair.pending);
    assert!(out.schedule.is_empty());
    pair.close(1);
    let (x, y) = (pair.last, pair.first);
    assert_eq!(pair.desk.slot(pair.bowl).cars, [x, y]);
    for k in [x, y] {
        assert!(pair.desk.state.can_board(k, pair.booking.boarding));
    }
    (pair.desk, x, y)
}

fn buried(d: &mut Desk, yard: &FixtureYard, x: EntityKey, y: EntityKey) -> PullOrder {
    let origin = yard.spec.bowl[0].id;
    let dst = &yard.spec.bowl[2];
    let order = d.pull_order(vec![y], dst.id.get(), TrackEnd::A, 42);
    assert!(d.slot(dst.id).cars.is_empty());
    assert!(d.inputs.car(y).unwrap().length_mm <= dst.clear_mm);
    assert_eq!(d.slot(dst.id).reserved_by, Some(order.grant));
    let before = d.state.clone();
    assert_eq!(
        d.state.plan_pull(&d.inputs, at(CLOSE + 1), order.clone()),
        Err(YardFault::BlockedCut {
            track: origin,
            blocking: x
        })
    );
    assert_eq!(
        d.state, before,
        "blocked move consumed a claim or changed the work ledger"
    );
    order
}

fn credits(yard: &FixtureYard, work: &[WorkCredit], n: usize, elapsed: i64) {
    assert_eq!(work.len(), n);
    let mut service = 0;
    for w in work {
        assert_eq!(w.moves, 1);
        let ms = w.service.get();
        if yard.spec.kind == YardKind::Hump {
            assert!((240_000..=480_000).contains(&ms));
        } else {
            assert_eq!(ms, 10 * MIN as u64);
        }
        service += ms;
    }
    assert_eq!(
        service, elapsed as u64,
        "one charged trim job per actual move"
    );
    eprintln!("{} {n} moves, {service} ms active trim time", yard.name);
}

#[test]
fn access_buried_y_fails() {
    for yard in yards() {
        let (mut d, x, y) = standing(yard);
        let order = buried(&mut d, yard, x, y);
        eprintln!(
            "{} X={x:?} blocked Y={y:?} despite reserved capacity on {:?}",
            yard.name, order.to
        );
    }
}

#[test]
fn access_stage_x_then_y() {
    for yard in yards() {
        let (mut d, x, y) = standing(yard);
        let from = yard.spec.bowl[0].id;
        let stage = yard.spec.bowl[1].id;
        let move_y = buried(&mut d, yard, x, y);
        let dest = move_y.to;
        let start = CLOSE + 1;
        let before = d.state.work_credits().len();
        let move_x = d.pull_order(vec![x], stage.get(), TrackEnd::A, 99);
        assert_ne!(move_x.grant, move_y.grant);
        let open = d.pull(move_x, start);
        assert_eq!(d.slot(stage).cars, [x]);
        assert_eq!(d.slot(stage).reserved_by, None);
        assert_eq!(d.slot(from).cars, [y]);
        assert_eq!(d.slot(dest).reserved_by, Some(move_y.grant));
        let finish = d.pull(move_y, open);
        assert!(d.slot(from).cars.is_empty());
        assert_eq!(d.slot(dest).cars, [y]);
        assert_eq!(d.slot(dest).reserved_by, None);
        assert_eq!(d.slot(stage).cars, [x]);
        credits(yard, &d.state.work_credits()[before..], 2, finish - start);
    }
}

#[test]
fn access_opposite_lead_y() {
    for yard in yards() {
        let (mut d, x, y) = standing(yard);
        let from = yard.spec.bowl[0].id;
        let to = yard.spec.departure[0].id;
        let start = CLOSE + 1;
        let mut order = d.pull_order(vec![y], to.get(), TrackEnd::B, 42);
        let before = d.state.clone();
        assert_eq!(order.lead, lead(2));
        if yard.spec.kind == YardKind::Flat {
            assert_eq!(
                d.state.plan_pull(&d.inputs, at(start), order),
                Err(YardFault::LeadUnavailable(lead(2)))
            );
            assert_eq!(before, d.state);
            continue;
        }
        assert!(
            yard.spec.bowl[0]
                .access
                .contains(&(TrackEnd::B, order.lead))
        );
        let grant = order.grant;
        order.grant = GrantId::new_checked(75);
        assert_eq!(
            d.state.plan_pull(&d.inputs, at(start), order.clone()),
            Err(YardFault::MissingClaim(to))
        );
        assert_eq!(before, d.state);
        order.grant = grant;
        let event = d.state.plan_pull(&d.inputs, at(start), order).unwrap();
        let pending = d.fire(at(start), event);
        assert!(!d.state.lead_available(lead(2), Tick::new(start)));
        assert!(d.state.lead_available(lead(1), Tick::new(start)));
        assert_eq!(d.slot(from).cars, [x]);
        assert!(d.slot(to).cars.is_empty());
        let end = next(&pending).0.t;
        d.advance(&pending);
        assert!(d.state.lead_available(lead(2), end));
        assert_eq!(d.slot(to).cars, [y]);
        assert_eq!(d.slot(to).reserved_by, None);
        credits(
            yard,
            &d.state.work_credits()[before.work_credits().len()..],
            1,
            end.get() - start,
        );
    }
}
