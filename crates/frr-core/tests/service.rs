use frr_core::{
    key::{RailroadId, ShipperSiteId, TrackId, YardId},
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
