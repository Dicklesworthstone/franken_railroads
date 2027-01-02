use frr_core::{
    ContentHash,
    quantity::{Kg, KgMm, Mm, QuantityFault, Rational, Rounding},
};
use frr_gen::{
    generate_topology,
    movement::accounting::{AccountingError, SupportInterval, SupportTotals, account_movements},
};
use frr_net_schema::{GeometryVersionId, LinkVersionRef, SpanRef, TrackSlot};

fn link() -> LinkVersionRef {
    generate_topology("shortline-mini/v1", 0)
        .unwrap()
        .graph
        .spans()[0]
        .link()
}
fn span(link: LinkVersionRef, from: u64, to: u64, track: u8) -> SpanRef {
    SpanRef::linear(link, Mm::new(from), Mm::new(to), TrackSlot::Main(track)).unwrap()
}
fn cut(
    link: LinkVersionRef,
    support: u32,
    start: u64,
    end: u64,
    track_count: u16,
) -> SupportInterval {
    SupportInterval {
        support,
        link,
        start: Mm::new(start),
        end: Mm::new(end),
        track_count,
    }
}
fn totals(mass_distance: i128, route: u64, track: u64) -> SupportTotals {
    SupportTotals {
        mass_distance: KgMm::new(mass_distance),
        route_length: Mm::new(route),
        track_length: Mm::new(track),
        uncounted_length: Mm::ZERO,
    }
}

// Independent arbitrary-precision base-ten product. The factors fit u32,
// so each single-digit product plus carry fits u64 regardless of width.
fn decimal_product(factors: &[u32]) -> String {
    let mut digits = vec![1_u64];
    for &factor in factors {
        let mut carry = 0;
        for d in &mut digits {
            let product = *d * u64::from(factor) + carry;
            *d = product % 10;
            carry = product / 10;
        }
        while carry > 0 {
            digits.push(carry % 10);
            carry /= 10;
        }
    }
    digits
        .into_iter()
        .rev()
        .map(|d| char::from(b'0' + d as u8))
        .collect()
}

#[test]
fn i128_accumulator_exact() {
    let link = link();
    let traversals = std::iter::repeat_n((span(link, 0, 37_001, 1), Kg::new(3_800_003)), 1_000_000);
    let rows = account_movements(&[cut(link, 7, 0, 37_001, 1)], traversals).unwrap();
    // Exact decimal reference: 3,800,003 kg × 37,001 mm × 1,000,000 movements.
    let exact = decimal_product(&[3_800_003, 37_001, 1_000_000]);
    let total = rows[&7].mass_distance;
    eprintln!("million movements: kg·mm={total:?}, decimal product={exact}");
    assert_eq!(total.get().to_string(), exact, "kg·mm accumulation drift");
    assert_eq!(rows[&7], totals(140_603_911_003_000_000, 37_001, 37_001));
    // One rounding at the report boundary. Rounding per movement would
    // lose 603,911 tonne-km even before the final fractional remainder.
    let report = total
        .tonne_kilometers()
        .unwrap()
        .rounded(Rounding::HalfEven)
        .unwrap();
    assert_eq!(report, (140_603_911, Rational::new(3, 1_000).unwrap()));
}

#[test]
fn proration_at_support_boundary() {
    let link = link();
    // Supplied out of order; both counties use the same absolute chainage.
    let cuts = [cut(link, 2, 370, 1_000, 1), cut(link, 1, 0, 370, 1)];
    let rows = account_movements(&cuts, [(span(link, 0, 1_000, 1), Kg::new(111))]).unwrap();
    eprintln!("37/63 county split, 111 kg over 1,000 mm: {rows:?}");
    assert_eq!(rows[&1], totals(41_070, 370, 370));
    assert_eq!(rows[&2], totals(69_930, 630, 630));
    let rows = account_movements(&cuts, [(span(link, 369, 371, 1), Kg::new(111))]).unwrap();
    assert_eq!(rows[&1].mass_distance, KgMm::new(111));
    assert_eq!(rows[&2].mass_distance, KgMm::new(111));
}

#[test]
fn route_vs_track_mile_denominators() {
    let link = link();
    let cuts = [cut(link, 5, 0, 100, 2)];
    let empty = account_movements(&cuts, []).unwrap();
    eprintln!("double track, no traffic: {empty:?}");
    assert_eq!(empty[&5], totals(0, 100, 200));
    let rows = account_movements(
        &cuts,
        [
            (span(link, 0, 100, 1), Kg::new(60)),
            (span(link, 0, 100, 2), Kg::new(70)),
        ],
    )
    .unwrap();
    assert_eq!(rows[&5], totals(13_000, 100, 200));
}

#[test]
fn partial_traversal_crosses_disjoint_parts_of_one_support() {
    let link = link();
    let cuts = [
        cut(link, 5, 0, 10, 1),
        cut(link, 9, 10, 20, 1),
        cut(link, 5, 30, 40, 2),
    ];
    let rows = account_movements(&cuts, [(span(link, 7, 34, 1), Kg::new(10))]).unwrap();
    assert_eq!(rows[&5], totals(70, 20, 30));
    assert_eq!(rows[&9], totals(100, 10, 10));
}

#[test]
fn refuses_invalid_partitions_and_incompatible_geometry() {
    let link = link();
    let a = cut(link, 1, 0, 10, 1);
    assert!(matches!(
        account_movements(&[a, cut(link, 2, 9, 12, 1)], []),
        Err(AccountingError::OverlappingIntervals { .. })
    ));
    assert!(matches!(
        account_movements(&[cut(link, 2, 3, 3, 1)], []),
        Err(AccountingError::EmptyInterval(_))
    ));
    assert!(matches!(
        account_movements(&[cut(link, 2, 3, 4, 0)], []),
        Err(AccountingError::NoTracks(_))
    ));
    let other = LinkVersionRef {
        geometry_version: GeometryVersionId::new(ContentHash::hash(b"revised")),
        ..link
    };
    assert!(matches!(
        account_movements(&[a], [(span(other, 0, 10, 1), Kg::new(1))]),
        Err(AccountingError::GeometryMismatch { .. })
    ));
    assert!(matches!(
        account_movements(&[a, cut(other, 2, 10, 20, 1)], []),
        Err(AccountingError::GeometryMismatch { .. })
    ));
    let circle = SpanRef::circular(
        link,
        Mm::new(8),
        Mm::new(2),
        Mm::new(10),
        TrackSlot::Main(1),
    )
    .unwrap();
    assert_eq!(
        account_movements(&[a], [(circle, Kg::new(1))]),
        Err(AccountingError::CircularTraversal(link))
    );
}

#[test]
fn refuses_mass_distance_and_denominator_overflow() {
    let link = link();
    // Each product fits in i128. Adding two exceeds i128::MAX.
    let distance = 1_u64 << 63;
    let traversal = (span(link, 0, distance, 1), Kg::new(distance));
    assert_eq!(
        account_movements(&[cut(link, 1, 0, distance, 1)], [traversal; 2]),
        Err(AccountingError::Quantity(QuantityFault::Overflow))
    );
    assert_eq!(
        account_movements(&[cut(link, 1, 0, u64::MAX, 2)], []),
        Err(AccountingError::Quantity(QuantityFault::Overflow))
    );
}

#[test]
fn unreported_parallel_tracks_never_yield_a_complete_denominator() {
    use frr_gen::movement::accounting::{MileageCoverage::*, account_movements_with_coverage};
    let link = link();
    let unknown = cut(link, 1, 0, 40, 0);
    for strict in [RouteAndTrack, TrackOnly] {
        assert_eq!(
            account_movements_with_coverage([(unknown, strict)], []),
            Err(AccountingError::NoTracks(unknown))
        );
    }
    let counted = cut(link, 1, 40, 50, 3);
    for route in [false, true] {
        let policies = [(unknown, Reported { route }), (counted, Reported { route })];
        let rows = account_movements_with_coverage(policies, [(span(link, 10, 46, 1), Kg::new(5))])
            .unwrap();
        let row = rows[&1];
        assert_eq!(
            row,
            SupportTotals {
                uncounted_length: Mm::new(40),
                ..totals(180, if route { 50 } else { 0 }, 30)
            }
        );
        assert_eq!(row.complete_track_length(), None);
        let empty = account_movements_with_coverage([policies[1]], []).unwrap();
        assert_eq!(empty[&1].complete_track_length(), Some(Mm::new(30)));
        assert!(matches!(
            account_movements_with_coverage([policies[0], policies[0]], []),
            Err(AccountingError::OverlappingIntervals { .. })
        ));
    }
    let other = generate_topology("shortline-mini/v1", 0)
        .unwrap()
        .graph
        .spans()
        .iter()
        .map(|s| s.link())
        .find(|v| v.link != link.link)
        .unwrap();
    let policy = Reported { route: false };
    assert_eq!(
        account_movements_with_coverage(
            [
                (cut(link, 1, 0, u64::MAX, 0), policy),
                (cut(other, 1, 0, 1, 0), policy),
            ],
            []
        ),
        Err(AccountingError::Quantity(QuantityFault::Overflow))
    );
    eprintln!("Uncounted track retained with and without route mileage, including overflow");
}

#[test]
fn siding_on_a_separate_link_counts_track_and_actual_traversal_only() {
    use frr_gen::movement::accounting::{MileageCoverage, account_movements_with_coverage};
    use frr_net_schema::TrackSlot;

    let world = generate_topology("shortline-mini/v1", 7).unwrap();
    let main = world
        .graph
        .spans()
        .iter()
        .find(|span| matches!(span.track(), TrackSlot::Main(_)))
        .unwrap()
        .link();
    let siding = world
        .graph
        .spans()
        .iter()
        .find(|span| matches!(span.track(), TrackSlot::Siding(_)))
        .unwrap();
    assert_ne!(main.link, siding.link().link);
    let covered = [
        (cut(main, 7, 0, 900, 1), MileageCoverage::RouteAndTrack),
        (
            cut(siding.link(), 7, 0, 1000, 1),
            MileageCoverage::TrackOnly,
        ),
    ];
    let on_siding =
        SpanRef::linear(siding.link(), Mm::new(100), Mm::new(800), siding.track()).unwrap();
    let empty = account_movements_with_coverage(covered, []).unwrap();
    assert_eq!(empty[&7], totals(0, 900, 1900));
    let traffic = account_movements_with_coverage(
        covered,
        [(span(main, 0, 900, 1), Kg::new(3)), (on_siding, Kg::new(2))],
    )
    .unwrap();
    assert_eq!(traffic[&7], totals(4100, 900, 1900));
    let overlap = [(covered[1].0, MileageCoverage::RouteAndTrack), covered[1]];
    assert!(matches!(
        account_movements_with_coverage(overlap, []),
        Err(AccountingError::OverlappingIntervals { .. })
    ));
}
