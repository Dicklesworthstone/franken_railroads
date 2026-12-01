use frr_core::{
    key::{EntityKey, EntityKindRegistry, SegId, UnitId},
    quantity::Mm,
};
use frr_kernel::authority::{
    AuthorityError, ClaimState, Direction, DirectionClaim, PhysicalAuthority, Reservation,
    SegmentSpec, UnitClaim, UnitSpec,
};

fn unit(id: u32) -> UnitId {
    UnitId::new_checked(id)
}
fn segment(id: u32) -> SegId {
    SegId::new_checked(id)
}
fn train(serial: u64) -> EntityKey {
    let registry = EntityKindRegistry::built_in().unwrap();
    EntityKey::new_checked(registry.kind(2).unwrap(), serial).unwrap()
}
fn specs() -> (Vec<UnitSpec>, Vec<SegmentSpec>) {
    let mut units = Vec::new();
    for id in [1, 2, 3, 10, 11, 20, 21, 22] {
        units.push(UnitSpec {
            id: unit(id),
            capacity: if id == 10 || id == 11 { 3 } else { 1 },
            clear_length: Mm::new(if id == 10 || id == 11 { 1500 } else { 100 }),
            segment: if id < 10 { Some(segment(1)) } else { None },
            conflicts: if id == 20 { vec![unit(21)] } else { vec![] },
        });
    }
    (
        units,
        vec![SegmentSpec {
            id: segment(1),
            forward_exit: unit(10),
            reverse_exit: unit(11),
        }],
    )
}
fn state() -> PhysicalAuthority {
    let (units, segments) = specs();
    PhysicalAuthority::new(units, segments).unwrap()
}
fn request(serial: u64, path: &[u32], exit: u32, mm: u64, direction: Direction) -> Reservation {
    let mut route: Vec<_> = path
        .iter()
        .map(|&id| UnitClaim {
            unit: unit(id),
            standing: false,
        })
        .collect();
    route.push(UnitClaim {
        unit: unit(exit),
        standing: true,
    });
    Reservation {
        train: train(serial),
        length: Mm::new(mm),
        route,
        directions: vec![DirectionClaim {
            segment: segment(1),
            direction,
        }],
    }
}
fn standalone(serial: u64, path: &[u32]) -> Reservation {
    Reservation {
        train: train(serial),
        length: Mm::new(50),
        route: path
            .iter()
            .map(|&id| UnitClaim {
                unit: unit(id),
                standing: false,
            })
            .collect(),
        directions: vec![],
    }
}

#[test]
fn final_receiving_failure_rolls_back_all_resources_and_counter() {
    let mut authority = state();
    let first = authority
        .reserve(request(1, &[1], 10, 900, Direction::Forward))
        .unwrap();
    let before = authority.canonical_bytes();
    assert_eq!(
        authority.reserve(request(2, &[2], 10, 700, Direction::Forward)),
        Err(AuthorityError::Clearance(unit(10)))
    );
    assert_eq!(
        authority.canonical_bytes(),
        before,
        "partial unit or direction acquisition changed state"
    );
    assert_eq!(authority.holders(unit(2)).count(), 0);
    let second = authority
        .reserve(request(2, &[2], 10, 600, Direction::Forward))
        .unwrap();
    assert_eq!(
        second.get(),
        first.get() + 1,
        "failed admission must not consume the grant sequence"
    );
    assert_eq!(
        authority.holders(unit(10)).collect::<Vec<_>>(),
        [first, second]
    );
    eprintln!(
        "atomic admission: a final receiving-length refusal leaves earlier resources and counter intact"
    );
}

#[test]
fn direction_membership_is_owned_and_shared_until_the_last_tail() {
    let mut authority = state();
    let a = authority
        .reserve(request(1, &[1, 2], 10, 600, Direction::Forward))
        .unwrap();
    let b = authority
        .reserve(request(2, &[3], 10, 500, Direction::Forward))
        .unwrap();
    assert_eq!(
        authority.segment_holders(segment(1)).collect::<Vec<_>>(),
        [a, b]
    );
    let before = authority.canonical_bytes();
    assert_eq!(
        authority.cancel_unused(b, train(1)),
        Err(AuthorityError::WrongTrain)
    );
    assert_eq!(authority.canonical_bytes(), before);
    authority.enter(a, unit(1), train(1)).unwrap();
    assert_eq!(
        authority.tail_clear(a, unit(1), train(1)),
        Err(AuthorityError::HeadNotBeyond(unit(1)))
    );
    assert_eq!(
        authority.cancel_unused(a, train(1)),
        Err(AuthorityError::AlreadyEntered)
    );
    authority.enter(a, unit(2), train(1)).unwrap();
    authority.tail_clear(a, unit(1), train(1)).unwrap();
    assert_eq!(
        authority.claim_state(a, unit(1)).unwrap(),
        ClaimState::Released
    );
    assert_eq!(
        authority.segment_holders(segment(1)).collect::<Vec<_>>(),
        [a, b],
        "one block release freed the entire segment claim"
    );
    authority.enter(a, unit(10), train(1)).unwrap();
    authority.tail_clear(a, unit(2), train(1)).unwrap();
    assert_eq!(
        authority.segment_holders(segment(1)).collect::<Vec<_>>(),
        [b],
        "one tail freed another grant's direction claim"
    );
    assert_eq!(
        authority.reserve(request(3, &[1], 11, 700, Direction::Reverse)),
        Err(AuthorityError::OpposingDirection(segment(1)))
    );
    authority.cancel_unused(b, train(2)).unwrap();
    let reverse = authority
        .reserve(request(3, &[1], 11, 700, Direction::Reverse))
        .unwrap();
    assert_eq!(
        authority.segment_holders(segment(1)).collect::<Vec<_>>(),
        [reverse]
    );
    assert_eq!(
        authority.holders(unit(10)).collect::<Vec<_>>(),
        [a],
        "unused cancellation freed occupied receiving space"
    );
    authority.tail_clear(a, unit(10), train(1)).unwrap();
    assert_eq!(
        authority.claim_state(a, unit(10)),
        Err(AuthorityError::UnknownGrant(a))
    );
    eprintln!(
        "same-direction members survive other trains' cancellation and actual rear clearance"
    );
}

#[test]
fn capacity_conflicts_and_whole_train_fit_are_independent() {
    let mut authority = state();
    let first = authority.reserve(standalone(1, &[20])).unwrap();
    let before = authority.canonical_bytes();
    assert_eq!(
        authority.reserve(standalone(2, &[22, 21])),
        Err(AuthorityError::Conflict {
            unit: unit(21),
            other: unit(20)
        })
    );
    assert_eq!(authority.canonical_bytes(), before);
    assert_eq!(authority.holders(unit(22)).count(), 0);
    assert_eq!(
        authority.reserve(standalone(3, &[20])),
        Err(AuthorityError::Capacity(unit(20)))
    );
    authority.cancel_unused(first, train(1)).unwrap();
    let inverse = authority.reserve(standalone(2, &[21])).unwrap();
    assert_eq!(
        authority.reserve(standalone(3, &[20])),
        Err(AuthorityError::Conflict {
            unit: unit(20),
            other: unit(21)
        })
    );
    authority.cancel_unused(inverse, train(2)).unwrap();
    // Long moving trains can occupy more than one short block, but the
    // far-end storage must fit their complete consist.
    assert!(
        authority
            .reserve(request(4, &[1, 2], 10, 1500, Direction::Forward))
            .is_ok()
    );
    assert_eq!(
        authority.reserve(request(5, &[3], 11, 1501, Direction::Reverse)),
        Err(AuthorityError::Clearance(unit(11)))
    );
}

#[test]
fn far_end_is_reserved_in_route_order_and_operations_reject_wrong_owner() {
    let mut authority = state();
    let mut wrong = request(1, &[1], 10, 100, Direction::Forward);
    wrong.route[1].standing = false;
    assert_eq!(
        authority.reserve(wrong.clone()),
        Err(AuthorityError::MissingExit {
            segment: segment(1),
            unit: unit(10)
        })
    );
    wrong.route[1].standing = true;
    wrong.route.swap(0, 1);
    assert_eq!(
        authority.reserve(wrong),
        Err(AuthorityError::MissingExit {
            segment: segment(1),
            unit: unit(10)
        })
    );
    let id = authority
        .reserve(request(1, &[1], 10, 100, Direction::Forward))
        .unwrap();
    let before = authority.canonical_bytes();
    assert_eq!(
        authority.enter(id, unit(1), train(2)),
        Err(AuthorityError::WrongTrain)
    );
    assert_eq!(
        authority.enter(id, unit(10), train(1)),
        Err(AuthorityError::EntryOrder(unit(10)))
    );
    assert_eq!(
        authority.tail_clear(id, unit(1), train(1)),
        Err(AuthorityError::TailOrder(unit(1)))
    );
    assert_eq!(authority.canonical_bytes(), before);
    authority.enter(id, unit(1), train(1)).unwrap();
    authority.enter(id, unit(10), train(1)).unwrap();
    authority.tail_clear(id, unit(1), train(1)).unwrap();
    assert_eq!(
        authority.claim_state(id, unit(10)),
        Ok(ClaimState::Occupied)
    );
}

#[test]
fn authority_snapshot_round_trip_preserves_occupied_and_unused_claims() {
    let mut authority = state();
    let a = authority
        .reserve(request(1, &[1, 2], 10, 600, Direction::Forward))
        .unwrap();
    let b = authority
        .reserve(request(2, &[3], 10, 500, Direction::Forward))
        .unwrap();
    authority.enter(a, unit(1), train(1)).unwrap();
    authority.enter(a, unit(2), train(1)).unwrap();
    authority.tail_clear(a, unit(1), train(1)).unwrap();
    let bytes = authority.canonical_bytes();
    let (units, segments) = specs();
    let mut restored =
        PhysicalAuthority::from_bytes(&bytes, units.clone(), segments.clone()).unwrap();
    assert_eq!(restored, authority);
    assert_eq!(restored.canonical_bytes(), bytes);
    restored.enter(a, unit(10), train(1)).unwrap();
    restored.tail_clear(a, unit(2), train(1)).unwrap();
    assert_eq!(
        restored.segment_holders(segment(1)).collect::<Vec<_>>(),
        [b]
    );
    assert_eq!(
        authority.segment_holders(segment(1)).collect::<Vec<_>>(),
        [a, b],
        "restore must fork state"
    );
    for n in 0..bytes.len() {
        assert!(
            PhysicalAuthority::from_bytes(&bytes[..n], units.clone(), segments.clone()).is_err(),
            "accepted truncated snapshot {n}"
        );
    }
    let mut suffix = bytes.clone();
    suffix.push(0);
    assert!(PhysicalAuthority::from_bytes(&suffix, units.clone(), segments.clone()).is_err());
    let mut different = units.clone();
    different[0].clear_length = Mm::new(101);
    assert_eq!(
        PhysicalAuthority::from_bytes(&bytes, different, segments.clone()),
        Err(AuthorityError::SpecMismatch)
    );
    let mut reordered = units;
    reordered.reverse();
    assert_eq!(
        PhysicalAuthority::new(reordered, segments)
            .unwrap()
            .specification_digest(),
        authority.specification_digest()
    );
}

#[test]
fn snapshot_rejects_forged_overcapacity_and_impossible_progress() {
    let mut authority = state();
    authority
        .reserve(request(1, &[1], 10, 600, Direction::Forward))
        .unwrap();
    authority
        .reserve(request(2, &[2], 10, 600, Direction::Forward))
        .unwrap();
    let mut forged = authority.canonical_bytes();
    let (mut units, segments) = specs();
    units
        .iter_mut()
        .find(|u| u.id == unit(10))
        .unwrap()
        .capacity = 1;
    let narrow = PhysicalAuthority::new(units.clone(), segments.clone()).unwrap();
    let tag_len = b"frr.kernel.physical-authority.v1\0".len();
    // Even if a file claims the current spec digest, rebuilding active
    // reservations must catch impossible resource states.
    forged[tag_len..tag_len + 32].copy_from_slice(narrow.specification_digest().as_bytes());
    assert_eq!(
        PhysicalAuthority::from_bytes(&forged, units, segments),
        Err(AuthorityError::InvalidSnapshot)
    );

    let (units, segments) = specs();
    let mut forged = authority.canonical_bytes();
    let first = tag_len + 32 + 8 + 8;
    // entered=0 and cleared=1 claims rear clearance without head entry.
    forged[first + 28..first + 32].copy_from_slice(&1u32.to_be_bytes());
    assert_eq!(
        PhysicalAuthority::from_bytes(&forged, units, segments),
        Err(AuthorityError::InvalidSnapshot)
    );
}

#[test]
fn unused_cancellation_releases_only_its_grant_and_never_reuses_id() {
    let mut authority = state();
    let a = authority
        .reserve(request(1, &[1], 10, 700, Direction::Forward))
        .unwrap();
    authority.cancel_unused(a, train(1)).unwrap();
    let b = authority
        .reserve(request(1, &[1], 11, 700, Direction::Reverse))
        .unwrap();
    assert!(b.get() > a.get());
    let before = authority.canonical_bytes();
    assert_eq!(
        authority.cancel_unused(a, train(1)),
        Err(AuthorityError::UnknownGrant(a))
    );
    assert_eq!(
        authority.tail_clear(a, unit(1), train(1)),
        Err(AuthorityError::UnknownGrant(a))
    );
    assert_eq!(authority.canonical_bytes(), before);
    assert_eq!(
        authority.segment_holders(segment(1)).collect::<Vec<_>>(),
        [b]
    );
}

#[test]
fn invalid_specs_and_nontrain_reservations_are_rejected() {
    let (units, segments) = specs();
    let mut duplicate = units.clone();
    duplicate.push(duplicate[0].clone());
    assert_eq!(
        PhysicalAuthority::new(duplicate, segments.clone()),
        Err(AuthorityError::InvalidSpec)
    );
    let mut missing = units.clone();
    missing[0].segment = Some(segment(99));
    assert_eq!(
        PhysicalAuthority::new(missing, segments.clone()),
        Err(AuthorityError::UnknownSegment(segment(99)))
    );
    let mut conflict = units.clone();
    conflict[0].conflicts.push(unit(999));
    assert_eq!(
        PhysicalAuthority::new(conflict, segments),
        Err(AuthorityError::InvalidSpec)
    );

    let mut authority = state();
    let mut invalid = request(1, &[1], 10, 100, Direction::Forward);
    let kinds = EntityKindRegistry::built_in().unwrap();
    invalid.train = EntityKey::new_checked(kinds.kind(3).unwrap(), 1).unwrap();
    assert_eq!(
        authority.reserve(invalid),
        Err(AuthorityError::InvalidReservation)
    );
    let mut duplicate = request(1, &[1], 10, 100, Direction::Forward);
    duplicate.directions.push(duplicate.directions[0]);
    assert_eq!(
        authority.reserve(duplicate),
        Err(AuthorityError::InvalidReservation)
    );
    assert_eq!(
        authority,
        state(),
        "invalid construction requests must not alter physical state"
    );
}
