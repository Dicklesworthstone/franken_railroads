use frr_core::{
    key::{BlockId, LeadId, RailroadId, ShipperSiteId, TrackEnd, TrackId, YardId},
    rng::{IntQuantileTable, QUANTILE_KNOTS, QuantizerId},
    service::*,
};

fn run(plan: u32, version: u32, symbol: u32, day: i32, section: u8) -> ServiceRun {
    ServiceRun {
        plan: PlanId::new(plan),
        version,
        service: ServiceSymbol::new(symbol),
        date: ServiceDate::new(day),
        section,
    }
}

#[test]
fn run_identity_and_order_freeze_all_five_fields() {
    let values = [
        run(0, 9, 9, 9, 9),
        run(1, 0, 9, 9, 9),
        run(1, 1, 0, 9, 9),
        run(1, 1, 1, -1, 9),
        run(1, 1, 1, 0, 0),
        run(1, 1, 1, 0, 1),
    ];
    assert!(values.windows(2).all(|pair| pair[0] < pair[1]));
    assert_eq!(
        values[3].to_bytes(),
        [
            0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0xff, 0xff, 0xff, 0xff, 9
        ]
    );
    for value in values {
        assert_eq!(ServiceRun::from_bytes(&value.to_bytes()), Ok(value));
    }
}

#[test]
fn week_time_and_weekday_bounds_apply_on_decode() {
    assert!(WeekTime::new(604_799_999).is_ok());
    for ms in [604_800_000, u32::MAX] {
        assert!(WeekTime::new(ms).is_err());
        assert!(WeekTime::from_bytes(&ms.to_be_bytes()).is_err());
    }
    assert!(ServiceDays::new(0x7f).is_ok());
    assert!(ServiceDays::from_bytes(&[0x80]).is_err());
}

#[test]
fn local_round_trip_includes_overnight_window_ordered_tracks_and_switch_law() {
    let values: Box<[i64]> = (0..QUANTILE_KNOTS as i64).collect();
    let law = QuantizerId::LINEAR_4097_FLOOR;
    let digest = IntQuantileTable::content_digest(&values, law).unwrap();
    let local = LocalService {
        symbol: ServiceSymbol::new(23),
        home: YardId::new(3),
        days: ServiceDays::new(0x40).unwrap(),
        on_duty: WeekTime::new(550_000_000).unwrap(),
        stops: vec![IndustryStop {
            customer: ShipperSiteId::new_checked(12),
            tracks: vec![TrackId::new_checked(8), TrackId::new_checked(1)],
            capacity_mm: 870_000,
            window: (
                WeekTime::new(590_000_000).unwrap(),
                WeekTime::new(6_000_000).unwrap(),
            ),
            switch_time: IntQuantileTable::new(values, law, digest).unwrap(),
        }],
        max_cars: 16,
        assignment: AssignmentRef {
            id: AssignmentId::new(9),
            version: 4,
        },
    };
    let bytes = local.to_bytes();
    assert_eq!(LocalService::from_bytes(&bytes).unwrap(), local);
    let mut corrupt = bytes.clone();
    let pos = corrupt
        .windows(32)
        .position(|w| w == digest.as_bytes())
        .unwrap();
    corrupt[pos] ^= 1;
    assert!(LocalService::from_bytes(&corrupt).is_err());
    let mut trailing = bytes;
    trailing.push(0);
    assert!(LocalService::from_bytes(&trailing).is_err());
    assert!(LocalService::from_bytes(&trailing[..18]).is_err());
}

#[test]
fn owner_class_tags_are_stable() {
    let rows = [
        (
            OwnerClass::Railroad(RailroadId::new_checked(42)),
            vec![0, 0, 0, 0, 42],
        ),
        (OwnerClass::Private, vec![1]),
        (OwnerClass::Pool, vec![2]),
    ];
    for (owner, bytes) in rows {
        assert_eq!(owner.to_bytes(), bytes);
        assert_eq!(OwnerClass::from_bytes(&bytes), Ok(owner));
    }
    assert!(OwnerClass::from_bytes(&[3]).is_err());
}

fn quantile_table(offset: i64) -> IntQuantileTable {
    let values: Box<[i64]> = (0..QUANTILE_KNOTS as i64).map(|v| v + offset).collect();
    let law = QuantizerId::LINEAR_4097_FLOOR;
    let digest = IntQuantileTable::content_digest(&values, law).unwrap();
    IntQuantileTable::new(values, law, digest).unwrap()
}

/// BDX-0011 test 1: canonical round trip of `ServiceRun` and its scalar/ref components
/// using the exact spec fixture `(plan=7, version=3, service=1201, date=-1, section=0)`.
#[test]
fn round_trip_service_run_and_scalars() {
    eprintln!(
        "checking hand-pinned canonical wire round trip for ServiceRun(7,3,1201,-1,0), scalars, and AssignmentRef"
    );
    let fixture = run(7, 3, 1201, -1, 0);
    let expected_bytes = [
        0, 0, 0, 7, 0, 0, 0, 3, 0, 0, 4, 0xb1, 0xff, 0xff, 0xff, 0xff, 0,
    ];
    assert_eq!(fixture.to_bytes(), expected_bytes);
    let decoded = ServiceRun::from_bytes(&expected_bytes).unwrap();
    assert_eq!(decoded, fixture);
    assert_eq!(decoded.to_bytes(), expected_bytes);
    assert!(ServiceRun::from_bytes(&expected_bytes[..16]).is_err());
    let mut extra = expected_bytes.to_vec();
    extra.push(0);
    assert_eq!(
        ServiceRun::from_bytes(&extra),
        Err(ServiceError::TrailingBytes)
    );

    assert_eq!(PlanId::new(7).to_bytes(), [0, 0, 0, 7]);
    assert_eq!(PlanId::from_bytes(&[0, 0, 0, 7]), Ok(PlanId::new(7)));
    assert_eq!(ServiceSymbol::new(1201).to_bytes(), [0, 0, 4, 0xb1]);
    assert_eq!(
        ServiceSymbol::from_bytes(&[0, 0, 4, 0xb1]),
        Ok(ServiceSymbol::new(1201))
    );
    assert_eq!(ServiceDate::new(-1).to_bytes(), [0xff, 0xff, 0xff, 0xff]);
    assert_eq!(
        ServiceDate::from_bytes(&[0xff, 0xff, 0xff, 0xff]),
        Ok(ServiceDate::new(-1))
    );
    assert_eq!(AssignmentId::new(9).to_bytes(), [0, 0, 0, 9]);
    assert_eq!(
        AssignmentId::from_bytes(&[0, 0, 0, 9]),
        Ok(AssignmentId::new(9))
    );

    let assign = AssignmentRef {
        id: AssignmentId::new(9),
        version: 4,
    };
    let assign_bytes = [0, 0, 0, 9, 0, 0, 0, 4];
    assert_eq!(assign.to_bytes(), assign_bytes);
    let assign_rt = AssignmentRef::from_bytes(&assign_bytes).unwrap();
    assert_eq!(assign_rt, assign);
    assert_eq!(assign_rt.to_bytes(), assign_bytes);
}

/// BDX-0011 test 1: canonical round trip of `OwnerClass`, `TrackEnd`, and yard track keys
/// (`YardId`, `TrackId`, `BlockId`, `LeadId`).
#[test]
fn round_trip_owner_class_and_yard_keys() {
    eprintln!(
        "checking hand-pinned canonical wire round trip for OwnerClass, TrackEnd, YardId, TrackId, BlockId, LeadId"
    );
    for (owner, bytes) in [
        (
            OwnerClass::Railroad(RailroadId::new_checked(42)),
            vec![0, 0, 0, 0, 42],
        ),
        (OwnerClass::Private, vec![1]),
        (OwnerClass::Pool, vec![2]),
    ] {
        assert_eq!(owner.to_bytes(), bytes);
        let decoded = OwnerClass::from_bytes(&bytes).unwrap();
        assert_eq!(decoded, owner);
        assert_eq!(decoded.to_bytes(), bytes);
    }

    assert_eq!(TrackEnd::A.to_bytes(), [0]);
    assert_eq!(TrackEnd::B.to_bytes(), [1]);
    assert_eq!(TrackEnd::from_bytes(&[0]), Ok(TrackEnd::A));
    assert_eq!(TrackEnd::from_bytes(&[1]), Ok(TrackEnd::B));
    assert!(TrackEnd::from_bytes(&[2]).is_err());

    let yard = YardId::new(3);
    assert_eq!(yard.to_bytes(), [13, 0, 0, 0, 3]);
    assert_eq!(YardId::from_bytes(&[13, 0, 0, 0, 3]), Ok(yard));

    let track = TrackId::new_checked(8);
    assert_eq!(track.to_bytes(), [0, 0, 0, 8]);
    assert_eq!(TrackId::from_bytes(&[0, 0, 0, 8]), Ok(track));

    let block = BlockId::new_checked(14);
    assert_eq!(block.to_bytes(), [0, 0, 0, 14]);
    assert_eq!(BlockId::from_bytes(&[0, 0, 0, 14]), Ok(block));

    let lead = LeadId::new_checked(2);
    assert_eq!(lead.to_bytes(), [0, 0, 0, 2]);
    assert_eq!(LeadId::from_bytes(&[0, 0, 0, 2]), Ok(lead));
}

/// BDX-0011 test 1: canonical round trip of a `LocalService` carrying two `IndustryStop`s.
#[test]
fn round_trip_local_service_two_stops() {
    eprintln!("checking byte-identical round trip for LocalService with two IndustryStops");
    let stop_one = IndustryStop {
        customer: ShipperSiteId::new_checked(101),
        tracks: vec![TrackId::new_checked(4), TrackId::new_checked(5)],
        capacity_mm: 450_000,
        window: (
            WeekTime::new(28_800_000).unwrap(),
            WeekTime::new(57_600_000).unwrap(),
        ),
        switch_time: quantile_table(10),
    };
    let stop_two = IndustryStop {
        customer: ShipperSiteId::new_checked(202),
        tracks: vec![TrackId::new_checked(9)],
        capacity_mm: 920_000,
        window: (
            WeekTime::new(597_600_000).unwrap(),
            WeekTime::new(7_200_000).unwrap(),
        ),
        switch_time: quantile_table(25),
    };
    let local = LocalService {
        symbol: ServiceSymbol::new(55),
        home: YardId::new(3),
        days: ServiceDays::new(0b0011_1111).unwrap(),
        on_duty: WeekTime::new(21_600_000).unwrap(),
        stops: vec![stop_one, stop_two],
        max_cars: 24,
        assignment: AssignmentRef {
            id: AssignmentId::new(11),
            version: 2,
        },
    };
    let bytes = local.to_bytes();
    let decoded = LocalService::from_bytes(&bytes).unwrap();
    assert_eq!(decoded, local);
    assert_eq!(decoded.stops.len(), 2);
    assert_eq!(decoded.to_bytes(), bytes);
}

/// BDX-0011 test 2: `ServiceRun` ordering golden over the exact bead sequence;
/// killed by `mut-run-order-date-first` (which orders `date` before `service`).
#[test]
fn service_run_order_golden() {
    eprintln!(
        "checking ServiceRun golden lexicographic order (plan, version, service, date, section)"
    );
    let expected = [
        run(7, 3, 1201, -1, 0),
        run(7, 3, 1201, 0, 0),
        run(7, 3, 1201, 0, 1),
        run(7, 3, 1202, -5, 0),
        run(7, 4, 1, -9, 0),
        run(8, 0, 0, 0, 0),
    ];
    for pair in expected.windows(2) {
        assert!(
            pair[0] < pair[1],
            "expected {:?} < {:?} in canonical ServiceRun order",
            pair[0],
            pair[1]
        );
    }
    let mut scrambled = expected.to_vec();
    scrambled.reverse();
    scrambled.sort();
    assert_eq!(scrambled, expected);
}

/// BDX-0011 test 3: `WeekTime` accepts `[0, 604_799_999]` and rejects `>= 604_800_000`
/// both at construction and at canonical decode.
#[test]
fn week_time_bounds() {
    eprintln!(
        "checking WeekTime bounds [0, 604_799_999] and rejection of 604_800_000 and u32::MAX"
    );
    let min = WeekTime::new(0).unwrap();
    assert_eq!(min.get(), 0);
    assert_eq!(min.to_bytes(), [0, 0, 0, 0]);
    assert_eq!(WeekTime::from_bytes(&[0, 0, 0, 0]), Ok(min));

    let max = WeekTime::new(604_799_999).unwrap();
    assert_eq!(max.get(), 604_799_999);
    assert_eq!(max.to_bytes(), [0x24, 0x0c, 0x83, 0xff]);
    assert_eq!(WeekTime::from_bytes(&[0x24, 0x0c, 0x83, 0xff]), Ok(max));

    assert_eq!(
        WeekTime::new(604_800_000),
        Err(WeekTimeError::InvalidField("week time"))
    );
    assert_eq!(
        WeekTime::new(u32::MAX),
        Err(WeekTimeError::InvalidField("week time"))
    );
    assert_eq!(
        WeekTime::from_bytes(&[0x24, 0x0c, 0x84, 0x00]),
        Err(WeekTimeError::InvalidField("week time"))
    );
    assert_eq!(
        WeekTime::from_bytes(&[0xff, 0xff, 0xff, 0xff]),
        Err(WeekTimeError::InvalidField("week time"))
    );
}

/// BDX-0011 test 4: `LocalService.days` (`ServiceDays`) accepts `0b0111_1111` and rejects bit 7 set.
#[test]
fn local_days_mask() {
    eprintln!(
        "checking ServiceDays weekday mask accepts 0b0111_1111 and rejects bit 7 set (0b1000_0000)"
    );
    let all_days = ServiceDays::new(0b0111_1111).unwrap();
    assert_eq!(all_days.get(), 0b0111_1111);
    assert_eq!(all_days.to_bytes(), [0x7f]);
    assert_eq!(ServiceDays::from_bytes(&[0x7f]), Ok(all_days));
    assert_eq!(
        ServiceDays::new(0b1000_0000),
        Err(ServiceError::InvalidField("service days"))
    );
    assert_eq!(
        ServiceDays::from_bytes(&[0x80]),
        Err(ServiceError::InvalidField("service days"))
    );
    assert_eq!(
        ServiceDays::new(0xff),
        Err(ServiceError::InvalidField("service days"))
    );
}

/// BDX-0011 test 5: overnight `IndustryStop.window` `(Sunday 22:00, Monday 02:00)` is legal data.
#[test]
fn window_wrap_is_data() {
    eprintln!(
        "checking IndustryStop.window preserves Sunday 22:00 -> Monday 02:00 without reordering"
    );
    let sun_22 = WeekTime::new(597_600_000).unwrap();
    let mon_02 = WeekTime::new(7_200_000).unwrap();
    assert_eq!(sun_22.to_bytes(), [0x23, 0x9e, 0xa7, 0x00]);
    assert_eq!(mon_02.to_bytes(), [0x00, 0x6d, 0xdd, 0x00]);
    let stop = IndustryStop {
        customer: ShipperSiteId::new_checked(77),
        tracks: vec![TrackId::new_checked(3)],
        capacity_mm: 500_000,
        window: (sun_22, mon_02),
        switch_time: quantile_table(0),
    };
    let bytes = stop.to_bytes();
    let decoded = IndustryStop::from_bytes(&bytes).unwrap();
    assert_eq!(decoded, stop);
    assert_eq!(decoded.window.0.get(), 597_600_000);
    assert_eq!(decoded.window.1.get(), 7_200_000);
    assert_eq!(decoded.to_bytes(), bytes);
}
