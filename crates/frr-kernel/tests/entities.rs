use frr_core::{
    key::{EntityKey, EntityKind, EntityKindRegistry, RailroadId},
    quantity::{Kg, Mm},
};
use frr_kernel::entity::{Car, CarLocation, Consist, EntityError, EntityRoster, RosterChange};

fn key(kind: u8, serial: u64) -> EntityKey {
    let registry = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(EntityKind::new_checked(kind, registry).unwrap(), serial).unwrap()
}

fn car(serial: u64) -> Car {
    Car {
        key: key(3, serial),
        tare: Kg::new(20_000 + serial),
        load: Kg::new(60_000 + serial),
        length: Mm::new(12_000 + serial),
    }
}

fn carrier() -> RailroadId {
    RailroadId::new_checked(7)
}

fn roster() -> EntityRoster {
    EntityRoster::new(
        [car(1), car(2), car(3)],
        [Consist { train: key(2, 1), cars: vec![car(3).key, car(1).key] }],
        [(car(2).key, carrier())],
    ).unwrap()
}

#[test]
fn ordered_roster_derives_gross_and_length_from_real_cars() {
    let roster = roster();
    assert_eq!(roster.train_mass(key(2, 1)).unwrap(), Kg::new(160_008));
    assert_eq!(roster.train_length(key(2, 1)).unwrap(), Mm::new(24_004));
    assert_eq!(roster.consist(key(2, 1)).unwrap().cars, vec![car(3).key, car(1).key]);
    assert_eq!(roster.location(car(2).key), Some(CarLocation::External(carrier())));
    assert_eq!(roster.cars().count(), 3);
    assert_eq!(roster.verify(), Ok(()));
}

#[test]
fn initialization_refuses_duplicate_or_unplaced_membership() {
    let a = car(1);
    let train = key(2, 1);
    assert_eq!(EntityRoster::new([a, a], [], []), Err(EntityError::DuplicateCar(a.key)));
    assert_eq!(EntityRoster::new([a], [], []), Err(EntityError::MissingLocation(a.key)));
    assert_eq!(
        EntityRoster::new([a], [Consist { train, cars: vec![a.key, a.key] }], []),
        Err(EntityError::DuplicateLocation(a.key)),
    );
    assert_eq!(
        EntityRoster::new([a], [Consist { train, cars: vec![a.key] }], [(a.key, carrier())]),
        Err(EntityError::DuplicateLocation(a.key)),
    );
    assert_eq!(
        EntityRoster::new([a], [Consist { train, cars: vec![key(3, 99)] }], []),
        Err(EntityError::UnknownCar(key(3, 99))),
    );
    assert_eq!(
        EntityRoster::new([a], [
            Consist { train, cars: vec![a.key] },
            Consist { train: key(2, 2), cars: vec![a.key] },
        ], []),
        Err(EntityError::DuplicateLocation(a.key)),
    );
}

#[test]
fn split_and_couple_preserve_order_mass_and_each_car_once() {
    let mut roster = roster();
    let before = roster.encode();
    let train = key(2, 1);
    let rear = key(2, 2);
    assert_eq!(
        roster.split(train, 1, rear).unwrap(),
        RosterChange::Split { front: train, rear, at: 1 },
    );
    assert_eq!(roster.location(car(1).key), Some(CarLocation::Train(rear)));
    assert_eq!(roster.location(car(3).key), Some(CarLocation::Train(train)));
    assert_eq!(roster.train_mass(train).unwrap().get() + roster.train_mass(rear).unwrap().get(), 160_008);
    assert_eq!(roster.train_length(train).unwrap().get() + roster.train_length(rear).unwrap().get(), 24_004);
    assert_eq!(roster.verify(), Ok(()));
    assert_eq!(roster.couple(train, rear).unwrap(), RosterChange::Coupled { front: train, rear });
    assert!(roster.consist(rear).is_none());
    assert_eq!(roster.encode(), before);
}

#[test]
fn rejected_edits_are_atomic() {
    let mut roster = roster();
    let before = roster.encode();
    let train = key(2, 1);
    for at in [0, 2, usize::MAX] {
        assert_eq!(roster.split(train, at, key(2, 2)), Err(EntityError::InvalidSplit));
        assert_eq!(roster.encode(), before);
    }
    assert_eq!(roster.split(train, 1, train), Err(EntityError::DuplicateTrain(train)));
    assert_eq!(roster.couple(train, train), Err(EntityError::DuplicateTrain(train)));
    assert_eq!(roster.couple(train, key(2, 99)), Err(EntityError::UnknownTrain(key(2, 99))));
    assert_eq!(roster.remove_car(car(1).key, carrier()), Err(EntityError::LocationMismatch(car(1).key)));
    assert_eq!(
        roster.assemble(Consist { train: key(2, 3), cars: vec![car(2).key, car(1).key] }, carrier()),
        Err(EntityError::LocationMismatch(car(1).key)),
    );
    assert_eq!(
        roster.assemble(Consist { train: key(2, 3), cars: vec![car(2).key] }, RailroadId::new_checked(8)),
        Err(EntityError::LocationMismatch(car(2).key)),
    );
    assert_eq!(roster.encode(), before);
    assert_eq!(roster.verify(), Ok(()));
}

#[test]
fn arrivals_assembly_release_and_removal_are_explicit() {
    let mut roster = roster();
    let arrived = car(4);
    assert_eq!(roster.add_car(arrived, carrier()).unwrap(), RosterChange::Arrived { car: arrived, custodian: carrier() });
    let consist = Consist { train: key(2, 2), cars: vec![car(2).key, arrived.key] };
    assert_eq!(roster.assemble(consist.clone(), carrier()).unwrap(), RosterChange::Assembled { consist: consist.clone(), custodian: carrier() });
    assert_eq!(roster.train_mass(consist.train).unwrap(), Kg::new(160_012));
    assert_eq!(roster.release(consist.train, carrier()).unwrap(), RosterChange::Released { consist, custodian: carrier() });
    assert_eq!(roster.remove_car(arrived.key, carrier()).unwrap(), RosterChange::Removed { car: arrived, custodian: carrier() });
    assert!(roster.car(arrived.key).is_none());
    assert!(roster.location(arrived.key).is_none());
    assert_eq!(roster.cars().count(), 3);
    assert_eq!(roster.verify(), Ok(()));
}

#[test]
fn invalid_mass_and_coupling_overflow_leave_state_intact() {
    let mut roster = roster();
    let before = roster.encode();
    let overmass = Car { tare: Kg::new(u64::MAX), load: Kg::new(1), ..car(8) };
    assert_eq!(roster.add_car(overmass, carrier()), Err(EntityError::Overflow));
    assert_eq!(roster.encode(), before);

    let large = Car { tare: Kg::new(1_u64 << 63), load: Kg::ZERO, ..car(1) };
    let large2 = Car { key: car(2).key, ..large };
    let mut roster = EntityRoster::new([large, large2], [
        Consist { train: key(2, 1), cars: vec![large.key] },
        Consist { train: key(2, 2), cars: vec![large2.key] },
    ], []).unwrap();
    let before = roster.encode();
    assert_eq!(roster.couple(key(2, 1), key(2, 2)), Err(EntityError::Overflow));
    assert_eq!(roster.encode(), before);
    assert_eq!(roster.verify(), Ok(()));
}

#[test]
fn canonical_restore_survives_split_and_future_transitions() {
    let mut original = roster();
    original.split(key(2, 1), 1, key(2, 9)).unwrap();
    let snapshot = original.encode();
    let mut restored = EntityRoster::restore(&snapshot).unwrap();
    assert_eq!(restored, original);
    assert_eq!(restored.digest(), original.digest());
    for state in [&mut original, &mut restored] {
        state.couple(key(2, 1), key(2, 9)).unwrap();
        state.release(key(2, 1), carrier()).unwrap();
        state.remove_car(car(1).key, carrier()).unwrap();
    }
    assert_eq!(restored, original);
}

#[test]
fn canonical_bytes_ignore_input_insertion_order_but_keep_car_order() {
    let a = roster();
    let b = EntityRoster::new(
        [car(3), car(2), car(1)],
        [Consist { train: key(2, 1), cars: vec![car(3).key, car(1).key] }],
        [(car(2).key, carrier())],
    ).unwrap();
    assert_eq!(a.encode(), b.encode());
    let c = EntityRoster::new(
        [car(1), car(2), car(3)],
        [Consist { train: key(2, 1), cars: vec![car(1).key, car(3).key] }],
        [(car(2).key, carrier())],
    ).unwrap();
    assert_ne!(a.digest(), c.digest());
}

#[test]
fn restore_refuses_bad_counts_membership_and_trailing_data() {
    let roster = EntityRoster::new([car(1)], [
        Consist { train: key(2, 1), cars: vec![car(1).key] },
    ], []).unwrap();
    let bytes = roster.encode();
    for end in 0..bytes.len() {
        assert!(EntityRoster::restore(&bytes[..end]).is_err(), "accepted truncated byte count {end}");
    }
    let mut extra = bytes.clone();
    extra.push(0);
    assert!(EntityRoster::restore(&extra).is_err());
    let header = b"frr-kernel/entity-roster/v1\0".len();
    let mut bad_count = bytes.clone();
    bad_count[header..header + 8].copy_from_slice(&u64::MAX.to_be_bytes());
    assert!(EntityRoster::restore(&bad_count).is_err());
    let mut mismatch = bytes.clone();
    let location_payload = header + 8 + 8 + 24 + 1;
    mismatch[location_payload..location_payload + 8].copy_from_slice(&key(2, 9).to_bytes());
    assert_eq!(EntityRoster::restore(&mismatch), Err(EntityError::LocationMismatch(car(1).key)));
}
