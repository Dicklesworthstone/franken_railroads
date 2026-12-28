use super::{fixtures::yards, steps::*};
use frr_yard::*;

#[test]
fn po_yard_2_grant_valid() {
    for yard in yards() {
        let mut desk = Desk::new(yard.spec.clone());
        let train = desk.approach(7, &[(10, 19_000), (2, 16_500)]);
        let dest = yard.spec.receiving[1].id;
        let out = desk.receive(train, dest, 10, 55);
        assert_eq!(desk.slot(dest).cars, [car(10), car(2)]);
        assert_eq!(desk.slot(dest).used_mm, 35_500);
        assert_eq!(out.cars.len(), 2);
        assert_eq!(
            transition(
                &desk.state,
                &desk.inputs,
                at(11),
                &YardEvent::ReceivingAssigned { train, track: dest }
            ),
            Err(YardFault::MissingReservation { train })
        );
        eprintln!(
            "{}: reservation 55 assigned to {dest:?}, consumed exactly once",
            yard.name
        );
    }
}

#[test]
fn po_yard_2_grant_missing() {
    for yard in yards() {
        let mut desk = Desk::new(yard.spec.clone());
        let train = desk.approach(8, &[(5, 20_000)]);
        let before = desk.state.clone();
        let offered = desk.fire(at(10), YardEvent::InboundOffered { train });
        assert_eq!(next(&offered).1, YardEvent::ReceivingFull { train });
        let held = desk.advance(&offered);
        assert_eq!(desk.state, before);
        assert_eq!(
            held.obs.as_slice(),
            [YardObs::Held {
                train,
                cause: "awaiting scheduled clearance".into()
            }]
        );
        assert!(held.cars.is_empty() && held.state.writes.is_empty());
        assert_eq!(
            transition(
                &desk.state,
                &desk.inputs,
                at(11),
                &YardEvent::ReceivingAssigned {
                    train,
                    track: track(1)
                }
            ),
            Err(YardFault::MissingReservation { train })
        );
        eprintln!(
            "{}: a free track without a grant keeps train 8 on approach",
            yard.name
        );
    }
}

#[test]
fn po_yard_2_grant_mismatched() {
    for yard in yards() {
        let mut desk = Desk::new(yard.spec.clone());
        let train = desk.approach(1, &[(1, 18_000)]);
        let dest = track(1);
        desk.reserve(train, dest, 10);
        let mut out = YardOutputs::default();
        out.obs.push(YardObs::InboundOffered { train });
        let initial = out.clone();
        for (grant, track) in [(10, track(2)), (11, dest)] {
            desk.inputs
                .grants
                .insert((train, dest), GrantId::new_checked(grant));
            let assignment = YardEvent::ReceivingAssigned { train, track };
            assert_eq!(
                step(&desk.state, &desk.inputs, at(3), &assignment, &mut out),
                Err(YardFault::MissingReservation { train })
            );
            assert_eq!(out, initial, "refusal appended a partial write");
        }
        eprintln!(
            "{}: grant with wrong track or ID refused atomically",
            yard.name
        );
    }
}

#[test]
fn po_yard_2_clear_length_every_commit() {
    for yard in yards() {
        let mut desk = Desk::new(yard.spec.clone());
        for (i, s) in yard.spec.receiving.iter().enumerate() {
            let mut lengths = Vec::new();
            let mut mm = s.clear_mm;
            let mut serial = (i as u64 + 1) * 1000;
            while mm > 0 {
                let len = mm.min(20_000);
                lengths.push((serial, len));
                serial += 1;
                mm -= len;
            }
            let mut over = desk.clone();
            lengths.last_mut().unwrap().1 += 1;
            let n = i as u32 + 1;
            let train = over.approach(n, &lengths);
            over.reserve(train, s.id, serial);
            let offer = over.fire(at(i as i64), YardEvent::InboundOffered { train });
            let (key, event) = next(&offer);
            assert_eq!(
                transition(&over.state, &over.inputs, key, &event),
                Err(YardFault::OverCapacity {
                    track: s.id,
                    by_mm: 1
                })
            );
            lengths.last_mut().unwrap().1 -= 1;
            let train = desk.approach(n, &lengths);
            desk.receive(train, s.id, i as i64, serial);
            assert_eq!(desk.slot(s.id).used_mm, s.clear_mm);
        }
        eprintln!(
            "{}: every receiving track filled to its limit, each 1 mm overflow refused",
            yard.name
        );
    }
}

#[test]
fn po_yard_2_race_one_assigned_held_length_cause() {
    // Pre-made reservations, no kernel allocator. Only the winner holds a
    // name. Prime the winning inspection and its independent sort clearance.
    let mut spec = yards()[0].spec.clone();
    spec.receiving[1].clear_mm = 40_000;
    let mut desk = Desk::new(spec);
    desk.assignments(vec![assignment(3, 0, 120 * MIN)]);
    let first = desk.approach(1, &[(1, 20_000), (2, 22_000)]);
    let second = desk.approach(2, &[(3, 21_000), (4, 21_000)]);
    desk.reserve(first, track(1), 50);
    let offers = [first, second].map(|train| {
        desk.fire(
            EventKey {
                target: train,
                ..at(0)
            },
            YardEvent::InboundOffered { train },
        )
    });
    let [yes, no] = offers.map(|r| next(&r));
    assert_eq!(
        yes.1,
        YardEvent::ReceivingAssigned {
            train: first,
            track: track(1)
        }
    );
    assert_eq!(no.1, YardEvent::ReceivingFull { train: second });
    let inspection = desk.fire(yes.0, yes.1);
    let before_hold = desk.state.clone();
    let held = desk.fire(no.0, no.1);
    assert_eq!(desk.state, before_hold);
    assert!(desk.slot(track(2)).cars.is_empty());
    assert_eq!(
        held.obs.as_slice(),
        [YardObs::Held {
            train: second,
            cause: "receiving track short by 2000 mm".into()
        }]
    );
    assert_eq!(desk.slot(track(1)).used_mm, 42_000);
    assert!(held.cars.is_empty());
    assert!(
        [car(3), car(4)]
            .iter()
            .all(|&k| desk.state.dwell(k).is_none())
    );
    desk.advance(&inspection);
    let clearance = desk.sort(first, 16 * MIN);
    let released = next(&clearance).0.t;
    desk.advance(&clearance);
    assert_eq!(desk.slot(track(1)).used_mm, 0);
    assert_eq!(desk.slot(track(3)).used_mm, 42_000);
    let received = desk.receive(second, track(1), released.get() + 1, 51);
    assert_eq!(received.cars.len(), 2);
    assert_eq!(desk.slot(track(1)).cars, [car(3), car(4)]);
    assert_eq!(desk.slot(track(1)).used_mm, 42_000);
    eprintln!(
        "one named assignment, 42000 mm held on approach, 2000 mm short. Grant 51 admitted only after independent clearance at {released:?}"
    );
}
