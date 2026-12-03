use frr_core::{ContentHash, Digest, time::*};

fn date(year: i32, month: u8, day: u8) -> CivilDate {
    CivilDate::new(year, month, day).unwrap()
}
fn time(hour: u8, minute: u8) -> LocalTime {
    LocalTime::new(hour, minute, 0, 0).unwrap()
}
fn local(year: i32, month: u8, day: u8, hour: u8, minute: u8) -> LocalDateTime {
    LocalDateTime::new(date(year, month, day), time(hour, minute))
}
fn utc(year: i32, month: u8, day: u8, hour: u8, minute: u8) -> UtcMillis {
    UtcMillis::new(
        date(year, month, day).start_of_day().unwrap().get()
            + time(hour, minute).millis_since_midnight(),
    )
}
fn zone(name: &str) -> ZoneRulesId {
    ZoneRulesId::new(name).unwrap()
}
fn hash(label: &str) -> ContentHash {
    Digest::hash(label.as_bytes())
}

// Explicit synthetic transition tables for the bead's known answers. They
// are not a captured/admitted IANA release or legal applicability evidence.
fn fixture_rules() -> PinnedZoneRules {
    let make = |name: &str, initial, spring_hour, fall_hour| {
        ZoneRules::new(
            zone(name),
            utc(2025, 12, 1, 0, 0),
            utc(2027, 2, 1, 0, 0),
            initial,
            vec![
                ZoneTransition {
                    at: utc(2026, 3, 8, spring_hour, 0),
                    seconds_east: initial + 3600,
                },
                ZoneTransition {
                    at: utc(2026, 11, 1, fall_hour, 0),
                    seconds_east: initial,
                },
            ],
        )
        .unwrap()
    };
    PinnedZoneRules::new(
        hash("synthetic/BD-0013.2/2026-known-answers/v1"),
        vec![
            make("America/New_York", -18_000, 7, 6),
            make("America/Chicago", -21_600, 8, 7),
            make("America/Matamoros", -21_600, 8, 7),
            ZoneRules::new(
                zone("America/Monterrey"),
                utc(2025, 12, 1, 0, 0),
                utc(2027, 2, 1, 0, 0),
                -21_600,
                vec![],
            )
            .unwrap(),
        ],
    )
    .unwrap()
}
fn calendar(
    rules: &PinnedZoneRules,
    name: &str,
    boundary: LocalTime,
    policy: LocalResolution,
) -> OperatingCalendar {
    OperatingCalendar::new(zone(name), rules.revision(), boundary, policy)
}
fn occurrence(which: LocalResolution) -> LocalTimeEvidence {
    LocalTimeEvidence::Occurrence(which)
}

#[test]
fn spring_gap() {
    eprintln!(
        "calendar::spring_gap: refuse nonexistent label; explicit gap resolution yields first valid instant, not 03:30"
    );
    let rules = fixture_rules();
    let cal = calendar(
        &rules,
        "America/New_York",
        time(0, 0),
        LocalResolution::FirstValidInstantAfterGap,
    );
    let label = local(2026, 3, 8, 2, 30);
    for evidence in [
        LocalTimeEvidence::None,
        occurrence(LocalResolution::EarlierOccurrence),
        occurrence(LocalResolution::LaterOccurrence),
        LocalTimeEvidence::StatedOffset { minutes_east: -300 },
    ] {
        assert_eq!(
            rules.resolve_local(label, &cal, evidence),
            Err(CalendarFault::NonexistentLocalTime)
        );
    }
    assert_eq!(
        rules.resolve_local(
            label,
            &cal,
            occurrence(LocalResolution::FirstValidInstantAfterGap)
        ),
        Ok(UtcMillis::new(1_772_953_200_000)) // 2026-03-08T07:00:00Z
    );
    assert_eq!(
        rules.resolve_local(local(2026, 3, 8, 2, 0), &cal, LocalTimeEvidence::None),
        Err(CalendarFault::NonexistentLocalTime)
    );
    assert_eq!(
        rules.resolve_local(local(2026, 3, 8, 3, 0), &cal, LocalTimeEvidence::None),
        Ok(UtcMillis::new(1_772_953_200_000)) // 2026-03-08T07:00:00Z
    );
    let before = UtcMillis::new(utc(2026, 3, 8, 7, 0).get() - 1);
    assert_eq!(
        rules.local_at(before, &cal).unwrap().time(),
        LocalTime::new(1, 59, 59, 999).unwrap()
    );
    assert_eq!(
        rules.local_at(utc(2026, 3, 8, 7, 0), &cal).unwrap().time(),
        time(3, 0)
    );
}

#[test]
fn fall_back_both() {
    eprintln!(
        "calendar::fall_back_both: both repeated labels and stated offsets, including transition endpoints"
    );
    let rules = fixture_rules();
    let cal = calendar(
        &rules,
        "America/New_York",
        time(0, 0),
        LocalResolution::RequireOffset,
    );
    let label = local(2026, 11, 1, 1, 30);
    for evidence in [
        LocalTimeEvidence::None,
        occurrence(LocalResolution::RequireOffset),
        occurrence(LocalResolution::FirstValidInstantAfterGap),
    ] {
        assert_eq!(
            rules.resolve_local(label, &cal, evidence),
            Err(CalendarFault::AmbiguousLocalTime)
        );
    }
    for (evidence, expected) in [
        (
            occurrence(LocalResolution::EarlierOccurrence),
            UtcMillis::new(1_793_511_000_000), // 2026-11-01T05:30:00Z
        ),
        (
            occurrence(LocalResolution::LaterOccurrence),
            UtcMillis::new(1_793_514_600_000), // 2026-11-01T06:30:00Z
        ),
        (
            LocalTimeEvidence::StatedOffset { minutes_east: -240 },
            UtcMillis::new(1_793_511_000_000), // 2026-11-01T05:30:00Z
        ),
        (
            LocalTimeEvidence::StatedOffset { minutes_east: -300 },
            UtcMillis::new(1_793_514_600_000), // 2026-11-01T06:30:00Z
        ),
    ] {
        assert_eq!(rules.resolve_local(label, &cal, evidence), Ok(expected));
        assert_eq!(rules.local_at(expected, &cal), Ok(label));
    }
    assert_eq!(
        rules.resolve_local(
            label,
            &cal,
            LocalTimeEvidence::StatedOffset { minutes_east: -420 }
        ),
        Err(CalendarFault::NonexistentLocalTime)
    );
    assert_eq!(
        rules.resolve_local(local(2026, 11, 1, 1, 0), &cal, LocalTimeEvidence::None),
        Err(CalendarFault::AmbiguousLocalTime)
    );
    assert_eq!(
        rules.resolve_local(local(2026, 11, 1, 2, 0), &cal, LocalTimeEvidence::None),
        Ok(utc(2026, 11, 1, 7, 0))
    );
}

#[test]
fn mx_nuevo_laredo_monterrey() {
    eprintln!(
        "calendar::mx_nuevo_laredo_monterrey: exact locality assignment kills the country-level-assignment mutant"
    );
    let rules = fixture_rules();
    let border = calendar(
        &rules,
        "America/Matamoros",
        time(0, 0),
        LocalResolution::RequireOffset,
    );
    let inland = calendar(
        &rules,
        "America/Monterrey",
        time(0, 0),
        LocalResolution::RequireOffset,
    );
    let record = |location: &str, cal: OperatingCalendar| {
        CalendarAssignment::new(
            location,
            "operating-day",
            utc(2026, 1, 1, 0, 0),
            utc(2027, 1, 1, 0, 0),
            cal,
            hash("synthetic locality assignment evidence"),
        )
        .unwrap()
    };
    let assignments = CalendarAssignments::new(vec![
        record("MX/Nuevo-Laredo", border.clone()),
        record("MX/Monterrey", inland.clone()),
    ])
    .unwrap();
    let at_earlier = UtcMillis::new(1_793_514_600_000); // 2026-11-01T06:30:00Z
    let at = UtcMillis::new(1_793_518_200_000); // 2026-11-01T07:30:00Z
    let label = local(2026, 11, 1, 1, 30);
    let border_row = assignments
        .assignment_at("MX/Nuevo-Laredo", "operating-day", at)
        .unwrap();
    let inland_row = assignments
        .assignment_at("MX/Monterrey", "operating-day", at)
        .unwrap();
    assert_eq!(
        rules.resolve_local(label, border_row.calendar(), LocalTimeEvidence::None),
        Err(CalendarFault::AmbiguousLocalTime)
    );
    assert_eq!(
        rules.resolve_local(
            label,
            border_row.calendar(),
            occurrence(LocalResolution::EarlierOccurrence)
        ),
        Ok(at_earlier)
    );
    assert_eq!(
        rules.resolve_local(
            label,
            border_row.calendar(),
            occurrence(LocalResolution::LaterOccurrence)
        ),
        Ok(at)
    );
    assert_eq!(
        rules.resolve_local(label, inland_row.calendar(), LocalTimeEvidence::None),
        Ok(at)
    );
    assert!(
        assignments
            .assignment_at("MX", "operating-day", at)
            .is_err()
    );
    assert!(
        assignments
            .assignment_at("MX/Nuevo-Laredo", "legal-payment", at)
            .is_err()
    );
    let country_only = CalendarAssignments::new(vec![record("MX", inland.clone())]).unwrap();
    assert!(
        country_only
            .assignment_at("MX/Nuevo-Laredo", "operating-day", at)
            .is_err(),
        "a country row is not locality evidence"
    );
    let planted_country_zone = rules
        .resolve_local(
            label,
            &inland,
            occurrence(LocalResolution::EarlierOccurrence),
        )
        .unwrap();
    assert_ne!(
        planted_country_zone,
        utc(2026, 11, 1, 6, 30),
        "country-level-assignment plant activates a one-hour error at Nuevo Laredo"
    );
}

#[test]
fn operating_day_cut() {
    eprintln!(
        "calendar::operating_day_cut: half-open Chicago 06:00 boundary, 23/25-hour days and repeated boundary policies"
    );
    let rules = fixture_rules();
    let cal = calendar(
        &rules,
        "America/Chicago",
        time(6, 0),
        LocalResolution::RequireOffset,
    );
    assert_eq!(
        rules.operating_day(UtcMillis::new(1_781_521_140_000), &cal), // 2026-06-15T10:59:00Z
        Ok(date(2026, 6, 14))
    );
    assert_eq!(
        rules.operating_day(UtcMillis::new(1_781_521_200_000), &cal), // 2026-06-15T11:00:00Z
        Ok(date(2026, 6, 15))
    );
    for (day, expected_ms) in [
        (date(2026, 10, 31), 90_000_000_i64), // 25 h fall-back operating day
        (date(2026, 3, 7), 82_800_000_i64),   // 23 h spring-forward operating day
    ] {
        let (from, to) = rules.operating_interval(day, &cal).unwrap();
        assert_eq!(to.checked_sub(from).unwrap(), expected_ms);
        assert_eq!(rules.operating_day(from, &cal), Ok(day));
        assert_eq!(
            rules.operating_day(UtcMillis::new(to.get() - 1), &cal),
            Ok(day)
        );
        assert_eq!(
            rules.operating_day(to, &cal),
            Ok(day.checked_add_days(1).unwrap())
        );
    }
    let early = calendar(
        &rules,
        "America/New_York",
        time(1, 30),
        LocalResolution::EarlierOccurrence,
    );
    let late = calendar(
        &rules,
        "America/New_York",
        time(1, 30),
        LocalResolution::LaterOccurrence,
    );
    assert_eq!(
        rules.operating_day(utc(2026, 11, 1, 6, 15), &early),
        Ok(date(2026, 11, 1)),
        "01:15 on the second occurrence is after the first 01:30 boundary"
    );
    assert_eq!(
        rules.operating_day(utc(2026, 11, 1, 5, 45), &late),
        Ok(date(2026, 10, 31)),
        "first 01:45 is before the second 01:30 boundary"
    );
    let unresolved = calendar(
        &rules,
        "America/New_York",
        time(1, 30),
        LocalResolution::RequireOffset,
    );
    assert_eq!(
        rules.operating_day(utc(2026, 11, 1, 6, 15), &unresolved),
        Err(CalendarFault::AmbiguousLocalTime)
    );
    let gap = calendar(
        &rules,
        "America/New_York",
        time(2, 30),
        LocalResolution::FirstValidInstantAfterGap,
    );
    assert_eq!(
        rules.operating_day(utc(2026, 3, 8, 6, 59), &gap),
        Ok(date(2026, 3, 7))
    );
    assert_eq!(
        rules.operating_day(utc(2026, 3, 8, 7, 0), &gap),
        Ok(date(2026, 3, 8))
    );
}

#[test]
fn demurrage_71_5h() {
    eprintln!(
        "calendar::demurrage_71_5h: resolve both ends before elapsed-time arithmetic; kill elapsed-local-time mutant"
    );
    let rules = fixture_rules();
    let cal = calendar(
        &rules,
        "America/New_York",
        time(0, 0),
        LocalResolution::RequireOffset,
    );
    let placed_local = local(2026, 3, 7, 8, 0);
    let released_local = local(2026, 3, 10, 8, 30);
    let placed = rules
        .resolve_local(placed_local, &cal, LocalTimeEvidence::None)
        .unwrap();
    let released = rules
        .resolve_local(released_local, &cal, LocalTimeEvidence::None)
        .unwrap();
    assert_eq!(placed, UtcMillis::new(1_772_888_400_000)); // 2026-03-07T13:00:00Z
    assert_eq!(released, UtcMillis::new(1_773_145_800_000)); // 2026-03-10T12:30:00Z
    let support = ConversionPolicy::NoLeapInSupport {
        from: placed,
        to: released,
    };
    let elapsed = TimeScale::PosixMs
        .elapsed(placed, released, support)
        .unwrap();
    assert_eq!(
        elapsed, 257_400_000,
        "71.5 hours under explicitly admitted no-leap support"
    );
    let placed_civil = CivilInstant::new(
        placed_local,
        cal.zone_rules().clone(),
        rules.revision(),
        LocalTimeEvidence::None,
    );
    let released_civil = CivilInstant::new(
        released_local,
        cal.zone_rules().clone(),
        rules.revision(),
        LocalTimeEvidence::None,
    );
    assert_eq!(
        rules.elapsed_between(
            &placed_civil,
            &released_civil,
            &cal,
            TimeScale::PosixMs,
            support,
        ),
        Ok(257_400_000),
        "elapsed_between resolves instants first (71.5 h); mut-calendar-elapsed-local-time yields 72.5 h and fails"
    );
    assert_eq!(
        rules.elapsed_between(
            &placed_civil,
            &released_civil,
            &cal,
            TimeScale::Utc,
            ConversionPolicy::RefuseLeapLabels,
        ),
        Err(CalendarFault::UndeclaredScale)
    );
    let planted_civil_difference = utc(2026, 3, 10, 8, 30)
        .checked_sub(utc(2026, 3, 7, 8, 0))
        .unwrap();
    assert_eq!(
        planted_civil_difference, 261_000_000,
        "elapsed-local-time plant produces 72.5 hours"
    );
    assert_ne!(
        elapsed, planted_civil_difference,
        "mutant cannot reproduce the resolved known answer"
    );
}

#[test]
fn operating_day_survives_midnight_crossing_rollback() {
    eprintln!(
        "operating_day_survives_midnight_crossing_rollback: an already-resolved boundary survives a local date moving backwards"
    );
    let make = |initial, transition_at, next_offset| {
        PinnedZoneRules::new(
            hash("synthetic midnight-crossing rollback"),
            vec![
                ZoneRules::new(
                    zone("Test/Rollback"),
                    utc(2026, 10, 25, 0, 0),
                    utc(2026, 11, 10, 0, 0),
                    initial,
                    vec![ZoneTransition {
                        at: transition_at,
                        seconds_east: next_offset,
                    }],
                )
                .unwrap(),
            ],
        )
        .unwrap()
    };
    let rules = make(0, utc(2026, 11, 1, 0, 30), -3600);
    let early = calendar(
        &rules,
        "Test/Rollback",
        time(0, 0),
        LocalResolution::EarlierOccurrence,
    );
    let late = calendar(
        &rules,
        "Test/Rollback",
        time(0, 0),
        LocalResolution::LaterOccurrence,
    );
    let at = utc(2026, 11, 1, 0, 45);
    assert_eq!(rules.local_at(at, &early), Ok(local(2026, 10, 31, 23, 45)));
    assert_eq!(
        rules.operating_day(at, &early),
        Ok(date(2026, 11, 1)),
        "first midnight had occurred before the date rolled back"
    );
    assert_eq!(
        rules.operating_day(at, &late),
        Ok(date(2026, 10, 31)),
        "second midnight has not yet occurred"
    );
    for (at, day) in [
        (utc(2026, 10, 31, 23, 59), date(2026, 10, 31)),
        (utc(2026, 11, 1, 0, 0), date(2026, 11, 1)),
        (utc(2026, 11, 1, 0, 29), date(2026, 11, 1)),
        (utc(2026, 11, 1, 1, 0), date(2026, 11, 1)),
    ] {
        assert_eq!(rules.operating_day(at, &early), Ok(day));
    }

    // The rule format accepts offsets beyond the fixture's usual one-hour
    // DST shifts. A nominal-UTC bound must cover that full accepted range.
    let wide = make(18 * 3600, utc(2026, 11, 1, 12, 0), -18 * 3600);
    let early = calendar(
        &wide,
        "Test/Rollback",
        time(0, 0),
        LocalResolution::EarlierOccurrence,
    );
    let at = utc(2026, 11, 1, 13, 0);
    assert_eq!(wide.local_at(at, &early), Ok(local(2026, 10, 31, 19, 0)));
    assert_eq!(
        wide.operating_day(at, &early),
        Ok(date(2026, 11, 2)),
        "the true operating day may be two dates beyond the current wall date"
    );
    let late = calendar(
        &wide,
        "Test/Rollback",
        time(0, 0),
        LocalResolution::LaterOccurrence,
    );
    assert_eq!(wide.operating_day(at, &late), Ok(date(2026, 10, 31)));
}

#[test]
fn unknown_zone() {
    eprintln!(
        "calendar::unknown_zone: missing zone and mismatched revision refuse; rule or boundary changes alter scenario identity"
    );
    let rules = fixture_rules();
    let unknown = calendar(
        &rules,
        "America/Not-Registered",
        time(0, 0),
        LocalResolution::RequireOffset,
    );
    assert_eq!(
        rules.resolve_local(local(2026, 6, 1, 0, 0), &unknown, LocalTimeEvidence::None),
        Err(CalendarFault::UnknownZoneRules)
    );
    let cal = calendar(
        &rules,
        "America/New_York",
        time(0, 0),
        LocalResolution::RequireOffset,
    );
    let changed = OperatingCalendar::new(
        zone("America/New_York"),
        hash("another revision"),
        time(0, 0),
        LocalResolution::RequireOffset,
    );
    assert_eq!(
        rules.resolve_local(local(2026, 6, 1, 0, 0), &changed, LocalTimeEvidence::None),
        Err(CalendarFault::OutsideRuleRevision)
    );
    let epoch = ScenarioEpoch::new(utc(2026, 1, 1, 0, 0), cal.digest());
    assert_ne!(
        epoch.id(),
        ScenarioEpoch::new(epoch.origin(), changed.digest()).id()
    );
    let boundary_change = calendar(
        &rules,
        "America/New_York",
        time(6, 0),
        LocalResolution::RequireOffset,
    );
    assert_ne!(cal.digest(), boundary_change.digest());
    let policy_change = calendar(
        &rules,
        "America/New_York",
        time(0, 0),
        LocalResolution::LaterOccurrence,
    );
    assert_ne!(cal.digest(), policy_change.digest());
}

#[test]
fn leap_second_label_refused() {
    eprintln!(
        "calendar::leap_second_label_refused: source second 60 cannot enter a LocalTime at construction or decode"
    );
    assert_eq!(
        LocalTime::new(23, 59, 60, 0),
        Err(TimeFault::InvalidLocalTime)
    );
    assert!(
        serde_json::from_str::<LocalTime>(r#"{"hour":23,"minute":59,"second":60,"millis":0}"#)
            .is_err()
    );
}

#[test]
fn clipped_fold_and_coverage_boundaries() {
    eprintln!(
        "clipped_fold_and_coverage_boundaries: do not mistake a missing occurrence for uniqueness; exact half-open coverage"
    );
    for (from, to, initial, transitions) in [
        (
            utc(2026, 11, 1, 6, 0),
            utc(2026, 11, 10, 0, 0),
            -18_000,
            vec![],
        ),
        (
            utc(2026, 10, 25, 0, 0),
            utc(2026, 11, 1, 6, 0),
            -14_400,
            vec![],
        ),
    ] {
        let rules = PinnedZoneRules::new(
            hash("synthetic clipped revision"),
            vec![ZoneRules::new(zone("America/New_York"), from, to, initial, transitions).unwrap()],
        )
        .unwrap();
        let cal = calendar(
            &rules,
            "America/New_York",
            time(0, 0),
            LocalResolution::RequireOffset,
        );
        assert_eq!(
            rules.resolve_local(local(2026, 11, 1, 1, 30), &cal, LocalTimeEvidence::None),
            Err(CalendarFault::OutsideRuleRevision)
        );
    }
    let from = utc(2026, 1, 1, 0, 0);
    let to = utc(2026, 1, 10, 0, 0);
    let rules = PinnedZoneRules::new(
        hash("synthetic UTC"),
        vec![ZoneRules::new(zone("Etc/UTC"), from, to, 0, vec![]).unwrap()],
    )
    .unwrap();
    let cal = calendar(
        &rules,
        "Etc/UTC",
        time(0, 0),
        LocalResolution::RequireOffset,
    );
    assert!(rules.local_at(from, &cal).is_ok());
    assert!(rules.local_at(UtcMillis::new(to.get() - 1), &cal).is_ok());
    for at in [UtcMillis::new(from.get() - 1), to] {
        assert_eq!(
            rules.local_at(at, &cal),
            Err(CalendarFault::OutsideRuleRevision)
        );
    }
    // At either extreme, a legal offset could put another occurrence outside
    // this revision. The exact guarded local-label support is half-open too.
    let first = rules
        .local_at(UtcMillis::new(from.get() + 86_399_000), &cal)
        .unwrap();
    let before = rules
        .local_at(UtcMillis::new(from.get() + 86_399_000 - 1), &cal)
        .unwrap();
    let last = rules
        .local_at(UtcMillis::new(to.get() - 86_399_000 - 1), &cal)
        .unwrap();
    let after = rules
        .local_at(UtcMillis::new(to.get() - 86_399_000), &cal)
        .unwrap();
    for label in [first, last] {
        assert!(
            rules
                .resolve_local(label, &cal, LocalTimeEvidence::None)
                .is_ok()
        );
    }
    for label in [before, after] {
        assert_eq!(
            rules.resolve_local(label, &cal, LocalTimeEvidence::None),
            Err(CalendarFault::OutsideRuleRevision)
        );
    }
    assert_eq!(
        rules.operating_day(from, &cal),
        Err(CalendarFault::OutsideRuleRevision)
    );
}

#[test]
fn rule_validation_and_canonical_pinning() {
    eprintln!(
        "rule_validation_and_canonical_pinning: reject invalid transitions and tampered wire, canonically bind source and rules"
    );
    let rules = fixture_rules();
    let encoded = serde_json::to_string(&rules).unwrap();
    assert_eq!(
        serde_json::from_str::<PinnedZoneRules>(&encoded).unwrap(),
        rules
    );
    let mut reversed = rules.zones().to_vec();
    reversed.reverse();
    assert_eq!(
        PinnedZoneRules::new(rules.source(), reversed)
            .unwrap()
            .revision(),
        rules.revision()
    );
    assert_ne!(
        PinnedZoneRules::new(hash("different source"), rules.zones().to_vec())
            .unwrap()
            .revision(),
        rules.revision()
    );
    let mut modified = serde_json::to_value(&rules).unwrap();
    modified["zones"][0]["initial_seconds_east"] = (-21_660).into();
    assert!(
        serde_json::from_value::<PinnedZoneRules>(modified).is_err(),
        "payload changes must not retain the old revision"
    );
    let valid = rules.zones()[0].clone();
    let make = |initial, transitions| {
        ZoneRules::new(
            valid.zone().clone(),
            valid.from(),
            valid.to(),
            initial,
            transitions,
        )
    };
    assert_eq!(
        make(86_400, vec![]),
        Err(CalendarRuleError::OffsetOutOfRange)
    );
    assert_eq!(
        make(
            0,
            vec![ZoneTransition {
                at: valid.from(),
                seconds_east: 3600
            }]
        ),
        Err(CalendarRuleError::TransitionOutsideCoverage)
    );
    assert_eq!(
        make(
            0,
            vec![ZoneTransition {
                at: valid.to(),
                seconds_east: 3600
            }]
        ),
        Err(CalendarRuleError::TransitionOutsideCoverage)
    );
    assert_eq!(
        make(
            0,
            vec![ZoneTransition {
                at: utc(2026, 3, 1, 0, 0),
                seconds_east: 0
            }]
        ),
        Err(CalendarRuleError::RedundantTransition)
    );
    assert_eq!(
        make(
            0,
            vec![
                ZoneTransition {
                    at: utc(2026, 3, 1, 0, 0),
                    seconds_east: 3600
                },
                ZoneTransition {
                    at: utc(2026, 2, 1, 0, 0),
                    seconds_east: 0
                }
            ]
        ),
        Err(CalendarRuleError::TransitionOutOfOrder)
    );
    assert_eq!(
        PinnedZoneRules::new(rules.source(), vec![valid.clone(), valid]),
        Err(CalendarRuleError::DuplicateZone)
    );
    assert_eq!(
        PinnedZoneRules::new(rules.source(), vec![]),
        Err(CalendarRuleError::EmptyRevision)
    );
    for invalid in [
        "",
        "../UTC",
        "/UTC",
        "America//Chicago",
        "America/Chicago ",
        "America\\Chicago",
    ] {
        assert!(ZoneRulesId::new(invalid).is_err(), "reject {invalid:?}");
        assert!(
            serde_json::from_str::<ZoneRulesId>(&serde_json::to_string(invalid).unwrap()).is_err()
        );
    }
}

#[test]
fn civil_instant_preserves_provenance() {
    eprintln!(
        "civil_instant_preserves_provenance: label, zone, revision and evidence survive wire; zone/revision substitution refuses"
    );
    let rules = fixture_rules();
    let cal = calendar(
        &rules,
        "America/New_York",
        time(0, 0),
        LocalResolution::RequireOffset,
    );
    let value = CivilInstant::new(
        local(2026, 11, 1, 1, 30),
        cal.zone_rules().clone(),
        rules.revision(),
        occurrence(LocalResolution::LaterOccurrence),
    );
    let decoded: CivilInstant =
        serde_json::from_str(&serde_json::to_string(&value).unwrap()).unwrap();
    assert_eq!(decoded, value);
    assert_eq!(decoded.local(), local(2026, 11, 1, 1, 30));
    assert_eq!(decoded.resolve(&rules, &cal), Ok(utc(2026, 11, 1, 6, 30)));
    let wrong_zone = calendar(
        &rules,
        "America/Chicago",
        time(0, 0),
        LocalResolution::RequireOffset,
    );
    assert_eq!(
        decoded.resolve(&rules, &wrong_zone),
        Err(CalendarFault::UnknownZoneRules)
    );
    let wrong_revision = OperatingCalendar::new(
        zone("America/New_York"),
        hash("wrong revision"),
        time(0, 0),
        LocalResolution::RequireOffset,
    );
    assert_eq!(
        decoded.resolve(&rules, &wrong_revision),
        Err(CalendarFault::OutsideRuleRevision)
    );
}

#[test]
fn effective_dated_assignments() {
    eprintln!(
        "effective_dated_assignments: half-open effective windows, exact keys, overlapping mappings and provenance identity"
    );
    let rules = fixture_rules();
    let cal = calendar(
        &rules,
        "America/Chicago",
        time(6, 0),
        LocalResolution::RequireOffset,
    );
    let first = CalendarAssignment::new(
        "yard/A",
        "operations",
        utc(2026, 1, 1, 0, 0),
        utc(2026, 6, 1, 0, 0),
        cal.clone(),
        hash("instrument v1"),
    )
    .unwrap();
    let second = CalendarAssignment::new(
        "yard/A",
        "operations",
        first.to(),
        utc(2027, 1, 1, 0, 0),
        cal.clone(),
        hash("instrument v2"),
    )
    .unwrap();
    let assignments = CalendarAssignments::new(vec![second.clone(), first.clone()]).unwrap();
    assert_eq!(
        assignments
            .assignment_at("yard/A", "operations", first.from())
            .unwrap(),
        &first
    );
    assert_eq!(
        assignments
            .assignment_at("yard/A", "operations", UtcMillis::new(first.to().get() - 1))
            .unwrap(),
        &first
    );
    assert_eq!(
        assignments
            .assignment_at("yard/A", "operations", first.to())
            .unwrap(),
        &second
    );
    for (location, purpose, at) in [
        ("yard/A", "operations", second.to()),
        ("yard/A", "report", first.from()),
        ("yard/B", "operations", first.from()),
    ] {
        assert!(assignments.assignment_at(location, purpose, at).is_err());
    }
    assert_eq!(
        assignments.digest(),
        CalendarAssignments::new(vec![first.clone(), second.clone()])
            .unwrap()
            .digest()
    );
    let changed_evidence = CalendarAssignment::new(
        "yard/A",
        "operations",
        first.from(),
        first.to(),
        cal,
        hash("corrected instrument"),
    )
    .unwrap();
    assert_ne!(
        assignments.digest(),
        CalendarAssignments::new(vec![changed_evidence, second])
            .unwrap()
            .digest()
    );
    assert_eq!(
        CalendarAssignments::new(vec![first.clone(), first.clone()]),
        Err(CalendarRuleError::OverlappingAssignments)
    );
    let duplicate_wire = serde_json::to_string(&vec![first.clone(), first]).unwrap();
    assert!(serde_json::from_str::<CalendarAssignments>(&duplicate_wire).is_err());
    assert_eq!(
        serde_json::from_str::<CalendarAssignments>(&serde_json::to_string(&assignments).unwrap())
            .unwrap(),
        assignments
    );
}

#[test]
fn historical_second_offsets_and_range_extremes() {
    eprintln!(
        "historical_second_offsets_and_range_extremes: offsets do not lose seconds and civil overflow never wraps"
    );
    let historical = ZoneRules::new(
        zone("Test/Seconds"),
        utc(1969, 1, 1, 0, 0),
        utc(1971, 1, 1, 0, 0),
        19_830,
        vec![],
    )
    .unwrap();
    let rules =
        PinnedZoneRules::new(hash("synthetic second-offset table"), vec![historical]).unwrap();
    let cal = calendar(
        &rules,
        "Test/Seconds",
        time(0, 0),
        LocalResolution::RequireOffset,
    );
    let label = LocalDateTime::new(date(1970, 1, 1), LocalTime::new(5, 30, 30, 0).unwrap());
    assert_eq!(
        rules.resolve_local(label, &cal, LocalTimeEvidence::None),
        Ok(UtcMillis::new(0))
    );
    assert_eq!(rules.local_at(UtcMillis::new(0), &cal), Ok(label));
    assert_eq!(
        rules.resolve_local(
            label,
            &cal,
            LocalTimeEvidence::StatedOffset { minutes_east: 330 }
        ),
        Err(CalendarFault::NonexistentLocalTime)
    );
    for year in [i32::MIN, i32::MAX] {
        assert_eq!(
            rules.resolve_local(local(year, 1, 1, 0, 0), &cal, LocalTimeEvidence::None),
            Err(CalendarFault::OutsideRuleRevision)
        );
    }
}
