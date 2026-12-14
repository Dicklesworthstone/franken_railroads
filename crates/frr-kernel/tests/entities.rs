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
        [Consist {
            train: key(2, 1),
            cars: vec![car(3).key, car(1).key],
        }],
        [(car(2).key, carrier())],
    )
    .unwrap()
}

#[test]
fn ordered_roster_derives_gross_and_length_from_real_cars() {
    let roster = roster();
    assert_eq!(roster.train_mass(key(2, 1)).unwrap(), Kg::new(160_008));
    assert_eq!(roster.train_length(key(2, 1)).unwrap(), Mm::new(24_004));
    assert_eq!(
        roster.consist(key(2, 1)).unwrap().cars,
        vec![car(3).key, car(1).key]
    );
    assert_eq!(
        roster.location(car(2).key),
        Some(CarLocation::External(carrier()))
    );
    assert_eq!(roster.cars().count(), 3);
    assert_eq!(roster.verify(), Ok(()));
}

#[test]
fn initialization_refuses_duplicate_or_unplaced_membership() {
    let a = car(1);
    let train = key(2, 1);
    assert_eq!(
        EntityRoster::new([a, a], [], []),
        Err(EntityError::DuplicateCar(a.key))
    );
    assert_eq!(
        EntityRoster::new([a], [], []),
        Err(EntityError::MissingLocation(a.key))
    );
    assert_eq!(
        EntityRoster::new(
            [a],
            [Consist {
                train,
                cars: vec![a.key, a.key]
            }],
            []
        ),
        Err(EntityError::DuplicateLocation(a.key)),
    );
    assert_eq!(
        EntityRoster::new(
            [a],
            [Consist {
                train,
                cars: vec![a.key]
            }],
            [(a.key, carrier())]
        ),
        Err(EntityError::DuplicateLocation(a.key)),
    );
    assert_eq!(
        EntityRoster::new(
            [a],
            [Consist {
                train,
                cars: vec![key(3, 99)]
            }],
            []
        ),
        Err(EntityError::UnknownCar(key(3, 99))),
    );
    assert_eq!(
        EntityRoster::new(
            [a],
            [
                Consist {
                    train,
                    cars: vec![a.key]
                },
                Consist {
                    train: key(2, 2),
                    cars: vec![a.key]
                },
            ],
            []
        ),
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
        RosterChange::Split {
            front: train,
            rear,
            at: 1
        },
    );
    assert_eq!(roster.location(car(1).key), Some(CarLocation::Train(rear)));
    assert_eq!(roster.location(car(3).key), Some(CarLocation::Train(train)));
    assert_eq!(
        roster.train_mass(train).unwrap().get() + roster.train_mass(rear).unwrap().get(),
        160_008
    );
    assert_eq!(
        roster.train_length(train).unwrap().get() + roster.train_length(rear).unwrap().get(),
        24_004
    );
    assert_eq!(roster.verify(), Ok(()));
    assert_eq!(
        roster.couple(train, rear).unwrap(),
        RosterChange::Coupled { front: train, rear }
    );
    assert!(roster.consist(rear).is_none());
    assert_eq!(roster.encode(), before);
}

#[test]
fn rejected_edits_are_atomic() {
    let mut roster = roster();
    let before = roster.encode();
    let train = key(2, 1);
    for at in [0, 2, usize::MAX] {
        assert_eq!(
            roster.split(train, at, key(2, 2)),
            Err(EntityError::InvalidSplit)
        );
        assert_eq!(roster.encode(), before);
    }
    assert_eq!(
        roster.split(train, 1, train),
        Err(EntityError::DuplicateTrain(train))
    );
    assert_eq!(
        roster.couple(train, train),
        Err(EntityError::DuplicateTrain(train))
    );
    assert_eq!(
        roster.couple(train, key(2, 99)),
        Err(EntityError::UnknownTrain(key(2, 99)))
    );
    assert_eq!(
        roster.remove_car(car(1).key, carrier()),
        Err(EntityError::LocationMismatch(car(1).key))
    );
    assert_eq!(
        roster.assemble(
            Consist {
                train: key(2, 3),
                cars: vec![car(2).key, car(1).key]
            },
            carrier()
        ),
        Err(EntityError::LocationMismatch(car(1).key)),
    );
    assert_eq!(
        roster.assemble(
            Consist {
                train: key(2, 3),
                cars: vec![car(2).key]
            },
            RailroadId::new_checked(8)
        ),
        Err(EntityError::LocationMismatch(car(2).key)),
    );
    assert_eq!(roster.encode(), before);
    assert_eq!(roster.verify(), Ok(()));
}

#[test]
fn arrivals_assembly_release_and_removal_are_explicit() {
    let mut roster = roster();
    let arrived = car(4);
    assert_eq!(
        roster.add_car(arrived, carrier()).unwrap(),
        RosterChange::Arrived {
            car: arrived,
            custodian: carrier()
        }
    );
    let consist = Consist {
        train: key(2, 2),
        cars: vec![car(2).key, arrived.key],
    };
    assert_eq!(
        roster.assemble(consist.clone(), carrier()).unwrap(),
        RosterChange::Assembled {
            consist: consist.clone(),
            custodian: carrier()
        }
    );
    assert_eq!(roster.train_mass(consist.train).unwrap(), Kg::new(160_012));
    assert_eq!(
        roster.release(consist.train, carrier()).unwrap(),
        RosterChange::Released {
            consist,
            custodian: carrier()
        }
    );
    assert_eq!(
        roster.remove_car(arrived.key, carrier()).unwrap(),
        RosterChange::Removed {
            car: arrived,
            custodian: carrier()
        }
    );
    assert!(roster.car(arrived.key).is_none());
    assert!(roster.location(arrived.key).is_none());
    assert_eq!(roster.cars().count(), 3);
    assert_eq!(roster.verify(), Ok(()));
}

#[test]
fn invalid_mass_and_coupling_overflow_leave_state_intact() {
    let mut roster = roster();
    let before = roster.encode();
    let overmass = Car {
        tare: Kg::new(u64::MAX),
        load: Kg::new(1),
        ..car(8)
    };
    assert_eq!(
        roster.add_car(overmass, carrier()),
        Err(EntityError::Overflow)
    );
    assert_eq!(roster.encode(), before);

    let large = Car {
        tare: Kg::new(1_u64 << 63),
        load: Kg::ZERO,
        ..car(1)
    };
    let large2 = Car {
        key: car(2).key,
        ..large
    };
    let mut roster = EntityRoster::new(
        [large, large2],
        [
            Consist {
                train: key(2, 1),
                cars: vec![large.key],
            },
            Consist {
                train: key(2, 2),
                cars: vec![large2.key],
            },
        ],
        [],
    )
    .unwrap();
    let before = roster.encode();
    assert_eq!(
        roster.couple(key(2, 1), key(2, 2)),
        Err(EntityError::Overflow)
    );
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
        [Consist {
            train: key(2, 1),
            cars: vec![car(3).key, car(1).key],
        }],
        [(car(2).key, carrier())],
    )
    .unwrap();
    assert_eq!(a.encode(), b.encode());
    let c = EntityRoster::new(
        [car(1), car(2), car(3)],
        [Consist {
            train: key(2, 1),
            cars: vec![car(1).key, car(3).key],
        }],
        [(car(2).key, carrier())],
    )
    .unwrap();
    assert_ne!(a.digest(), c.digest());
}

#[test]
fn restore_refuses_bad_counts_membership_and_trailing_data() {
    let roster = EntityRoster::new(
        [car(1)],
        [Consist {
            train: key(2, 1),
            cars: vec![car(1).key],
        }],
        [],
    )
    .unwrap();
    let bytes = roster.encode();
    for end in 0..bytes.len() {
        assert!(
            EntityRoster::restore(&bytes[..end]).is_err(),
            "accepted truncated byte count {end}"
        );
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
    assert_eq!(
        EntityRoster::restore(&mismatch),
        Err(EntityError::LocationMismatch(car(1).key))
    );
}

#[test]
fn locomotive_only_registration_keeps_cars_conserved_and_empty_freight_invalid() {
    let mut roster = roster();
    let before = roster.encode();
    let train = key(2, 8);
    let empty = Consist {
        train,
        cars: vec![],
    };
    assert_eq!(
        EntityRoster::new([], [empty.clone()], []),
        Err(EntityError::EmptyConsist(train))
    );
    assert_eq!(
        roster.assemble(empty, carrier()),
        Err(EntityError::EmptyConsist(train))
    );
    assert_eq!(roster.encode(), before);
    assert_eq!(
        roster.assemble_locomotive_only(train),
        Ok(RosterChange::LocomotiveOnlyAssembled { train })
    );
    assert!(roster.is_locomotive_only(train));
    assert!(!roster.is_locomotive_only(key(2, 1)));
    assert!(!roster.is_locomotive_only(key(2, 99)));
    assert_eq!(roster.consist(train).unwrap().cars, Vec::<EntityKey>::new());
    assert_eq!(roster.train_mass(train).unwrap(), Kg::ZERO);
    assert_eq!(roster.train_length(train).unwrap(), Mm::ZERO);
    assert_eq!(roster.cars().count(), 3);
    assert_eq!(roster.verify(), Ok(()));
    assert_eq!(
        roster.assemble_locomotive_only(train),
        Err(EntityError::DuplicateTrain(train))
    );
    assert_eq!(
        roster.assemble_locomotive_only(car(8).key),
        Err(EntityError::WrongKind {
            key: car(8).key,
            expected: 2
        })
    );
    roster.release(train, carrier()).unwrap();
    assert_eq!(
        roster.encode(),
        before,
        "ordinary rosters retain their exact v1 bytes"
    );
    eprintln!(
        "explicit locomotive-only registration adds no freight car and does not admit an ordinary empty consist"
    );
}

#[test]
fn locomotive_only_identity_cannot_be_repurposed_by_freight_work() {
    use frr_kernel::entity::SwitchWork;
    let mut roster = roster();
    let light = key(2, 8);
    roster.assemble_locomotive_only(light).unwrap();
    let before = roster.encode();
    assert_eq!(
        roster.split(light, 0, key(2, 9)),
        Err(EntityError::LocomotiveOnly(light))
    );
    assert_eq!(
        roster.couple(light, key(2, 1)),
        Err(EntityError::LocomotiveOnly(light))
    );
    assert_eq!(
        roster.couple(key(2, 1), light),
        Err(EntityError::LocomotiveOnly(light))
    );
    assert_eq!(
        roster.switch(&SwitchWork {
            train: light,
            after: None,
            set_out: vec![],
            pick_up: vec![car(2).key],
            custodian: carrier(),
        }),
        Err(EntityError::LocomotiveOnly(light))
    );
    assert_eq!(roster.encode(), before);
    assert_eq!(roster.verify(), Ok(()));
    eprintln!(
        "a marked positioning train refuses pickup, coupling and splitting atomically, preserving every freight car"
    );
}

#[test]
fn locomotive_only_wire_marker_is_explicit_canonical_and_not_legacy_empty_freight() {
    let mut light_roster = EntityRoster::new([], [], []).unwrap();
    let legacy_empty = light_roster.encode();
    let train = key(2, 8);
    light_roster.assemble_locomotive_only(train).unwrap();
    let bytes = light_roster.encode();
    let v1 = b"frr-kernel/entity-roster/v1\0";
    let v2 = b"frr-kernel/entity-roster/v2\0";
    assert!(legacy_empty.starts_with(v1));
    assert!(bytes.starts_with(v2));
    assert_eq!(EntityRoster::restore(&bytes).unwrap(), light_roster);
    for end in 0..bytes.len() {
        assert!(
            EntityRoster::restore(&bytes[..end]).is_err(),
            "truncated at {end}"
        );
    }
    let marker = v2.len() + 8 + 8 + 8;
    for tag in [0, 2, 255] {
        let mut changed = bytes.clone();
        changed[marker] = tag;
        assert!(
            EntityRoster::restore(&changed).is_err(),
            "changed formation tag {tag}"
        );
    }
    let mut without_marker = v1.to_vec();
    without_marker.extend(0u64.to_be_bytes());
    without_marker.extend(1u64.to_be_bytes());
    without_marker.extend(train.to_bytes());
    without_marker.extend(0u64.to_be_bytes());
    assert_eq!(
        EntityRoster::restore(&without_marker),
        Err(EntityError::EmptyConsist(train))
    );
    let mut noncanonical = legacy_empty;
    noncanonical[..v2.len()].copy_from_slice(v2);
    assert_eq!(
        EntityRoster::restore(&noncanonical),
        Err(EntityError::InvalidWire)
    );
    let mut mixed = roster();
    mixed.assemble_locomotive_only(train).unwrap();
    assert_eq!(EntityRoster::restore(&mixed.encode()).unwrap(), mixed);
    eprintln!(
        "v2 records preserve explicit locomotive-only identities; ordinary v1 and malformed unmarked empty trains cannot acquire that meaning"
    );
}

#[test]
fn freight_formation_waits_for_real_cars_under_its_declared_custodian() {
    use frr_kernel::entity::SwitchWork;
    let mut roster = roster();
    let before = roster.encode();
    let train = key(2, 8);
    assert_eq!(
        roster.begin_formation(train, carrier()),
        Ok(RosterChange::FormationStarted {
            train,
            custodian: carrier(),
        })
    );
    assert!(roster.is_forming(train));
    assert!(!roster.is_locomotive_only(train));
    assert_eq!(roster.formation_custodian(train), Some(carrier()));
    assert_eq!(roster.train_mass(train), Ok(Kg::ZERO));
    assert_eq!(roster.train_length(train), Ok(Mm::ZERO));
    assert_eq!(roster.cars().count(), 3);
    assert_eq!(roster.verify(), Ok(()));
    let pending = roster.encode();
    assert_eq!(
        roster.begin_formation(train, carrier()),
        Err(EntityError::DuplicateTrain(train))
    );
    assert_eq!(
        roster.split(train, 0, key(2, 9)),
        Err(EntityError::UnformedTrain(train))
    );
    assert_eq!(
        roster.couple(train, key(2, 1)),
        Err(EntityError::UnformedTrain(train))
    );
    assert_eq!(
        roster.couple(key(2, 1), train),
        Err(EntityError::UnformedTrain(train))
    );
    assert_eq!(roster.encode(), pending);

    let pickup = SwitchWork {
        train,
        after: None,
        set_out: vec![],
        pick_up: vec![car(2).key],
        custodian: carrier(),
    };
    for (cars, expected) in [
        (vec![car(1).key], EntityError::LocationMismatch(car(1).key)),
        (
            vec![car(2).key, car(2).key],
            EntityError::DuplicateLocation(car(2).key),
        ),
        (vec![car(99).key], EntityError::UnknownCar(car(99).key)),
    ] {
        assert_eq!(
            roster.switch(&SwitchWork {
                pick_up: cars,
                ..pickup.clone()
            }),
            Err(expected)
        );
        assert_eq!(
            roster.encode(),
            pending,
            "failed formation must retain every car and its original custody"
        );
    }
    let foreign = RailroadId::new_checked(9);
    assert_eq!(
        roster.switch(&SwitchWork {
            custodian: foreign,
            ..pickup.clone()
        }),
        Err(EntityError::FormationCustodian {
            train,
            expected: carrier(),
            actual: foreign
        })
    );
    assert_eq!(roster.encode(), pending);
    roster.switch(&pickup).unwrap();
    assert!(!roster.is_forming(train));
    assert_eq!(roster.formation_custodian(train), None);
    assert_eq!(roster.consist(train).unwrap().cars, [car(2).key]);
    assert_eq!(
        roster.train_mass(train).unwrap(),
        car(2).gross_mass().unwrap()
    );
    assert_eq!(roster.train_length(train).unwrap(), car(2).length);
    assert_eq!(roster.cars().count(), 3);
    assert_eq!(roster.verify(), Ok(()));
    roster
        .switch(&SwitchWork {
            set_out: pickup.pick_up.clone(),
            pick_up: vec![],
            ..pickup
        })
        .unwrap();
    assert!(
        roster.consist(train).is_none(),
        "the completed freight train retires at its final setout"
    );
    assert_eq!(roster.encode(), before);
    eprintln!(
        "formation creates no car, refuses duplicate or foreign stock atomically, and ends only on an actual pickup"
    );
}

#[test]
fn forming_train_snapshots_preserve_custodian_without_changing_legacy_rosters() {
    let mut formation = EntityRoster::new([], [], []).unwrap();
    let train = key(2, 8);
    formation.begin_formation(train, carrier()).unwrap();
    let bytes = formation.encode();
    let v3 = b"frr-kernel/entity-roster/v3\0";
    assert!(bytes.starts_with(v3));
    assert_eq!(EntityRoster::restore(&bytes).unwrap(), formation);
    for end in 0..bytes.len() {
        assert!(
            EntityRoster::restore(&bytes[..end]).is_err(),
            "truncated formation at {end}"
        );
    }
    let marker = v3.len() + 8 + 8 + 8;
    for tag in [0, 1, 3, 255] {
        let mut altered = bytes.clone();
        altered[marker] = tag;
        assert!(
            EntityRoster::restore(&altered).is_err(),
            "formation cannot acquire train kind {tag}"
        );
    }
    let mut with_car = bytes.clone();
    let count = marker + 1 + 4;
    with_car[count..count + 8].copy_from_slice(&1_u64.to_be_bytes());
    with_car.extend(car(1).key.to_bytes());
    assert_eq!(
        EntityRoster::restore(&with_car),
        Err(EntityError::UnformedTrain(train))
    );
    let mut old_tag = bytes.clone();
    old_tag[..v3.len()].copy_from_slice(b"frr-kernel/entity-roster/v2\0");
    assert_eq!(
        EntityRoster::restore(&old_tag),
        Err(EntityError::InvalidWire)
    );

    let mut mixed = roster();
    mixed.assemble_locomotive_only(key(2, 9)).unwrap();
    let old = mixed.encode();
    mixed.begin_formation(train, carrier()).unwrap();
    assert_eq!(EntityRoster::restore(&mixed.encode()).unwrap(), mixed);
    mixed.release(train, carrier()).unwrap();
    assert_eq!(
        mixed.encode(),
        old,
        "a cancelled formation leaves exact preexisting v2 bytes"
    );
    let mut noncanonical = old;
    noncanonical[..v3.len()].copy_from_slice(v3);
    assert_eq!(
        EntityRoster::restore(&noncanonical),
        Err(EntityError::InvalidWire)
    );
    eprintln!(
        "v3 preserves pending formation custody, rejects nonempty and malformed formation records, and keeps v1/v2 canonical bytes"
    );
}

#[test]
fn intermediate_stop_exchanges_the_named_cut_and_final_setout_retires_train() {
    use frr_kernel::entity::SwitchWork;
    let mut roster = roster();
    let train = key(2, 1);
    let work = SwitchWork {
        train,
        after: Some(car(3).key),
        set_out: vec![car(1).key],
        pick_up: vec![car(2).key],
        custodian: carrier(),
    };
    roster.switch(&work).unwrap();
    assert_eq!(
        roster.consist(train).unwrap().cars,
        [car(3).key, car(2).key]
    );
    assert_eq!(
        roster.location(car(1).key),
        Some(CarLocation::External(carrier()))
    );
    assert_eq!(roster.location(car(2).key), Some(CarLocation::Train(train)));
    assert_eq!(roster.train_mass(train).unwrap().get(), 160_010);
    assert_eq!(roster.train_length(train).unwrap().get(), 24_005);
    assert_eq!(EntityRoster::restore(&roster.encode()).unwrap(), roster);
    assert_eq!(roster.verify(), Ok(()));
    roster
        .switch(&SwitchWork {
            train,
            after: None,
            set_out: vec![car(3).key, car(2).key],
            pick_up: vec![],
            custodian: carrier(),
        })
        .unwrap();
    assert!(roster.consist(train).is_none());
    assert!(
        roster
            .cars()
            .all(|car| roster.location(car.key) == Some(CarLocation::External(carrier())))
    );
    assert_eq!(roster.verify(), Ok(()));
}

#[test]
fn stale_cuts_duplicate_pickups_and_wrong_custody_roll_back_the_whole_stop() {
    use frr_kernel::entity::SwitchWork;
    let mut roster = roster();
    let train = key(2, 1);
    let before = roster.encode();
    let work = SwitchWork {
        train,
        after: None,
        set_out: vec![car(3).key],
        pick_up: vec![car(2).key],
        custodian: carrier(),
    };
    for (invalid, fault) in [
        (
            SwitchWork {
                after: Some(car(2).key),
                ..work.clone()
            },
            EntityError::CutMismatch(train),
        ),
        (
            SwitchWork {
                set_out: vec![car(1).key],
                ..work.clone()
            },
            EntityError::CutMismatch(train),
        ),
        (
            SwitchWork {
                pick_up: vec![car(2).key; 2],
                ..work.clone()
            },
            EntityError::DuplicateLocation(car(2).key),
        ),
        (
            SwitchWork {
                custodian: RailroadId::new_checked(99),
                ..work.clone()
            },
            EntityError::LocationMismatch(car(2).key),
        ),
        (
            SwitchWork {
                pick_up: vec![],
                set_out: vec![],
                ..work
            },
            EntityError::EmptySwitchWork,
        ),
    ] {
        assert_eq!(roster.switch(&invalid), Err(fault));
        assert_eq!(roster.encode(), before);
    }
}

#[test]
fn heavy_pickup_is_checked_against_the_post_setout_mass() {
    use frr_kernel::entity::SwitchWork;
    let heavy = Car {
        tare: Kg::new(u64::MAX),
        load: Kg::ZERO,
        ..car(1)
    };
    let replacement = Car {
        key: car(2).key,
        ..heavy
    };
    let train = key(2, 1);
    let mut roster = EntityRoster::new(
        [heavy, replacement],
        [Consist {
            train,
            cars: vec![heavy.key],
        }],
        [(replacement.key, carrier())],
    )
    .unwrap();
    let before = roster.encode();
    let work = SwitchWork {
        train,
        after: None,
        set_out: vec![],
        pick_up: vec![replacement.key],
        custodian: carrier(),
    };
    assert_eq!(roster.switch(&work), Err(EntityError::Overflow));
    assert_eq!(roster.encode(), before);
    roster
        .switch(&SwitchWork {
            set_out: vec![heavy.key],
            ..work
        })
        .unwrap();
    assert_eq!(roster.consist(train).unwrap().cars, [replacement.key]);
    assert_eq!(roster.train_mass(train).unwrap(), Kg::new(u64::MAX));
    assert_eq!(roster.verify(), Ok(()));
}
