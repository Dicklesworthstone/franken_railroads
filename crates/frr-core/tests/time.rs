use frr_core::{Digest, ids::*, key::*, quantity::DurationMs, time::*};

fn digest(byte: u8) -> Digest {
    Digest::from_bytes([byte; 32])
}
fn date(y: i32, m: u8, d: u8) -> CivilDate {
    CivilDate::new(y, m, d).unwrap()
}
fn principal() -> PrincipalRef {
    PrincipalRef {
        id: PrincipalId::new(7),
        kind: PrincipalKind::Human,
        registry_head: digest(2),
    }
}

#[test]
fn tick_checked() {
    eprintln!("checking signed tick and epoch overflow, including widened u64 duration addition");
    assert_eq!(
        Tick::new(i64::MAX).checked_add(DurationMs::new(1)),
        Err(TimeFault::Overflow)
    );
    assert_eq!(
        Tick::new(i64::MIN).checked_sub(Tick::new(1)),
        Err(TimeFault::Overflow)
    );
    assert_eq!(
        Tick::new(i64::MAX).checked_sub(Tick::new(-1)),
        Err(TimeFault::Overflow)
    );
    assert_eq!(
        Tick::new(i64::MIN).checked_add(DurationMs::new(u64::MAX)),
        Ok(Tick::new(i64::MAX))
    );
    assert_eq!(
        Tick::new(0).checked_add(DurationMs::new(u64::MAX)),
        Err(TimeFault::Overflow)
    );
    assert_eq!(
        Tick::new(-5).checked_add(DurationMs::new(9)),
        Ok(Tick::new(4))
    );
    assert_eq!(Tick::new(-5).checked_sub(Tick::new(9)), Ok(-14));
    assert_eq!(
        ScenarioEpoch::new(UtcMillis::new(i64::MAX), digest(1)).at(Tick::new(1)),
        Err(TimeFault::Overflow)
    );
    assert_eq!(
        ScenarioEpoch::new(UtcMillis::new(i64::MIN), digest(1)).at(Tick::new(-1)),
        Err(TimeFault::Overflow)
    );
    let epoch = ScenarioEpoch::new(UtcMillis::new(-86_400_000), digest(1));
    assert_eq!(epoch.at(Tick::new(86_400_000)), Ok(UtcMillis::new(0)));
    assert_eq!(epoch.tick_at(UtcMillis::new(0)), Ok(Tick::new(86_400_000)));
    assert_eq!(ScenarioEpoch::from_bytes(&epoch.to_bytes()).unwrap(), epoch);
    assert_ne!(
        epoch.id(),
        ScenarioEpoch::new(epoch.origin(), digest(2)).id(),
        "pinned calendar changes the epoch identity"
    );
    for value in [i64::MIN, -1, 0, 1, i64::MAX] {
        assert_eq!(
            Tick::from_bytes(&Tick::new(value).to_bytes()),
            Ok(Tick::new(value))
        );
        assert_eq!(
            UtcMillis::from_bytes(&UtcMillis::new(value).to_bytes()),
            Ok(UtcMillis::new(value))
        );
        assert_eq!(
            serde_json::from_str::<Tick>(&serde_json::to_string(&Tick::new(value)).unwrap())
                .unwrap(),
            Tick::new(value)
        );
    }
    assert_eq!(
        i64::MAX.wrapping_add(1),
        i64::MIN,
        "wrapping-add plant activates a far-future-to-past error"
    );
    for budget in [
        EventBudget {
            max_events: 1_000,
            max_tick: Some(Tick::new(500)),
        },
        EventBudget {
            max_events: 0,
            max_tick: None,
        },
    ] {
        assert_eq!(
            serde_json::from_str::<EventBudget>(&serde_json::to_string(&budget).unwrap()).unwrap(),
            budget
        );
    }
}

#[test]
fn tick_interval_half_open() {
    eprintln!("checking empty, inverted and adjacent half-open windows at construction and decode");
    assert_eq!(
        TickInterval::new(Tick::new(10), Tick::new(5)),
        Err(TimeFault::InvertedInterval)
    );
    let empty = TickInterval::new(Tick::new(5), Tick::new(5)).unwrap();
    assert!(empty.is_empty());
    assert!(!empty.contains(Tick::new(5)));
    let window = TickInterval::new(Tick::new(5), Tick::new(10)).unwrap();
    assert!(!window.is_empty());
    for (at, contains) in [(4, false), (5, true), (9, true), (10, false)] {
        assert_eq!(window.contains(Tick::new(at)), contains);
    }
    let adjacent = TickInterval::new(Tick::new(10), Tick::new(20)).unwrap();
    assert!(adjacent.contains(Tick::new(10)));
    assert!(serde_json::from_str::<TickInterval>(r#"{"start":10,"end":5}"#).is_err());
    assert_eq!(
        serde_json::from_str::<TickInterval>(r#"{"start":5,"end":10}"#).unwrap(),
        window
    );
    assert!(
        window.start <= Tick::new(10) && Tick::new(10) <= window.end,
        "closed-end plant activates the double-counted boundary"
    );
}

#[test]
fn civil_date_valid() {
    eprintln!(
        "checking Gregorian leap days, negative eras, day arithmetic, exact wire and range refusal"
    );
    assert!(CivilDate::new(2028, 2, 29).is_ok());
    for (y, m, d) in [
        (2027, 2, 29),
        (1900, 2, 29),
        (2100, 2, 29),
        (2026, 13, 1),
        (2026, 0, 1),
        (2026, 4, 31),
        (2026, 1, 0),
    ] {
        assert!(CivilDate::new(y, m, d).is_err(), "invalid date {y}-{m}-{d}");
    }
    assert_eq!(date(1970, 1, 1).days_since_unix_epoch(), 0);
    assert_eq!(date(1969, 12, 31).days_since_unix_epoch(), -1);
    assert_eq!(
        date(2000, 2, 29).start_of_day().unwrap().get(),
        951_782_400_000
    );
    assert_eq!(
        date(2028, 2, 28).checked_add_days(1).unwrap(),
        date(2028, 2, 29)
    );
    assert_eq!(
        date(2027, 2, 28).checked_add_days(1).unwrap(),
        date(2027, 3, 1)
    );
    assert_eq!(
        date(2026, 1, 1).checked_add_days(-1).unwrap(),
        date(2025, 12, 31)
    );
    for y in [
        i32::MIN,
        -400,
        -1,
        0,
        1,
        400,
        1600,
        1900,
        2000,
        2028,
        i32::MAX,
    ] {
        for m in [1, 2, 3, 12] {
            let value = date(y, m, 1);
            assert_eq!(
                CivilDate::from_unix_day(value.days_since_unix_epoch()).unwrap(),
                value
            );
            assert_eq!(CivilDate::from_bytes(&value.to_bytes()).unwrap(), value);
            assert_eq!(
                serde_json::from_str::<CivilDate>(&serde_json::to_string(&value).unwrap()).unwrap(),
                value
            );
        }
    }
    assert_eq!(
        date(i32::MAX, 12, 31).checked_add_days(1),
        Err(TimeFault::Overflow)
    );
    assert_eq!(
        date(i32::MIN, 1, 1).checked_add_days(-1),
        Err(TimeFault::Overflow)
    );
    assert_eq!(CivilDate::from_unix_day(i64::MAX), Err(TimeFault::Overflow));
    assert_eq!(
        date(i32::MAX, 1, 1).start_of_day(),
        Err(TimeFault::Overflow)
    );
    assert!(serde_json::from_str::<CivilDate>(r#"{"year":2027,"month":2,"day":29}"#).is_err());
    assert!(LocalTime::new(23, 59, 60, 0).is_err());
    assert!(LocalTime::new(24, 0, 0, 0).is_err());
    assert!(LocalTime::new(0, 60, 0, 0).is_err());
    assert!(LocalTime::new(0, 0, 0, 1000).is_err());
    assert_eq!(
        LocalTime::new(23, 59, 59, 999)
            .unwrap()
            .millis_since_midnight(),
        86_399_999
    );
}

#[test]
fn posix_no_leap_support() {
    eprintln!(
        "checking exact POSIX elapsed time only on admitted no-leap support and explicit refusal outside it"
    );
    let from = date(2026, 1, 1).start_of_day().unwrap();
    let to = date(2026, 2, 1).start_of_day().unwrap();
    let policy = ConversionPolicy::NoLeapInSupport { from, to };
    let inside = date(2026, 1, 2).start_of_day().unwrap();
    assert_eq!(
        TimeScale::PosixMs.elapsed(from, inside, policy),
        Ok(86_400_000)
    );
    assert_eq!(
        TimeScale::PosixMs.elapsed(inside, from, policy),
        Ok(-86_400_000)
    );
    assert_eq!(
        TimeScale::PosixMs.elapsed(from, to, policy),
        Ok(2_678_400_000)
    );
    assert_eq!(TimeScale::default(), TimeScale::PosixMs);
    assert_eq!(SmearFunctionId::from_registered(1).get(), 1);
    let leap_label = LocalDateTime::new(date(2016, 12, 31), LocalTime::new(23, 59, 59, 0).unwrap());
    assert_eq!(leap_label.date(), date(2016, 12, 31));
    assert_eq!(leap_label.time().second(), 59);
    for evidence in [
        TimeLabelEvidence::Ordinary,
        TimeLabelEvidence::LeapSecond { label: leap_label },
    ] {
        assert_eq!(
            serde_json::from_str::<TimeLabelEvidence>(&serde_json::to_string(&evidence).unwrap())
                .unwrap(),
            evidence
        );
    }
    assert_eq!(
        TimeScale::PosixMs.elapsed(UtcMillis::new(from.get() - 1), inside, policy),
        Err(TimeFault::ConversionNotImplemented)
    );
    assert_eq!(
        TimeScale::PosixMs.elapsed(from, UtcMillis::new(to.get() + 1), policy),
        Err(TimeFault::ConversionNotImplemented)
    );
    for scale in [
        TimeScale::Utc,
        TimeScale::Tai,
        TimeScale::Smeared {
            function: SmearFunctionId::from_registered(1),
        },
    ] {
        assert_eq!(
            scale.elapsed(from, inside, policy),
            Err(TimeFault::ConversionNotImplemented)
        );
    }
    assert_eq!(
        TimeScale::PosixMs.elapsed(
            from,
            inside,
            ConversionPolicy::LeapTable { table: digest(1) }
        ),
        Err(TimeFault::ConversionNotImplemented)
    );
    assert_eq!(
        TimeScale::PosixMs.elapsed(
            from,
            inside,
            ConversionPolicy::NoLeapInSupport { from: to, to: from }
        ),
        Err(TimeFault::InvertedInterval)
    );
}

mod wire {
    use super::*;
    #[test]
    fn roundtrip_sim_cursor() {
        eprintln!(
            "checking world, epoch, tick and committed frontier survive exact cursor encoding"
        );
        let cursor = SimCursor {
            world: WorldId::new(9),
            epoch: ScenarioEpochId::from_digest(digest(3)),
            tick: Tick::new(86_400_000),
            frontier: digest(4),
        };
        let bytes = cursor.to_bytes();
        assert_eq!(bytes.len(), 81);
        assert_eq!(&bytes[..9], &[1, 0, 0, 0, 0, 0, 0, 0, 9]);
        assert_eq!(&bytes[41..49], &[0, 0, 0, 0, 5, 38, 92, 0]);
        assert_eq!(SimCursor::from_bytes(&bytes).unwrap().to_bytes(), bytes);
        assert_eq!(
            serde_json::from_str::<SimCursor>(&serde_json::to_string(&cursor).unwrap()).unwrap(),
            cursor
        );
        for len in 0..81 {
            assert!(SimCursor::from_bytes(&bytes[..len]).is_err());
        }
        let mut wrong_world = bytes;
        wrong_world[0] = CompanyId::KIND_TAG;
        assert!(SimCursor::from_bytes(&wrong_world).is_err());
    }
    #[test]
    fn delivery_cursor_generation_none_vs_some() {
        eprintln!(
            "checking non-simulation delivery cannot collapse into simulated generation zero"
        );
        let none = DeliveryCursor {
            principal: principal(),
            generation: None,
            revision: BeliefRev(u64::MAX),
        };
        let some = DeliveryCursor {
            generation: Some(WorldGeneration(0)),
            ..none
        };
        assert_ne!(none, some);
        assert_ne!(none.to_bytes(), some.to_bytes());
        assert_eq!(none.to_bytes().len(), 47);
        assert_eq!(some.to_bytes().len(), 55);
        for cursor in [none, some] {
            let bytes = cursor.to_bytes();
            assert_eq!(DeliveryCursor::from_bytes(&bytes).unwrap(), cursor);
            assert_eq!(
                serde_json::from_str::<DeliveryCursor>(&serde_json::to_string(&cursor).unwrap())
                    .unwrap(),
                cursor
            );
            for len in 0..bytes.len() {
                assert!(DeliveryCursor::from_bytes(&bytes[..len]).is_err());
            }
            let mut trailing = bytes.clone();
            trailing.push(0);
            assert!(DeliveryCursor::from_bytes(&trailing).is_err());
        }
        let mut invalid = none.to_bytes();
        invalid[38] = 2;
        assert!(DeliveryCursor::from_bytes(&invalid).is_err());
        assert_eq!(
            none.generation.unwrap_or(WorldGeneration(0)),
            some.generation.unwrap(),
            "zero-generation plant erases this distinction"
        );
    }
    #[test]
    fn release_stamp_and_bounds() {
        eprintln!(
            "checking independent release/retrieval/witness facts and open/unbounded interval decoding"
        );
        let stamp = ReleaseStamp {
            released: Some(
                Bounds::new(
                    Bound::Closed(UtcMillis::new(5)),
                    Bound::Open(UtcMillis::new(10)),
                )
                .unwrap(),
            ),
            retrieval: Some(SourceArtifactRef::from_digest(digest(1))),
            witness: Some(AvailabilityWitnessRef::from_digest(digest(2))),
        };
        let stamps = [
            stamp,
            ReleaseStamp {
                released: None,
                ..stamp
            },
            ReleaseStamp {
                retrieval: None,
                ..stamp
            },
            ReleaseStamp {
                witness: None,
                ..stamp
            },
        ];
        for (i, value) in stamps.iter().enumerate() {
            let bytes = value.to_bytes();
            assert_eq!(ReleaseStamp::from_bytes(&bytes).unwrap(), *value);
            assert_eq!(
                serde_json::from_str::<ReleaseStamp>(&serde_json::to_string(value).unwrap())
                    .unwrap(),
                *value
            );
            for other in &stamps[..i] {
                assert_ne!(value, other);
                assert_ne!(bytes, other.to_bytes());
            }
            for len in 0..bytes.len() {
                assert!(ReleaseStamp::from_bytes(&bytes[..len]).is_err());
            }
        }
        let bounds = stamp.released.unwrap();
        assert!(bounds.contains(&UtcMillis::new(5)));
        assert!(!bounds.contains(&UtcMillis::new(10)));
        assert!(
            Bounds::new(
                Bound::Closed(UtcMillis::new(10)),
                Bound::Open(UtcMillis::new(5))
            )
            .is_err()
        );
        let half = Bounds::new(Bound::Unbounded, Bound::Closed(UtcMillis::new(5))).unwrap();
        assert!(half.contains(&UtcMillis::new(i64::MIN)));
        assert!(half.contains(&UtcMillis::new(5)));
        let equal_open = Bounds::new(
            Bound::Open(UtcMillis::new(5)),
            Bound::Closed(UtcMillis::new(5)),
        )
        .unwrap();
        assert!(!equal_open.contains(&UtcMillis::new(5)));
        assert!(
            serde_json::from_str::<Bounds<UtcMillis>>(
                r#"{"lower":{"Closed":10},"upper":{"Open":5}}"#
            )
            .is_err()
        );
        assert!(ReleaseStamp::from_bytes(&[8]).is_err());
        assert!(ReleaseStamp::from_bytes(&[1, 3, 0]).is_err());
    }
}

mod key {
    use super::*;
    #[test]
    fn event_key_order() {
        eprintln!(
            "checking total (tick, round, phase, target, origin, oseq) order independent of insertion order"
        );
        let registry = EntityKindRegistry::built_in().unwrap();
        let kind = registry.kind(3).unwrap();
        let a = EntityKey::new_checked(kind, 1).unwrap();
        let b = EntityKey::new_checked(kind, 2).unwrap();
        let base = EventKey {
            t: Tick::new(5),
            round: 0,
            phase: Phase::Grant,
            target: a,
            origin: a,
            oseq: 1,
        };
        assert!(
            EventKey {
                phase: Phase::Decision,
                ..base
            } < EventKey {
                round: 1,
                phase: Phase::Exogenous,
                ..base
            }
        );
        assert!(
            base < EventKey {
                phase: Phase::Yard,
                ..base
            }
        );
        let ordered = [
            base,
            EventKey { oseq: 2, ..base },
            EventKey { origin: b, ..base },
            EventKey { target: b, ..base },
            EventKey {
                phase: Phase::Yard,
                ..base
            },
            EventKey { round: 1, ..base },
            EventKey {
                t: Tick::new(6),
                ..base
            },
        ];
        let mut reversed = ordered.to_vec();
        reversed.reverse();
        reversed.sort();
        assert_eq!(reversed, ordered);
        for (tag, phase) in [
            Phase::Exogenous,
            Phase::InfraChange,
            Phase::Release,
            Phase::Movement,
            Phase::Grant,
            Phase::Yard,
            Phase::Crew,
            Phase::Decision,
            Phase::Observe,
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(u8::from(phase), tag as u8);
            assert_eq!(Phase::try_from(tag as u8).unwrap(), phase);
        }
        assert!(Phase::try_from(9).is_err());
        assert!(serde_json::from_str::<Phase>("255").is_err());
        let bytes = base.to_bytes();
        assert_eq!(EventKey::from_bytes(&bytes, registry).unwrap(), base);
        for len in 0..35 {
            assert!(EventKey::from_bytes(&bytes[..len], registry).is_err());
        }
        let mut bad = bytes;
        bad[10] = 9;
        assert!(EventKey::from_bytes(&bad, registry).is_err());
        // The kernel's minting-site invariant, deliberately a fixture helper:
        // uniqueness is stateful and is not claimed by the value's decoder.
        let mut minted = std::collections::BTreeSet::new();
        let mut mint = |key: EventKey| {
            if minted.insert((key.origin, key.oseq)) {
                Ok(key)
            } else {
                Err("duplicate origin sequence")
            }
        };
        assert!(mint(base).is_ok());
        assert!(
            mint(EventKey {
                phase: Phase::Yard,
                ..base
            })
            .is_err()
        );
        assert!(mint(EventKey { oseq: 2, ..base }).is_ok());
        let consist = ConsistRevision {
            train: a,
            rev: 3,
            digest: digest(9),
        };
        assert_eq!(
            serde_json::from_str::<ConsistRevision>(&serde_json::to_string(&consist).unwrap())
                .unwrap(),
            consist
        );
        assert_ne!(consist, ConsistRevision { rev: 4, ..consist });
    }
    #[test]
    fn dp_key_roundtrip_and_order() {
        eprintln!("checking decision priority and Crew/Power desk order with exact typed keys");
        let base = DpKey {
            world: WorldId::new(1),
            generation: WorldGeneration(2),
            raised_at: Tick::new(3),
            priority: 1,
            company: CompanyId::new(4),
            desk: DeskId::Crew(DistrictId::new(1)),
            seq: u64::MAX,
        };
        assert!(
            base < DpKey {
                priority: 2,
                ..base
            }
        );
        assert!(
            base < DpKey {
                desk: DeskId::Power(PoolId::new(1)),
                ..base
            }
        );
        for key in [
            base,
            DpKey {
                desk: DeskId::OpPlan,
                ..base
            },
            DpKey {
                desk: DeskId::Power(PoolId::new(1)),
                ..base
            },
        ] {
            let bytes = key.to_bytes();
            assert_eq!(DpKey::from_bytes(&bytes).unwrap(), key);
            assert_eq!(DpKey::from_bytes(&bytes).unwrap().to_bytes(), bytes);
            assert_eq!(
                serde_json::from_str::<DpKey>(&serde_json::to_string(&key).unwrap()).unwrap(),
                key
            );
            for len in 0..bytes.len() {
                assert!(DpKey::from_bytes(&bytes[..len]).is_err());
            }
        }
    }
}
