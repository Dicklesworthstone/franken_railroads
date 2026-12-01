use frr_core::{
    key::TrackId,
    time::{Tick, TickInterval},
};
use frr_plan::check::capacity::*;
use std::collections::BTreeMap;

fn span(a: i64, b: i64) -> TickInterval {
    TickInterval {
        start: Tick::new(a),
        end: Tick::new(b),
    }
}
fn track(n: u32) -> TrackId {
    TrackId::new_checked(n)
}
fn supply(track_id: u32, a: i64, b: i64, cap: u32) -> CapacityWindow<TrackId> {
    CapacityWindow {
        resource: track(track_id),
        interval: span(a, b),
        capacity: cap,
    }
}
fn use_at(track_id: u32, a: i64, b: i64, quantity: u32, source: u32) -> Occupancy<TrackId, u32> {
    Occupancy {
        resource: track(track_id),
        interval: span(a, b),
        quantity,
        source,
    }
}

#[test]
fn cutover_union_names_every_source_and_its_quantity_on_the_overlap() {
    let caps = [supply(1, -10, 40, 4)];
    let old = use_at(1, 0, 20, 2, 10);
    let new = use_at(1, 10, 30, 3, 11);
    for claim in [old, new] {
        assert!(
            check_capacity(&caps, &[claim])
                .unwrap()
                .conflicts
                .is_empty()
        );
    }
    let all = check_capacity(&caps, &[new, old]).unwrap();
    assert_eq!(all.peaks, BTreeMap::from([(track(1), 5)]));
    assert_eq!(
        all.conflicts,
        [Overload {
            resource: track(1),
            interval: span(10, 20),
            capacity: 4,
            required: 5,
            contributors: BTreeMap::from([(10, 2), (11, 3)])
        }]
    );
}

#[test]
fn releases_precede_starts_while_supply_and_bookings_switch_together() {
    let caps = [supply(1, 0, 10, 2), supply(1, 10, 20, 1)];
    let bookings = [
        use_at(1, 0, 10, 2, 3),
        use_at(1, 10, 20, 1, 4),
        use_at(1, 10, 10, 10, 12),
        use_at(2, 0, 40, 0, 8),
    ];
    let report = check_capacity(&caps, &bookings).unwrap();
    assert!(report.conflicts.is_empty());
    assert_eq!(report.peaks, BTreeMap::from([(track(1), 2)]));
}

#[test]
fn a_known_outage_and_a_gap_in_evidence_have_distinct_results() {
    let booking = [use_at(1, 2, 18, 2, 7)];
    let base = [supply(1, 0, 20, 2)];
    assert!(
        check_capacity(&base, &booking)
            .unwrap()
            .conflicts
            .is_empty()
    );
    let outage = [
        supply(1, 0, 5, 2),
        supply(1, 5, 12, 0),
        supply(1, 12, 20, 2),
    ];
    let report = check_capacity(&outage, &booking).unwrap();
    assert_eq!(
        (report.conflicts[0].interval, report.conflicts[0].capacity),
        (span(5, 12), 0)
    );
    assert_eq!(
        check_capacity(&[outage[0], outage[2]], &booking),
        Err(CapacityFault::MissingCapacity {
            resource: track(1),
            interval: span(5, 12),
            contributors: BTreeMap::from([(7, 2)])
        })
    );
}

#[test]
fn deterministic_per_resource_peaks_and_duplicate_source_contributions_use_wide_arithmetic() {
    let mut bookings = [
        use_at(3, 0, 6, u32::MAX, 1),
        use_at(3, 1, 5, u32::MAX, 1),
        use_at(3, 2, 4, 1, 2),
        use_at(1, 0, 1, 2, 9),
    ];
    let mut caps = [supply(3, 0, 6, u32::MAX), supply(1, 0, 1, 1)];
    let report = check_capacity(&caps, &bookings).unwrap();
    bookings.reverse();
    caps.reverse();
    assert_eq!(report, check_capacity(&caps, &bookings).unwrap());
    assert_eq!(report.conflicts.len(), 2);
    assert_eq!(report.conflicts[0].resource, track(1));
    assert_eq!(
        report.conflicts[1].contributors,
        BTreeMap::from([(1, 2 * u64::from(u32::MAX))])
    );
    assert_eq!(report.peaks[&track(3)], 2 * u64::from(u32::MAX) + 1);
}

#[test]
fn overlapping_supply_does_not_fabricate_capacity_and_reversed_intervals_are_reported() {
    let booking = use_at(1, 5, 8, 1, 2);
    assert_eq!(
        check_capacity(&[supply(1, -1, 9, 1), supply(1, 2, 12, 1)], &[booking]),
        Err(CapacityFault::OverlappingSupply {
            resource: track(1),
            interval: span(2, 9)
        })
    );
    assert!(matches!(
        check_capacity(&[supply(1, 5, 3, 1)], &[booking]),
        Err(CapacityFault::ReversedSupply { .. })
    ));
    assert!(matches!(
        check_capacity(&[], &[use_at(1, 2, 1, 0, 1)]),
        Err(CapacityFault::ReversedOccupancy { .. })
    ));
}

#[test]
fn sorted_sweep_matches_independent_tick_by_tick_oracle_over_reordered_claims() {
    let caps = [supply(1, 0, 37, 9), supply(1, 37, 100, 3)];
    let mut bookings = Vec::new();
    for i in 0..10_000 {
        let start = (i * 83 % 90) as i64;
        bookings.push(use_at(
            1,
            start,
            start + 1 + (i % 9) as i64,
            (i % 5 + 1) as u32,
            (i % 21) as u32,
        ));
    }
    let mut expected_peak = 0;
    let mut first = None;
    for t in 0..100 {
        let mut active = BTreeMap::new();
        for c in bookings
            .iter()
            .filter(|c| c.interval.contains(Tick::new(t)))
        {
            *active.entry(c.source).or_insert(0u64) += u64::from(c.quantity);
        }
        let total = active.values().sum::<u64>();
        expected_peak = expected_peak.max(total);
        if total > if t < 37 { 9 } else { 3 } && first.is_none() {
            first = Some((Tick::new(t), active));
        }
    }
    let result = check_capacity(&caps, &bookings).unwrap();
    assert_eq!(result.peaks[&track(1)], expected_peak);
    assert_eq!(
        (
            result.conflicts[0].interval.start,
            &result.conflicts[0].contributors
        ),
        first.as_ref().map(|(t, m)| (*t, m)).unwrap()
    );
    bookings.reverse();
    assert_eq!(check_capacity(&caps, &bookings).unwrap(), result);
}
